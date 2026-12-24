<script lang="ts">
  // Wie die Artikel eines Arbeitsbereichs aussehen: Schriftgröße,
  // Sortierung, Zierbuchstaben, Lesemodus. Steht in den Wiki-Einstellungen
  // und im Einrichtungsassistenten (Schritt 15).
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Regler from "../design/Regler.svelte";
  import Schalter from "../design/Schalter.svelte";
  import type { Sortierung, Wikieinstellungen } from "../lib/kern";
  import { aendereWiki, wikieinstellungenVon } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich: id }: { bereich: string } = $props();
  const z = holeZustand();
  const bereich = $derived(z.bereiche.find((b) => b.id === id) ?? null);
  const einst = $derived(wikieinstellungenVon(bereich));
  let fehler = $state<string | null>(null);

  const SORTIERUNGEN: { wert: Sortierung; anzeige: string }[] = [
    { wert: "name", anzeige: "Name A–Z" },
    { wert: "name_absteigend", anzeige: "Name Z–A" },
    { wert: "geaendert", anzeige: "Zuletzt geändert" },
    { wert: "beginn", anzeige: "Nach Weltdatum" },
  ];
  const JE_SEITE = [15, 25, 50, 100, 200, 0].map((n) => ({ wert: n, anzeige: n === 0 ? "Alle auf einer Seite" : `${n} je Seite` }));

  async function setze(aenderung: Partial<Wikieinstellungen>) {
    if (!bereich) return;
    fehler = await aendereWiki(bereich, aenderung);
  }
</script>

<Karte titel="Lesen" eintrag="Lesen im Wiki">
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <Regler beschriftung="Schriftgröße der Artikel" wert={einst.schriftgrad} min={50} max={200} schritt={5} einheit="%" onchange={(w) => setze({ schriftgrad: w })} />
  <div class="reihe">
    <Auswahl
      beschriftung="Sortierung in den Übersichten"
      wert={einst.sortierung}
      moeglichkeiten={SORTIERUNGEN}
      onchange={(e) => setze({ sortierung: (e.currentTarget as HTMLSelectElement).value as Sortierung })}
    />
    <Auswahl
      beschriftung="Kacheln je Seite"
      wert={einst.je_seite}
      moeglichkeiten={JE_SEITE}
      onchange={(e) => setze({ je_seite: Number((e.currentTarget as HTMLSelectElement).value) })}
    />
  </div>
  <Schalter beschriftung="Unter-Kategorien über den Kacheln zeigen" an={einst.unterkategorien} onchange={(an) => setze({ unterkategorien: an })} />
  <Schalter beschriftung="Zierbuchstabe am Anfang langer Artikel" an={einst.initialen} onchange={(an) => setze({ initialen: an })} />
  <Schalter
    beschriftung="Bild und Steckbrief auch im Lesemodus zeigen"
    an={!!einst.steckbrief_im_lesemodus}
    onchange={(an) => setze({ steckbrief_im_lesemodus: an })}
  />
</Karte>

<style>
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
  }
</style>
