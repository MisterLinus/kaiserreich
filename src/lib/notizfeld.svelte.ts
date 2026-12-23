// Das Schreibfeld für eine eigene Notiz, unter einem Artikel und in der
// Lese-Ecke. Es schließt erst, wenn das Speichern geklappt hat. Eine
// angefangene Notiz speichert die App beim Verlassen von selbst, ohne zu
// fragen; nur „Abbrechen“ verwirft sie.
import { getContext, onDestroy } from "svelte";
import { dieseAnmeldung } from "./anmelderunde";
import type { Kurz } from "./kern";
import { ungespeichert, type Waechter } from "./ungespeichert.svelte";

interface Inhalt {
  text: string;
  fuerAdmin: boolean;
  artikel: Kurz | null;
}

export class Notizfeld {
  /** Die Notiz, die gerade geschrieben wird: „neu“ oder ihre Kennung. */
  offen = $state<string | null>(null);
  text = $state("");
  fuerAdmin = $state(false);
  artikel = $state<Kurz | null>(null);
  speichert = $state(false);
  #anfang = "";
  #sichere: (id: string) => Promise<boolean> = async () => true;
  #lauf: Promise<boolean> | null = null;

  /** Nur beim Aufbau einer Komponente rufen. */
  constructor(name: string) {
    const gilt = dieseAnmeldung();
    const waechter: Waechter = { name: () => name, offen: () => this.angefangen, sichere: () => this.speichere(), still: true };
    const abmelden = ungespeichert.melde(getContext<number>("tab") ?? 0, waechter);
    onDestroy(() => {
      // Auch wenn die Seite ohne Nachfrage verschwindet, etwa im Hauptmenü.
      if (gilt() && ungespeichert.offen().includes(waechter)) void this.speichere();
      abmelden();
    });
  }

  #stand = () => JSON.stringify([this.text, this.fuerAdmin, this.artikel?.kennung ?? null]);

  /** Hier steht etwas, das noch nirgends gespeichert ist. */
  get angefangen(): boolean {
    return this.offen !== null && this.text.trim() !== "" && this.#stand() !== this.#anfang;
  }

  /** Öffnet das Feld. `sichere` speichert die Notiz und sagt, ob es geklappt hat; eine neue hat noch keine Kennung. */
  async oeffne(id: string, inhalt: Partial<Inhalt>, sichere: (id: string) => Promise<boolean>) {
    if (this.angefangen && !(await this.speichere())) return;
    this.offen = id;
    this.text = inhalt.text ?? "";
    this.fuerAdmin = inhalt.fuerAdmin ?? false;
    this.artikel = inhalt.artikel ?? null;
    this.#anfang = this.#stand();
    this.#sichere = sichere;
  }

  schliesse() {
    this.offen = null;
  }

  speichere(): Promise<boolean> {
    return (this.#lauf ??= this.#speichere().finally(() => (this.#lauf = null)));
  }

  async #speichere(): Promise<boolean> {
    if (this.offen !== null && this.text.trim()) {
      this.speichert = true;
      try {
        if (!(await this.#sichere(this.offen === "neu" ? "" : this.offen))) return false;
      } finally {
        this.speichert = false;
      }
    }
    this.schliesse();
    return true;
  }
}
