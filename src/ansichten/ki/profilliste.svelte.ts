// Die Profile für die Köpfe neben Aufträgen (0.5.8). Ohne sie bleibt jede
// Liste benutzbar, darum gibt es hier keine Fehlermeldung.
import { ladeKiprofile, type Kiprofilanzeige } from "../../lib/kern";

export class Profilliste {
  #alle = $state.raw<Kiprofilanzeige[]>([]);
  async lade() {
    try {
      this.#alle = (await ladeKiprofile())?.profile ?? [];
    } catch {
      // Dann steht dort das Zeichen der KI.
    }
  }
  mit(id: string | null | undefined) {
    return this.#alle.find((p) => p.profil.id === id);
  }
  /** Der Verlauf merkt sich nur den Namen. */
  genannt(name: string) {
    return this.#alle.find((p) => p.profil.name === name);
  }
}
