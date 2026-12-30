// @vitest-environment node
// Was vor und nach jedem Bau geprüft wird, an kleinen erfundenen Ordnern.
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { build, type Rolldown } from "vite";
import { enthaeltSchluessel, istEigenes, pruefeEigenes, pruefeEingetragen, pruefeErgebnis, pruefeKorrekturen, pruefeSchluesselImCode, pruefeVersion, saetzeDerMesswelt } from "../skripte/pruefungen";
import { TESTSEITEN } from "../skripte/testseiten";

const HIER = fileURLToPath(new URL("..", import.meta.url));
// Erst hier zusammengesetzt, sonst fände die Prüfung diese Datei.
const erfunden = (art = "api03") => ["sk", "ant", art, "a1B2_-".repeat(15)].join("-");

let ordner: string;
beforeEach(() => void (ordner = mkdtempSync(join(tmpdir(), "kaiserreich-pruefung-"))));
afterEach(() => (vi.unstubAllEnvs(), rmSync(ordner, { recursive: true, force: true })));

function lege(datei: string, inhalt: string | Uint8Array) {
  mkdirSync(dirname(join(ordner, datei)), { recursive: true });
  writeFileSync(join(ordner, datei), inhalt);
}
function git(...a: string[]) {
  const e = spawnSync("git", ["-c", "user.name=Probe", "-c", "user.email=probe@example.invalid", "-c", "commit.gpgsign=false", "-c", "core.autocrlf=false", ...a], { cwd: ordner, encoding: "utf8" });
  if (e.status !== 0) throw new Error(e.stderr);
}
function trageEin(text = "Stand") {
  git("add", "-A", "-f");
  git("commit", "-q", "-m", text);
}

describe("Schlüssel zu Claude", () => {
  const breit = (text: string) => Buffer.from(text, "utf16le");

  it("jede Art fällt auf, auch mitten in einer Datei und so, wie Windows Text ablegt", () => {
    for (const art of ["api03", "usr", "admin01"]) {
      for (const nurGanze of [false, true]) {
        expect(enthaeltSchluessel(Buffer.from(`\u0000Süß${erfunden(art)}\u0000`), nurGanze)).toBe(true);
        expect(enthaeltSchluessel(breit(`vor ${erfunden(art)} nach`), nurGanze)).toBe(true);
        // An einer ungeraden Stelle.
        expect(enthaeltSchluessel(Buffer.concat([Buffer.from("x"), breit(erfunden(art))]), nurGanze)).toBe(true);
      }
    }
  });

  it("der bloße Anfang und kurze Stücke sind keiner", () => {
    for (const text of ["", "Er beginnt mit „sk-ant-“ und", "sk-ant-usr-kurz", "sk-ant-adminsk-ant-oat"]) expect(enthaeltSchluessel(Buffer.from(text))).toBe(false);
  });

  it("aneinandergereihte Wörter in der fertigen Datei sind keiner, im Code zählen sie", () => {
    const text = Buffer.from(["sk", "ant", "ki", "schluessel.binki", "verwaltungkaiserreich"].join("-"));
    expect(enthaeltSchluessel(text, true)).toBe(false);
    expect(enthaeltSchluessel(text)).toBe(true);
  });
});

describe("Vor dem Bauen", () => {
  beforeEach(() => {
    git("init", "-q", "-b", "main");
    lege("lies.md", "Hallo");
    trageEin();
  });

  it("ein Schlüssel im Code hält an und wird nicht genannt", () => {
    expect(() => pruefeSchluesselImCode(ordner)).not.toThrow();
    lege("src/Süß und fein.ts", `const s = "${erfunden()}";`);
    trageEin();
    const fehler = (() => {
      try {
        pruefeSchluesselImCode(ordner);
      } catch (f) {
        return (f as Error).message;
      }
    })();
    expect(fehler).toContain("src/Süß und fein.ts");
    expect(fehler).not.toContain("a1B2");
  });

  it("Eigenes der Spielleitung hält an, auch tief unten und anders geschrieben", () => {
    const eigenes = ["ki-verwaltung/profile/x.json", "a/KI-Verwaltung/y", "KI-Kosten/2026-12.json", "x/KI-Messung/z.json", "x/KI-Probelauf/z.json", "ki-schluessel.bin", "Anmeldung/KI-Schluessel.bin", "ki-geraet.json", "Testwelt/kaiserreich.toml", "Anfang/a.md", "Testprotokoll/laeufe.json", "docs/figur.json", "figuren/Eva.ZIP", "x/eva-sprueche.json"];
    const erlaubt = ["kern/src/testwelt.rs", "src/testversion/Testweltseite.svelte", "kern/src/ki/messwelt/messwelt.json", "docs/beispiel-ki-profil.json", "public/anmeldung/bild.webp"];
    expect(eigenes.filter((p) => !istEigenes(p))).toEqual([]);
    expect(erlaubt.filter(istEigenes)).toEqual([]);
    expect(() => pruefeEigenes(ordner)).not.toThrow();
    lege("x/KI-Kosten/2026-12.json", "{}");
    trageEin();
    expect(() => pruefeEigenes(ordner)).toThrow("x/KI-Kosten/2026-12.json");
  });

  it("nicht eingetragene Änderungen und fehlende Korrekturen halten an", () => {
    expect(() => (pruefeEingetragen(ordner), pruefeKorrekturen(ordner))).not.toThrow();
    lege("neu.md", "neu");
    expect(() => pruefeEingetragen(ordner)).toThrow("neu.md");
    git("checkout", "-q", "-b", "phase");
    git("checkout", "-q", "main");
    trageEin("Wichtige Korrektur");
    git("checkout", "-q", "phase");
    expect(() => pruefeKorrekturen(ordner)).toThrow("Wichtige Korrektur");
    git("merge", "-q", "main");
    expect(() => pruefeKorrekturen(ordner)).not.toThrow();
    git("branch", "-q", "-D", "main");
    expect(() => pruefeKorrekturen(ordner)).toThrow("Git antwortet nicht");
  });

  it("0.6 hält an, solange eine Korrektur aus 0.5 fehlt", () => {
    // Nach Zahlen, nicht nach Buchstaben: 0.5.10 ist neuer als 0.5.9.
    git("branch", "-q", "bau-0.5.9");
    git("checkout", "-q", "-b", "bau-0.6.0");
    git("checkout", "-q", "-b", "bau-0.5.10", "bau-0.5.9");
    lege("behoben.md", "ja");
    trageEin("Fehler in 0.5.10 behoben");
    git("checkout", "-q", "bau-0.6.0");
    expect(() => pruefeKorrekturen(ordner, "0.6.0-test.1")).toThrow("Fehler in 0.5.10 behoben");
    expect(() => pruefeKorrekturen(ordner, "0.5.11")).not.toThrow();
    git("merge", "-q", "bau-0.5.10");
    expect(pruefeKorrekturen(ordner, "0.6.0-test.1")).toEqual(["main", "bau-0.5.10"]);
    // Ein einzelner Commit ohne Verlauf gilt nur, wenn ein gesicherter Zweig genau denselben Inhalt hat.
    git("branch", "-q", "sicherung/bau-0.6.0");
    git("checkout", "-q", "-b", "release", "main");
    git("read-tree", "-u", "--reset", "bau-0.6.0");
    trageEin("Version 0.6.0");
    expect(pruefeKorrekturen(ordner, "0.6.0")).toEqual(["main", "bau-0.5.10"]);
    lege("anders.md", "ja");
    trageEin("Noch etwas");
    expect(() => pruefeKorrekturen(ordner, "0.6.0")).toThrow("Fehler in 0.5.10 behoben");
  });

  it("dieses Repository selbst besteht", () => {
    expect(() => (pruefeSchluesselImCode(HIER), pruefeEigenes(HIER))).not.toThrow();
  }, 60_000);

  it("außerhalb eines Repositorys gilt nichts als geprüft", () => {
    rmSync(join(ordner, ".git"), { recursive: true, force: true });
    vi.stubEnv("GIT_CEILING_DIRECTORIES", dirname(ordner));
    for (const pruefe of [pruefeEingetragen, pruefeKorrekturen, pruefeSchluesselImCode, pruefeEigenes]) expect(() => pruefe(ordner)).toThrow("Git antwortet nicht");
  });
});

describe("Version", () => {
  function lies(version: string, cargo = version, schloss = version) {
    lege("package.json", JSON.stringify({ version }));
    lege("package-lock.json", JSON.stringify({ version: schloss, packages: { "": { version: schloss } } }));
    lege("Cargo.toml", `[workspace]\nmembers = []\n\n[workspace.package]\nversion = "${cargo}"\n`);
    lege(`docs/patchnotes/${version}.md`, "## Neu\n");
  }

  it("ein Zwischenstand wird nicht veröffentlicht, eine fertige Version nicht zur Testversion", () => {
    lies("0.5.0");
    expect(pruefeVersion(ordner, false)).toBe("0.5.0");
    expect(() => pruefeVersion(ordner, true)).toThrow("keine Testversion");
    lies("0.5.0-test.7");
    expect(pruefeVersion(ordner, true)).toBe("0.5.0-test.7");
    expect(() => pruefeVersion(ordner, false)).toThrow("Zwischenstand");
    lies("0.5.0-rc.1");
    expect(() => pruefeVersion(ordner, false)).toThrow("Zwischenstand");
  });

  it("überall steht dieselbe, und die Patch-Notes sind da", () => {
    lies("0.5.0", "0.4.9");
    expect(() => pruefeVersion(ordner, false)).toThrow("Cargo.toml 0.4.9");
    lies("0.5.0", "0.5.0", "0.4.9");
    expect(() => pruefeVersion(ordner, false)).toThrow("package-lock.json 0.4.9");
    lies("0.5.0");
    lege("docs/patchnotes/0.5.0.md", "\n");
    expect(() => pruefeVersion(ordner, false)).toThrow("Patch-Notes fehlen");
    rmSync(join(ordner, "docs"), { recursive: true });
    expect(() => pruefeVersion(ordner, false)).toThrow("Patch-Notes fehlen");
  });
});

describe("Nach dem Bauen", () => {
  const messwelt = saetzeDerMesswelt(HIER);
  const testseiten = TESTSEITEN.map((t) => t.satz);
  const pruefe = (testbau: boolean) => () => pruefeErgebnis({ exe: join(ordner, "app.exe"), oberflaeche: join(ordner, "dist"), testbau, messwelt, testseiten });
  const exe = (...inhalt: string[]) => lege("app.exe", `MZ\u0000${inhalt.join("\u0000")}`);

  beforeEach(() => {
    exe("Kaiserreich", "sk-ant-Das sieht nicht nach einem Schlüssel aus");
    lege("dist/index.html", "<html></html>");
    lege("dist/assets/index.js", "let a=1");
  });

  it("die gewöhnliche App ohne Teile der Testversion besteht", () => {
    expect(pruefe(false)).not.toThrow();
  });

  it("jeder einzelne Teil der Testversion fällt in der gewöhnlichen App auf", () => {
    for (const satz of messwelt) {
      exe("Kaiserreich", satz);
      expect(pruefe(false), satz).toThrow("Messwelt");
    }
    exe("Kaiserreich");
    for (const satz of testseiten) {
      lege("dist/assets/index.js", `let a="${satz}"`);
      expect(pruefe(false), satz).toThrow("Testseiten");
    }
  });

  it("der Testversion darf davon nichts fehlen", () => {
    expect(pruefe(true)).toThrow("Messwelt");
    exe(...messwelt);
    lege("dist/assets/index.js", testseiten.slice(1).join());
    expect(pruefe(true)).toThrow("Testseiten");
    lege("dist/assets/mehr.js", testseiten[0]);
    expect(pruefe(true)).not.toThrow();
  });

  it("ein Schlüssel in der .exe oder der Oberfläche hält an", () => {
    exe("Kaiserreich", erfunden());
    expect(pruefe(false)).toThrow("app.exe");
    exe("Kaiserreich");
    lege("dist/bilder/bild.webp", Buffer.from(erfunden(), "utf16le"));
    expect(pruefe(false)).toThrow("bild.webp");
  });

  it("fehlt etwas, gilt es nicht als geprüft", () => {
    rmSync(join(ordner, "dist"), { recursive: true });
    expect(pruefe(false)).toThrow("Oberfläche fehlt");
    lege("app.exe", "kein Programm");
    expect(pruefe(false)).toThrow("kein Programm");
    rmSync(join(ordner, "app.exe"));
    expect(pruefe(false)).toThrow("fertige Datei fehlt");
  });
});

describe("Testseiten im gewöhnlichen Bau", () => {
  /** Baut eine kleine erfundene Seite mit den Einstellungen der App, ohne etwas zu schreiben. */
  async function baue(seiten: string[]) {
    const eingang = join(ordner, "eingang.js");
    writeFileSync(eingang, seiten.map((s, i) => `import * as s${i} from ${JSON.stringify(join(HIER, s))};\nconsole.log(s${i}.default ?? s${i});`).join("\n"));
    const e = (await build({ root: HIER, configFile: join(HIER, "vite.config.ts"), logLevel: "silent", publicDir: false, build: { write: false, outDir: join(ordner, "dist"), rolldownOptions: { input: eingang } } })) as Rolldown.RolldownOutput;
    return e.output.map((t) => (t.type === "chunk" ? t.code : "")).join("\n");
  }
  const seiten = TESTSEITEN.filter((t) => t.datei.endsWith(".svelte"));

  it("jeder Satz steht wirklich in seiner Datei", () => {
    for (const { datei, satz } of TESTSEITEN) expect(readFileSync(join(HIER, datei), "utf8"), datei).toContain(satz);
  });

  it("die gewöhnliche App bekommt sie nicht", async () => {
    vi.stubEnv("KAISERREICH_TESTBAU", "");
    const code = await baue(seiten.map((t) => t.datei));
    expect(TESTSEITEN.filter((t) => code.includes(t.satz))).toEqual([]);
    expect(code.length).toBeLessThan(5000);
  }, 60_000);

  it("die Testversion bekommt sie", async () => {
    vi.stubEnv("KAISERREICH_TESTBAU", "ja");
    const code = await baue(["src/ansichten/ki/Messung.svelte", "src/testversion/Testweltseite.svelte"]);
    // Der Rahmen zöge die ganze App nach sich.
    expect(TESTSEITEN.filter((t) => !code.includes(t.satz)).map((t) => t.datei)).toEqual(["src/testversion/Testrahmen.svelte"]);
  }, 60_000);
});

describe("Patch-Notes für Spieler", () => {
  it("0.5.0 nennt die KI in genau einem Satz und keine Beträge", () => {
    const text = readFileSync(join(HIER, "docs/patchnotes/0.5.0.md"), "utf8");
    const saetze = text.split(/\n|(?<=[.!?])\s/).filter((s) => /\bKI\b|Künstliche|Claude/.test(s));
    expect(saetze).toHaveLength(1);
    expect(saetze[0]).toContain("nur für die Spielleitung");
    expect(text).toContain("## Neu");
    expect(text).not.toMatch(/\$|€|<!--|Testversion|Testwelt/);
  });
});
