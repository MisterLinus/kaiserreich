<script lang="ts">
  // „Kalender bearbeiten“: Monate mit ihren Tagen, Wochentage, Jahreszeiten,
  // Jahresnamen, Zählung, Bezugstag, Epochen und Jahresrhythmen eines
  // Kalenders. Nur für den Admin. Daten in Artikeln ändern sich nie; passen
  // welche danach nicht mehr, nennt die Seite sie vor dem Speichern.
  import Rueckfrage from "../ansichten/Rueckfrage.svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import { fehlertext, kalenderAusDatei, ladeKalender, speichereKalender, type Betroffen, type Bezug, type Kalenderregeln } from "../lib/kern";
  import { artikelseite, ladeUebersicht } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich, kennung }: { bereich: string; kennung: string } = $props();
  const z = holeZustand();

  type Zeile = { name: string; tage: number };
  type Jahreszeit = { name: string; monat: number; tag: number };
  type Rhythmus = { name: string; jahre: string; ab: number; unter_namen: boolean };
  type Formular = {
    name: string;
    monate: Zeile[];
    wochentage: string;
    erster_wochentag: number;
    jahreszeiten: Jahreszeit[];
    jahresnamen: { jahr: number; name: string }[];
    zaehlung: "rueckwaerts" | "vorwaerts";
    erster_tag: string;
    beginnt_kalender: string;
    beginnt_datum: string;
    mit_epochen: boolean;
    epochen_jahre: number;
    epochen_zeichen: string;
    epochen_ohne_angabe: number;
    jahr: string;
    jahr_vor: string;
    rhythmen: Rhythmus[];
  };

  let f = $state<Formular | null>(null);
  let andere = $state<Bezug[]>([]);
  let nutzer = $state(0);
  let fehler = $state<string | null>(null);
  let meldung = $state<string | null>(null);
  let betroffen = $state<Betroffen[] | null>(null);
  let laeuft = $state(false);
  /** Der zuletzt gespeicherte Stand, für „Rückgängig“. */
  let vorher = $state<{ name: string; regeln: Kalenderregeln } | null>(null);

  const text = (w: unknown) => (w === null || w === undefined ? "" : String(w));

  function ausRegeln(name: string, r: Kalenderregeln): Formular {
    return {
      name,
      monate: r.monate.map((m) => ({ ...m })),
      wochentage: (r.wochentage ?? []).join("\n"),
      erster_wochentag: r.erster_wochentag ?? 0,
      jahreszeiten: (r.jahreszeiten ?? []).map((j) => ({ name: j.name, monat: j.monat, tag: j.tag ?? 1 })),
      jahresnamen: Object.entries(r.jahresnamen ?? {}).map(([jahr, name]) => ({ jahr: Number(jahr), name })),
      zaehlung: r.zaehlung ?? "rueckwaerts",
      erster_tag: text(r.erster_tag),
      beginnt_kalender: r.beginnt?.kalender ?? "",
      beginnt_datum: text(r.beginnt?.datum),
      mit_epochen: !!r.epochen,
      epochen_jahre: r.epochen?.jahre ?? 3000,
      epochen_zeichen: r.epochen?.zeichen ?? "E",
      epochen_ohne_angabe: r.epochen?.ohne_angabe ?? 1,
      jahr: r.jahr ?? "",
      jahr_vor: r.jahr_vor ?? "",
      rhythmen: (r.rhythmen ?? []).map((x) => ({ name: x.name, jahre: x.jahre.join("\n"), ab: x.ab ?? 1, unter_namen: !!x.unter_namen })),
    };
  }

  function alsRegeln(f: Formular): Kalenderregeln {
    const liste = (t: string) => t.split(/\r?\n/).map((z) => z.trim()).filter(Boolean);
    const wochentage = liste(f.wochentage);
    return {
      monate: f.monate.map((m) => ({ name: m.name.trim(), tage: Number(m.tage) || 0 })),
      wochentage,
      erster_wochentag: wochentage.length ? Math.min(f.erster_wochentag, wochentage.length - 1) : 0,
      jahreszeiten: f.jahreszeiten.filter((j) => j.name.trim()).map((j) => ({ name: j.name.trim(), monat: Number(j.monat), tag: Number(j.tag) || 1 })),
      jahresnamen: Object.fromEntries(f.jahresnamen.filter((j) => j.name.trim()).map((j) => [String(j.jahr), j.name.trim()])),
      zaehlung: f.zaehlung,
      erster_tag: f.zaehlung === "vorwaerts" && f.erster_tag.trim() ? f.erster_tag.trim() : null,
      beginnt: f.beginnt_kalender && f.beginnt_datum.trim() ? { kalender: f.beginnt_kalender, datum: f.beginnt_datum.trim() } : null,
      epochen: f.mit_epochen ? { jahre: Number(f.epochen_jahre), zeichen: f.epochen_zeichen.trim() || "E", ohne_angabe: Number(f.epochen_ohne_angabe) || 1 } : null,
      jahr: f.jahr.trim() || null,
      jahr_vor: f.jahr_vor.trim() || null,
      rhythmen: f.rhythmen.filter((r) => r.name.trim()).map((r) => ({ name: r.name.trim(), jahre: liste(r.jahre), ab: Number(r.ab) || 1, unter_namen: r.unter_namen })),
    };
  }

  async function lade() {
    try {
      const b = await ladeKalender(bereich, kennung);
      f = ausRegeln(b.name, b.regeln);
      andere = b.andere;
      nutzer = b.nutzer;
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  $effect(() => {
    lade();
  });

  async function speichere(erzwingen: boolean) {
    if (!f || laeuft) return;
    laeuft = true;
    fehler = meldung = null;
    try {
      const alt = await ladeKalender(bereich, kennung);
      const r = await speichereKalender(bereich, kennung, f.name, alsRegeln(f), erzwingen);
      if (!r.gespeichert) {
        betroffen = r.betroffen;
        return;
      }
      betroffen = null;
      vorher = { name: alt.name, regeln: alt.regeln };
      meldung = r.betroffen.length ? `Gespeichert. ${r.betroffen.length} Artikel haben jetzt Daten, die der Kalender nicht kennt; ihre Dateien sind unverändert.` : "Gespeichert.";
      ladeUebersicht(bereich).catch(() => {});
    } catch (e) {
      fehler = fehlertext(e);
    } finally {
      laeuft = false;
    }
  }

  async function nimmZurueck() {
    if (!vorher) return;
    try {
      await speichereKalender(bereich, kennung, vorher.name, vorher.regeln, true);
      f = ausRegeln(vorher.name, vorher.regeln);
      vorher = null;
      meldung = "Der vorige Stand ist wieder da.";
    } catch (e) {
      fehler = fehlertext(e);
    }
  }

  async function ausDatei() {
    if (!f) return;
    fehler = meldung = null;
    try {
      const v = await kalenderAusDatei(kennung, f.name);
      if (!v) return;
      const { name, ...regeln } = v;
      f = ausRegeln(name?.trim() || f.name, regeln);
      meldung = "Aus der Datei übernommen. Prüfe die Angaben und speichere dann.";
    } catch (e) {
      fehler = fehlertext(e);
    }
  }

  function taste(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "z" && vorher && !(e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement)) {
      e.preventDefault();
      nimmZurueck();
    }
  }

  const zaehlungen = [
    { wert: "rueckwaerts" as const, anzeige: "Mit Jahren vor der Zeitenwende (ohne Jahr 0)" },
    { wert: "vorwaerts" as const, anzeige: "Nur vorwärts ab dem ersten Tag" },
  ];
  const wochentagsliste = $derived(f ? f.wochentage.split(/\r?\n/).map((w) => w.trim()).filter(Boolean) : []);
  const monatsliste = $derived(f ? f.monate.map((m, i) => ({ wert: i + 1, anzeige: m.name || `Monat ${i + 1}` })) : []);
  const jahrestage = $derived(f ? f.monate.reduce((s, m) => s + (Number(m.tage) || 0), 0) : 0);
</script>

<svelte:window onkeydown={taste} />

<h2>Kalender bearbeiten</h2>
{#if !z.darfVerwalten}
  <Hinweis art="warnung">Kalender kann nur der Admin bearbeiten.</Hinweis>
{:else if !f}
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{:else}<p class="leise">Lade …</p>{/if}
{:else}
  <p class="leise">
    {nutzer === 1 ? "1 Artikel nutzt" : `${nutzer} Artikel nutzen`} diesen Kalender. Ihre Daten bleiben beim Speichern, wie sie sind.
  </p>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#if meldung}
    <Hinweis>{meldung}{#if vorher}{" "}<Knopf art="still" onclick={nimmZurueck}>Rückgängig</Knopf>{/if}</Hinweis>
  {/if}

  <div class="knoepfe">
    <Knopf art="haupt" onclick={() => speichere(false)} disabled={laeuft}>Speichern</Knopf>
    <Knopf art="neben" onclick={ausDatei}>Aus Datei übernehmen</Knopf>
    <Knopf art="still" onclick={() => z.flaeche.zeige(artikelseite(bereich, kennung))}>Zum Artikel</Knopf>
  </div>

  <div class="karten">
    <Karte titel="Name und Zählung">
      <label class="feld"><span>Name des Kalenders</span><input type="text" bind:value={f.name} /></label>
      <Auswahl beschriftung="Zählung der Jahre" bind:wert={f.zaehlung} moeglichkeiten={zaehlungen} />
      {#if f.zaehlung === "vorwaerts"}
        <label class="feld">
          <span>Erster Tag, den der Kalender kennt (leer: 1. Tag des Jahres 1)</span>
          <input type="text" placeholder="z. B. 2.5.0" bind:value={f.erster_tag} />
        </label>
      {/if}
      <div class="reihe">
        <label class="feld"><span>So heißt ein Jahr („{"{}"}“ ist die Zahl)</span><input type="text" placeholder={"{} n.d.g.K"} bind:value={f.jahr} /></label>
        {#if f.zaehlung === "rueckwaerts"}
          <label class="feld"><span>So heißt ein Jahr davor</span><input type="text" placeholder={"{} v.d.g.K"} bind:value={f.jahr_vor} /></label>
        {/if}
      </div>
      <Schalter beschriftung="In Epochen zählen" an={f.mit_epochen} onchange={(an) => (f!.mit_epochen = an)} />
      {#if f.mit_epochen}
        <div class="reihe">
          <label class="feld"><span>Jahre je Epoche</span><input type="number" min="1" bind:value={f.epochen_jahre} /></label>
          <label class="feld"><span>Zeichen</span><input type="text" maxlength="4" bind:value={f.epochen_zeichen} /></label>
          <label class="feld"><span>Epoche, wenn keine angegeben ist</span><input type="number" min="1" bind:value={f.epochen_ohne_angabe} /></label>
        </div>
      {/if}
    </Karte>

    <Karte titel="Bezugstag">
      <p class="leise klein">Auf welchen Tag eines anderen Kalenders der 1. Tag des Jahres 1 dieses Kalenders fällt. Ohne Bezugstag ist dies der Grundkalender.</p>
      <div class="reihe">
        <Auswahl
          beschriftung="Anderer Kalender"
          bind:wert={f.beginnt_kalender}
          moeglichkeiten={[{ wert: "", anzeige: "Keiner (Grundkalender)" }, ...andere.map((k) => ({ wert: k.kennung, anzeige: k.titel }))]}
        />
        {#if f.beginnt_kalender}
          <label class="feld"><span>Tag in jenem Kalender</span><input type="text" placeholder="z. B. 1.1.5173 v.d.g.K" bind:value={f.beginnt_datum} /></label>
        {/if}
      </div>
    </Karte>

    <Karte titel={`Monate · ${jahrestage} Tage im Jahr`}>
      {#each f.monate as m, i (i)}
        <div class="zeile">
          <span class="nummer">{i + 1}.</span>
          <input type="text" aria-label={`Name des ${i + 1}. Monats`} bind:value={m.name} />
          <input type="number" min="1" class="zahl" aria-label={`Tage des ${i + 1}. Monats`} bind:value={m.tage} />
          <Knopf art="still" aria-label={`${i + 1}. Monat entfernen`} onclick={() => f!.monate.splice(i, 1)}>Entfernen</Knopf>
        </div>
      {/each}
      <div><Knopf art="still" onclick={() => f!.monate.push({ name: "", tage: 30 })}>Monat hinzufügen</Knopf></div>
    </Karte>

    <Karte titel="Wochentage">
      <label class="feld"><span>Ein Wochentag je Zeile</span><textarea rows="7" bind:value={f.wochentage}></textarea></label>
      {#if wochentagsliste.length > 0}
        <Auswahl
          beschriftung="Wochentag des 1. Tages im Jahr 1"
          bind:wert={f.erster_wochentag}
          moeglichkeiten={wochentagsliste.map((w, i) => ({ wert: i, anzeige: w }))}
        />
      {/if}
    </Karte>

    <Karte titel="Jahreszeiten">
      {#each f.jahreszeiten as j, i (i)}
        <div class="zeile">
          <input type="text" aria-label="Name der Jahreszeit" bind:value={j.name} />
          <span class="leise klein">beginnt am</span>
          <input type="number" min="1" class="zahl" aria-label="Tag" bind:value={j.tag} />
          <select aria-label="Monat" bind:value={j.monat}>
            {#each monatsliste as m (m.wert)}<option value={m.wert}>{m.anzeige}</option>{/each}
          </select>
          <Knopf art="still" onclick={() => f!.jahreszeiten.splice(i, 1)}>Entfernen</Knopf>
        </div>
      {/each}
      <div><Knopf art="still" onclick={() => f!.jahreszeiten.push({ name: "", monat: 1, tag: 1 })}>Jahreszeit hinzufügen</Knopf></div>
    </Karte>

    <Karte titel="Jahresnamen">
      <p class="leise klein">Einzelne Jahre mit eigenem Namen, etwa „Siegesjahr“.</p>
      {#each f.jahresnamen as j, i (i)}
        <div class="zeile">
          <input type="number" class="zahl" aria-label="Jahr" bind:value={j.jahr} />
          <input type="text" aria-label="Name des Jahres" bind:value={j.name} />
          <Knopf art="still" onclick={() => f!.jahresnamen.splice(i, 1)}>Entfernen</Knopf>
        </div>
      {/each}
      <div><Knopf art="still" onclick={() => f!.jahresnamen.push({ jahr: 1, name: "" })}>Jahresnamen hinzufügen</Knopf></div>
    </Karte>

    <Karte titel="Jahresrhythmen">
      <p class="leise klein">Namen, die sich Jahr für Jahr wiederholen, etwa „Jahr der Ernte, Jahr der Sonne …“. Der markierte Rhythmus steht unter dem Namen von Artikeln.</p>
      {#each f.rhythmen as r, i (i)}
        <fieldset class="rhythmus">
          <legend>Rhythmus {i + 1}</legend>
          <div class="reihe">
            <label class="feld"><span>Name</span><input type="text" bind:value={r.name} /></label>
            <label class="feld"><span>Beginnt mit dem Jahr</span><input type="number" bind:value={r.ab} /></label>
          </div>
          <label class="feld"><span>Ein Jahresname je Zeile, in ihrer Reihenfolge</span><textarea rows="4" bind:value={r.jahre}></textarea></label>
          <Schalter
            beschriftung="Unter dem Namen zeigen"
            an={r.unter_namen}
            onchange={(an) => f!.rhythmen.forEach((x, j) => (x.unter_namen = an && j === i))}
          />
          <div><Knopf art="still" onclick={() => f!.rhythmen.splice(i, 1)}>Rhythmus entfernen</Knopf></div>
        </fieldset>
      {/each}
      <div><Knopf art="still" onclick={() => f!.rhythmen.push({ name: "", jahre: "", ab: 1, unter_namen: f!.rhythmen.length === 0 })}>Rhythmus hinzufügen</Knopf></div>
    </Karte>
  </div>

  {#if betroffen}
    <Rueckfrage
      titel="Daten, die dann nicht mehr passen"
      text={`Bei ${betroffen.length} Artikeln passt ein Datum nicht mehr zum geänderten Kalender. Ihre Dateien bleiben unverändert; du kannst die Daten später selbst anpassen.`}
      namen={betroffen.slice(0, 10).map((b) => `${b.titel}: ${b.grund}`)}
      weitere={Math.max(0, betroffen.length - 10)}
      knopf="Trotzdem speichern"
      onja={() => speichere(true)}
      onnein={() => (betroffen = null)}
    />
  {/if}
{/if}

<style>
  h2 {
    margin: 0;
    font-family: var(--schrift-titel);
    font-size: var(--text-haupttitel);
    font-weight: 600;
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    margin: var(--abstand-3) 0;
  }
  .karten {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(24rem, 1fr));
    gap: var(--abstand-4);
    align-items: start;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  .nummer {
    min-width: 2ch;
    color: var(--text-leise);
  }
  .feld {
    display: flex;
    flex: 1 1 14rem;
    flex-direction: column;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  input,
  textarea,
  select {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
  }
  textarea {
    padding: var(--abstand-1) var(--abstand-2);
    resize: vertical;
  }
  .zeile input[type="text"] {
    flex: 1 1 10rem;
  }
  .zahl {
    width: 6rem;
  }
  .rhythmus {
    display: grid;
    gap: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    padding: var(--abstand-2) var(--abstand-3);
  }
</style>
