// Patch-Notes lesen. Sie kommen als schlichter Text mit etwas Markdown von
// GitHub: Überschriften, Listen, fett, kursiv. Daraus entsteht eine Gliederung,
// die die Oberfläche selbst zeichnet. So landet nie fremdes HTML in der App.

export type Teil = { art: "text" | "fett" | "kursiv" | "code"; text: string };

export type Block =
  | { art: "titel"; stufe: 1 | 2 | 3; teile: Teil[] }
  | { art: "absatz"; teile: Teil[] }
  | { art: "liste"; geordnet: boolean; punkte: Teil[][] };

const MUSTER = /\*\*([^*]+)\*\*|__([^_]+)__|`([^`]+)`|\*([^*\s][^*]*)\*|(?<![\p{L}\p{N}])_([^_\s][^_]*)_(?![\p{L}\p{N}])|\[([^\]]+)\]\(([^)\s]+)\)/gu;

/** Zerlegt eine Zeile in schlichten, fetten und kursiven Text. */
export function leseZeile(zeile: string): Teil[] {
  const teile: Teil[] = [];
  const haenge = (art: Teil["art"], text: string) => {
    if (!text) return;
    const letzter = teile[teile.length - 1];
    if (letzter && letzter.art === art) letzter.text += text;
    else teile.push({ art, text });
  };
  let stelle = 0;
  for (const fund of zeile.matchAll(MUSTER)) {
    haenge("text", zeile.slice(stelle, fund.index));
    if (fund[1] ?? fund[2]) haenge("fett", fund[1] ?? fund[2]);
    else if (fund[3]) haenge("code", fund[3]);
    else if (fund[4] ?? fund[5]) haenge("kursiv", fund[4] ?? fund[5]);
    // Ein Link wird zu seinem Text. Die Adresse steht dahinter, wenn sie etwas anderes sagt.
    else if (fund[6]) haenge("text", fund[6] === fund[7] ? fund[6] : `${fund[6]} (${fund[7]})`);
    stelle = fund.index + fund[0].length;
  }
  haenge("text", zeile.slice(stelle));
  return teile;
}

/** Macht aus dem Text der Patch-Notes eine Gliederung aus Überschriften, Absätzen und Listen. */
export function leseNotizen(text: string): Block[] {
  const bloecke: Block[] = [];
  let absatz: string[] = [];
  const schliesseAbsatz = () => {
    if (absatz.length) bloecke.push({ art: "absatz", teile: leseZeile(absatz.join(" ")) });
    absatz = [];
  };
  for (const roh of text.replace(/\r\n?/g, "\n").split("\n")) {
    const zeile = roh.trim();
    const letzter = bloecke[bloecke.length - 1];
    if (!zeile) {
      schliesseAbsatz();
      continue;
    }
    const titel = /^(#{1,6})\s+(.*?)\s*#*$/.exec(zeile);
    if (titel) {
      schliesseAbsatz();
      bloecke.push({ art: "titel", stufe: Math.min(3, titel[1].length) as 1 | 2 | 3, teile: leseZeile(titel[2]) });
      continue;
    }
    if (/^([-*_])\1{2,}$/.test(zeile.replace(/\s/g, ""))) {
      // Eine Trennlinie trennt nur.
      schliesseAbsatz();
      continue;
    }
    const punkt = /^([-*+•]|\d+[.)])\s+(.*)$/.exec(zeile);
    if (punkt) {
      const geordnet = /^\d/.test(punkt[1]);
      const eingerueckt = /^\s/.test(roh);
      if (!absatz.length && letzter?.art === "liste" && (letzter.geordnet === geordnet || eingerueckt)) {
        letzter.punkte.push(leseZeile(punkt[2]));
      } else {
        schliesseAbsatz();
        bloecke.push({ art: "liste", geordnet, punkte: [leseZeile(punkt[2])] });
      }
      continue;
    }
    // Eine eingerückte Zeile direkt nach einem Listenpunkt setzt ihn fort.
    if (!absatz.length && letzter?.art === "liste" && /^\s{2,}/.test(roh)) {
      const punkte = letzter.punkte;
      const bisher = punkte[punkte.length - 1];
      const dazu = leseZeile(` ${zeile}`);
      const ende = bisher[bisher.length - 1];
      if (ende?.art === "text" && dazu[0]?.art === "text") {
        ende.text += dazu[0].text;
        dazu.shift();
      }
      bisher.push(...dazu);
      continue;
    }
    absatz.push(zeile);
  }
  schliesseAbsatz();
  return bloecke;
}
