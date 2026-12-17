import { mount } from "svelte";
import App from "./App.svelte";
import "./app.css";
// raw: lightningcss rejects ::picker(select)::-webkit-scrollbar in the vendor file
import glassCss from "./vendor/liquid-glass/liquid-glass.css?raw";
import "./vendor/liquid-glass/liquid-glass.js";
import "./vendor/liquid-glass/canh-nen.js";

document.head.append(Object.assign(document.createElement("style"), { textContent: glassCss }));

const app = mount(App, { target: document.getElementById("app")! });

export default app;
