// Baut die gewöhnliche App zum Veröffentlichen, mit denselben Prüfungen wie die
// Testversion. Es lädt nichts hoch. Wie es danach weitergeht, steht in
// docs/veroeffentlichen.md.
//
//   npm run veroeffentlichen              prüfen, testen und bauen
//   npm run veroeffentlichen -- --pruefen nur prüfen
import { baue } from "./bauen.mjs";

baue({
  testbau: false,
  tests: [
    "npm run check",
    "npm run test",
    "cargo test --offline --workspace",
    // Allein gebaut ist der Kern wie in der fertigen App, ohne die Messwelt.
    "cargo test --offline -p kaiserreich-kern --test messwelt",
  ],
  bau: "npm run tauri build -- --no-bundle",
  umgebung: { KAISERREICH_VEROEFFENTLICHEN: "ja", KAISERREICH_TESTBAU: undefined },
});
