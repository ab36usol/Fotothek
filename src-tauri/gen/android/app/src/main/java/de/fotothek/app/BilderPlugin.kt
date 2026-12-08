package de.fotothek.app

// Bilder entschlüsseln, die die Fotothek nicht selbst lesen kann (nur Android): iPhone-Fotos (HEIC) und
// Standbilder aus Videos. Am PC übernimmt das Windows (wic.rs, video.rs). Aufgerufen aus Rust (src-tauri/src/handy_bilder.rs).
// Die Pixel gehen als Rohdaten (RGB, 3 Byte je Bildpunkt) über eine Datei im Cache-Ordner der App an Rust,
// Rust löscht sie gleich wieder. Die Originale werden nur gelesen.

import android.app.Activity
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.media.MediaMetadataRetriever
import android.os.Build
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File
import java.io.FileOutputStream
import java.util.UUID
import java.util.concurrent.Executors

@InvokeArg
class BildAuftrag {
  var pfad: String = ""
  /** Kurze Kante mindestens so groß (0 = volle Größe) */
  var kante: Int = 0
  /** Nur Videos: Stelle in Millisekunden */
  var stelleMs: Long = 0
}

@TauriPlugin
class BilderPlugin(private val activity: Activity) : Plugin(activity) {
  // Nicht im Haupt-Thread entschlüsseln (die Oberfläche bliebe sonst stehen); zwei gleichzeitig reichen
  private val arbeiter = Executors.newFixedThreadPool(2)

  init {
    // Reste von einem Absturz aufräumen
    activity.cacheDir.listFiles { f -> f.name.startsWith("bild-") && f.name.endsWith(".rgb") }?.forEach { it.delete() }
  }

  private fun imHintergrund(invoke: Invoke, arbeit: () -> JSObject) {
    arbeiter.execute {
      try {
        invoke.resolve(arbeit())
      } catch (e: Throwable) {
        invoke.reject(e.message ?: e.toString())
      }
    }
  }

  /** HEIC kann Android erst ab Version 9 entschlüsseln – davor „fehlt“ es (wie die Erweiterung unter Windows) */
  private fun heicMoeglich(pfad: String) =
    Build.VERSION.SDK_INT >= 28 || !(pfad.endsWith(".heic", true) || pfad.endsWith(".heif", true))

  @Command
  fun bildPruefen(invoke: Invoke) {
    val a = invoke.parseArgs(BildAuftrag::class.java)
    imHintergrund(invoke) {
      if (!heicMoeglich(a.pfad)) throw IllegalStateException("fehlt: HEIC erst ab Android 9")
      val o = BitmapFactory.Options().apply { inJustDecodeBounds = true }
      BitmapFactory.decodeFile(a.pfad, o)
      if (o.outWidth <= 0 || o.outHeight <= 0) throw IllegalStateException("Bild kann nicht entschlüsselt werden")
      JSObject().apply {
        put("breite", o.outWidth)
        put("hoehe", o.outHeight)
      }
    }
  }

  /** Bild wie gespeichert (ohne Drehen), bei `kante` > 0 gleich beim Entschlüsseln verkleinert */
  @Command
  fun bildLesen(invoke: Invoke) {
    val a = invoke.parseArgs(BildAuftrag::class.java)
    imHintergrund(invoke) {
      if (!heicMoeglich(a.pfad)) throw IllegalStateException("fehlt: HEIC erst ab Android 9")
      val masse = BitmapFactory.Options().apply { inJustDecodeBounds = true }
      BitmapFactory.decodeFile(a.pfad, masse)
      var stufe = 1
      if (a.kante > 0) {
        val kurz = minOf(masse.outWidth, masse.outHeight)
        while (kurz / (stufe * 2) >= a.kante) stufe *= 2
      }
      val o = BitmapFactory.Options().apply {
        inSampleSize = stufe
        inPreferredConfig = Bitmap.Config.ARGB_8888
      }
      val bild = BitmapFactory.decodeFile(a.pfad, o) ?: throw IllegalStateException("Bild kann nicht entschlüsselt werden")
      rohdaten(bild, 0)
    }
  }

  /** Standbild aus einem Video; `drehung`: um so viel Grad hat Android das Bild schon gedreht */
  @Command
  fun videoBild(invoke: Invoke) {
    val a = invoke.parseArgs(BildAuftrag::class.java)
    imHintergrund(invoke) {
      val r = MediaMetadataRetriever()
      try {
        r.setDataSource(a.pfad)
        val drehung = r.extractMetadata(MediaMetadataRetriever.METADATA_KEY_VIDEO_ROTATION)?.toIntOrNull() ?: 0
        val bild =
          r.getFrameAtTime(a.stelleMs * 1000, MediaMetadataRetriever.OPTION_CLOSEST_SYNC)
            ?: r.getFrameAtTime(0, MediaMetadataRetriever.OPTION_CLOSEST_SYNC)
            ?: throw IllegalStateException("Kein Standbild im Video")
        rohdaten(bild, drehung)
      } finally {
        r.release()
      }
    }
  }

  /** Pixel zeilenweise als RGB in eine Datei schreiben (spart Speicher bei großen Fotos) */
  private fun rohdaten(bild0: Bitmap, drehung: Int): JSObject {
    val bild =
      if (Build.VERSION.SDK_INT >= 26 && bild0.config == Bitmap.Config.HARDWARE) {
        bild0.copy(Bitmap.Config.ARGB_8888, false).also { bild0.recycle() }
      } else {
        bild0
      }
    val b = bild.width
    val h = bild.height
    val datei = File(activity.cacheDir, "bild-${UUID.randomUUID()}.rgb")
    try {
      val zeile = IntArray(b)
      val bytes = ByteArray(b * 3)
      FileOutputStream(datei).buffered(1 shl 20).use { aus ->
        for (y in 0 until h) {
          bild.getPixels(zeile, 0, b, 0, y, b, 1)
          var i = 0
          for (p in zeile) {
            bytes[i++] = (p shr 16).toByte()
            bytes[i++] = (p shr 8).toByte()
            bytes[i++] = p.toByte()
          }
          aus.write(bytes)
        }
      }
    } catch (e: Throwable) {
      datei.delete()
      throw e
    } finally {
      bild.recycle()
    }
    return JSObject().apply {
      put("datei", datei.absolutePath)
      put("breite", b)
      put("hoehe", h)
      put("drehung", drehung)
    }
  }
}
