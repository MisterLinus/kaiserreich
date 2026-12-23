// Namen in der Form, in der sie verglichen werden, Zeichen für Zeichen wie
// `grundform` im Kern (kern/src/wiki/suche.rs): klein, ohne Umlaute und Akzente.
const GLEICH: Record<string, string> = { a: "äàáâãåæ", o: "öòóôõøœ", u: "üùúû", e: "éèêë", i: "íìîï", s: "ß", c: "ç", n: "ñ", y: "ýÿ" };
const ZEICHEN = new Map(Object.entries(GLEICH).flatMap(([grund, alle]) => [...alle].map((c) => [c, grund] as const)));

export const grundform = (text: string) =>
  [...text]
    .map((c) => {
      const klein = [...c.toLowerCase()][0];
      return ZEICHEN.get(klein) ?? klein;
    })
    .join("");
