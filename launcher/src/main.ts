import { mount } from "svelte";
import App from "./App.svelte";
import "./app.css";
import "./styles/classic.css";
// raw: lightningcss rejects ::picker(select)::-webkit-scrollbar in the vendor file
import glassCss from "./vendor/liquid-glass/liquid-glass.css?raw";
import "./vendor/liquid-glass/liquid-glass.js";
import "./vendor/liquid-glass/canh-nen.js";

// The kit's own reduced-motion block is dropped: app.css applies it from the user's motion choice instead.
const css = glassCss.replace(/@media \(prefers-reduced-motion: reduce\) \{[^\n]*\n/, "");
document.head.append(Object.assign(document.createElement("style"), { textContent: css }));

const app = mount(App, { target: document.getElementById("app")! });

export default app;
