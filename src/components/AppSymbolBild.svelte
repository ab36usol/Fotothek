<script lang="ts">
  // Kleines Vorschaubild der wählbaren App-Symbole (Einstellungen › App-Symbol, nur auf dem Handy).
  // Gleich halten mit src-tauri/icons/quelle.svg und den Android-Grafiken in gen/android/app/src/main/res/drawable/.
  interface Props {
    name: string;
    groesse?: number;
  }
  let { name, groesse = 48 }: Props = $props();
  const id = $props.id();
</script>

<svg width={groesse} height={groesse} viewBox="18 18 72 72" aria-hidden="true" class="symbol">
  {#if name === "Fotostapel"}
    <defs>
      <linearGradient id="{id}-g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2f74e0" /><stop offset="1" stop-color="#0a4fbf" /></linearGradient>
      <linearGradient id="{id}-h" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#bfe0ff" /><stop offset="1" stop-color="#eef7ff" /></linearGradient>
    </defs>
    <rect width="108" height="108" fill="url(#{id}-g)" />
    <g transform="translate(54 54) scale(0.84) translate(-54 -54)">
      <rect x="31" y="29" width="48" height="38" rx="3.5" fill="#fff" opacity=".55" transform="rotate(-8 55 48)" />
      <rect x="26" y="38" width="56" height="44" rx="4" fill="#fff" />
      <rect x="29.5" y="41.5" width="49" height="37" rx="2" fill="url(#{id}-h)" />
      <circle cx="68" cy="52" r="5.5" fill="#ffb300" />
      <path d="M29.5 72 L45 55 L56 67 L63 60 L78.5 75 L78.5 76.5 Q78.5 78.5 76.5 78.5 L31.5 78.5 Q29.5 78.5 29.5 76.5 Z" fill="#2e9b4f" />
    </g>
  {:else}
    <defs>
      <linearGradient id="{id}-g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#19a7b8" /><stop offset="1" stop-color="#1557c6" /></linearGradient>
      <linearGradient id="{id}-a" x1="0" y1="0" x2="0" y2="1">
        <stop offset="0" stop-color="#ffb36b" /><stop offset=".6" stop-color="#ff7a59" /><stop offset="1" stop-color="#d9507a" />
      </linearGradient>
    </defs>
    <rect width="108" height="108" fill="url(#{id}-g)" />
    <g transform="translate(54 54) scale(0.86) translate(-54 -54) rotate(-6 54 54)">
      <rect x="33" y="26.5" width="46" height="58" rx="3" fill="#0b3a6e" opacity=".3" />
      <rect x="31" y="24" width="46" height="58" rx="3" fill="#fff" />
      <rect x="35" y="28" width="38" height="38" rx="1.5" fill="url(#{id}-a)" />
      <circle cx="54" cy="52" r="7" fill="#ffe08a" />
      <rect x="35" y="55" width="38" height="11" fill="#3d4f9a" />
      <rect x="35" y="55" width="38" height="2" fill="#ffd27a" opacity=".7" />
      <path d="M54 78.5 C47.5 74 47 70.6 49.6 69.6 C51.4 68.9 53 70 54 71.4 C55 70 56.6 68.9 58.4 69.6 C61 70.6 60.5 74 54 78.5 Z" fill="#e5484d" />
    </g>
  {/if}
</svg>

<style>
  .symbol {
    flex: none;
    border-radius: 50%;
  }
</style>
