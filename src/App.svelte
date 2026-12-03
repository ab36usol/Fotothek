<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { open } from "@tauri-apps/plugin-dialog";
  import ImagePlus from "@lucide/svelte/icons/image-plus";
  import FolderPlus from "@lucide/svelte/icons/folder-plus";
  import Images from "@lucide/svelte/icons/images";
  import Upload from "@lucide/svelte/icons/upload";
  import TriangleAlert from "@lucide/svelte/icons/triangle-alert";

  import Knopf from "./components/Knopf.svelte";
  import FotoRaster from "./components/FotoRaster.svelte";
  import Grossansicht from "./components/Grossansicht.svelte";
  import Fortschritt from "./components/Fortschritt.svelte";
  import Meldungen from "./components/Meldungen.svelte";
  import { zustand } from "./lib/zustand.svelte";
  import { T } from "./lib/texte";

  let fokus = $state(0);
  let ziehen = $state(false);
  let raster: HTMLDivElement | undefined = $state();

  const BILD_ENDUNGEN = ["jpg", "jpeg", "jpe", "png", "webp", "gif"];

  onMount(() => {
    zustand.start();
    let aufheben: (() => void) | undefined;
    getCurrentWebview()
      .onDragDropEvent((e) => {
        const t = e.payload.type;
        if (t === "enter" || t === "over") ziehen = true;
        else if (t === "leave") ziehen = false;
        else if (t === "drop") {
          ziehen = false;
          zustand.fotosHinzufuegen(e.payload.paths);
        }
      })
      .then((f) => (aufheben = f));
    return () => aufheben?.();
  });

  async function fotosWaehlen() {
    const auswahl = await open({
      title: T.dialog.fotosWaehlen,
      multiple: true,
      directory: false,
      filters: [{ name: T.dialog.bilderFilter, extensions: BILD_ENDUNGEN }],
    });
    if (auswahl) zustand.fotosHinzufuegen(Array.isArray(auswahl) ? auswahl : [auswahl]);
  }

  async function ordnerWaehlen() {
    const auswahl = await open({ title: T.dialog.ordnerWaehlen, directory: true, multiple: false });
    if (auswahl) zustand.fotosHinzufuegen(Array.isArray(auswahl) ? auswahl : [auswahl]);
  }

  function grossansichtSchliessen() {
    if (zustand.grossansicht !== null) fokus = zustand.grossansicht;
    zustand.grossansicht = null;
    // Tastatur-Fokus zurück ins Raster
    queueMicrotask(() => raster?.querySelector<HTMLElement>(".scroller")?.focus());
  }

  const beschaeftigt = $derived(zustand.hinzufuegen !== null);
</script>

<div class="fenster">
  <nav class="leiste" aria-label="Bereiche">
    <div class="logo">
      <Images size={34} aria-hidden={true} />
      <span>{T.programmName}</span>
    </div>
    <button type="button" class="bereich aktiv" aria-current="page">
      <Images size={26} aria-hidden={true} />
      <span>{T.navigation.alleFotos}</span>
    </button>
  </nav>

  <main class="inhalt">
    <header class="kopf">
      <h1>{T.navigation.alleFotos}</h1>
      <div class="aktionen">
        <Knopf symbol={ImagePlus} text={T.knoepfe.fotosHinzufuegen} art="haupt" onclick={fotosWaehlen} deaktiviert={beschaeftigt} />
        <Knopf symbol={FolderPlus} text={T.knoepfe.ordnerHinzufuegen} onclick={ordnerWaehlen} deaktiviert={beschaeftigt} />
      </div>
    </header>

    <Fortschritt />

    <div class="raster" bind:this={raster}>
      {#if zustand.startFehler}
        <div class="leer">
          <TriangleAlert size={72} aria-hidden={true} />
          <p class="gross">{T.fehler.startFehler}</p>
        </div>
      {:else if zustand.geladen && zustand.fotos.length === 0}
        <div class="leer">
          <Images size={96} aria-hidden={true} strokeWidth={1.5} />
          <h2>{T.leer.titel}</h2>
          <p>{T.leer.text}</p>
          <div class="leer-knoepfe">
            <Knopf symbol={ImagePlus} text={T.knoepfe.fotosHinzufuegen} art="haupt" gross onclick={fotosWaehlen} deaktiviert={beschaeftigt} />
            <Knopf symbol={FolderPlus} text={T.knoepfe.ordnerHinzufuegen} gross onclick={ordnerWaehlen} deaktiviert={beschaeftigt} />
          </div>
          <p class="leise">{T.leer.ziehenHinweis}</p>
        </div>
      {:else if zustand.geladen}
        <FotoRaster fotos={zustand.fotos} bind:fokus onoeffnen={(i) => (zustand.grossansicht = i)} />
      {/if}
    </div>
  </main>
</div>

{#if zustand.grossansicht !== null && zustand.fotos.length > 0}
  <Grossansicht fotos={zustand.fotos} bind:index={zustand.grossansicht} onschliessen={grossansichtSchliessen} />
{/if}

{#if ziehen}
  <div class="ablegen" aria-live="assertive">
    <div class="ablegen-karte">
      <Upload size={80} aria-hidden={true} />
      <h2>{T.ablegen.titel}</h2>
      <p>{T.ablegen.text}</p>
    </div>
  </div>
{/if}

<Meldungen />

<style>
  .fenster {
    display: flex;
    height: 100%;
  }
  .leiste {
    width: var(--leiste-breite);
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 16px 12px;
    background: var(--hg-flaeche);
    border-right: 2px solid var(--linie);
  }
  .logo {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px 20px;
    font-size: var(--schrift-gross);
    font-weight: 700;
    color: var(--akzent);
  }
  .bereich {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: var(--knopf-hoehe);
    padding: 0 14px;
    border: 2px solid transparent;
    border-radius: var(--rundung);
    background: transparent;
    font-weight: 700;
    text-align: left;
    cursor: pointer;
  }
  .bereich:hover {
    background: var(--hg-flaeche-stark);
  }
  .bereich.aktiv {
    background: var(--akzent);
    color: var(--akzent-text);
  }
  .inhalt {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .kopf {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 12px;
    padding: 14px var(--rand);
    border-bottom: 2px solid var(--linie);
  }
  h1 {
    margin: 0;
    font-size: var(--schrift-titel);
  }
  .aktionen {
    display: flex;
    gap: 12px;
    flex-wrap: wrap;
  }
  .raster {
    flex: 1;
    min-height: 0;
  }
  .leer {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    gap: 12px;
    padding: 24px;
    max-width: 760px;
    margin: 0 auto;
    color: var(--text);
  }
  .leer h2 {
    margin: 8px 0 0;
    font-size: var(--schrift-titel);
  }
  .leer p {
    margin: 0;
    font-size: var(--schrift-gross);
  }
  .leer .leise {
    font-size: var(--schrift);
    color: var(--text-leise);
  }
  .leer-knoepfe {
    display: flex;
    gap: 16px;
    flex-wrap: wrap;
    justify-content: center;
    margin: 20px 0;
  }
  .gross {
    font-size: var(--schrift-gross);
  }
  .ablegen {
    position: fixed;
    inset: 0;
    z-index: 60;
    display: flex;
    align-items: center;
    justify-content: center;
    background: color-mix(in srgb, var(--akzent) 30%, transparent);
    pointer-events: none;
  }
  .ablegen-karte {
    text-align: center;
    padding: 40px 56px;
    border: 5px dashed var(--akzent);
    border-radius: 24px;
    background: var(--hg);
    max-width: 600px;
  }
  .ablegen-karte h2 {
    font-size: var(--schrift-titel);
    margin: 12px 0 8px;
  }
  .ablegen-karte p {
    font-size: var(--schrift-gross);
    margin: 0;
  }
</style>
