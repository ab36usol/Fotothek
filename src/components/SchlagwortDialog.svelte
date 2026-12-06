<script lang="ts">
  // Schlagwörter für ein Foto oder eine Auswahl: vorhandene sehen und entfernen, neue eintippen
  // (mit Vorschlägen beim Tippen) oder einen Vorschlag anklicken.
  import X from "@lucide/svelte/icons/x";
  import Check from "@lucide/svelte/icons/check";
  import Plus from "@lucide/svelte/icons/plus";
  import Tag from "@lucide/svelte/icons/tag";
  import Undo2 from "@lucide/svelte/icons/undo-2";
  import Dialog from "./Dialog.svelte";
  import Knopf from "./Knopf.svelte";
  import { api, type SchlagwortEintrag, type SchlagwortInAuswahl } from "../lib/api";
  import { falten, zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  interface Props {
    fotos: number[];
  }

  let { fotos }: Props = $props();

  let vorhanden = $state<SchlagwortInAuswahl[]>([]);
  let eingabe = $state("");
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  /** Zuletzt entfernt – für „Rückgängig“ direkt im Fenster */
  let entfernt = $state<{ name: string; weg: SchlagwortEintrag[] } | null>(null);
  let feld: HTMLInputElement | undefined = $state();

  // Vorhandene Schlagwörter laden – und nach jeder Änderung neu
  $effect(() => {
    zustand.schlagwortStand;
    const liste = fotos;
    api
      .schlagwoerterDerFotos(liste)
      .then((v) => {
        if (liste === fotos) vorhanden = v;
      })
      .catch((e) => console.error(e));
  });

  /** Vorschläge: passend zur Eingabe (Anfang zuerst), sonst die häufigsten. Ohne die, die alle Fotos schon haben. */
  const vorschlaege = $derived.by(() => {
    const schonAlle = new Set(vorhanden.filter((v) => v.anzahl >= fotos.length).map((v) => v.id));
    const kandidaten = zustand.schlagwoerter.filter((s) => !schonAlle.has(s.id));
    const t = falten(eingabe.trim());
    if (t === "") return [...kandidaten].sort((a, b) => b.anzahl - a.anzahl).slice(0, 12);
    // Passend im Namen zuerst (Anfang vor Mitte), danach passend über ein Ober-Schlagwort („Tiere“ → „Hund“)
    const rang = (s: { name: string; id: number }) => {
      const n = falten(s.name);
      if (n.startsWith(t)) return 0;
      if (n.includes(t)) return 1;
      return falten(zustand.schlagwortPfad(s.id)).includes(t) ? 2 : 3;
    };
    return kandidaten
      .map((s) => ({ s, r: rang(s) }))
      .filter((x) => x.r < 3)
      .sort((a, b) => a.r - b.r || b.s.anzahl - a.s.anzahl)
      .map((x) => x.s)
      .slice(0, 12);
  });

  /** Ober-Schlagwörter als kleiner Hinweis („in Tiere“) */
  function oben(id: number): string | null {
    const p = zustand.schlagwortBaum.pfad(id);
    return p.length > 1
      ? p
          .slice(0, -1)
          .map((k) => k.name)
          .join(" › ")
      : null;
  }

  async function vergeben(name: string) {
    if (laeuft) return;
    laeuft = true;
    fehler = await zustand.schlagwortVergeben(fotos, name);
    laeuft = false;
    if (fehler === null) {
      eingabe = "";
      entfernt = null;
    }
    feld?.focus();
  }

  function absenden(e: SubmitEvent) {
    e.preventDefault();
    vergeben(eingabe);
  }

  async function entfernen(s: SchlagwortInAuswahl) {
    const weg = await zustand.schlagwortEntfernen(fotos, s.id, false);
    if (weg && weg.length > 0) entfernt = { name: s.name, weg };
  }

  async function rueckgaengig() {
    if (!entfernt) return;
    const weg = entfernt.weg;
    entfernt = null;
    await zustand.schlagwortZurueck(weg, false);
  }

  function schliessen() {
    zustand.schlagwortDialog = null;
  }
</script>

<Dialog titel={T.schlagwoerter.dialogTitel(fotos.length)} onabbrechen={schliessen} breit>
  <p class="leise">{fotos.length === 1 ? T.schlagwoerter.vorhandenEins : T.schlagwoerter.vorhandenMehrere}</p>
  {#if vorhanden.length === 0}
    <p class="keine">{T.schlagwoerter.keine}</p>
  {:else}
    <ul class="chips">
      {#each vorhanden as s (s.id)}
        <li class="chip">
          <Tag size={22} aria-hidden={true} />
          <span class="chip-name">{s.name}</span>
          {#if fotos.length > 1}<span class="chip-anzahl">{T.schlagwoerter.beiAnzahl(s.anzahl, fotos.length)}</span>{/if}
          <button type="button" class="chip-weg" aria-label={T.schlagwoerter.entfernenBeschriftung(s.name)} title={T.schlagwoerter.entfernenBeschriftung(s.name)} onclick={() => entfernen(s)}>
            <X size={24} aria-hidden={true} />
          </button>
        </li>
      {/each}
    </ul>
  {/if}
  {#if entfernt}
    <div class="entfernt" role="status">
      <span>{T.schlagwoerter.entferntKurz(entfernt.name)}</span>
      <Knopf symbol={Undo2} text={T.knoepfe.rueckgaengig} onclick={rueckgaengig} />
    </div>
  {/if}

  <form class="neu" onsubmit={absenden}>
    <label for="schlagworteingabe">{T.schlagwoerter.eingabeBeschriftung}</label>
    <div class="neu-zeile">
      <!-- svelte-ignore a11y_autofocus -->
      <input
        id="schlagworteingabe"
        type="text"
        bind:this={feld}
        bind:value={eingabe}
        oninput={() => (fehler = null)}
        placeholder={T.schlagwoerter.eingabePlatzhalter}
        maxlength="200"
        autocomplete="off"
        spellcheck="false"
        autofocus
        aria-invalid={fehler !== null}
      />
      <Knopf symbol={Plus} text={T.knoepfe.hinzufuegen} typ="submit" art="haupt" deaktiviert={laeuft} />
    </div>
    {#if fehler}
      <p class="fehler" role="alert">{fehler}</p>
    {/if}
  </form>

  {#if vorschlaege.length > 0}
    <p class="leise vorschlag-titel">{T.schlagwoerter.vorschlaege}</p>
    <ul class="vorschlaege">
      {#each vorschlaege as s (s.id)}
        <li>
          <button type="button" class="vorschlag" disabled={laeuft} onclick={() => vergeben(s.name)}>
            <Plus size={22} aria-hidden={true} />
            <span>{s.name}</span>
            {#if oben(s.id)}<span class="vorschlag-oben">{T.schlagwoerter.inOben(oben(s.id)!)}</span>{/if}
          </button>
        </li>
      {/each}
    </ul>
  {/if}

  {#snippet knoepfe()}
    <Knopf symbol={Check} text={T.filter.fertig} art="haupt" onclick={schliessen} />
  {/snippet}
</Dialog>

<style>
  p {
    margin: 0 0 12px;
  }
  .leise {
    color: var(--text-leise);
  }
  .keine {
    font-style: italic;
  }
  .vorschlag-oben {
    color: var(--text-leise);
    font-size: var(--schrift);
  }
  .chips,
  .vorschlaege {
    list-style: none;
    margin: 0 0 16px;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 48px;
    padding: 0 4px 0 14px;
    border: 2px solid var(--akzent);
    border-radius: 24px;
    background: var(--akzent-hell);
  }
  .chip-name {
    font-weight: 700;
  }
  .chip-anzahl {
    color: var(--text-leise);
    font-size: var(--schrift);
  }
  .chip-weg {
    width: 44px;
    height: 44px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: none;
    border-radius: 50%;
    background: transparent;
    cursor: pointer;
  }
  .chip-weg:hover {
    background: var(--hg-flaeche-stark);
  }
  .entfernt {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 12px;
    margin-bottom: 16px;
    padding: 8px 12px;
    border-radius: 12px;
    background: var(--hg-flaeche);
  }
  .neu {
    border-top: 2px solid var(--linie);
    padding-top: 16px;
    margin-bottom: 12px;
  }
  label {
    display: block;
    font-weight: 700;
    margin-bottom: 8px;
  }
  .neu-zeile {
    display: flex;
    gap: 10px;
  }
  input[type="text"] {
    flex: 1;
    min-width: 0;
    min-height: var(--knopf-hoehe);
    padding: 0 14px;
    font: inherit;
    color: var(--text);
    background: var(--hg);
    border: 2px solid var(--linie);
    border-radius: 10px;
  }
  input[type="text"][aria-invalid="true"] {
    border-color: var(--gefahr);
  }
  .fehler {
    margin-top: 10px;
    color: var(--gefahr);
    font-weight: 700;
  }
  .vorschlag-titel {
    font-size: var(--schrift);
  }
  .vorschlag {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 44px;
    padding: 0 16px 0 10px;
    border: 2px solid var(--linie);
    border-radius: 22px;
    background: transparent;
    cursor: pointer;
    font-size: var(--schrift);
  }
  .vorschlag:hover:not(:disabled) {
    background: var(--hg-flaeche);
    border-color: var(--akzent);
  }
</style>
