<script lang="ts">
  // Fenster in der Mitte (modal). Esc oder „Abbrechen“ schließt; der Tastatur-Fokus bleibt im Fenster.
  import type { Snippet } from "svelte";

  interface Props {
    titel: string;
    onabbrechen: () => void;
    children: Snippet;
    knoepfe: Snippet;
    /** Schmal für kurze Rückfragen, breit für Listen */
    breit?: boolean;
  }

  let { titel, onabbrechen, children, knoepfe, breit = false }: Props = $props();

  let fenster: HTMLDialogElement | undefined = $state();
  const kennung = `dialog-${Math.random().toString(36).slice(2)}`;

  $effect(() => {
    if (fenster && !fenster.open) fenster.showModal();
  });
</script>

<dialog
  bind:this={fenster}
  class:breit
  aria-labelledby={kennung}
  oncancel={(e) => {
    e.preventDefault();
    onabbrechen();
  }}
>
  <h2 id={kennung}>{titel}</h2>
  <div class="inhalt">
    {@render children()}
  </div>
  <div class="knoepfe">
    {@render knoepfe()}
  </div>
</dialog>

<style>
  dialog {
    width: min(620px, calc(100vw - 32px));
    /* Uhrzeit-Leiste und Gestenleiste auf dem Handy freihalten (am PC sind beide 0) */
    top: env(safe-area-inset-top, 0px);
    bottom: env(safe-area-inset-bottom, 0px);
    max-height: calc(100dvh - 48px - env(safe-area-inset-top, 0px) - env(safe-area-inset-bottom, 0px));
    padding: 28px 30px 24px;
    border: 3px solid var(--linie);
    border-radius: 18px;
    background: var(--hg);
    color: var(--text);
    box-shadow: 0 18px 60px rgba(0, 0, 0, 0.35);
    display: flex;
    flex-direction: column;
  }
  dialog:not([open]) {
    display: none;
  }
  dialog.breit {
    width: min(760px, calc(100vw - 32px));
  }
  dialog::backdrop {
    background: rgba(0, 0, 0, 0.55);
  }
  h2 {
    margin: 0 0 14px;
    font-size: var(--schrift-titel);
    line-height: 1.25;
  }
  .inhalt {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    /* Platz für den Fokusrahmen (wird sonst vom Rollbereich abgeschnitten) */
    padding: 8px;
    margin: -8px;
    font-size: var(--schrift-gross);
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 12px;
    margin-top: 24px;
  }
  @media (max-width: 700px) {
    dialog,
    dialog.breit {
      width: calc(100vw - 16px);
      max-width: none;
      max-height: calc(100dvh - 16px - env(safe-area-inset-top, 0px) - env(safe-area-inset-bottom, 0px));
      padding: 20px 16px 16px;
      border-width: 2px;
    }
    .knoepfe {
      margin-top: 16px;
    }
  }
</style>
