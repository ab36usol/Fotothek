<script lang="ts">
  // Großer Knopf, immer mit Symbol UND Text.
  import type { Component } from "svelte";

  interface Props {
    symbol: Component<{ size?: number; "aria-hidden"?: boolean; strokeWidth?: number }>;
    text: string;
    onclick?: () => void;
    art?: "haupt" | "neben" | "leise" | "gefahr";
    deaktiviert?: boolean;
    gross?: boolean;
    /** „submit“ für den Hauptknopf eines Formulars (Enter löst ihn aus) */
    typ?: "button" | "submit";
    gedrueckt?: boolean;
  }

  let {
    symbol: Symbol,
    text,
    onclick,
    art = "neben",
    deaktiviert = false,
    gross = false,
    typ = "button",
    gedrueckt,
  }: Props = $props();
</script>

<button type={typ} class="knopf {art}" class:gross disabled={deaktiviert} aria-pressed={gedrueckt} {onclick}>
  <Symbol size={gross ? 30 : 24} strokeWidth={2.2} aria-hidden={true} />
  <span>{text}</span>
</button>

<style>
  .knopf {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    min-height: var(--knopf-hoehe);
    padding: 0 20px;
    border-radius: var(--rundung);
    border: 2px solid var(--linie);
    background: var(--hg-flaeche);
    color: var(--text);
    font-weight: 700;
    font-size: var(--schrift);
    cursor: pointer;
    white-space: nowrap;
    touch-action: manipulation;
  }
  .knopf:hover:not(:disabled) {
    background: var(--hg-flaeche-stark);
  }
  .haupt {
    background: var(--akzent);
    border-color: var(--akzent);
    color: var(--akzent-text);
  }
  .haupt:hover:not(:disabled) {
    background: var(--akzent);
    filter: brightness(1.1);
  }
  .gefahr {
    background: var(--gefahr);
    border-color: var(--gefahr);
    color: var(--gefahr-text);
  }
  .gefahr:hover:not(:disabled) {
    background: var(--gefahr);
    filter: brightness(1.1);
  }
  .leise {
    background: transparent;
    border-color: transparent;
  }
  .gross {
    min-height: calc(var(--knopf-hoehe) * 1.35);
    padding: 0 30px;
    font-size: var(--schrift-gross);
  }
  .knopf:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
