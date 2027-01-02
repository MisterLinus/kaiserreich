import { mount } from "svelte";
import App from "./App.svelte";
import { rabenlisten } from "./design/rabenliste";
import { ladeTeststand } from "./lib/kern";
import Testrahmen from "./testversion/Testrahmen.svelte";
import "./design/design.css";
import "./design/bogenstile.css";

rabenlisten();

// Nur die Testversion bekommt einen eigenen Rahmen um die App herum.
const target = document.getElementById("app")!;
Promise.resolve()
  .then(ladeTeststand)
  .catch(() => null)
  .then((stand) => (stand ? mount(Testrahmen, { target, props: { stand } }) : mount(App, { target })));
