// Welche Teile der Oberfläche nur zur Testversion gehören. Im gewöhnlichen Bau
// ersetzt Vite sie durch leere Bausteine, mit ihnen fallen auch die Prüfpunkte weg.
import { normalizePath, type Plugin } from "vite";

/** Der Satz steht im Quelltext nur in diesen Dateien. Er verrät nach dem Bauen, ob sie dabei sind. */
export const TESTSEITEN = [
  { datei: "src/testversion/Testrahmen.svelte", satz: "Testwelt und Protokoll" },
  { datei: "src/testversion/Testweltseite.svelte", satz: "Jede Datei wird danach mit dem Original verglichen" },
  { datei: "src/testversion/punkte.ts", satz: "In der normalen App einen Artikel" },
  { datei: "src/ansichten/ki/Messung.svelte", satz: "Messung starten" },
];

/** Gebaut wird die Testversion nur vom Skript, und das setzt diese Angabe (siehe `src-tauri/build.rs`). */
export const istTestbau = () => !!process.env.KAISERREICH_TESTBAU;

const LEER = "\0leere-testseite";

export function ohneTestseiten(): Plugin {
  let seiten = new Set<string>();
  return {
    name: "ohne-testseiten",
    apply: "build",
    enforce: "pre",
    configResolved(c) {
      seiten = new Set(TESTSEITEN.filter((t) => t.datei.endsWith(".svelte")).map((t) => normalizePath(`${c.root}/${t.datei}`).toLowerCase()));
    },
    async resolveId(quelle, von, wahl) {
      if (quelle === LEER) return LEER;
      const ziel = await this.resolve(quelle, von, { ...wahl, skipSelf: true });
      return ziel && seiten.has(normalizePath(ziel.id.split("?")[0]).toLowerCase()) ? LEER : null;
    },
    load(id) {
      return id === LEER ? "export default function () {}" : null;
    },
  };
}
