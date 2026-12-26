// Regeltexte lesbar machen (0.6.5): Überschriften, Aufzählungen, Tabellen und
// Zeilen wie „Begriff: Bedeutung“. Es entsteht nie HTML aus dem Text selbst.

export type Stueck = { text: string; fett: boolean };
export type Textblock =
  | { art: "titel"; text: Stueck[] }
  | { art: "satz"; text: Stueck[] }
  | { art: "punkte"; zeilen: Stueck[][] }
  | { art: "tabelle"; kopf: Stueck[][]; zeilen: Stueck[][][] }
  | { art: "begriffe"; zeilen: { name: string; farbe: string; teile: Stueck[][] }[] };

export function stuecke(text: string): Stueck[] {
  return text
    .split(/(\*\*[^*]+\*\*)/)
    .filter(Boolean)
    .map((t) => (/^\*\*[^*]+\*\*$/.test(t) ? { text: t.slice(2, -2), fett: true } : { text: t, fett: false }));
}

/** Aus dem Feld „Farben“ eines Eintrags: je Zeile „Begriff: Farbe“. */
export function farben(feld: string | undefined): Map<string, string> {
  return new Map((feld ?? "").split("\n").flatMap((z) => (z.includes(":") ? [[z.slice(0, z.lastIndexOf(":")).trim(), z.slice(z.lastIndexOf(":") + 1).trim()] as [string, string]] : [])));
}

const zellen = (z: string) => z.trim().replace(/^\||\|$/g, "").split("|").map((x) => stuecke(x.trim()));
const BEGRIFF = /^([^:|]{1,34}):\s+(.+)$/;

export function regeltext(text: string, bunt: Map<string, string> = new Map()): Textblock[] {
  const aus: Textblock[] = [];
  const zeilen = text.split("\n");
  for (let i = 0; i < zeilen.length; i++) {
    const z = zeilen[i].trim();
    if (!z) continue;
    const letzter = aus.at(-1);
    if (/^#{1,4}\s/.test(z)) aus.push({ art: "titel", text: stuecke(z.replace(/^#+\s*/, "")) });
    else if (z.startsWith("|") && /^\|[\s:|-]+\|?$/.test(zeilen[i + 1]?.trim() ?? "")) {
      const kopf = zellen(z);
      const reihen: Stueck[][][] = [];
      for (i += 2; zeilen[i]?.trim().startsWith("|"); i++) reihen.push(zellen(zeilen[i]));
      i--;
      aus.push({ art: "tabelle", kopf, zeilen: reihen });
    } else if (/^[-•]\s/.test(z)) {
      const punkt = stuecke(z.slice(2).trim());
      if (letzter?.art === "punkte" && zeilen[i - 1]?.trim()) letzter.zeilen.push(punkt);
      else aus.push({ art: "punkte", zeilen: [punkt] });
    } else {
      const b = BEGRIFF.exec(z);
      const name = b?.[1].trim() ?? (bunt.has(z) ? z : "");
      if (!name) aus.push({ art: "satz", text: stuecke(z) });
      else {
        const zeile = { name, farbe: bunt.get(name) ?? "", teile: (b?.[2] ?? "").split(" | ").map((t) => stuecke(t.trim())) };
        if (letzter?.art === "begriffe") letzter.zeilen.push(zeile);
        else aus.push({ art: "begriffe", zeilen: [zeile] });
      }
    }
  }
  return aus;
}
