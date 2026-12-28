<script lang="ts">
  // Die volle Suche mit Filtern: Umfang, Kategorie und Unter-Kategorie,
  // Tags, Sichtbarkeit und ein Feldwert, etwa alle Lebewesen eines Volkes.
  // Ohne Suchtext zeigen die Filter allein alle passenden Artikel.
  import Geheimtruhe from "../ansichten/Geheimtruhe.svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Leerbild from "../design/Leerbild.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { fehlertext, ladeSuchfilter, LEERE_SUCHE, merkmaleLeer, sucheImWiki, type Merkmale, type Sichtfilter, type Suchfilter, type Suchtreffer, type Suchumfang } from "../lib/kern";
  import { aendereWiki, artikelseite, ladeUebersicht, suchvorlage, uebersichten, weltjahr, wikieinstellungenVon, zahl } from "../lib/wiki.svelte";
  import { untrack } from "svelte";
  import { seitengedaechtnis } from "../lib/ort";
  import { holeZustand } from "../lib/zustand.svelte";
  import Rueckfrage from "../ansichten/Rueckfrage.svelte";
  import Sammelordner from "../ansichten/Sammelordner.svelte";
  import { gemeint } from "../lib/mehrfach";
  import { rueckfrage, wirfWeg } from "../lib/wegwerfen";

  let { bereich, anfangstext }: { bereich: string; anfangstext: string } = $props();
  const z = holeZustand();
  const JE_SEITE = 25;

  // svelte-ignore state_referenced_locally
  let text = $state(anfangstext);
  let umfang = $state<Suchumfang>(untrack(() => z.suchumfang));
  // Die Wahl gilt auch für das Suchfeld und die Schnellsuche.
  $effect(() => {
    if (umfang !== "mit_notizen") z.suchumfang = umfang;
  });
  let kategorie = $state("");
  let unter = $state("");
  let tags = $state<string[]>([]);
  let sicht = $state<Sichtfilter>("alle");
  let feld = $state("");
  let wert = $state("");
  /** Filter aus der Filterleiste einer Kategorie, über eine gemerkte Suche (0.4.2). */
  let merkmale = $state<Merkmale>({});
  let alleBereiche = $state(false);

  // Eine gemerkte Suche aus der Seitenleiste übernimmt alle Filter.
  $effect(() => {
    const v = suchvorlage.suche;
    if (!v || suchvorlage.bereich !== bereich) return;
    untrack(() => {
      const a = v.anfrage;
      text = a.text;
      umfang = a.umfang;
      kategorie = a.kategorie ?? "";
      unter = a.unter ?? "";
      tags = [...a.tags];
      sicht = a.sicht;
      feld = a.feld ?? "";
      wert = a.wert ?? "";
      merkmale = a.merkmale ?? {};
      alleBereiche = v.alle_bereiche;
      suchvorlage.suche = null;
    });
  });

  // Wer aus einem Treffer zurückkommt, findet seine Suche wieder (0.5.3).
  type Stand = { text: string; umfang: Suchumfang; kategorie: string; unter: string; tags: string[]; sicht: Sichtfilter; feld: string; wert: string; merkmale: Merkmale; alleBereiche: boolean };
  const gedaechtnis = seitengedaechtnis<Stand>(z.flaeche, "suche");
  const frueher = gedaechtnis.alt;
  if (frueher && !suchvorlage.suche) {
    text = frueher.text;
    umfang = frueher.umfang;
    kategorie = frueher.kategorie;
    unter = frueher.unter;
    tags = frueher.tags;
    sicht = frueher.sicht;
    feld = frueher.feld;
    wert = frueher.wert;
    merkmale = frueher.merkmale;
    alleBereiche = frueher.alleBereiche;
  }
  $effect(() => gedaechtnis.merke($state.snapshot({ text, umfang, kategorie, unter, tags, sicht, feld, wert, merkmale, alleBereiche }) as Stand));

  // ---------- Suche merken (C-03) ----------

  let merkname = $state("");
  let merkmeldung = $state<string | null>(null);
  const arbeitsbereich = $derived(z.bereiche.find((b) => b.id === bereich));
  const gemerkt = $derived(wikieinstellungenVon(arbeitsbereich).suchen ?? []);

  async function merke() {
    const name = merkname.trim();
    if (!name || !arbeitsbereich) return;
    const neu = { name, anfrage: { ...anfrage(0), anzahl: 0 }, alle_bereiche: alleBereiche };
    const liste = [...gemerkt.filter((s) => s.name.toLowerCase() !== name.toLowerCase()), neu];
    const fehler = await aendereWiki(arbeitsbereich, { suchen: liste });
    merkmeldung = fehler ?? `Gemerkt als „${name}“. Du findest sie in der Seitenleiste.`;
    if (!fehler) merkname = "";
  }

  let treffer = $state<Suchtreffer[]>([]);
  let gesamt = $state(0);
  let laedt = $state(false);
  let fehler = $state<string | null>(null);
  let filter = $state<Suchfilter>({ tags: [], felder: [] });

  const kategorien = $derived(uebersichten[bereich]?.kategorien.filter((k) => k.anzahl > 0) ?? []);
  const unterkategorien = $derived(kategorien.find((k) => k.kennung === kategorie)?.unter.filter((u) => u.anzahl > 0) ?? []);
  const feldwerte = $derived(filter.felder.find((f) => f.kennung === feld)?.werte ?? []);
  const freieTags = $derived(filter.tags.filter((t) => !tags.includes(t.wert)));
  const aktiv = $derived(!!text.trim() || !!kategorie || tags.length > 0 || sicht !== "alle" || (!!feld && !!wert) || !merkmaleLeer(merkmale));

  $effect(() => {
    if (!uebersichten[bereich]) ladeUebersicht(bereich).catch(() => {});
  });

  // Die Filter richten sich nach der Kategorie: ihre Felder und die Tags darin.
  $effect(() => {
    const k = kategorie || null;
    let aktuell = true;
    Promise.resolve(ladeSuchfilter(bereich, k))
      .then((f) => aktuell && (filter = f ?? { tags: [], felder: [] }))
      .catch(() => {});
    return () => (aktuell = false);
  });

  function anfrage(ab: number) {
    return {
      ...LEERE_SUCHE,
      text: text.trim(),
      umfang,
      kategorie: kategorie || null,
      unter: unter || null,
      tags: [...tags],
      sicht,
      feld: feld && wert ? feld : null,
      wert: feld && wert ? wert : null,
      ab,
      anzahl: JE_SEITE,
      ...(merkmaleLeer(merkmale) ? {} : { merkmale: $state.snapshot(merkmale) }),
    };
  }

  /** Die Suche, zu der die Treffer gehören; null, solange eine neue läuft. */
  let gezeigteSuche: object | null = null;
  let laedtWeitere = false;

  // Bei jeder Änderung wird neu gesucht, beim Tippen kurz danach.
  $effect(() => {
    const a = anfrage(0);
    const alle = alleBereiche;
    void runde;
    void weltjahr.stand;
    let aktuell = true;
    gezeigteSuche = null;
    const warten = setTimeout(() => {
      laedt = true;
      Promise.resolve(sucheImWiki(bereich, a, alle))
        .then((e) => {
          if (!aktuell) return;
          treffer = e?.treffer ?? [];
          gesamt = e?.gesamt ?? 0;
          gezeigteSuche = a;
          fehler = null;
        })
        .catch((e) => aktuell && (fehler = fehlertext(e)))
        .finally(() => aktuell && (laedt = false));
    }, 150);
    return () => {
      aktuell = false;
      clearTimeout(warten);
    };
  });

  async function weitere() {
    const suche = gezeigteSuche;
    if (laedtWeitere || !suche) return;
    laedtWeitere = true;
    try {
      const e = await sucheImWiki(bereich, anfrage(treffer.length), alleBereiche);
      // Inzwischen anders gesucht: Diese Treffer gehören nicht mehr dazu.
      if (suche === gezeigteSuche) treffer = [...treffer, ...e.treffer];
    } catch (e) {
      if (suche === gezeigteSuche) fehler = fehlertext(e);
    } finally {
      laedtWeitere = false;
    }
  }

  function waehleKategorie(k: string) {
    kategorie = k;
    unter = "";
    feld = "";
    wert = "";
    // Felder gehören zu ihrer Kategorie.
    merkmale = {};
  }

  /** Die übernommenen Filter als Marken, jede einzeln zu entfernen. */
  const marken = $derived.by(() => {
    const aus: { text: string; weg: () => void }[] = [];
    for (const [k, w] of Object.entries(merkmale.felder ?? {})) {
      const f = filter.felder.find((x) => x.kennung === k);
      const text = f?.werte.find((x) => x.wert.toLowerCase() === w.toLowerCase())?.text ?? w;
      aus.push({
        text: `${f?.name ?? k}: ${text}`,
        weg: () => {
          const felder = { ...merkmale.felder };
          delete felder[k];
          merkmale = { ...merkmale, felder };
        },
      });
    }
    if (merkmale.stand) aus.push({ text: `Stand: ${merkmale.stand}`, weg: () => (merkmale = { ...merkmale, stand: null }) });
    if (merkmale.bild != null) aus.push({ text: merkmale.bild ? "Mit Bild" : "Ohne Bild", weg: () => (merkmale = { ...merkmale, bild: null }) });
    if (merkmale.datum != null) aus.push({ text: merkmale.datum ? "Mit Datum" : "Ohne Datum", weg: () => (merkmale = { ...merkmale, datum: null }) });
    return aus;
  });

  function oeffne(t: Suchtreffer, e: MouseEvent) {
    const seite = artikelseite(t.bereich, t.artikel.kennung);
    z.suchziel = !t.im_titel && text.trim() ? { seite, text: text.trim() } : null;
    if (e.ctrlKey || e.button === 1) z.flaeche.oeffne(seite);
    else z.flaeche.zeige(seite);
  }

  // ---------- Auswählen und in den Papierkorb ----------

  let auswaehlen = $state(false);
  let gewaehlt = $state<Record<string, Suchtreffer>>({});
  const anzahlGewaehlt = $derived(Object.keys(gewaehlt).length);
  let wegfrage = $state<Suchtreffer[] | null>(null);
  /** Nach dem Löschen und beim Rückgängig: gleiche Suche noch einmal. */
  let runde = $state(0);

  const schluessel = (t: Suchtreffer) => `${t.bereich}:${t.artikel.kennung}`;
  /** Der zuletzt angeklickte Treffer, für „bis hierher“ mit der Umschalttaste (0.5.7). */
  let zuletzt: string | null = null;
  const alleHier = $derived(treffer.length > 0 && treffer.every((t) => gewaehlt[schluessel(t)]));
  /** Ein Ordner gehört zu einem Arbeitsbereich: Aus zweien zugleich geht es nicht. */
  const ausBereichen = $derived([...new Set(Object.values(gewaehlt).map((t) => t.bereich))]);
  function kreuzeAlle(welche: Suchtreffer[], an: boolean) {
    const neu = { ...gewaehlt };
    for (const t of welche) {
      if (an) neu[schluessel(t)] = t;
      else delete neu[schluessel(t)];
    }
    gewaehlt = neu;
  }
  function kreuze(t: Suchtreffer, e: MouseEvent) {
    const an = !gewaehlt[schluessel(t)];
    const welche = gemeint(treffer.map(schluessel), zuletzt, schluessel(t), e.shiftKey);
    kreuzeAlle(treffer.filter((x) => welche.includes(schluessel(x))), an);
    zuletzt = schluessel(t);
  }

  async function wirfGewaehlteWeg() {
    const liste = wegfrage ?? [];
    wegfrage = null;
    const je = new Map<string, Suchtreffer[]>();
    for (const t of liste) je.set(t.bereich, [...(je.get(t.bereich) ?? []), t]);
    for (const [b, ts] of je) await wirfWeg(z, b, ts.map((t) => t.artikel), () => void runde++);
    gewaehlt = {};
  }

  function zuruecksetzen() {
    text = "";
    umfang = "titel_und_text";
    waehleKategorie("");
    tags = [];
    sicht = "alle";
  }
</script>

<div class="suchseite">
<header class="kopf">
  <h2>Suche</h2>
</header>

<div class="aufbau">
  <aside class="filter" aria-label="Filter">
    <label class="suchtext">
      <span>Suchen nach</span>
      <!-- svelte-ignore a11y_autofocus -->
      <input type="search" bind:value={text} placeholder="Name, Wort oder Satzteil …" autocomplete="off" spellcheck="false" autofocus />
    </label>

    <fieldset>
      <legend>Worin suchen</legend>
      <label><input type="radio" bind:group={umfang} value="nur_titel" /> Nur Titel</label>
      <label><input type="radio" bind:group={umfang} value="titel_und_text" /> Titel und Text</label>
      <label><input type="radio" bind:group={umfang} value="mit_notizen" /> Titel, Text und Notizen <span class="leise klein">(nur deine eigenen)</span></label>
    </fieldset>

    <Auswahl
      beschriftung="Kategorie"
      wert={kategorie}
      onchange={(e) => waehleKategorie((e.currentTarget as HTMLSelectElement).value)}
      moeglichkeiten={[{ wert: "", anzeige: "Alle Kategorien" }, ...kategorien.map((k) => ({ wert: k.kennung, anzeige: k.name }))]}
    />
    {#if unterkategorien.length > 0}
      <Auswahl beschriftung="Unter-Kategorie" bind:wert={unter} moeglichkeiten={[{ wert: "", anzeige: "Alle" }, ...unterkategorien.map((u) => ({ wert: u.name, anzeige: u.name }))]} />
    {/if}

    {#if marken.length > 0}
      <ul class="tags" aria-label="Gewählte Filter">
        {#each marken as m (m.text)}
          <li>{m.text} <button type="button" aria-label={`Filter ${m.text} entfernen`} onclick={m.weg}>×</button></li>
        {/each}
      </ul>
    {/if}

    {#if filter.felder.length > 0}
      <Auswahl
        beschriftung="Feld"
        wert={feld}
        onchange={(e) => ((feld = (e.currentTarget as HTMLSelectElement).value), (wert = ""))}
        moeglichkeiten={[{ wert: "", anzeige: "Kein Feld" }, ...filter.felder.map((f) => ({ wert: f.kennung, anzeige: f.name }))]}
      />
      {#if feld}
        <Auswahl
          beschriftung="Wert"
          bind:wert
          moeglichkeiten={[{ wert: "", anzeige: "Bitte wählen" }, ...feldwerte.map((w) => ({ wert: w.wert, anzeige: `${w.text} (${w.anzahl})` }))]}
        />
      {/if}
    {/if}

    {#if filter.tags.length > 0}
      <Auswahl
        beschriftung="Tag hinzufügen"
        wert=""
        onchange={(e) => {
          const t = (e.currentTarget as HTMLSelectElement).value;
          if (t) tags = [...tags, t];
          (e.currentTarget as HTMLSelectElement).value = "";
        }}
        moeglichkeiten={[{ wert: "", anzeige: "Tag wählen …" }, ...freieTags.map((t) => ({ wert: t.wert, anzeige: `${t.text} (${t.anzahl})` }))]}
      />
      {#if tags.length > 0}
        <ul class="tags" aria-label="Gewählte Tags">
          {#each tags as t (t)}
            <li>{t} <button type="button" aria-label={`Tag ${t} entfernen`} onclick={() => (tags = tags.filter((x) => x !== t))}>×</button></li>
          {/each}
        </ul>
      {/if}
    {/if}

    <Auswahl
      beschriftung="Sichtbarkeit"
      bind:wert={sicht}
      moeglichkeiten={[
        { wert: "alle", anzeige: "Alle Artikel" },
        { wert: "offen", anzeige: "Nur ohne Geheimes" },
        { wert: "geheim", anzeige: "Nur mit Spielleitungs-Teilen" },
      ]}
    />

    <Schalter beschriftung="In allen Bereichen suchen" bind:an={alleBereiche} />

    <Knopf art="still" onclick={zuruecksetzen}>Alles zurücksetzen</Knopf>

    {#if z.darfVerwalten && aktiv}
      <form
        class="merken"
        onsubmit={(e) => {
          e.preventDefault();
          merke();
        }}
      >
        <label>
          <span>Diese Suche merken als</span>
          <input type="text" bind:value={merkname} placeholder="etwa „Lebende Zwerge“" maxlength="60" />
        </label>
        <Knopf type="submit" disabled={!merkname.trim()}>Suche merken</Knopf>
        {#if merkmeldung}<p class="leise klein" role="status">{merkmeldung}</p>{/if}
      </form>
    {/if}
  </aside>

  <section class="ergebnis" aria-label="Treffer" aria-busy={laedt}>
    {#if fehler}
      <Hinweis art="fehler">{fehler}</Hinweis>
    {:else if !aktiv}
      <p class="leise">Gib einen Suchtext ein oder wähle einen Filter.</p>
    {:else}
      <div class="zeile">
        <p class="zahl" role="status">{gesamt === 1 ? "1 Treffer" : `${zahl(gesamt)} Treffer`}</p>
        {#if treffer.length}
          <Knopf art={auswaehlen ? "haupt" : "still"} aria-pressed={auswaehlen} onclick={() => ((auswaehlen = !auswaehlen), (gewaehlt = {}), (zuletzt = null))}>Auswählen</Knopf>
          {#if auswaehlen}
            <span class="leise">{anzahlGewaehlt === 1 ? "1 Artikel" : `${anzahlGewaehlt} Artikel`} gewählt.</span>
            <Knopf art="still" onclick={() => kreuzeAlle(treffer, !alleHier)}>{alleHier ? "Keinen auf dieser Seite" : "Alle auf dieser Seite"}</Knopf>
            <span class="leise klein">Umschalt und Klick wählt alles bis dorthin.</span>
            {#if ausBereichen.length > 1}
              <span class="leise klein">In einen Ordner lassen sich nur Artikel aus einem Arbeitsbereich zugleich legen.</span>
            {:else}
              {#key ausBereichen[0] ?? bereich}<Sammelordner bereich={ausBereichen[0] ?? bereich} artikel={Object.values(gewaehlt).map((t) => t.artikel.kennung)} onfertig={() => (gewaehlt = {})} />{/key}
            {/if}
            {#if z.darfVerwalten}<Knopf art="gefahr" disabled={anzahlGewaehlt === 0} onclick={() => (wegfrage = Object.values(gewaehlt))}><Zeichen name="papierkorb" /> In den Papierkorb</Knopf>{/if}
          {/if}
        {/if}
      </div>
      {#if gesamt === 0 && !laedt}
        <Leerbild bild="treffer"><p class="leise">Dazu steht nichts im Wiki. Ein kürzeres Wort oder weniger Filter helfen oft.</p></Leerbild>
      {/if}
      <ol class="liste">
        {#each treffer as t (`${t.bereich}:${t.artikel.kennung}`)}
          <li>
            {#if auswaehlen}
              <label class="haken"
                ><input type="checkbox" checked={!!gewaehlt[`${t.bereich}:${t.artikel.kennung}`]} onclick={(e) => kreuze(t, e)} />
                <span class="unsichtbar">{t.artikel.titel} auswählen</span></label
              >
            {/if}
            <a
              class="titel"
              href={`#${artikelseite(t.bereich, t.artikel.kennung)}`}
              onclick={(e) => (e.preventDefault(), oeffne(t, e))}
              onauxclick={(e) => e.button === 1 && (e.preventDefault(), oeffne(t, e))}>{t.artikel.titel}</a
            ><Geheimtruhe artikel={t.artikel} />
            <span class="ort">
              {#if alleBereiche}{`${t.bereichsname} · `}{/if}{t.kategorie ?? "Ohne Kategorie"}{t.artikel.unter ? ` › ${t.artikel.unter}` : ""}{t.artikel.zeithinweis ? ` · ${t.artikel.zeithinweis}` : ""}
            </span>
            {#if t.artikel.nur_spielleitung}<span class="geheim"><Zeichen name="schloss" /> Nur Spielleitung</span>{/if}
            {#if t.ausschnitt}
              <!-- Der Kern liefert den Ausschnitt maskiert; nur <mark> ist darin echtes HTML. -->
              <p class="ausschnitt">
                {#if t.ausschnitt_geheim && !t.artikel.nur_spielleitung}<span class="geheim"><Zeichen name="schloss" /> Nur Spielleitung</span>{/if}
                {@html t.ausschnitt}
              </p>
            {/if}
          </li>
        {/each}
      </ol>
      {#if treffer.length < gesamt}
        <Knopf art="still" onclick={weitere}>Weitere anzeigen</Knopf>
      {/if}
    {/if}
  </section>
</div>
</div>

{#if wegfrage}
  <Rueckfrage {...rueckfrage(wegfrage.map((t) => t.artikel))} knopf="In den Papierkorb" gefahr onja={wirfGewaehlteWeg} onnein={() => (wegfrage = null)} />
{/if}

<style>
  .suchseite {
    container-type: inline-size;
  }
  .kopf h2 {
    margin: 0 0 var(--abstand-4);
    font-family: var(--schrift-titel);
    font-size: var(--text-titel);
  }
  .aufbau {
    display: grid;
    grid-template-columns: minmax(15rem, 19rem) 1fr;
    gap: var(--abstand-6);
    align-items: start;
  }
  @container (max-width: 46rem) {
    .aufbau {
      grid-template-columns: 1fr;
    }
  }
  .filter {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  .suchtext {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .suchtext input {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-gross);
  }
  fieldset {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    margin: 0;
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  legend {
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .tags li {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-1);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    font-size: var(--text-klein);
  }
  .tags button {
    border: 0;
    background: none;
    color: var(--text-leise);
    font: inherit;
    cursor: pointer;
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
    margin: 0 0 var(--abstand-3);
  }
  .zahl {
    margin: 0;
    color: var(--text-leise);
  }
  .haken {
    margin-right: var(--abstand-2);
  }
  .liste {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .liste li {
    padding: var(--abstand-3) 0;
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .titel {
    font-family: var(--schrift-titel);
    font-size: var(--text-gross);
    font-weight: 600;
    color: var(--akzent-text);
    text-decoration: none;
  }
  .titel:hover {
    text-decoration: underline;
  }
  .ort {
    margin-left: var(--abstand-2);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .geheim {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-1);
    margin-left: var(--abstand-2);
    font-size: 0.75rem;
    font-weight: 600;
    color: var(--warnung);
  }
  .ausschnitt {
    margin: var(--abstand-1) 0 0;
    max-width: var(--lesebreite);
    color: var(--text);
  }
  .ausschnitt .geheim {
    margin: 0 var(--abstand-2) 0 0;
  }
</style>
