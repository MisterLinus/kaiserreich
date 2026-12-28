// „Zu Charakter hinzufügen“ (0.6.5): Artikel aus dem Wiki in den Ordner eines
// Charakters legen, ohne das Wiki zu verlassen. Ein Fenster für alle Stellen.
type Artikel = { kennung: string; titel: string };
class ZuCharakter {
  auftrag = $state.raw<{ bereich: string; artikel: Artikel[]; bogen?: string; onfertig?: () => void } | null>(null);
  frage(bereich: string, artikel: Artikel[], bogen?: string, onfertig?: () => void) {
    if (artikel.length) this.auftrag = { bereich, artikel, bogen, onfertig };
  }
  schliesse() {
    this.auftrag = null;
  }
}
export const zuCharakter = new ZuCharakter();
/** Ebenso „Zu Kampagne hinzufügen“, nur für die Spielleitung (0.6.8). */
export const zuKampagne = new ZuCharakter();
