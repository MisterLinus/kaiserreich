// Lässt alle Prüfungen laufen, misst die Dauer jedes Teils und hängt eine
// Zeile an docs/testdauer.csv an. Aufruf: npm run test:messen
//
// Gemessen wird die Zeit von Aufruf bis Ende, wie man sie am Rechner erlebt.
// Muss Rust vorher neu übersetzen, zählt das zum dritten Teil dazu.
import { spawnSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const wurzel = join(dirname(fileURLToPath(import.meta.url)), "..");
const datei = join(wurzel, "docs", "testdauer.csv");
const KOPF = "zeitpunkt;stand;typpruefung_s;oberflaeche_s;kern_und_huelle_s;gesamt_s;pruefungen_oberflaeche;pruefungen_rust;ergebnis\n";

const TEILE = [
  { name: "Typprüfung", befehl: "npm run check" },
  { name: "Oberfläche", befehl: "npm run test" },
  { name: "Kern und Hülle", befehl: "cargo test --workspace" },
];

/** Führt einen Befehl aus, zeigt seine Ausgabe und liefert Dauer, Erfolg und Text. */
function laufe(befehl) {
  const beginn = performance.now();
  const lauf = spawnSync(befehl, { cwd: wurzel, shell: true, encoding: "utf8", maxBuffer: 256 * 1024 * 1024 });
  const text = `${lauf.stdout ?? ""}${lauf.stderr ?? ""}`;
  process.stdout.write(text);
  return { sekunden: (performance.now() - beginn) / 1000, gut: lauf.status === 0, text };
}

const farblos = (text) => text.replace(/\u001b\[[0-9;]*m/g, "");
const zahl = (sekunden) => sekunden.toFixed(1).replace(".", ",");

const laeufe = [];
for (const teil of TEILE) {
  console.log(`\n===== ${teil.name}: ${teil.befehl} =====`);
  laeufe.push(laufe(teil.befehl));
  if (!laeufe.at(-1).gut) break;
}
while (laeufe.length < TEILE.length) laeufe.push({ sekunden: 0, gut: false, text: "" });

const oberflaeche = /Tests\s+(?:\d+ failed \| )?(\d+) passed/.exec(farblos(laeufe[1].text))?.[1] ?? "";
const rust = [...farblos(laeufe[2].text).matchAll(/test result: \w+\. (\d+) passed/g)].reduce((summe, t) => summe + Number(t[1]), 0);
const gesamt = laeufe.reduce((summe, l) => summe + l.sekunden, 0);
const gut = laeufe.every((l) => l.gut);
const stand = spawnSync("git rev-parse --short HEAD", { cwd: wurzel, shell: true, encoding: "utf8" }).stdout?.trim() || "unbekannt";

mkdirSync(dirname(datei), { recursive: true });
if (!existsSync(datei)) writeFileSync(datei, KOPF);
appendFileSync(
  datei,
  [new Date().toISOString().slice(0, 19) + "Z", stand, ...laeufe.map((l) => zahl(l.sekunden)), zahl(gesamt), oberflaeche, rust || "", gut ? "bestanden" : "fehlgeschlagen"].join(";") + "\n",
);

console.log("\n===== Dauer der Prüfungen =====");
TEILE.forEach((teil, i) => console.log(`${teil.name.padEnd(16)} ${zahl(laeufe[i].sekunden).padStart(7)} s${laeufe[i].gut ? "" : "   NICHT bestanden"}`));
console.log(`${"Gesamt".padEnd(16)} ${zahl(gesamt).padStart(7)} s`);
console.log(`Prüfungen: ${oberflaeche || "?"} Oberfläche, ${rust || "?"} Kern und Hülle. Eingetragen in docs/testdauer.csv.`);
process.exit(gut ? 0 : 1);
