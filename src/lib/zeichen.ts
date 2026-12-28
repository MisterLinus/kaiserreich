// Schlichte Zeichen für Siegel (0.6.12), jedes in einem Feld von 100 mal 100
// um die Mitte. Ein Siegel nennt sein Zeichen in der Angabe „Zeichen“.
// Die Formen sind bewusst einfach: Sie stehen klein im Wachs.
export const ZEICHEN: Record<string, string> = {
  stern: `<path d="M50 20 L57.6 40.2 L79 41.2 L62.3 54.6 L68 75.4 L50 63.6 L32 75.4 L37.7 54.6 L21 41.2 L42.4 40.2Z"/>`,
  feder: `<g transform="rotate(30 50 50)"><path d="M50 12 C36 30 36 56 49 74 Z"/><path d="M50 12 C64 30 64 56 51 74 Z"/><path d="M50 72 L50 90" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round"/></g>`,
  hand: `<rect x="36" y="48" width="30" height="30" rx="9"/><rect x="36" y="26" width="7" height="28" rx="3.5"/><rect x="44" y="20" width="7" height="34" rx="3.5"/><rect x="52" y="23" width="7" height="31" rx="3.5"/><rect x="60" y="30" width="6" height="26" rx="3"/><rect x="24" y="48" width="7" height="24" rx="3.5" transform="rotate(-38 27.5 60)"/>`,
  halbmond: `<path d="M62 18 A32 32 0 1 0 82 62 A26 26 0 1 1 62 18Z"/>`,
  mond: `<path d="M62 18 A32 32 0 1 0 82 62 A26 26 0 1 1 62 18Z"/>`,
  knochen: `<g transform="rotate(-40 50 50)"><rect x="30" y="45" width="40" height="10" rx="3"/><circle cx="29" cy="44" r="7"/><circle cx="29" cy="56" r="7"/><circle cx="71" cy="44" r="7"/><circle cx="71" cy="56" r="7"/></g>`,
  kraut: `<path d="M50 84 C50 64 49 44 52 22" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round"/><ellipse cx="39" cy="58" rx="12" ry="6" transform="rotate(30 39 58)"/><ellipse cx="61" cy="46" rx="12" ry="6" transform="rotate(-32 61 46)"/><ellipse cx="42" cy="36" rx="9" ry="4.5" transform="rotate(35 42 36)"/><ellipse cx="52" cy="22" rx="5" ry="8"/>`,
  herz: `<path d="M50 80 C20 60 20 32 37 30 C45 29 50 35 50 40 C50 35 55 29 63 30 C80 32 80 60 50 80Z"/>`,
  tropfen: `<path d="M50 16 C66 40 72 52 72 62 A22 22 0 0 1 28 62 C28 52 34 40 50 16Z"/>`,
  auge: `<path d="M12 50 C28 28 72 28 88 50 C72 72 28 72 12 50Z M50 38 A12 12 0 1 0 50 62 A12 12 0 1 0 50 38Z" fill-rule="evenodd"/>`,
  fluegel: `<path d="M18 62 C30 30 58 22 84 26 C74 32 70 38 72 44 C62 44 58 48 60 54 C50 54 46 58 48 64 C38 62 28 64 18 62Z"/>`,
  schluessel: `<circle cx="34" cy="50" r="14" fill="none" stroke="currentColor" stroke-width="7"/><rect x="46" y="46.5" width="40" height="7"/><rect x="70" y="53" width="6" height="12"/><rect x="80" y="53" width="6" height="9"/>`,
};
/** Das Zeichen zu einem Namen, ohne Rücksicht auf Groß und Klein. Unbekanntes wird ein Stern. */
export const zeichen = (name: string | undefined) => ZEICHEN[(name ?? "").trim().toLowerCase()] ?? ZEICHEN.stern;
/** Der Rand eines Wachskleckses: ein Kreis mit leichten Beulen. */
export const WACHSRAND = Array.from({ length: 18 }, (_, i) => {
  const [a, r] = [(i * 20 * Math.PI) / 180, 44 + (i % 3 === 0 ? 3 : i % 2 ? -1 : 1.5)];
  return `${i ? "L" : "M"}${(50 + Math.cos(a) * r).toFixed(1)} ${(50 + Math.sin(a) * r).toFixed(1)}`;
}).join("") + "Z";
export const ROEMISCH = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII", "XIII", "XIV", "XV", "XVI", "XVII", "XVIII", "XIX", "XX"];
/** Angaben, die das Aussehen steuern und deshalb nicht als Text erscheinen. */
export const STILLE_ANGABEN = new Set(["zeichen", "wachs"]);
