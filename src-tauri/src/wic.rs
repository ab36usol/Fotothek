//! Bilder mit den Bausteinen von Windows entschlüsseln (Windows Imaging Component, „WIC“).
//! Für iPhone-Fotos (HEIC) braucht Windows die Erweiterungen „HEIF-Bilderweiterungen“ und
//! „HEVC-Videoerweiterungen“ aus dem Microsoft Store. Fehlen sie, gibt es `WicFehler::ErweiterungFehlt`.
//! Keine Netzwerkfunktionen – nur Dateien lesen.

use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WicFehler {
    /// Windows kann dieses Format nicht öffnen (Erweiterung fehlt)
    ErweiterungFehlt,
    /// Datei beschädigt oder unlesbar
    Kaputt(String),
}

impl std::fmt::Display for WicFehler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WicFehler::ErweiterungFehlt => write!(f, "Windows-Erweiterung für dieses Format fehlt"),
            WicFehler::Kaputt(t) => write!(f, "{t}"),
        }
    }
}

#[cfg(windows)]
mod innen {
    use super::WicFehler;
    use image::{DynamicImage, RgbImage};
    use std::path::Path;
    use windows::core::{Interface, HSTRING};
    use windows::Win32::Foundation::GENERIC_READ;
    use windows::Win32::Graphics::Imaging::*;
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED};

    fn fehler(e: windows::core::Error) -> WicFehler {
        let code = e.code();
        // Kein passender Baustein (HEIF-Erweiterung fehlt) oder Media Foundation ohne HEVC-Erweiterung (0xC00D…)
        // 0x88982F50 = WINCODEC_ERR_COMPONENTNOTFOUND
        if code.0 as u32 == 0x8898_2F50 || (code.0 as u32) & 0xFFFF_0000 == 0xC00D_0000 {
            WicFehler::ErweiterungFehlt
        } else {
            WicFehler::Kaputt(format!("{e}"))
        }
    }

    fn fabrik() -> Result<IWICImagingFactory, WicFehler> {
        // COM für diesen Faden einschalten (schadet nicht, wenn es schon an ist)
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).map_err(fehler)
        }
    }

    fn erstes_bild(f: &IWICImagingFactory, pfad: &Path) -> Result<IWICBitmapFrameDecode, WicFehler> {
        let name = HSTRING::from(pfad.as_os_str());
        unsafe {
            let d = f
                .CreateDecoderFromFilename(&name, None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)
                .map_err(fehler)?;
            d.GetFrame(0).map_err(fehler)
        }
    }

    pub fn pruefen(pfad: &Path) -> Result<(), WicFehler> {
        let f = fabrik()?;
        erstes_bild(&f, pfad).map(|_| ())
    }

    pub fn dekodieren(pfad: &Path, kurze_kante: Option<u32>) -> Result<DynamicImage, WicFehler> {
        let f = fabrik()?;
        let bild = erstes_bild(&f, pfad)?;
        unsafe {
            let (mut b, mut h) = (0u32, 0u32);
            bild.GetSize(&mut b, &mut h).map_err(fehler)?;
            if b == 0 || h == 0 {
                return Err(WicFehler::Kaputt("Größe 0".into()));
            }
            let mut quelle: IWICBitmapSource = bild.cast().map_err(fehler)?;
            // Für Vorschaubilder gleich beim Entschlüsseln verkleinern
            if let Some(k) = kurze_kante {
                let kurz = b.min(h);
                if kurz > k {
                    let faktor = f64::from(k) / f64::from(kurz);
                    let (nb, nh) = (((f64::from(b) * faktor).round() as u32).max(1), ((f64::from(h) * faktor).round() as u32).max(1));
                    let s = f.CreateBitmapScaler().map_err(fehler)?;
                    s.Initialize(&quelle, nb, nh, WICBitmapInterpolationModeFant).map_err(fehler)?;
                    quelle = s.cast().map_err(fehler)?;
                    (b, h) = (nb, nh);
                }
            }
            let u = f.CreateFormatConverter().map_err(fehler)?;
            u.Initialize(&quelle, &GUID_WICPixelFormat24bppRGB, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)
                .map_err(fehler)?;
            let zeile = b.checked_mul(3).ok_or_else(|| WicFehler::Kaputt("zu groß".into()))?;
            let mut pixel = vec![0u8; zeile as usize * h as usize];
            u.CopyPixels(std::ptr::null(), zeile, &mut pixel).map_err(fehler)?;
            RgbImage::from_raw(b, h, pixel).map(DynamicImage::ImageRgb8).ok_or_else(|| WicFehler::Kaputt("Pixel".into()))
        }
    }
}

/// Handy: Android entschlüsselt (handy_bilder.rs, ab Android 9 auch HEIC)
#[cfg(target_os = "android")]
mod innen {
    pub use crate::handy_bilder::{dekodieren, pruefen};
}

#[cfg(not(any(windows, target_os = "android")))]
mod innen {
    use super::WicFehler;
    use std::path::Path;
    pub fn pruefen(_: &Path) -> Result<(), WicFehler> {
        Err(WicFehler::ErweiterungFehlt)
    }
    pub fn dekodieren(_: &Path, _: Option<u32>) -> Result<image::DynamicImage, WicFehler> {
        Err(WicFehler::ErweiterungFehlt)
    }
}

/// Kann Windows die Datei öffnen? (schnell, ohne die Pixel zu entschlüsseln)
pub fn pruefen(pfad: &Path) -> Result<(), WicFehler> {
    innen::pruefen(pfad)
}

/// Erstes Bild der Datei als RGB, wie gespeichert (ohne Drehen). `kurze_kante`: gleich verkleinern.
pub fn dekodieren(pfad: &Path, kurze_kante: Option<u32>) -> Result<image::DynamicImage, WicFehler> {
    innen::dekodieren(pfad, kurze_kante)
}

#[cfg(test)]
mod tests {
    /// Echte iPhone-Fotos (nur von Hand): `$env:FOTOTHEK_TESTHEIC="D:\Bilder\test_HEIC_datein"; cargo test --lib wic -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn echte_heic_dateien() {
        let ordner = std::env::var("FOTOTHEK_TESTHEIC").expect("FOTOTHEK_TESTHEIC setzen");
        for e in std::fs::read_dir(ordner).unwrap().flatten() {
            let p = e.path();
            let a = crate::heif::aufbau(&p).unwrap();
            let t = std::time::Instant::now();
            let voll = super::dekodieren(&p, None).unwrap();
            let t_voll = t.elapsed();
            let t = std::time::Instant::now();
            let klein = super::dekodieren(&p, Some(400)).unwrap();
            if let Ok(z) = std::env::var("FOTOTHEK_TESTAUSGABE") {
                klein.save(std::path::Path::new(&z).join(format!("{}.png", p.file_stem().unwrap().to_string_lossy()))).unwrap();
            }
            println!(
                "{}: Aufbau {}×{} {:?} → angezeigt {:?}; Windows liefert {}×{} in {:?}, verkleinert {}×{} in {:?}",
                p.file_name().unwrap().to_string_lossy(),
                a.breite,
                a.hoehe,
                a.schritte,
                a.angezeigt(),
                voll.width(),
                voll.height(),
                t_voll,
                klein.width(),
                klein.height(),
                t.elapsed()
            );
        }
    }
}
