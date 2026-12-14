import { mount } from "svelte";
import App from "./App.svelte";
import "./design/design.css";

const app = mount(App, { target: document.getElementById("app")! });

export default app;
