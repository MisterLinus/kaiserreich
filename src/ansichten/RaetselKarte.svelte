<script lang="ts">
  // Kaiserle in den Wiki-Einstellungen: an oder aus, und welche
  // Artikel nie Lösung sein sollen (0.4.6). Nur für die Spielleitung.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import { fehlertext, ladeRaetselausschluss, ladeRaetselvorrat, ladeTippstand, liesRaetselEin, liesTippsEin, schliesseRaetselAus, type Einlesebericht, type Einlesezahl, type Raetselvorrat, type Tippstand } from "../lib/kern";
  import { reichtBis } from "../lib/spiele.svelte";
  import { aendereWiki, wikieinstellungenVon } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich: id }: { bereich: string } = $props();
  const z = holeZustand();
  const bereich = $derived(z.bereiche.find((b) => b.id === id) ?? null);
  const an = $derived(wikieinstellungenVon(bereich).raetsel !== false);
  let liste = $state<{ kennung: string; titel: string }[]>([]);
  let fehler = $state<string | null>(null);

  $effect(() => {
    ladeRaetselausschluss(id)
      .then((l) => (liste = l ?? []))
      .catch((f) => (fehler = fehlertext(f)));
  });

  // Tipps aus den Artikeln (0.5.5). Wer hier etwas sieht, spielt selbst mit:
  // Es stehen nur Anzahlen da, nie ein Name oder ein Tipp.
  let stand = $state<Tippstand[]>([]);
  let laeuft = $state(false);
  let meldung = $state<{ art: "erfolg" | "warnung" | "fehler"; text: string } | null>(null);
  $effect(() => {
    if (!an) return;
    ladeTippstand(id)
      .then((s) => (stand = s ?? []))
      .catch((f) => (meldung = { art: "fehler", text: fehlertext(f) }));
  });
  const WORT = { charakter: "Charaktere", ort: "Orte" } as const;
  const artikel = (n: number) => (n === 1 ? "1 Artikel" : `${n} Artikel`);
  const GRUENDE: [keyof Einlesebericht, string][] = [
    ["verborgen", "die Textstelle ist nicht mehr für alle sichtbar"],
    ["geaendert", "der Text hat sich seitdem geändert"],
    ["titel", "ein Tipp nennt den Namen"],
    ["unvollstaendig", "es sind nicht vier verschiedene Tipps mit Textstelle"],
    ["unbekannt", "der Artikel fehlt hier oder ist nicht zu raten"],
  ];
  function berichte(b: Einlesebericht) {
    const zurueck = GRUENDE.filter(([k]) => b[k] > 0);
    const text = `Tipps für ${artikel(b.uebernommen)} übernommen.`;
    if (!zurueck.length) return { art: "erfolg" as const, text };
    return { art: "warnung" as const, text: `${text} Zurückgehalten: ${zurueck.map(([k, w]) => `${artikel(b[k])} (${w})`).join(", ")}.` };
  }
  async function tue(was: () => Promise<void>) {
    laeuft = true;
    meldung = null;
    try {
      await was();
    } catch (f) {
      meldung = { art: "fehler", text: fehlertext(f) };
    }
    laeuft = false;
  }
  const liesEin = () =>
    tue(async () => {
      const e = await liesTippsEin(id);
      if (!e) return;
      stand = e.stand;
      meldung = berichte(e.bericht);
    });
  // Rätsel für Jahr schätzen und Vierergruppen (0.6.25), ebenso nur Anzahlen.
  let vorrat = $state<Raetselvorrat | null>(null);
  $effect(() => {
    if (!an) return;
    ladeRaetselvorrat(id).then(
      (v) => (vorrat = v ?? null),
      () => (vorrat = null),
    );
  });
  const RAETSEL = [["jahr", "Jahr schätzen", ["Karte", "Karten"]], ["vierer", "Vierergruppen", ["Rätsel", "Rätsel"]]] as const;
  function berichteRaetsel(b: { jahr: Einlesezahl | null; vierer: Einlesezahl | null }) {
    const saetze = RAETSEL.flatMap(([art, name, wort]) => {
      const x = b[art];
      if (!x) return [];
      const zahl = (n: number) => `${n} ${wort[n === 1 ? 0 : 1]}`;
      return [`${name}: ${zahl(x.uebernommen)} übernommen, ${x.tage} ${x.tage === 1 ? "Spieltag" : "Spieltage"} dazu.${x.schon_da ? ` ${zahl(x.schon_da)} schon da.` : ""}${x.zurueckgehalten ? ` ${zahl(x.zurueckgehalten)} zurückgehalten, weil der Beleg im Wiki fehlt, sich geändert hat oder nicht alle ihn sehen.` : ""}`];
    });
    const zurueck = RAETSEL.some(([art]) => b[art]?.zurueckgehalten);
    return { art: zurueck ? ("warnung" as const) : ("erfolg" as const), text: saetze.join(" ") };
  }
  const liesRaetsel = () =>
    tue(async () => {
      const e = await liesRaetselEin(id);
      if (!e) return;
      vorrat = e.vorrat;
      meldung = berichteRaetsel(e.bericht);
    });
  async function setze(wert: boolean) {
    if (bereich) fehler = await aendereWiki(bereich, { raetsel: wert });
  }
  async function erlaube(kennung: string) {
    try {
      liste = await schliesseRaetselAus(id, kennung, false);
      fehler = null;
    } catch (f) {
      fehler = fehlertext(f);
    }
  }
</script>

<Karte titel="Kaiserle" {meldung}>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <Schalter beschriftung="Spiele und tägliche Rätsel für alle in diesem Arbeitsbereich" {an} onchange={setze} />
  <p class="leise klein">Der Schalter gilt für Kaiserle, Höher oder Tiefer, Charakterraten, Wiki-Wettlauf, Jahr schätzen, Vierergruppen, den Zeitstrahl und Blindranking, samt den Ranglisten.</p>
  {#if an}
    <h3>Kaiserle: Tipps aus den Artikeln</h3>
    <p class="leise klein">
      Ab dem nächsten Tag zeigt jeder Fehlversuch einen von vier Tipps aus dem Artikel, und nur Artikel mit vier Tipps werden Lösung. Weil du
      selbst mitspielst, stehen hier nur Anzahlen. Öffne die Tippdatei nicht, sie enthält Lösungen.
    </p>
    {#each stand as s (s.art)}
      <p>
        {WORT[s.art]}: {s.vollstaendig} von {s.geeignet} mit Tipps{s.geaendert ? `, davon ${s.geaendert} mit inzwischen geändertem Text` : ""}.
        <span class="leise">{s.aktiv ? "Umgestellt ab dem nächsten Tag." : "Es gelten noch die alten Hinweise."}</span>
      </p>
    {/each}
    <div><Knopf onclick={liesEin} disabled={laeuft}>Tipps einlesen …</Knopf></div>
    <h3>Rätsel für Jahr schätzen und Vierergruppen</h3>
    <p class="leise klein">
      Beide Spiele brauchen eine Rätseldatei. Die App sucht jeden Beleg selbst in dem, was alle sehen dürfen. Öffne die Datei nicht, sie enthält
      Lösungen. Eine neue Datei hängt ihre Tage an.
    </p>
    {#if vorrat}
      {#each RAETSEL as [art, name] (art)}
        <p>{name}: {reichtBis(vorrat[art])}{#if vorrat[art].warnen}<strong> Zeit für neue Rätsel.</strong>{/if}</p>
      {/each}
    {/if}
    <div><Knopf onclick={liesRaetsel} disabled={laeuft}>Rätsel einlesen …</Knopf></div>
    {#if meldung}<Hinweis art={meldung.art}>{meldung.text}</Hinweis>{/if}
  {/if}
  {#if liste.length > 0}
    <p class="leise klein">Diese Artikel kommen in keinem Rätsel vor, nur in Blindranking:</p>
    <ul>
      {#each liste as a (a.kennung)}
        <li><span>{a.titel}</span><Knopf art="still" aria-label={`${a.titel} wieder erlauben`} onclick={() => erlaube(a.kennung)}>Erlauben</Knopf></li>
      {/each}
    </ul>
  {:else}
    <p class="leise klein">Soll ein Artikel in keinem Rätsel vorkommen, hakst du bei ihm im Menü „…“ „Nicht als Rätsel verwenden“ an. Er steht dann hier.</p>
  {/if}
</Karte>

<style>
  h3,
  p {
    margin: 0;
  }
  h3 {
    font-size: var(--text-normal);
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-2);
  }
</style>
