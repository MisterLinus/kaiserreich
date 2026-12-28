<script lang="ts">
  // „Kalender bearbeiten“: Monate mit ihren Tagen, Wochentage, Jahreszeiten,
  // Jahresnamen, Zählung, Bezugstag, Epochen, Jahresrhythmen, Monatsfarben,
  // Monde und Feste eines Kalenders. Nur für den Admin. Daten in Artikeln ändern sich nie; passen
  // welche danach nicht mehr, nennt die Seite sie vor dem Speichern.
  import Rueckfrage from "../ansichten/Rueckfrage.svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Freigabewahl from "../design/Freigabewahl.svelte";
  import Schalter from "../design/Schalter.svelte";
  import { fehlertext, kalenderAusDatei, ladeFesttermine, ladeKalender, speichereKalender, waehleBild, type Betroffen, type Bezug, type Fest, type Festtermin, type Freigabe, type Kalenderregeln, type Mond } from "../lib/kern";
  import { MONATSFARBEN, monatsfarbe, ohneMonat } from "../lib/kalenderansicht";
  import Mondzeichen from "../ansichten/Mondzeichen.svelte";
  import { artikelseite, ladeUebersicht } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";
  import { istVorn, tasteAus } from "../lib/tasten";

  let { bereich, kennung }: { bereich: string; kennung: string } = $props();
  const z = holeZustand();

  type Zeile = { name: string; tage: number; farbe?: string | null };
  type Mondzeile = { name: string; zyklus: number; farbe: string; versatz: number; nur_spielleitung: boolean; freigabe: Freigabe | null; bild: string };
  type Festzeile = { name: string; monat: number; tag: number; tage: number; alle_jahre: number; ab: string; bis: string; nur_spielleitung: boolean; freigabe: Freigabe | null };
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
    monde: Mondzeile[];
    feste: Festzeile[];
    bild_jahr: string;
    bild_monat: string;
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
  /** Der Kalender, wie er in der Datei stand, als dieses Formular ihn zuletzt sah. */
  let gesehen = "";
  /** Dasselbe, wie dieses Formular es schreiben würde. */
  let gesehenRegeln = $state("");
  const stand = (k: { name: string; regeln: Kalenderregeln }) => JSON.stringify([k.name, k.regeln]);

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
      monde: (r.monde ?? []).map((m) => ({ name: m.name, zyklus: m.zyklus, farbe: m.farbe ?? "", versatz: m.versatz ?? 0, nur_spielleitung: !!m.nur_spielleitung, freigabe: m.freigabe ?? null, bild: m.bild ?? "" })),
      feste: (r.feste ?? []).map((x) => ({ name: x.name, monat: x.monat, tag: x.tag ?? 1, tage: x.tage ?? 1, alle_jahre: x.alle_jahre ?? 1, ab: text(x.ab), bis: text(x.bis), nur_spielleitung: !!x.nur_spielleitung, freigabe: x.freigabe ?? null })),
      bild_jahr: r.bild_jahr ?? "",
      bild_monat: r.bild_monat ?? "",
    };
  }

  function alsRegeln(f: Formular): Kalenderregeln {
    const liste = (t: string) => t.split(/\r?\n/).map((z) => z.trim()).filter(Boolean);
    const wochentage = liste(f.wochentage);
    return {
      monate: f.monate.map((m) => ({ name: m.name.trim(), tage: Number(m.tage) || 0, ...(m.farbe ? { farbe: m.farbe } : {}) })),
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
      monde: f.monde
        .filter((m) => m.name.trim())
        .map((m): Mond => ({ name: m.name.trim(), zyklus: Number(m.zyklus) || 0, farbe: m.farbe.trim() || null, versatz: Number(m.versatz) || 0, nur_spielleitung: m.nur_spielleitung, ...frei(m), ...(m.bild ? { bild: m.bild } : {}) })),
      feste: f.feste
        .filter((x) => x.name.trim())
        .map((x): Fest => ({ name: x.name.trim(), monat: Number(x.monat), tag: Number(x.tag) || 1, tage: Number(x.tage) || 1, ...abstand(x), nur_spielleitung: x.nur_spielleitung, ...frei(x) })),
      ...(f.bild_jahr ? { bild_jahr: f.bild_jahr } : {}),
      ...(f.bild_monat ? { bild_monat: f.bild_monat } : {}),
    };
  }

  /** Abstand, erstes und letztes Jahr eines Festes. Was nicht gesetzt ist, steht auch nicht da. */
  const abstand = (x: { alle_jahre: number | null; ab: string; bis: string }) => ({
    ...((x.alle_jahre ?? 1) !== 1 ? { alle_jahre: Number(x.alle_jahre) } : {}),
    ...(x.ab.trim() ? { ab: x.ab.trim() } : {}),
    ...(x.bis.trim() ? { bis: x.bis.trim() } : {}),
  });

  /** Eine Freigabe zählt nur bei geheimen Monden und Festen, und nur, wenn sie jemanden nennt. */
  const frei = (x: { nur_spielleitung: boolean; freigabe: Freigabe | null }) =>
    x.nur_spielleitung && x.freigabe && x.freigabe.spieler.length + x.freigabe.gruppen.length > 0 ? { freigabe: x.freigabe } : {};

  /** Ein Bild aussuchen; es landet im Medienordner des Wikis. */
  async function bild(setze: (pfad: string) => void) {
    try {
      const pfad = await waehleBild(bereich);
      if (pfad) setze(pfad);
    } catch (e) {
      z.melde(`Das Bild ließ sich nicht übernehmen: ${fehlertext(e)}`, null, "fehler");
    }
  }
  const dateiname = (p: string) => p.split(/[\\/]/).pop() ?? p;

  async function lade() {
    try {
      const b = await ladeKalender(bereich, kennung);
      f = ausRegeln(b.name, b.regeln);
      gesehen = stand(b);
      gesehenRegeln = JSON.stringify([f.name, alsRegeln(f)]);
      andere = b.andere;
      nutzer = b.nutzer;
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  $effect(() => {
    lade();
  });

  /** Was gerade im Formular steht und noch nicht gespeichert ist. */
  const ungespeichert = $derived(!!f && !!gesehenRegeln && JSON.stringify([f.name, alsRegeln(f)]) !== gesehenRegeln);

  /** Zu jedem Fest, das einen Namen hat, sein nächstes Mal, der Reihe nach. */
  let termine = $state.raw<Festtermin[]>([]);
  let terminrunde = 0;
  $effect(() => {
    if (!f) return;
    const regeln = alsRegeln(f);
    const meine = ++terminrunde;
    if (!regeln.feste?.length) return void (termine = []);
    // Halb getippte Jahre liest der Kern nicht, dann steht dort nichts.
    const uhr = setTimeout(() => {
      ladeFesttermine(bereich, kennung, regeln)
        .then((t) => meine === terminrunde && (termine = t ?? []))
        .catch(() => meine === terminrunde && (termine = []));
    }, 250);
    return () => clearTimeout(uhr);
  });
  /** Ohne Namen zählt ein Fest noch nicht mit. */
  const termin = (i: number) => (f?.feste[i].name.trim() ? termine[f.feste.slice(0, i).filter((x) => x.name.trim()).length] : undefined);

  // ---------- Einen Monat entfernen ----------

  /** Der Monat, nach dem gerade gefragt wird, ab 1. */
  let monatWeg = $state<number | null>(null);
  const monatsname = (nr: number) => f?.monate[nr - 1]?.name.trim() || `Monat ${nr}`;
  /** Was mit diesem Monat aus dem Kalender ginge. */
  const gehtMit = $derived.by(() => {
    if (!f || monatWeg === null) return [];
    const nr = monatWeg;
    return [
      ...f.feste.filter((x) => Number(x.monat) === nr).map((x) => `Fest: ${x.name.trim() || "ohne Namen"}, am ${x.tag}.`),
      ...f.jahreszeiten.filter((j) => Number(j.monat) === nr).map((j) => `Jahreszeit: ${j.name.trim() || "ohne Namen"}, ab dem ${j.tag}.`),
      ...(f.zaehlung === "vorwaerts" && f.erster_tag.trim() && ohneMonat(f.erster_tag, nr) === null ? [`Erster Tag des Kalenders: ${f.erster_tag.trim()}`] : []),
    ];
  });

  /** Nimmt den Monat heraus, mit allem, was in ihm liegt. Was dahinter liegt, rückt einen Monat vor. */
  function entferneMonat() {
    if (!f || monatWeg === null) return;
    const nr = monatWeg;
    const ruecke = <T extends { monat: number }>(liste: T[]) => liste.filter((x) => Number(x.monat) !== nr).map((x) => (Number(x.monat) > nr ? { ...x, monat: Number(x.monat) - 1 } : x));
    f = {
      ...f,
      monate: f.monate.filter((_, i) => i !== nr - 1),
      feste: ruecke(f.feste),
      jahreszeiten: ruecke(f.jahreszeiten),
      erster_tag: ohneMonat(f.erster_tag, nr) ?? "",
    };
    monatWeg = null;
  }

  /** Was an den Jahresnamen noch nicht stimmt: Jedes Jahr trägt höchstens einen Namen. */
  function jahresnamenFehler(liste: Formular["jahresnamen"]): string | null {
    const je = new Map<number, string>();
    for (const { jahr, name } of liste) {
      const n = name.trim();
      if (!n) continue;
      if (typeof jahr !== "number" || !Number.isInteger(jahr)) return `Zum Jahresnamen „${n}“ fehlt das Jahr. Gespeichert ist noch nichts.`;
      const da = je.get(jahr);
      if (da !== undefined) return `Für das Jahr ${jahr} stehen zwei Namen da: „${da}“ und „${n}“. Ändere oder entferne einen davon; gespeichert ist noch nichts.`;
      je.set(jahr, n);
    }
    return null;
  }

  async function speichere(erzwingen: boolean) {
    if (!f || laeuft) return;
    const falsch = jahresnamenFehler(f.jahresnamen);
    if (falsch) {
      meldung = betroffen = null;
      fehler = falsch;
      return;
    }
    laeuft = true;
    fehler = meldung = null;
    try {
      const alt = await ladeKalender(bereich, kennung);
      if (stand(alt) !== gesehen) {
        gesehen = stand(alt);
        betroffen = null;
        fehler = "Der Kalender wurde inzwischen anderswo geändert. Gespeichert ist noch nichts. Speicherst du jetzt noch einmal, ersetzen deine Angaben den neuen Stand.";
        return;
      }
      const geschrieben = JSON.stringify([f.name, alsRegeln(f)]);
      const r = await speichereKalender(bereich, kennung, f.name, alsRegeln(f), erzwingen);
      if (!r.gespeichert) {
        betroffen = r.betroffen;
        return;
      }
      betroffen = null;
      gesehen = stand(await ladeKalender(bereich, kennung));
      gesehenRegeln = geschrieben;
      vorher = { name: alt.name, regeln: alt.regeln };
      meldung = r.betroffen.length ? `Gespeichert. ${r.betroffen.length === 1 ? "Ein Datum passt" : `${r.betroffen.length} Daten passen`} jetzt nicht zum Kalender; die Dateien sind unverändert.` : "Gespeichert.";
      ladeUebersicht(bereich).catch(() => {});
    } catch (e) {
      fehler = fehlertext(e);
    } finally {
      laeuft = false;
    }
  }

  async function nimmZurueck() {
    if (!vorher) return;
    fehler = meldung = null;
    try {
      if (stand(await ladeKalender(bereich, kennung)) !== gesehen) {
        vorher = null;
        fehler = "Der Kalender wurde inzwischen anderswo geändert. Zurückgenommen ist nichts, dort gilt der neue Stand.";
        return;
      }
      await speichereKalender(bereich, kennung, vorher.name, vorher.regeln, true);
      f = ausRegeln(vorher.name, vorher.regeln);
      gesehenRegeln = JSON.stringify([f.name, alsRegeln(f)]);
      vorher = null;
      gesehen = stand(await ladeKalender(bereich, kennung));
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

  // Strg+Z nimmt das Speichern nur zurück, wenn diese Seite vorn ist (B-33, U-10).
  let anker = $state<HTMLElement | null>(null);
  function taste(e: KeyboardEvent) {
    if (tasteAus(e) !== "Strg+Z" || !vorher || !istVorn(anker)) return;
    if ((e.target as HTMLElement | null)?.closest?.("input, textarea, select, [contenteditable]")) return;
    e.preventDefault();
    e.stopPropagation();
    nimmZurueck();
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
<span bind:this={anker} style="display: none"></span>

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
    <Knopf art="still" data-seite={artikelseite(bereich, kennung)} onclick={() => z.flaeche.zeige(artikelseite(bereich, kennung))}>Zum Artikel</Knopf>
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
          <span class="farbfeld" style:--monat={monatsfarbe(m.farbe, i + 1)} aria-hidden="true"></span>
          <select aria-label={`Farbe des ${i + 1}. Monats`} value={m.farbe ?? ""} onchange={(e) => (m.farbe = (e.target as HTMLSelectElement).value || null)}>
            <option value="">Farbe nach Reihe</option>
            {#each MONATSFARBEN as farbe (farbe.wert)}<option value={farbe.wert}>{farbe.name}</option>{/each}
          </select>
          <Knopf art="still" aria-label={`${i + 1}. Monat entfernen`} onclick={() => (monatWeg = i + 1)}>Entfernen</Knopf>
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

    <Karte titel="Monde">
      <p class="leise klein">
        Die Monde stehen beim Grundkalender und gelten für alle Kalender. Ein Mond ist voll am 1. Tag des Jahres 1, dann nach jedem Zyklus wieder; der Versatz
        verschiebt das um Tage. Geheime Monde sieht nur die Spielleitung. Die Farbe ist ein Farbname wie „black“ oder „purple“.
      </p>
      {#each f.monde as m, i (i)}
        <div class="zeile">
          <Mondzeichen name={m.name || "neu"} farbe={m.farbe || null} />
          <input type="text" aria-label="Name des Mondes" placeholder="Name" bind:value={m.name} />
          <label class="klein">Zyklus <input type="number" min="1" class="zahl" aria-label={`Zyklus von ${m.name || "Mond"} in Tagen`} bind:value={m.zyklus} /> Tage</label>
          <input type="text" class="kurz" aria-label={`Farbe von ${m.name || "Mond"}`} placeholder="Farbe" bind:value={m.farbe} />
          <label class="klein">Versatz <input type="number" class="zahl" aria-label={`Versatz von ${m.name || "Mond"}`} bind:value={m.versatz} /></label>
          <Schalter beschriftung="Nur Spielleitung" bind:an={m.nur_spielleitung} />
          <Freigabewahl geheim={m.nur_spielleitung} bind:freigabe={m.freigabe} beschriftung="Den Mond trotzdem sehen" />
          <Knopf art="still" onclick={() => bild((p) => (m.bild = p))} aria-label={`Bild für ${m.name || "Mond"} wählen`}>{m.bild ? `Bild: ${dateiname(m.bild)}` : "Bild wählen"}</Knopf>
          {#if m.bild}<Knopf art="still" onclick={() => (m.bild = "")} aria-label={`Bild von ${m.name || "Mond"} entfernen`}>Bild entfernen</Knopf>{/if}
          <Knopf art="still" onclick={() => f!.monde.splice(i, 1)}>Entfernen</Knopf>
        </div>
      {/each}
      <div><Knopf art="still" onclick={() => f!.monde.push({ name: "", zyklus: 30, farbe: "", versatz: 0, nur_spielleitung: false, freigabe: null, bild: "" })}>Mond hinzufügen</Knopf></div>
    </Karte>

    <Karte titel="Bilder der Kalenderansicht">
      <p class="leise klein">
        Ein Bild hinter jedem Jahr der Jahresansicht und eines hinter der Monatsansicht. Der Rand des Bildes wird zum Rahmen, die Mitte zum Hintergrund; Felder und
        Zahlen zeichnet die App darüber. Ohne eigenes Bild nimmt ein Kalender das des Standardkalenders. Mondbilder wählst du bei den Monden; die App schneidet sie rund aus.
      </p>
      {#each [{ feld: "bild_jahr", name: "Jahresseite" }, { feld: "bild_monat", name: "Monatsseite" }] as const as b (b.feld)}
        <div class="zeile">
          <span class="klein">{b.name}:</span>
          <span class="leise klein">{f[b.feld] ? dateiname(f[b.feld]) : "kein eigenes Bild"}</span>
          <Knopf art="still" onclick={() => bild((p) => (f![b.feld] = p))} aria-label={`Bild für die ${b.name} wählen`}>Bild wählen</Knopf>
          {#if f[b.feld]}<Knopf art="still" onclick={() => (f![b.feld] = "")} aria-label={`Bild der ${b.name} entfernen`}>Entfernen</Knopf>{/if}
        </div>
      {/each}
    </Karte>

    <Karte titel="Feste">
      <p class="leise klein">
        Feste kehren am selben Tag wieder, jedes Jahr oder alle paar Jahre, und stehen in der Kalenderansicht, auch in den anderen Kalendern. Bei einem
        Abstand von mehr als einem Jahr gehört dazu, in welchem Jahr das Fest zum ersten Mal ist. Ein Jahr vor der Zeitenwende schreibst du mit Minus, etwa
        „-200“{f.mit_epochen ? `, ein Jahr einer Epoche etwa „425 3${f.epochen_zeichen.trim() || "E"}“` : ""}.
      </p>
      {#each f.feste as x, i (i)}
        <div class="zeile">
          <input type="text" aria-label="Name des Festes" placeholder="Name" bind:value={x.name} />
          <span class="leise klein">am</span>
          <input type="number" min="1" class="zahl" aria-label="Tag" bind:value={x.tag} />
          <select aria-label="Monat" bind:value={x.monat}>
            {#each monatsliste as m (m.wert)}<option value={m.wert}>{m.anzeige}</option>{/each}
          </select>
          <label class="klein">Dauer <input type="number" min="1" class="zahl" aria-label="Dauer in Tagen" bind:value={x.tage} /> Tage</label>
          <label class="klein">alle <input type="number" min="1" class="zahl" aria-label={`Abstand von ${x.name || "Fest"} in Jahren`} bind:value={x.alle_jahre} /> {x.alle_jahre === 1 ? "Jahr" : "Jahre"}</label>
          <label class="klein">zum ersten Mal <input type="text" class="kurz" aria-label={`Erstes Jahr von ${x.name || "Fest"}`} placeholder={x.alle_jahre > 1 ? "Jahr" : "von Anfang an"} bind:value={x.ab} /></label>
          <label class="klein">zum letzten Mal <input type="text" class="kurz" aria-label={`Letztes Jahr von ${x.name || "Fest"}`} placeholder="ohne Ende" bind:value={x.bis} /></label>
          <Schalter beschriftung="Nur Spielleitung" bind:an={x.nur_spielleitung} />
          <Freigabewahl geheim={x.nur_spielleitung} bind:freigabe={x.freigabe} beschriftung="Das Fest trotzdem sehen" />
          <Knopf art="still" onclick={() => f!.feste.splice(i, 1)}>Entfernen</Knopf>
          {#if termin(i)}
            {@const t = termin(i)!}
            <span class="klein naechstes">{t.laeuft ? `läuft gerade, ${t.jahr}` : t.jahr ? `nächstes Mal ${t.jahr}` : t.vorbei ? "war schon zum letzten Mal" : ""}</span>
          {/if}
        </div>
      {/each}
      <div><Knopf art="still" onclick={() => f!.feste.push({ name: "", monat: 1, tag: 1, tage: 1, alle_jahre: 1, ab: "", bis: "", nur_spielleitung: false, freigabe: null })}>Fest hinzufügen</Knopf></div>
      {#if ungespeichert}<p class="klein" role="status">Noch nicht gespeichert. Im Kalender stehen deine Änderungen erst nach „Speichern“ oben auf dieser Seite.</p>{/if}
    </Karte>
  </div>

  {#if monatWeg !== null}
    <Rueckfrage
      titel={`„${monatsname(monatWeg)}“ entfernen?`}
      text={gehtMit.length ? "Das liegt in diesem Monat und geht mit ihm:" : "In diesem Monat liegen keine Feste und keine Jahreszeiten."}
      namen={gehtMit}
      nachsatz="Was dahinter liegt, rückt einen Monat vor. Gespeichert wird erst mit „Speichern“."
      knopf="Monat entfernen"
      gefahr
      onja={entferneMonat}
      onnein={() => (monatWeg = null)}
    />
  {/if}
  {#if betroffen}
    <Rueckfrage
      titel="Daten, die dann nicht mehr passen"
      text={`${betroffen.length === 1 ? "Ein Datum passt" : `${betroffen.length} Daten passen`} nicht mehr zum geänderten Kalender, in ${new Set(betroffen.map((b) => b.kennung)).size === 1 ? "einem Artikel" : `${new Set(betroffen.map((b) => b.kennung)).size} Artikeln`}. Ihre Dateien bleiben unverändert; du kannst die Daten später selbst anpassen.`}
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
  .kurz {
    width: 8rem;
  }
  .farbfeld {
    width: 1.25rem;
    height: 1.25rem;
    border-radius: var(--ecke-1);
    border: var(--rahmen) solid var(--rand);
    background: var(--monat);
  }
  .rhythmus {
    display: grid;
    gap: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    padding: var(--abstand-2) var(--abstand-3);
  }
</style>
