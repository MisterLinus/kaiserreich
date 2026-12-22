// Baut die Testversion von 0.5.0. Vorher prüft es, ob jede Korrektur aus der
// 0.4.X-Fassung (Zweig main) hier enthalten ist. Fehlt eine, wird nicht gebaut.
//
//   npm run testversion              prüfen und bauen
//   npm run testversion -- --pruefen nur prüfen
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const wurzel = fileURLToPath(new URL("..", import.meta.url));
const git = (...a) => spawnSync("git", a, { cwd: wurzel, encoding: "utf8" });
const halt = (grund) => {
  console.error(`\nKeine Testversion gebaut. ${grund}`);
  process.exit(1);
};
const lauf = (befehl, umgebung = {}) => {
  const e = spawnSync(befehl, { cwd: wurzel, stdio: "inherit", shell: true, env: { ...process.env, ...umgebung } });
  if (e.status !== 0) halt(`Fehlgeschlagen: ${befehl}`);
};

const { version } = JSON.parse(readFileSync(new URL("../package.json", import.meta.url), "utf8"));
if (!version.includes("-test.")) halt(`Version ${version} ist keine Testversion.`);

const offen = git("status", "--porcelain");
if (offen.status !== 0) halt("Git antwortet nicht.");
if (offen.stdout.trim()) halt(`Hier liegen Änderungen, die noch nicht eingetragen sind:\n${offen.stdout}`);

const fehlend = git("log", "--oneline", "HEAD..refs/heads/main");
if (fehlend.status !== 0) halt("Der Zweig main ist nicht zu finden.");
if (fehlend.stdout.trim()) halt(`Diese Korrekturen aus 0.4.X fehlen hier noch (git merge main):\n${fehlend.stdout}`);
console.log("Jede Korrektur aus 0.4.X ist enthalten.");

// Ein echter Schlüssel zu Claude gehört nie in den Code. Die Fundstelle wird
// genannt, der Schlüssel selbst nicht. Gesucht wird jede Art.
const schluessel = git("grep", "-lE", "sk-ant-[A-Za-z0-9_.~+/=-]{24,}");
if (schluessel.status === 0) halt(`Hier steht etwas, das wie ein Schlüssel zu Claude aussieht:\n${schluessel.stdout}`);
if (schluessel.status !== 1) halt("Die Suche nach Schlüsseln ist gescheitert.");
console.log("Im Code steht kein Schlüssel zu Claude.");

if (!process.argv.includes("--pruefen")) {
  // Die Sperren werden genau so geprüft, wie sie gleich gebaut werden.
  lauf("cargo test --offline -p kaiserreich --features testversion --lib -- testversion verbindung kibefehle rollen");
  lauf("cargo test --offline -p kaiserreich-kern --test schreibsperre");
  lauf("npm run tauri build -- --no-bundle --features testversion --config src-tauri/tauri.testversion.json", { KAISERREICH_TESTBAU: "ja" });
}
