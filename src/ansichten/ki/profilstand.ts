// Ein Profil kann in zwei Fenstern zugleich offen sein (0.5.0, Schritt 7).
// Gespeichert wird deshalb auf den Stand der Platte, und nur, was hier geändert ist.
import { ladeKiprofile, type Kiprofilanzeige } from "../../lib/kern";

const gleich = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);
const istObjekt = (x: unknown): x is Record<string, unknown> => typeof x === "object" && x !== null && !Array.isArray(x);

/** `neu` mit allem, was `hier` seit `alt` geändert ist, Feld für Feld. */
export function fuehreZusammen<T extends object>(alt: T, hier: T, neu: T): T {
  const aus = { ...neu };
  for (const k of Object.keys(hier) as (keyof T)[]) {
    const [a, h, n] = [alt[k], hier[k], neu[k]];
    if (gleich(a, h)) continue;
    aus[k] = istObjekt(a) && istObjekt(h) && istObjekt(n) ? fuehreZusammen(a, h, n) : h;
  }
  return aus;
}

/** Das Profil, wie es jetzt auf der Platte steht. */
export async function frischesProfil(id: string): Promise<Kiprofilanzeige["profil"]> {
  const da = (await ladeKiprofile()).profile.find((x) => x.profil.id === id);
  if (!da) throw "Dieses Profil gibt es nicht (mehr).";
  return da.profil;
}
