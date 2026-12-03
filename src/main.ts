// Schrift wird lokal mitgeliefert (keine Online-Schriften).
import "@fontsource/atkinson-hyperlegible/400.css";
import "@fontsource/atkinson-hyperlegible/700.css";
import "./app.css";

import { mount } from "svelte";
import App from "./App.svelte";
import { aussehen } from "./lib/aussehen.svelte";

// Schriftgröße und Farben sofort anwenden (kein Flackern beim Start)
aussehen.anwenden();

// Kein Rechtsklick-Menü des Browsers (es enthielte unpassende Einträge wie „Neu laden“).
window.addEventListener("contextmenu", (e) => e.preventDefault());

const app = mount(App, { target: document.getElementById("app")! });

export default app;
