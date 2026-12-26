// Der gemeinsame Ablauf für die Testversion und die gewöhnliche App: prüfen,
// testen, bauen und das Ergebnis durchsuchen. Hochgeladen wird nie etwas.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync, rmSync, statSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { pruefeEigenes, pruefeEingetragen, pruefeErgebnis, pruefeKorrekturen, pruefeSchluesselImCode, pruefeVersion, saetzeDerMesswelt } from "./pruefungen.ts";
import { TESTSEITEN } from "./testseiten.ts";

const wurzel = fileURLToPath(new URL("..", import.meta.url));

/**
 * `tests` läuft vor dem Bauen, `bau` baut. `umgebung` bekommt nur der Bau;
 * `undefined` nimmt eine Angabe heraus, die schon vorher gesetzt war.
 */
export function baue({ testbau, tests, bau, umgebung }) {
  const was = testbau ? "Testversion" : "Version zum Veröffentlichen";
  const lauf = (befehl, mehr = {}) => {
    console.log(`\n===== ${befehl} =====`);
    if (spawnSync(befehl, { cwd: wurzel, stdio: "inherit", shell: true, env: { ...process.env, ...mehr } }).status !== 0) throw new Error(`Fehlgeschlagen: ${befehl}`);
  };
  let gebaut = false;
  try {
    const version = pruefeVersion(wurzel, testbau);
    pruefeEingetragen(wurzel);
    console.log(`Jede Korrektur ist enthalten, geprüft gegen: ${pruefeKorrekturen(wurzel, version).join(", ")}.`);
    pruefeSchluesselImCode(wurzel);
    console.log("Im Code steht kein Schlüssel zu Claude.");
    pruefeEigenes(wurzel);
    console.log("Im Code liegt nichts aus der KI-Verwaltung, der Testwelt oder dem Kostenbuch.");
    const messwelt = saetzeDerMesswelt(wurzel);
    if (process.argv.includes("--pruefen")) return;

    for (const befehl of tests) lauf(befehl);
    const exe = join(wurzel, "target", "release", "kaiserreich.exe");
    // Sonst ginge nach einem stillen Fehlschlag die vorige Datei als neue durch.
    rmSync(exe, { force: true });
    lauf(bau, umgebung);
    gebaut = true;
    pruefeErgebnis({ exe, oberflaeche: join(wurzel, "dist"), testbau, messwelt, testseiten: TESTSEITEN.map((t) => t.satz) });
    console.log(`\n${was} ${version} ist gebaut und durchsucht. Hochgeladen wurde nichts.`);
    console.log(`Datei:              ${exe}`);
    console.log(`Größe:              ${statSync(exe).size.toLocaleString("de-DE")} Byte`);
    console.log(`Prüfsumme (SHA-256): ${createHash("sha256").update(readFileSync(exe)).digest("hex")}`);
  } catch (f) {
    console.error(`\n${gebaut ? `Diese Datei nicht weitergeben.` : `Keine ${was} gebaut.`} ${f.message}`);
    process.exit(1);
  }
}
