// Baut die Testversion von 0.5.0. Vorher prüft es, ob jede Korrektur aus der
// 0.4.X-Fassung (Zweig main) hier enthalten ist. Fehlt eine, wird nicht gebaut.
//
//   npm run testversion              prüfen und bauen
//   npm run testversion -- --pruefen nur prüfen
import { baue } from "./bauen.mjs";

baue({
  testbau: true,
  // Die Sperren werden genau so geprüft, wie sie gleich gebaut werden.
  tests: [
    "cargo test --offline -p kaiserreich --features testversion --lib -- testversion verbindung kibefehle rollen kiauftraege kiverwaltung kibilder kiplatz kizaehler schutzbefehle",
    "cargo test --offline -p kaiserreich-kern --test schreibsperre",
  ],
  bau: "npm run tauri build -- --no-bundle --features testversion --config src-tauri/tauri.testversion.json",
  umgebung: { KAISERREICH_TESTBAU: "ja", KAISERREICH_VEROEFFENTLICHEN: undefined },
});
