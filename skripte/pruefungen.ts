// Was vor und nach jedem Bau geprüft wird, bei der Testversion und bei der
// gewöhnlichen App. Eine Prüfung, die etwas findet, wirft einen Fehler mit dem
// Grund. Der Schlüssel selbst steht nie darin, nur die Datei.
import { spawnSync } from "node:child_process";
import { existsSync, lstatSync, readdirSync, readFileSync } from "node:fs";
import { basename, join } from "node:path";

function git(wurzel: string, ...a: string[]): string {
  const e = spawnSync("git", a, { cwd: wurzel, encoding: "utf8", maxBuffer: 256 * 1024 * 1024 });
  if (e.status !== 0) throw new Error(`Git antwortet nicht wie erwartet (git ${a[0]}). ${e.stderr ?? ""}`.trim());
  return e.stdout;
}

// ---------- Schlüssel zu Claude ----------

const ZEICHEN = "[A-Za-z0-9_.~+/=-]";
const SCHMAL = new RegExp(`sk-ant-(${ZEICHEN}{24,})`, "g");
/** So legt Windows Text oft ab: hinter jedem Zeichen ein Nullbyte. */
const BREIT = new RegExp(`${[..."sk-ant-"].map((z) => `${z}\\x00`).join("")}((?:${ZEICHEN}\\x00){24,})`, "g");

/**
 * Ob hier etwas steht, das wie ein Schlüssel zu Claude aussieht, egal welcher
 * Art. In einer fertigen Datei stehen fremde Texte ohne Lücke hintereinander.
 * Dort zählt mit `nurGanze` nur, was wie ausgewürfelt ist: Groß, Klein und Ziffern.
 */
export function enthaeltSchluessel(inhalt: Uint8Array, nurGanze = false): boolean {
  const text = Buffer.from(inhalt.buffer, inhalt.byteOffset, inhalt.byteLength).toString("latin1");
  return [SCHMAL, BREIT].some((muster) => [...text.matchAll(muster)].some(([, rest]) => !nurGanze || [/[a-z]/, /[A-Z]/, /[0-9]/].every((art) => art.test(rest))));
}

// ---------- Vor dem Bauen ----------

/** Ordner und Dateien, die nur auf den PC der Spielleitung gehören. */
const EIGENE_ORDNER = ["ki-verwaltung", "ki-kosten", "ki-messung", "ki-probelauf", "testwelt", "anfang", "testprotokoll"];
const EIGENE_DATEIEN = ["ki-schluessel.bin", "ki-geraet.json", "figur.json"];

export function istEigenes(pfad: string): boolean {
  const teile = pfad.toLowerCase().split("/");
  const datei = teile.at(-1)!;
  // Eine Figur zum Einlesen ist ein Archiv (0.5.6). Andere Archive gibt es hier nicht.
  return teile.some((t) => EIGENE_ORDNER.includes(t)) || EIGENE_DATEIEN.includes(datei) || datei.endsWith(".zip") || datei.endsWith("-sprueche.json");
}

/** Alle Dateien, die im Repository stehen. */
const dateien = (wurzel: string) => git(wurzel, "ls-files", "-z").split("\0").filter(Boolean);

export function pruefeEingetragen(wurzel: string) {
  const offen = git(wurzel, "status", "--porcelain");
  if (offen.trim()) throw new Error(`Hier liegen Änderungen, die noch nicht eingetragen sind:\n${offen}`);
}

/**
 * Ab 0.6 läuft die Fassung 0.5 daneben weiter. Deren neuester Zweig
 * (`bau-0.5.N`, das höchste N) zählt dann wie main: Was dort behoben ist, muss
 * auch hier sein.
 *
 * Veröffentlicht wird ein einzelner Commit ohne den Verlauf des Baus. Liegt
 * unter `sicherung/` ein Zweig mit genau demselben Inhalt, gilt dessen Verlauf.
 */
export function pruefeKorrekturen(wurzel: string, version = "0.5.0") {
  const [gross, mittel] = version.split(".").map(Number);
  const zweige = ["main"];
  if (gross > 0 || mittel >= 6) {
    const nummern = git(wurzel, "for-each-ref", "--format=%(refname)", "refs/heads/").split("\n").flatMap((z) => /^refs\/heads\/bau-0\.5\.(\d+)$/.exec(z.trim())?.[1] ?? []).map(Number);
    if (nummern.length) zweige.push(`bau-0.5.${Math.max(...nummern)}`);
  }
  const inhalt = git(wurzel, "rev-parse", "HEAD^{tree}").trim();
  const gleich = git(wurzel, "for-each-ref", "--format=%(tree) %(refname)", "refs/heads/sicherung/").split("\n").flatMap((z) => (z.startsWith(`${inhalt} `) ? [z.trim().slice(inhalt.length + 1)] : []));
  for (const zweig of zweige) {
    const fehlend = git(wurzel, "log", "--oneline", `refs/heads/${zweig}`, "--not", "HEAD", ...gleich);
    if (fehlend.trim()) throw new Error(`Diese Korrekturen vom Zweig ${zweig} fehlen hier noch (git merge ${zweig}):\n${fehlend}`);
  }
  return zweige;
}

export function pruefeSchluesselImCode(wurzel: string) {
  const funde = dateien(wurzel).filter((d) => {
    const pfad = join(wurzel, d);
    return lstatSync(pfad).isFile() && enthaeltSchluessel(readFileSync(pfad));
  });
  if (funde.length) throw new Error(`Hier steht etwas, das wie ein Schlüssel zu Claude aussieht:\n${funde.join("\n")}`);
}

export function pruefeEigenes(wurzel: string) {
  const funde = dateien(wurzel).filter(istEigenes);
  if (funde.length) throw new Error(`Diese Dateien gehören nicht ins Repository:\n${funde.join("\n")}`);
}

/** Liefert die Version. Überall muss dieselbe stehen, und ihre Patch-Notes müssen da sein. */
export function pruefeVersion(wurzel: string, testbau: boolean): string {
  const lies = (datei: string) => readFileSync(join(wurzel, datei), "utf8");
  const version: string = JSON.parse(lies("package.json")).version;
  if (!(testbau ? /^\d+\.\d+\.\d+-test\.\d+$/ : /^\d+\.\d+\.\d+$/).test(version)) {
    throw new Error(testbau ? `Version ${version} ist keine Testversion.` : `Version ${version} ist ein Zwischenstand. Veröffentlicht wird nur eine Nummer aus drei Teilen.`);
  }
  const schloss = JSON.parse(lies("package-lock.json"));
  const cargo = /\[workspace\.package\][^[]*?^version\s*=\s*"([^"]+)"/ms.exec(lies("Cargo.toml"))?.[1];
  const andere = Object.entries({ "Cargo.toml": cargo, "package-lock.json": schloss.version, "package-lock.json (packages)": schloss.packages?.[""]?.version }).filter(([, v]) => v !== version);
  if (andere.length) throw new Error(`In package.json steht ${version}, aber: ${andere.map(([wo, v]) => `${wo} ${v ?? "ohne Version"}`).join(", ")}.`);
  const notizen = `docs/patchnotes/${version}.md`;
  if (!existsSync(join(wurzel, notizen)) || !lies(notizen).trim()) throw new Error(`Die Patch-Notes fehlen: ${notizen}`);
  return version;
}

// ---------- Nach dem Bauen ----------

/** Sätze aus der erfundenen Welt der Messung. Sie liegt nur in der Testversion. */
export function saetzeDerMesswelt(wurzel: string): string[] {
  const ordner = join(wurzel, "kern/src/ki/messwelt");
  const alle = readdirSync(ordner, { recursive: true, encoding: "utf8" })
    .map((d) => join(ordner, d))
    .filter((d) => lstatSync(d).isFile())
    .map((d) => {
      const zeilen = readFileSync(d, "utf8").split(/\r?\n/).map((z) => z.trim());
      return zeilen.reduce((a, b) => (b.length > a.length ? b : a), "");
    });
  if (!alle.length || alle.some((s) => s.length < 40)) throw new Error("Die Messwelt ist nicht dort, wo die Prüfung sie sucht.");
  return alle;
}

export interface Ergebnis {
  /** Die fertige .exe. */
  exe: string;
  /** Der Ordner der gebauten Oberfläche. In der .exe liegt sie gepackt, deshalb wird sie hier durchsucht. */
  oberflaeche: string;
  testbau: boolean;
  /** Woran man die Messwelt in der .exe erkennt. */
  messwelt: string[];
  /** Woran man die Testseiten in der Oberfläche erkennt. */
  testseiten: string[];
}

/** Durchsucht, was gerade entstanden ist. */
export function pruefeErgebnis({ exe, oberflaeche, testbau, messwelt, testseiten }: Ergebnis) {
  if (!existsSync(exe)) throw new Error(`Die fertige Datei fehlt: ${exe}`);
  const programm = readFileSync(exe);
  if (programm.subarray(0, 2).toString("latin1") !== "MZ") throw new Error(`Das ist kein Programm: ${exe}`);
  if (enthaeltSchluessel(programm, true)) throw new Error(`In ${basename(exe)} steht etwas, das wie ein Schlüssel zu Claude aussieht. Gib die Datei nicht weiter.`);

  const teile = existsSync(oberflaeche) ? readdirSync(oberflaeche, { recursive: true, encoding: "utf8" }).filter((d) => lstatSync(join(oberflaeche, d)).isFile()) : [];
  const texte: string[] = [];
  for (const teil of teile) {
    const inhalt = readFileSync(join(oberflaeche, teil));
    if (enthaeltSchluessel(inhalt, true)) throw new Error(`In der Oberfläche steht etwas, das wie ein Schlüssel zu Claude aussieht: ${teil}. Gib die Datei nicht weiter.`);
    if (/\.(js|html)$/.test(teil)) texte.push(inhalt.toString("utf8"));
  }
  if (!texte.length) throw new Error(`Die gebaute Oberfläche fehlt: ${oberflaeche}`);

  // In der Testversion muss beides da sein. Das belegt zugleich, dass die Suche etwas findet.
  const gefunden = { "die erfundene Messwelt": messwelt.map((s) => programm.includes(s)), "die Testseiten": testseiten.map((s) => texte.some((t) => t.includes(s))) };
  for (const [was, da] of Object.entries(gefunden)) {
    if (testbau && !da.every(Boolean)) throw new Error(`In der Testversion fehlen Teile: ${was}.`);
    if (!testbau && da.some(Boolean)) throw new Error(`In der gewöhnlichen App stecken Teile der Testversion: ${was}.`);
  }
}
