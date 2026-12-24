// Mehrere auf einmal auswählen (0.5.7): Mit gedrückter Umschalttaste gilt ein
// Klick für alles zwischen dem zuletzt angeklickten Eintrag und diesem.

/** Die Einträge, die ein Klick meint, in der Reihenfolge der Liste. */
export function gemeint(liste: string[], zuletzt: string | null, jetzt: string, umschalt: boolean): string[] {
  const von = umschalt && zuletzt !== null ? liste.indexOf(zuletzt) : -1;
  const bis = liste.indexOf(jetzt);
  return von < 0 || bis < 0 ? [jetzt] : liste.slice(Math.min(von, bis), Math.max(von, bis) + 1);
}
