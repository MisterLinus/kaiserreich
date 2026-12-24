import type { ComponentProps } from "svelte";
import type Zeichen from "../design/Zeichen.svelte";

/** Was beim Rechtsklick aufgeht: ein Name zum Vorlesen, die Stelle und die Punkte. */
export interface Rechtsklick {
  name: string;
  x: number;
  y: number;
  punkte: { text: string; zeichen: ComponentProps<typeof Zeichen>["name"]; tu: () => void }[];
}
