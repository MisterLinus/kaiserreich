<script lang="ts">
  // Die Übersicht einer Kategorie oder Unter-Kategorie. Oben stehen die
  // Unter-Kategorien mit ihrer Zahl, darunter die Artikel als Kacheln.
  // Artikel mit Untereinträgen klappen ein Band unter ihrer Reihe auf.
  // Mit „Auswählen“ lassen sich Artikel in Mengen umhängen: über die Leiste
  // oder indem man die Kacheln auf eine Unter-Kategorie zieht.
  import Geheimtruhe from "../ansichten/Geheimtruhe.svelte";
  import Filterleiste from "../ansichten/Filterleiste.svelte";
  import NeuerEintrag from "../ansichten/NeuerEintrag.svelte";
  import Kachel from "../ansichten/Kachel.svelte";
  import Unterband from "../ansichten/Unterband.svelte";
  import StammbaumAnlegen from "../ansichten/StammbaumAnlegen.svelte";
  import chronikbild from "../design/wiki/historik/chronik.jpg";
  import Rueckfrage from "../ansichten/Rueckfrage.svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Leerbild from "../design/Leerbild.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import Freigabewahl from "../design/Freigabewahl.svelte";
  import { ausFreigabe } from "../lib/freigaben.svelte";
  import { fehlertext, haengeArtikelUm, legeHistorikbaumAn, ladeWikiliste, setzeSichten, type Freigabe, type Kurz, type Liste, type Merkmale, type Sortierung } from "../lib/kern";
  import { historikseite, kalenderansicht, kategorieseite, ladeUebersicht, lesestand, merkeLesewahl, artikelseite, stammbaumseite, symbol, uebersichten, weltjahr, wikieinstellungenVon, zahl } from "../lib/wiki.svelte";
  import { seitengedaechtnis } from "../lib/ort";
  import { gemeint } from "../lib/mehrfach";
  import { ladeLeseecke, leseecken } from "../lib/leseecke.svelte";
  import Sammelordner from "../ansichten/Sammelordner.svelte";
  import { zuCharakter, zuKampagne } from "../lib/zucharakter.svelte";
  import { holeZustand } from "../lib/zustand.svelte";
  import { rueckfrage, wirfWeg } from "../lib/wegwerfen";

  let { bereich, kategorie, unter }: { bereich: string; kategorie: string; unter: string | null } = $props();
  const z = holeZustand();

  const SORTIERUNGEN: { wert: Sortierung; anzeige: string }[] = [
    { wert: "name", anzeige: "Name A–Z" },
    { wert: "name_absteigend", anzeige: "Name Z–A" },
    { wert: "geaendert", anzeige: "Zuletzt geändert" },
    { wert: "beginn", anzeige: "Nach Weltdatum" },
  ];

  const einst = $derived(wikieinstellungenVon(z.bereiche.find((b) => b.id === bereich)));
  const info = $derived(uebersichten[bereich]?.kategorien.find((k) => k.kennung === kategorie));
  const name = $derived(info?.name ?? kategorie);
  /** In der Unter-Kategorie „Stammbäume“ entstehen neue Bäume über einen eigenen Knopf. */
  /** Leere Unter-Kategorien bleiben verborgen, außer „Stammbäume“ und „Historikbäume“: dort legt man Bäume an. */
  const gezeigt = (u: { name: string; anzahl: number }) => u.anzahl > 0 || ["stammbäume", "historikbäume"].includes(u.name.trim().toLowerCase());
  const baeume = $derived(unter?.trim().toLowerCase() === "stammbäume");
  const historik = $derived(unter?.trim().toLowerCase() === "historikbäume");
  let historikName = $state<string | null>(null);
  let legtAn = $state(false);
  async function legeHistorikAn() {
    const titel = historikName?.trim();
    if (!titel || legtAn) return;
    legtAn = true;
    try {
      const k = await legeHistorikbaumAn(bereich, titel);
      historikName = null;
      // Damit Menü und Kategorie gleich richtig zählen (0.6.15).
      await ladeUebersicht(bereich).catch(() => {});
      z.flaeche.zeige(historikseite(bereich, k));
    } catch (f) {
      z.melde(fehlertext(f), null, "fehler");
    } finally {
      legtAn = false;
    }
  }
  let baumAnlegen = $state(false);

  const jeSeite = $derived(einst.je_seite);
  let sortierung = $state<Sortierung>("name");
  let merkmale = $state<Merkmale>({});
  // Eine andere Kategorie oder Unter-Kategorie beginnt ohne Filter.
  const ort = $derived(`${bereich}/${kategorie}/${unter ?? ""}`);
  // Wer zurückkommt, findet Blatt, Filter, Reihenfolge und Bänder wieder (0.5.3).
  const gemerkt = seitengedaechtnis<{ seite: number; merkmale: Merkmale; sortierung: Sortierung; offen: Record<string, boolean> }>(z.flaeche, "kategorie");
  let zuerst = true;
  $effect.pre(() => {
    void ort;
    merkmale = zuerst ? (gemerkt.alt?.merkmale ?? {}) : {};
    zuerst = false;
  });
  let seite = $state(gemerkt.alt?.seite ?? 1);
  let liste = $state<Liste | null>(null);
  let kopf = $state<HTMLElement | null>(null);
  let fehler = $state<string | null>(null);
  /** Artikel, deren Untereinträge gerade aufgeklappt sind. */
  let offen = $state<Record<string, boolean>>(gemerkt.alt?.offen ?? {});
  /** Nach dem Umhängen wird die Liste neu geladen. */
  let runde = $state(0);

  // Die Sortierung beginnt mit der, die für diese Kategorie gemerkt ist, sonst
  // mit der ihrer Ober-Kategorie, sonst mit der aus den Wiki-Einstellungen (0.5.7).
  $effect(() => {
    if (!leseecken[bereich]) ladeLeseecke(bereich).catch(() => {});
  });
  const schluessel = $derived(`sortierung:${kategorie}${unter ? `/${unter}` : ""}`);
  const lesen = $derived(leseecken[bereich]?.lesen ?? {});
  const bekannt = (x: unknown): Sortierung | null => SORTIERUNGEN.find((s) => s.wert === x)?.wert ?? null;
  const vorgabe = $derived(bekannt(lesen[schluessel]) ?? bekannt(lesen[`sortierung:${kategorie}`]) ?? einst.sortierung);
  const dicht = $derived(lesen.kategorieansicht === "liste");
  async function merke(werte: Record<string, unknown>) {
    const f = await merkeLesewahl(bereich, werte);
    if (f) z.melde(`Das ließ sich nicht merken: ${f}`, null, "fehler");
  }
  function sortiere(neu: Sortierung) {
    waehle(() => (sortierung = neu));
    void merke({ [schluessel]: neu });
  }
  let vorgabeZuerst = true;
  $effect.pre(() => {
    const v = vorgabe;
    sortierung = (vorgabeZuerst ? gemerkt.alt?.sortierung : undefined) ?? v;
    vorgabeZuerst = false;
  });
  $effect(() => gemerkt.merke({ seite, merkmale: $state.snapshot(merkmale), sortierung, offen: $state.snapshot(offen) }));

  $effect(() => {
    if (!uebersichten[bereich]) ladeUebersicht(bereich).catch((e) => (fehler = fehlertext(e)));
  });

  $effect(() => {
    void runde;
    void lesestand(bereich);
    void weltjahr.stand;
    const anfrage = { kategorie, unter, merkmale: $state.snapshot(merkmale), sortierung, seite, je_seite: jeSeite };
    let aktuell = true;
    Promise.resolve(ladeWikiliste(bereich, anfrage))
      .then((l) => {
        if (!aktuell) return;
        liste = l;
        fehler = null;
      })
      .catch((e) => aktuell && (fehler = fehlertext(e)));
    return () => (aktuell = false);
  });

  /** Eine andere Seite der Kacheln beginnt wieder oben. */
  function blaettere(neu: number) {
    seite = neu;
    kopf?.scrollIntoView?.({ block: "start" });
  }

  function waehle(neu: () => void) {
    neu();
    seite = 1;
  }

  function gehe(ziel: string, ereignis: MouseEvent) {
    if (ereignis.ctrlKey || ereignis.button === 1) z.flaeche.oeffne(ziel);
    else z.flaeche.zeige(ziel);
  }

  // ---------- Auswählen und umhängen ----------

  let auswaehlen = $state(false);
  let gewaehlt = $state<Record<string, Kurz>>({});
  const anzahlGewaehlt = $derived(Object.keys(gewaehlt).length);
  const kategorien = $derived(uebersichten[bereich]?.kategorien ?? []);
  /** Die Kalender unter den gezeigten Artikeln, zum Öffnen der Kalenderansicht. */
  const kalenderHier = $derived((uebersichten[bereich]?.kalender ?? []).filter((k) => liste?.kacheln.some((x) => x.artikel.kennung === k.kennung)));
  let zielKategorie = $state("");
  let zielUnter = $state("");
  const zielInfo = $derived(kategorien.find((k) => k.kennung === (zielKategorie || kategorie)));

  function schalteAuswahl() {
    auswaehlen = !auswaehlen;
    zuletzt = null;
    gewaehlt = {};
    zielKategorie = kategorie;
    zielUnter = "";
  }

  /** Die Artikel, nach denen vor dem Löschen gefragt wird. */
  let wegfrage = $state<Kurz[] | null>(null);

  async function wirfGewaehlteWeg() {
    const artikel = wegfrage ?? [];
    wegfrage = null;
    if (
      await wirfWeg(z, bereich, artikel, () => {
        runde++;
      })
    )
      gewaehlt = {};
  }

  /** Der zuletzt angeklickte Artikel, für „bis hierher“ mit der Umschalttaste. */
  let zuletzt: string | null = null;
  const hier = $derived(liste?.kacheln.map((k) => k.artikel) ?? []);
  const alleHier = $derived(hier.length > 0 && hier.every((a) => gewaehlt[a.kennung]));
  function kreuzeAlle(artikel: Kurz[], an: boolean) {
    const neu = { ...gewaehlt };
    for (const a of artikel) {
      if (an) neu[a.kennung] = a;
      else delete neu[a.kennung];
    }
    gewaehlt = neu;
  }
  function kreuze(a: Kurz, e: MouseEvent) {
    const an = !gewaehlt[a.kennung];
    const welche = gemeint(hier.map((x) => x.kennung), zuletzt, a.kennung, e.shiftKey);
    kreuzeAlle(hier.filter((x) => welche.includes(x.kennung)), an);
    zuletzt = a.kennung;
  }

  /** Sichtbarkeit für die Mehrfachauswahl (Schritt 9). */
  let sichtWahl = $state<"alle" | "spielleiter">("spielleiter");
  let sichtFreigabe = $state<Freigabe | null>(null);

  /** Setzt die Sichtbarkeit aller gewählten Artikel. Strg+Z holt jedem seine alte zurück. */
  async function setzeSicht(artikel: Kurz[]) {
    if (artikel.length === 0) return;
    const sicht = sichtWahl === "alle" ? "alle" : ausFreigabe(sichtFreigabe);
    const neu = artikel.map((a): [string, typeof sicht] => [a.kennung, sicht]);
    try {
      const alt = await setzeSichten(bereich, neu);
      const nach = () => {
        runde++;
      };
      const name = artikel.length === 1 ? `„${artikel[0].titel}“` : `${artikel.length} Artikel`;
      z.verlauf.merke({
        name: `Freigabe für ${name} gesetzt`,
        zurueck: async () => {
          await setzeSichten(bereich, alt);
          nach();
        },
        wieder: async () => {
          await setzeSichten(bereich, neu);
          nach();
        },
      });
      const was = sicht === "alle" ? "für alle sichtbar" : sicht === "spielleiter" ? "nur für die Spielleitung" : "für die gewählten Spieler und Gruppen freigegeben";
      z.melde(`${name} ${artikel.length === 1 ? "ist" : "sind"} jetzt ${was}. Strg+Z nimmt es zurück.`);
      gewaehlt = {};
      nach();
    } catch (e) {
      z.melde(fehlertext(e), null, "fehler");
    }
  }

  /** Hängt Artikel um. Rückgängig bringt jeden an seinen alten Platz. */
  async function haengeUm(artikel: Kurz[], typ: string, unterZiel: string | null) {
    if (artikel.length === 0) return;
    try {
      const n = await haengeArtikelUm(bereich, artikel.map((a) => a.kennung), typ, unterZiel);
      const gruppen = new Map<string, { typ: string; unter: string | null; kennungen: string[] }>();
      for (const a of artikel) {
        const g = gruppen.get(`${a.typ}/${a.unter ?? ""}`) ?? { typ: a.typ, unter: a.unter, kennungen: [] };
        g.kennungen.push(a.kennung);
        gruppen.set(`${a.typ}/${a.unter ?? ""}`, g);
      }
      const nach = async () => {
        await ladeUebersicht(bereich).catch(() => {});
        runde++;
      };
      z.verlauf.merke({
        name: `${artikel.length === 1 ? `„${artikel[0].titel}“` : `${artikel.length} Artikel`} umgehängt`,
        zurueck: async () => {
          for (const g of gruppen.values()) await haengeArtikelUm(bereich, g.kennungen, g.typ, g.unter);
          await nach();
        },
        wieder: async () => {
          await haengeArtikelUm(bereich, artikel.map((a) => a.kennung), typ, unterZiel);
          await nach();
        },
      });
      const ziel = kategorien.find((k) => k.kennung === typ)?.name ?? typ;
      z.melde(`${n === 1 ? "Ein Artikel" : `${n} Artikel`} nach ${ziel}${unterZiel ? ` › ${unterZiel}` : ""} umgehängt. Strg+Z nimmt es zurück.`);
      gewaehlt = {};
      await nach();
    } catch (f) {
      z.melde(`Das Umhängen ging nicht: ${fehlertext(f)}`, null, "fehler");
    }
  }

  function ziehe(e: DragEvent, a: Kurz) {
    const mit = gewaehlt[a.kennung] ? Object.values(gewaehlt) : [a];
    e.dataTransfer?.setData("application/x-kaiserreich-artikel", JSON.stringify(mit));
    if (e.dataTransfer) e.dataTransfer.effectAllowed = "move";
  }

  function lasseFallen(e: DragEvent, zielUnterName: string) {
    const daten = e.dataTransfer?.getData("application/x-kaiserreich-artikel");
    if (!daten) return;
    e.preventDefault();
    void haengeUm(JSON.parse(daten) as Kurz[], kategorie, zielUnterName);
  }
</script>

<header class="kopf" bind:this={kopf}>
  <span class="symbol" style:--bild={`url("${symbol(name, unter, unter ? info?.unter.find((u) => u.name === unter)?.symbol : info?.symbol)}")`} aria-hidden="true"></span>
  <div>
    {#if unter}
      <p class="oben">
        <a href="#{kategorieseite(bereich, kategorie)}" onclick={(e) => (e.preventDefault(), gehe(kategorieseite(bereich, kategorie), e))}>{name}</a>
      </p>
    {/if}
    <h2>{unter ?? name}</h2>
    {#if liste}
      <p class="leise klein">{zahl(liste.artikel)} Artikel</p>
    {/if}
  </div>
</header>

{#if kalenderHier.length}
  <nav class="kalenderleiste" aria-label="Kalender öffnen">
    <span class="leise klein">Kalender öffnen:</span>
    {#each kalenderHier as k (k.kennung)}
      <Knopf art="still" data-seite={kalenderansicht(bereich, k.kennung)} onclick={(e: MouseEvent) => gehe(kalenderansicht(bereich, k.kennung), e)}>{k.titel}</Knopf>
    {/each}
  </nav>
{/if}

{#if !unter && einst.unterkategorien && info && info.unter.some(gezeigt)}
  <nav class="verzeichnis" aria-label="Unter-Kategorien">
    {#each info.unter.filter(gezeigt) as u (u.name)}
      {@const ziel = kategorieseite(bereich, kategorie, u.name)}
      <a
        href="#{ziel}"
        onclick={(e) => (e.preventDefault(), gehe(ziel, e))}
        onauxclick={(e) => e.button === 1 && (e.preventDefault(), gehe(ziel, e))}
        ondragover={(e) => auswaehlen && e.dataTransfer?.types.includes("application/x-kaiserreich-artikel") && e.preventDefault()}
        ondrop={(e) => lasseFallen(e, u.name)}
      >
        <span class="symbol klein" style:--bild={`url("${symbol(name, u.name, u.symbol)}")`} aria-hidden="true"></span>
        <span class="name">{u.name}</span>
        <span class="zahl">{zahl(u.anzahl)}</span>
      </a>
    {/each}
    {#if info.ohne_unter > 0}
      <span class="ohne leise klein">Ohne Unter-Kategorie: {zahl(info.ohne_unter)}</span>
    {/if}
  </nav>
{/if}

{#if liste?.filter}
  <Filterleiste {bereich} {kategorie} {unter} filter={liste.filter} {merkmale} onwahl={(neu) => waehle(() => (merkmale = neu))} />
{/if}

<div class="werkzeuge">
  {#if z.darfVerwalten && info}<NeuerEintrag {bereich} kategorien={uebersichten[bereich]?.kategorien.filter((k) => !k.ausgeblendet || k.kennung === kategorie) ?? []} hier={{ kategorie, unter, name: unter ?? name }} />{/if}
  <Auswahl beschriftung="Sortierung" wert={sortierung} moeglichkeiten={SORTIERUNGEN} onchange={(e) => sortiere((e.currentTarget as HTMLSelectElement).value as Sortierung)} />
  <Auswahl beschriftung="Ansicht" wert={dicht ? "liste" : "kacheln"} moeglichkeiten={[{ wert: "kacheln", anzeige: "Kacheln" }, { wert: "liste", anzeige: "Dichte Liste" }]} onchange={(e) => void merke({ kategorieansicht: (e.currentTarget as HTMLSelectElement).value })} />
  <Knopf art={auswaehlen ? "haupt" : "still"} aria-pressed={auswaehlen} onclick={schalteAuswahl}>Auswählen</Knopf>
  {#if baeume && z.darfVerwalten}<Knopf art="neben" onclick={() => (baumAnlegen = true)}>Neuer Stammbaum</Knopf>{/if}
  {#if historik && z.darfVerwalten}
    {#if historikName === null}
      <Knopf art="neben" onclick={() => (historikName = "")}>Neuer Historikbaum</Knopf>
    {:else}
      <form class="historikneu" onsubmit={(e) => (e.preventDefault(), legeHistorikAn())}>
        <!-- svelte-ignore a11y_autofocus -->
        <input bind:value={historikName} aria-label="Name des neuen Historikbaums" placeholder="etwa Die Länder von Verltria" autofocus />
        <Knopf art="haupt" type="submit" disabled={!historikName.trim() || legtAn}>Anlegen</Knopf>
        <Knopf art="still" onclick={() => (historikName = null)}>Abbrechen</Knopf>
      </form>
    {/if}
  {/if}
</div>

{#if baumAnlegen}
  <StammbaumAnlegen
    {bereich}
    onabbrechen={() => (baumAnlegen = false)}
    onfertig={(k) => {
      baumAnlegen = false;
      void ladeUebersicht(bereich).catch(() => {});
      z.flaeche.zeige(stammbaumseite(bereich, k));
    }}
  />
{/if}

{#if auswaehlen}
  <div class="umhaengen" role="region" aria-label={z.darfVerwalten ? "Umhängen" : "Auswahl"}>
    <span>{anzahlGewaehlt === 1 ? "1 Artikel" : `${anzahlGewaehlt} Artikel`} gewählt.</span>
    <Knopf art="still" disabled={hier.length === 0} onclick={() => kreuzeAlle(hier, !alleHier)}>{alleHier ? "Keinen auf dieser Seite" : "Alle auf dieser Seite"}</Knopf>
    <span class="leise klein">Umschalt und Klick wählt alles bis dorthin.</span>
    <Sammelordner {bereich} artikel={Object.keys(gewaehlt)} onfertig={() => (gewaehlt = {})} />
    {#if z.darfPenPaper}<Knopf disabled={anzahlGewaehlt === 0} onclick={() => zuCharakter.frage(bereich, Object.values(gewaehlt).map((a) => ({ kennung: a.kennung, titel: a.titel })), undefined, () => (gewaehlt = {}))}>Zu Charakter hinzufügen</Knopf>{/if}
    {#if z.darfRegeln}<Knopf disabled={anzahlGewaehlt === 0} onclick={() => zuKampagne.frage(bereich, Object.values(gewaehlt).map((a) => ({ kennung: a.kennung, titel: a.titel })), undefined, () => (gewaehlt = {}))}>Zu Kampagne hinzufügen</Knopf>{/if}
    {#if z.darfVerwalten}
    <label>
      <span>Nach</span>
      <select bind:value={zielKategorie} aria-label="Ziel-Kategorie">
        {#each kategorien as k (k.kennung)}<option value={k.kennung}>{k.name}</option>{/each}
      </select>
    </label>
    <label>
      <span>Unter-Kategorie</span>
      <input bind:value={zielUnter} list="umhaengen-unter" placeholder="keine" aria-label="Ziel-Unter-Kategorie" />
      <datalist id="umhaengen-unter">
        {#each zielInfo?.unter ?? [] as u (u.name)}<option value={u.name}></option>{/each}
      </datalist>
    </label>
    <Knopf art="haupt" disabled={anzahlGewaehlt === 0} onclick={() => haengeUm(Object.values(gewaehlt), zielKategorie || kategorie, zielUnter.trim() || null)}>Umhängen</Knopf>
      <span class="sichtwahl" role="group" aria-label="Freigabe setzen">
        <label>
          <span>Sichtbarkeit</span>
          <select bind:value={sichtWahl} aria-label="Sichtbarkeit der gewählten Artikel">
            <option value="alle">Für alle</option>
            <option value="spielleiter">Nur Spielleitung</option>
          </select>
        </label>
        <Freigabewahl bind:freigabe={sichtFreigabe} geheim={sichtWahl === "spielleiter"} />
        <Knopf disabled={anzahlGewaehlt === 0} onclick={() => setzeSicht(Object.values(gewaehlt))}>Freigabe setzen</Knopf>
      </span>
      <Knopf art="gefahr" disabled={anzahlGewaehlt === 0} onclick={() => (wegfrage = Object.values(gewaehlt))}><Zeichen name="papierkorb" /> In den Papierkorb</Knopf>
    {/if}
    {#if z.darfVerwalten && !unter && info && info.unter.some((u) => u.anzahl > 0)}
      <span class="leise klein">Oder die Artikel auf eine Unter-Kategorie oben ziehen.</span>
    {/if}
  </div>
{/if}

{#if wegfrage}
  <Rueckfrage {...rueckfrage(wegfrage)} knopf="In den Papierkorb" gefahr onja={wirfGewaehlteWeg} onnein={() => (wegfrage = null)} />
{/if}

{#if fehler}
  <Hinweis art="fehler">{fehler}</Hinweis>
{:else if liste && liste.kacheln.length === 0 && historik}
  <div class="historikleer">
    <img src={chronikbild} alt="" />
    <p class="leise">Noch kein Historikbaum. Ein Historikbaum zeigt Länder, Herrscher, Bauwerke oder was du willst als Balken auf einem Zeitstrahl.</p>
  </div>
{:else if liste && liste.kacheln.length === 0}
  <Leerbild bild="treffer"><p class="leise">In dieser Auswahl steht kein Artikel.</p></Leerbild>
{:else if liste}
  {#if dicht}
  <ul class="dicht" aria-label="Artikel">
    {#each liste.kacheln as k (k.artikel.kennung)}
      {@const s = artikelseite(bereich, k.artikel.kennung)}
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
      <li class:gewaehlt={!!gewaehlt[k.artikel.kennung]} draggable={auswaehlen && z.darfVerwalten} ondragstart={(e) => ziehe(e, k.artikel)}>
        {#if auswaehlen}
          <input type="checkbox" checked={!!gewaehlt[k.artikel.kennung]} aria-label={`${k.artikel.titel} auswählen`} onclick={(e) => kreuze(k.artikel, e)} />
        {/if}
        <a
          class="name"
          class:blass={k.artikel.tot || !!k.artikel.zeithinweis}
          href="#{s}"
          onclick={(e) => (e.preventDefault(), auswaehlen ? kreuze(k.artikel, e) : gehe(s, e))}
          onauxclick={(e) => e.button === 1 && (e.preventDefault(), gehe(s, e))}>{k.artikel.titel}</a
        ><Geheimtruhe artikel={k.artikel} />
        <span class="leise klein">
          {[unter ? null : k.artikel.unter, k.gehoert_zu ? `gehört zu ${k.gehoert_zu.titel}` : null, k.artikel.tot ? "verstorben" : null, k.artikel.zeichen?.text, k.artikel.zeithinweis].filter(Boolean).join(" · ")}
        </span>
        {#if k.artikel.nur_spielleitung && !k.artikel.verschlossen && !k.artikel.freigabe}<span class="leise klein" title="Nur Spielleitung"><Zeichen name="schloss" /></span>{/if}
        {#if k.artikel.untereintraege > 0}
          <button type="button" class="mehr" aria-expanded={!!offen[k.artikel.kennung]} onclick={() => (offen[k.artikel.kennung] = !offen[k.artikel.kennung])}>
            {offen[k.artikel.kennung] ? "Untereinträge zuklappen" : `${zahl(k.artikel.untereintraege)} ${k.artikel.untereintraege === 1 ? "Untereintrag" : "Untereinträge"}`}
          </button>
        {/if}
      </li>
      {#if offen[k.artikel.kennung]}
        <li class="band"><Unterband {bereich} kennung={k.artikel.kennung} titel={k.artikel.titel} gesperrt={auswaehlen} /></li>
      {/if}
    {/each}
  </ul>
  {:else}
  <div class="raster">
    {#each liste.kacheln as k (k.artikel.kennung)}
      {@const n = k.artikel.untereintraege}
      <div class="platz" class:gewaehlt={!!gewaehlt[k.artikel.kennung]} draggable={auswaehlen && z.darfVerwalten} ondragstart={(e) => ziehe(e, k.artikel)} role="group" aria-label={k.artikel.titel}>
        {#if auswaehlen}
          <label class="haken"><input type="checkbox" checked={!!gewaehlt[k.artikel.kennung]} onclick={(e) => kreuze(k.artikel, e)} /> <span class="unsichtbar">{k.artikel.titel} auswählen</span></label>
        {/if}
        <Kachel
          {bereich}
          artikel={k.artikel}
          kategorie={name}
          zusatz={k.gehoert_zu ? `gehört zu ${k.gehoert_zu.titel}` : ""}
          gesperrt={auswaehlen}
          onwahl={(e) => kreuze(k.artikel, e)}
        />
        {#if n > 0}
          <!-- 0.4.1: Klein unten rechts im Bild statt als Knopf unter der Kachel,
               damit alle Kacheln einer Reihe gleich hoch sind. -->
          <div class="bildecke">
            <button
              type="button"
              class="aufklapper"
              aria-expanded={!!offen[k.artikel.kennung]}
              title={offen[k.artikel.kennung] ? "Untereinträge zuklappen" : `${zahl(n)} ${n === 1 ? "Untereintrag" : "Untereinträge"} zeigen`}
              onclick={() => (offen[k.artikel.kennung] = !offen[k.artikel.kennung])}
            >
              <span class="unsichtbar">{offen[k.artikel.kennung] ? "Untereinträge zuklappen" : `${zahl(n)} ${n === 1 ? "Untereintrag" : "Untereinträge"}`}</span>
              <span aria-hidden="true">{offen[k.artikel.kennung] ? "×" : `+${zahl(n)}`}</span>
            </button>
          </div>
        {/if}
      </div>
      {#if offen[k.artikel.kennung]}
        <div class="voll"><Unterband {bereich} kennung={k.artikel.kennung} titel={k.artikel.titel} gesperrt={auswaehlen} /></div>
      {/if}
    {/each}
  </div>
  {/if}

  {#if liste.seiten > 1}
    <nav class="blaettern" aria-label="Seiten">
      <Knopf art="still" disabled={liste.seite <= 1} onclick={() => blaettere(liste!.seite - 1)}>Zurück</Knopf>
      <span>Seite {liste.seite} von {liste.seiten}</span>
      <Knopf art="still" disabled={liste.seite >= liste.seiten} onclick={() => blaettere(liste!.seite + 1)}>Weiter</Knopf>
    </nav>
  {/if}
{:else}
  <p class="leise">Lade …</p>
{/if}

<style>
  .kopf {
    display: flex;
    align-items: center;
    gap: var(--abstand-4);
  }
  .kopf h2 {
    margin: 0;
    font-family: var(--schrift-titel);
    font-size: var(--text-haupttitel);
    font-weight: 600;
  }
  .kopf p {
    margin: 0;
  }
  .oben a {
    color: var(--akzent-text);
  }
  .symbol {
    flex: none;
    width: 3rem;
    height: 3rem;
    background: var(--akzent);
    mask: var(--bild) center / contain no-repeat;
  }
  .symbol.klein {
    width: 1.25rem;
    height: 1.25rem;
  }
  .verzeichnis {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(13rem, 1fr));
    gap: var(--abstand-2);
  }
  .verzeichnis a {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
    padding: var(--abstand-1) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: var(--text);
    text-decoration: none;
  }
  .verzeichnis a:hover {
    border-color: var(--akzent);
  }
  .verzeichnis .name {
    flex: 1;
    min-width: 0;
  }
  .zahl {
    font-size: var(--text-klein);
    color: var(--text-leise);
    font-variant-numeric: tabular-nums;
  }
  .ohne {
    align-self: center;
  }
  .werkzeuge {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
    align-items: end;
  }
  .dicht {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .dicht li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1) var(--abstand-3);
    padding: var(--abstand-1) var(--abstand-2);
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .dicht li.gewaehlt {
    background: var(--flaeche-2);
  }
  .dicht li.band {
    display: block;
  }
  .dicht .name {
    color: var(--text);
    font-weight: 600;
    text-decoration: none;
  }
  .dicht .name:hover {
    text-decoration: underline;
  }
  .dicht .name.blass {
    color: var(--text-leise);
  }
  .dicht input {
    width: 1.2rem;
    height: 1.2rem;
    accent-color: var(--akzent);
  }
  .dicht .mehr {
    margin-left: auto;
    border: 0;
    background: none;
    color: var(--text-leise);
    font: inherit;
    font-size: var(--text-klein);
    text-decoration: underline;
    cursor: pointer;
  }
  .raster {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(10.5rem, 1fr));
    grid-auto-flow: dense;
    gap: var(--abstand-4);
  }
  .platz {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    min-width: 0;
  }
  .platz.gewaehlt {
    outline: 3px solid var(--akzent);
    outline-offset: 2px;
    border-radius: var(--ecke-2);
  }
  .haken {
    position: absolute;
    z-index: 2;
    top: var(--abstand-2);
    left: var(--abstand-2);
    display: inline-flex;
    padding: var(--abstand-1);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
    cursor: pointer;
  }
  .haken input {
    width: 1.2rem;
    height: 1.2rem;
    accent-color: var(--akzent);
  }
  .unsichtbar {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
  .umhaengen {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
    align-items: end;
    margin-bottom: var(--abstand-4);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--akzent);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
  }
  .sichtwahl {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: end;
  }
  .umhaengen label {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .umhaengen select,
  .umhaengen input {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  /* Liegt genau über dem quadratischen Bild der Kachel. */
  .bildecke {
    position: absolute;
    top: 0;
    left: 0;
    width: 100%;
    aspect-ratio: 1;
    pointer-events: none;
  }
  .aufklapper {
    position: absolute;
    right: var(--abstand-2);
    bottom: var(--abstand-2);
    min-width: 2rem;
    min-height: 1.6rem;
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--akzent);
    border-radius: var(--ecke-1);
    background: color-mix(in oklab, var(--flaeche-0) 82%, transparent);
    color: var(--akzent-text);
    font: inherit;
    font-size: var(--text-klein);
    font-weight: 600;
    cursor: pointer;
    pointer-events: auto;
  }
  .aufklapper[aria-expanded="true"] {
    background: var(--flaeche-2);
  }
  .voll {
    grid-column: 1 / -1;
  }
  .blaettern {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--abstand-4);
  }
  .historikneu {
    display: inline-flex;
    gap: var(--abstand-2);
    align-items: center;
  }
  .historikneu input {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .historikleer {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    align-items: center;
    padding: var(--abstand-4);
    text-align: center;
  }
  .historikleer img {
    width: min(36rem, 100%);
    border-radius: var(--ecke-2);
    box-shadow: var(--schatten-2);
  }
  .kalenderleiste {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
    margin-bottom: var(--abstand-3);
  }
</style>
