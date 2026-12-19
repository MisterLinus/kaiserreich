<script lang="ts">
  // Die Einstellungen des Wikis eines Arbeitsbereichs. Jede Änderung gilt
  // sofort und wird im Arbeitsbereich gespeichert. Darunter stehen Name,
  // Art, Kanka-Import, Speichern und Löschen des Bereichs.
  import Bereichsverwaltung from "../ansichten/Bereichsverwaltung.svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Regler from "../design/Regler.svelte";
  import Schalter from "../design/Schalter.svelte";
  import { fehlertext, legeKalenderAn, type Sortierung, type Wikieinstellungen, type Zufallsquelle } from "../lib/kern";
  import { aendereWiki, bildausschnitt, kalenderseite, ladeUebersicht, uebersichten, wikieinstellungenVon } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich: id }: { bereich: string } = $props();
  const z = holeZustand();
  const bereich = $derived(z.bereiche.find((b) => b.id === id) ?? null);
  const einst = $derived(wikieinstellungenVon(bereich));
  const uebersicht = $derived(uebersichten[id]);
  let fehler = $state<string | null>(null);

  $effect(() => {
    if (!uebersichten[id]) ladeUebersicht(id).catch(() => {});
  });

  const SORTIERUNGEN: { wert: Sortierung; anzeige: string }[] = [
    { wert: "name", anzeige: "Name A–Z" },
    { wert: "name_absteigend", anzeige: "Name Z–A" },
    { wert: "geaendert", anzeige: "Zuletzt geändert" },
    { wert: "beginn", anzeige: "Nach Weltdatum" },
  ];
  const JE_SEITE = [15, 25, 50, 100, 200, 0].map((n) => ({ wert: n, anzeige: n === 0 ? "Alle auf einer Seite" : `${n} je Seite` }));

  const kalender = $derived.by(() => {
    const liste = uebersicht?.kalender ?? [];
    const meist = liste[0]?.titel;
    return [{ wert: "", anzeige: meist ? `Der meistgenutzte (jetzt: ${meist})` : "Der meistgenutzte" }, ...liste.map((k) => ({ wert: k.kennung, anzeige: k.titel }))];
  });

  async function setze(aenderung: Partial<Wikieinstellungen>) {
    if (!bereich) return;
    fehler = await aendereWiki(bereich, aenderung);
    if (!fehler && ("standardkalender" in aenderung || "ausgeblendet" in aenderung)) ladeUebersicht(id).catch(() => {});
  }

  /** Lehnt die App die Gegenwart ab, springt das Feld auf den alten Wert zurück. */
  async function setzeGegenwart(feld: HTMLInputElement) {
    const vorher = String(einst.gegenwart ?? "");
    const t = feld.value.trim();
    if (t && !/^\d{1,2}\.\d{1,2}\.-?\d+$/.test(t) && !/^-?\d+-\d{1,2}-\d{1,2}$/.test(t)) {
      fehler = "Die Gegenwart braucht einen vollen Tag, etwa 22.3.1252.";
      feld.value = vorher;
      return;
    }
    await setze({ gegenwart: t || null });
    if (fehler) feld.value = vorher;
  }

  let neuerName = $state("");
  async function legeAn() {
    const name = neuerName.trim();
    if (!name) return;
    try {
      const k = await legeKalenderAn(id, name);
      neuerName = "";
      ladeUebersicht(id).catch(() => {});
      z.flaeche.zeige(kalenderseite(id, k));
    } catch (e) {
      fehler = fehlertext(e);
    }
  }

  function schalteKategorie(kennung: string, sichtbar: boolean) {
    const rest = einst.ausgeblendet.filter((k) => k !== kennung);
    setze({ ausgeblendet: sichtbar ? rest : [...rest, kennung] });
  }

  // ---------- Zufallsplätze ----------
  const plaetze = $derived(Array.from({ length: 5 }, (_, i): Zufallsquelle | null => einst.zufall[i] ?? null));
  const kategorieAuswahl = $derived([{ wert: "", anzeige: "Frei lassen" }, ...(uebersicht?.kategorien ?? []).map((k) => ({ wert: k.kennung, anzeige: k.name }))]);

  function setzePlatz(i: number, platz: Zufallsquelle | null) {
    const neu = plaetze.slice();
    neu[i] = platz;
    // Freie Plätze rutschen nicht nach vorn: Die Liste endet beim letzten belegten.
    const belegt = neu.map((p) => p ?? { kategorie: "", unter: null, frage: null });
    while (belegt.length > 0 && !belegt[belegt.length - 1].kategorie) belegt.pop();
    setze({ zufall: belegt });
  }
  const unterVon = (kategorie: string) => uebersicht?.kategorien.find((k) => k.kennung === kategorie)?.unter.filter((u) => u.anzahl > 0) ?? [];
</script>

{#if bereich}
  <h2>Wiki-Einstellungen</h2>
  <p class="leise">Für den Arbeitsbereich „{bereich.name}“. Änderungen gelten sofort.</p>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}

  <div class="karten">
  <Karte titel="Lesen">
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

  <Karte titel="Kalender">
    <div class="reihe">
      <Auswahl
        beschriftung="Standardkalender"
        wert={einst.standardkalender ?? ""}
        moeglichkeiten={kalender}
        onchange={(e) => setze({ standardkalender: (e.currentTarget as HTMLSelectElement).value || null })}
      />
      <Auswahl
        beschriftung="Daten zeigen in"
        wert={einst.anzeigekalender ?? ""}
        moeglichkeiten={[{ wert: "", anzeige: "Dem Kalender des Artikels" }, ...(uebersicht?.kalender ?? []).map((k) => ({ wert: k.kennung, anzeige: k.titel }))]}
        onchange={(e) => setze({ anzeigekalender: (e.currentTarget as HTMLSelectElement).value || null })}
      />
    </div>
    <p class="leise klein">Bei Daten im Standardkalender steht sein Name nicht eigens dabei. Ein Klick auf ein Datum zeigt es in allen Kalendern.</p>
    <label class="feld">
      <span>Gegenwart im Standardkalender, für das Alter (Tag.Monat.Jahr, leer: das Datum aus Kanka)</span>
      <input
        type="text"
        placeholder="z. B. 22.3.1252"
        value={einst.gegenwart ?? ""}
        onchange={(e) => setzeGegenwart(e.currentTarget as HTMLInputElement)}
      />
    </label>
    {#if z.darfVerwalten}
      <div class="reihe">
        <label class="feld">
          <span>Neuer Kalender</span>
          <input type="text" placeholder="Name des Kalenders" bind:value={neuerName} onkeydown={(e) => e.key === "Enter" && legeAn()} />
        </label>
        <div class="unten"><Knopf onclick={legeAn} disabled={!neuerName.trim()}>Neuen Kalender anlegen</Knopf></div>
      </div>
    {/if}
  </Karte>

  <Karte titel="Kategorien in der Seitenleiste">
    {#if uebersicht}
      <div class="spalten">
        {#each uebersicht.kategorien as k (k.kennung)}
          <Schalter beschriftung={k.name} an={!einst.ausgeblendet.includes(k.kennung)} onchange={(an) => schalteKategorie(k.kennung, an)} />
        {/each}
      </div>
    {:else}
      <p class="leise">Lade …</p>
    {/if}
  </Karte>

  <Karte titel="Zufallsplätze auf dem Dashboard">
    <p class="leise klein">Jeder Platz zeigt bei jedem Öffnen einen zufälligen Artikel aus seiner Kategorie. Die Überschrift ist frei wählbar.</p>
    {#each plaetze as platz, i (i)}
      <fieldset class="platz">
        <legend>Platz {i + 1}</legend>
        <Auswahl
          beschriftung="Kategorie"
          wert={platz?.kategorie ?? ""}
          moeglichkeiten={kategorieAuswahl}
          onchange={(e) => {
            const k = (e.currentTarget as HTMLSelectElement).value;
            setzePlatz(i, k ? { kategorie: k, unter: null, frage: platz?.frage ?? null } : null);
          }}
        />
        {#if platz?.kategorie && unterVon(platz.kategorie).length > 0}
          <Auswahl
            beschriftung="Unter-Kategorie"
            wert={platz.unter ?? ""}
            moeglichkeiten={[{ wert: "", anzeige: "Alle" }, ...unterVon(platz.kategorie).map((u) => ({ wert: u.name, anzeige: u.name }))]}
            onchange={(e) => setzePlatz(i, { ...platz, unter: (e.currentTarget as HTMLSelectElement).value || null })}
          />
        {/if}
        {#if platz?.kategorie}
          <label class="feld">
            <span>Überschrift (frei)</span>
            <input
              type="text"
              maxlength={80}
              placeholder="z. B. Wer wartet heute in der Taverne?"
              value={platz.frage ?? ""}
              onchange={(e) => setzePlatz(i, { ...platz, frage: (e.currentTarget as HTMLInputElement).value.trim() || null })}
            />
          </label>
        {/if}
      </fieldset>
    {/each}
  </Karte>

  <Karte titel="Bildausschnitte">
    <p class="leise">Legt für jedes Bild fest, welcher Teil in Kacheln und Steckbrief zu sehen ist.</p>
    <div><Knopf data-seite={bildausschnitt(id)} onclick={() => z.flaeche.zeige(bildausschnitt(id))}>Bildausschnitte festlegen</Knopf></div>
  </Karte>

  <Bereichsverwaltung seite={`bereich:${id}`} />
  </div>
{:else}
  <Hinweis art="warnung">Diesen Arbeitsbereich gibt es nicht (mehr). Vielleicht liegt er im Papierkorb.</Hinweis>
{/if}

<style>
  h2 {
    margin: 0;
    font-family: var(--schrift-titel);
    font-size: var(--text-haupttitel);
    font-weight: 600;
  }
  h2 + p {
    margin: calc(-1 * var(--abstand-3)) 0 0;
  }
  /* Ist genug Platz, stehen die Karten in zwei Spalten nebeneinander. */
  .karten {
    columns: 2 30rem;
    column-gap: var(--abstand-4);
  }
  .karten > :global(*) {
    break-inside: avoid;
    margin-bottom: var(--abstand-4);
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
  }
  .spalten {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(14rem, 1fr));
    gap: 0 var(--abstand-4);
  }
  .platz {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-3);
    margin: 0;
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  legend {
    padding: 0 var(--abstand-1);
    font-weight: 600;
  }
  .feld {
    display: flex;
    flex: 1 1 16rem;
    flex-direction: column;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .unten {
    align-self: flex-end;
  }
  .feld input {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
  }
</style>
