import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

// Tauri erwartet einen festen Port und keine Bildschirm-Löschung.
export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: "127.0.0.1",
    watch: { ignored: ["**/src-tauri/**"] },
  },
  build: {
    target: "es2022",
    // Keine Quelltext-Karten im fertigen Programm.
    sourcemap: false,
    // Alles lokal einbetten, nichts nachladen.
    assetsInlineLimit: 0,
  },
});
