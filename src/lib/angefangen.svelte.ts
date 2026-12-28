// Artikel mit einem Entwurf, der noch nicht mit „Fertig“ im Wiki steht (0.6.10).
import { ladeAngefangene, type Angefangen } from "./kern";

class Liste {
  #je = $state<Record<string, Angefangen[]>>({});
  von(bereich: string): Angefangen[] {
    return this.#je[bereich] ?? [];
  }
  hat(bereich: string, kennung: string): boolean {
    return this.von(bereich).some((a) => a.kennung === kennung);
  }
  /** Holt den Stand frisch. Klappt das nicht, bleibt der alte stehen. */
  async lade(bereich: string): Promise<Angefangen[]> {
    const neu = await Promise.resolve(ladeAngefangene(bereich)).catch(() => null);
    if (neu) this.#je[bereich] = neu;
    return this.von(bereich);
  }
}

export const angefangen = new Liste();
