// Ob Änderungen gerade sofort ankommen (0.6.10).
import { hoere, istLiveVerbunden } from "./kern";

class Live {
  an = $state(false);
  #gestartet = false;
  /** Hört zu, solange das Fenster offen ist. */
  beginne() {
    if (this.#gestartet) return;
    this.#gestartet = true;
    void Promise.resolve(hoere<boolean>("live_verbunden", (n) => (this.an = n.inhalt === true))).catch(() => {});
    void Promise.resolve(istLiveVerbunden()).then(
      (an) => (this.an = an === true),
      () => {},
    );
  }
}

export const live = new Live();
