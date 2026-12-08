<script lang="ts">
  // Begrüßung beim ersten Start: 3 kurze Schritte. Esc oder „Los geht's“ schließt.
  import ArrowRight from "@lucide/svelte/icons/arrow-right";
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import Check from "@lucide/svelte/icons/check";
  import ImagePlus from "@lucide/svelte/icons/image-plus";
  import FolderPlus from "@lucide/svelte/icons/folder-plus";
  import Upload from "@lucide/svelte/icons/upload";
  import Images from "@lucide/svelte/icons/images";
  import ShieldCheck from "@lucide/svelte/icons/shield-check";
  import HardDrive from "@lucide/svelte/icons/hard-drive";
  import Dialog from "./Dialog.svelte";
  import Knopf from "./Knopf.svelte";
  import { tick } from "svelte";
  import SchriftWahl from "./SchriftWahl.svelte";
  import { aussehen } from "../lib/aussehen.svelte";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  const ANZAHL = 3;
  const WEG_SYMBOL = [ImagePlus, FolderPlus, Upload];
  let schritt = $state(1);

  $effect(() => {
    zustand.einstellungenLaden();
    zustand.handyLaden();
  });

  // Handy: Schritt 2 fragt nach der Erlaubnis für die Fotos (statt der Wege für den PC)
  let freigabe = $state<"offen" | "laeuft" | "fertig" | "ohne">("offen");
  async function freigeben() {
    freigabe = "laeuft";
    freigabe = (await zustand.handyFreigeben()) === "keine" ? "ohne" : "fertig";
  }

  /** Schritt wechseln; der Tastatur-Fokus landet wieder auf dem Hauptknopf (Enter geht weiter) */
  async function gehe(n: number) {
    schritt = n;
    await tick();
    document.querySelector<HTMLElement>("dialog[open] .knoepfe button:last-child")?.focus();
  }

  function fertig() {
    aussehen.begruessungGesehen();
    zustand.begruessung = false;
  }

  const titel = $derived(
    schritt === 1
      ? T.begruessung.titel1
      : schritt === 2
        ? zustand.handy
          ? T.handy.begruessungTitel
          : T.begruessung.titel2
        : T.begruessung.titel3,
  );
</script>

<Dialog {titel} onabbrechen={fertig} breit>
  <p class="schritt">{T.begruessung.schritt(schritt, ANZAHL)}</p>
  {#if schritt === 1}
    <div class="bild"><Images size={96} strokeWidth={1.5} aria-hidden={true} /></div>
    <p>{T.begruessung.text1}</p>
  {:else if schritt === 2 && zustand.handy}
    <p>{T.handy.begruessungText}</p>
    {#if zustand.handy.erlaubnis !== "keine" && freigabe !== "ohne"}
      <p class="hinweis"><Check size={28} aria-hidden={true} /><span>{T.handy.begruessungFertig}</span></p>
    {:else}
      {#if freigabe === "ohne"}
        <p class="hinweis"><span>{T.handy.begruessungOhne}</span></p>
      {/if}
      <Knopf symbol={Images} text={T.handy.freigeben} art="haupt" deaktiviert={freigabe === "laeuft"} onclick={freigeben} />
    {/if}
  {:else if schritt === 2}
    <ul class="wege">
      {#each T.begruessung.wege as w, i (w.titel)}
        {@const Symbol = WEG_SYMBOL[i]}
        <li>
          <Symbol size={36} aria-hidden={true} />
          <span><strong>{w.titel}</strong> – {w.text}</span>
        </li>
      {/each}
    </ul>
    <p class="hinweis"><ShieldCheck size={28} aria-hidden={true} /><span>{T.begruessung.text2}</span></p>
  {:else}
    {#if zustand.handy}
      <p>{T.begruessung.text3handy}</p>
    {:else}
      <p>{T.begruessung.text3}</p>
    {/if}
    {#if zustand.einstellungen && !zustand.handy}
      <p class="pfad"><HardDrive size={26} aria-hidden={true} /><span>{zustand.einstellungen.bibliothek}</span></p>
    {/if}
    <p>{T.begruessung.text3schrift}</p>
    <SchriftWahl />
  {/if}
  {#snippet knoepfe()}
    {#if schritt > 1}
      <Knopf symbol={ArrowLeft} text={T.begruessung.zurueck} onclick={() => gehe(schritt - 1)} />
    {/if}
    {#if schritt < ANZAHL}
      <Knopf symbol={ArrowRight} text={T.begruessung.weiter} art="haupt" onclick={() => gehe(schritt + 1)} />
    {:else}
      <Knopf symbol={Check} text={T.begruessung.los} art="haupt" onclick={fertig} />
    {/if}
  {/snippet}
</Dialog>

<style>
  p {
    margin: 0 0 14px;
  }
  .schritt {
    color: var(--text-leise);
    font-size: var(--schrift);
  }
  .bild {
    display: flex;
    justify-content: center;
    color: var(--akzent);
    margin: 8px 0 16px;
  }
  .wege {
    list-style: none;
    margin: 0 0 16px;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .wege li {
    display: flex;
    align-items: center;
    gap: 16px;
  }
  .wege :global(svg) {
    flex: none;
    color: var(--akzent);
  }
  .hinweis,
  .pfad {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 16px;
    border-radius: 12px;
    background: var(--hg-flaeche);
  }
  .hinweis :global(svg),
  .pfad :global(svg) {
    flex: none;
  }
  .pfad {
    font-weight: 700;
    overflow-wrap: anywhere;
  }
</style>
