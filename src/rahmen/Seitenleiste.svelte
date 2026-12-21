<script lang="ts">
  // Die Seitenleiste führt zu den Seiten der App. Ein Klick zeigt die Seite
  // im aktuellen Tab; mit Strg oder der mittleren Maustaste entsteht ein
  // neuer Tab. Ist ein Arbeitsbereich vorn, stehen seine Kategorien hier.
  // Ein Klick auf den Namen öffnet die Übersicht, der Pfeil klappt die
  // Unter-Kategorien auf. Was aufgeklappt ist, merkt sich der Bereich.
  import { bereichsseite, EINSTELLUNGEN, FEEDBACK, GESICHERTES, historikziel, PAPIERKORB, START } from "../lib/seiten";
  import { suchseite, suchvorlage, aendereWiki, aufbauseite, leseeckenseite, praesentationenseite, statistikseite, listenseite, verlinkungsseite, bereichDerSeite, kategorieseite, ladeUebersicht, symbol, uebersichten, wikieinstellungen, wikieinstellungenVon } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";
  import NeuerEintrag from "../ansichten/NeuerEintrag.svelte";
  import Suchfeld from "../ansichten/Suchfeld.svelte";
  import { ladeLeseecke, leseecken } from "../lib/leseecke.svelte";
  import { ladePraesentationen } from "../lib/kern";

  const z = holeZustand();
  const ARTEN = { welt: "Welt", kampagne: "Kampagne", schreibprojekt: "Schreibprojekt" } as const;

  const offene = $derived(z.bereiche.flatMap((b) => {
    const seite = bereichsseite(b);
    return seite ? [{ seite, titel: b.name, zusatz: b.art ? ARTEN[b.art] : "" }] : [];
  }));

  /** Der Arbeitsbereich der vorderen Seite. */
  const bereich = $derived.by(() => {
    const id = bereichDerSeite(z.flaeche.aktiveSeite);
    return id ? (z.bereiche.find((b) => b.id === id) ?? null) : null;
  });
  const einst = $derived(wikieinstellungenVon(bereich));
  const uebersicht = $derived(bereich?.id ? uebersichten[bereich.id] : undefined);
  const kategorien = $derived(uebersicht?.kategorien.filter((k) => !k.ausgeblendet && k.anzahl > 0) ?? []);
  /**
   * Was aufgeklappt ist, merkt sich die Spielleitung in den Wiki-Einstellungen.
   * Spieler dürfen die nicht schreiben (0.4.1): Bei ihnen merkt es sich dieses
   * Gerät. Die Überschriften „Wiki“ und „Arbeitsbereiche“ merkt sich immer das Gerät.
   */
  const MERKER = "kaiserreich.seitenleiste";
  function liesMerker(): Record<string, boolean> {
    try {
      return JSON.parse(localStorage.getItem(MERKER) ?? "{}");
    } catch {
      return {};
    }
  }
  let geraet = $state<Record<string, boolean>>(liesMerker());
  function merke(schluessel: string, offen: boolean) {
    geraet[schluessel] = offen;
    try {
      localStorage.setItem(MERKER, JSON.stringify(geraet));
    } catch {
      // Ohne Speicher gilt es bis zum Neustart.
    }
  }
  const allgemeinOffen = $derived(!bereich || (z.darfVerwalten ? einst.allgemein_offen : (geraet[`${bereich.id}:allgemein`] ?? true)));
  const wikiOffen = $derived(!bereich?.id || (geraet[`${bereich.id}:wiki`] ?? true));
  const bereicheOffen = $derived(geraet["arbeitsbereiche"] ?? true);
  /** Ist eine Kategorie aufgeklappt? */
  function istOffen(kennung: string): boolean {
    if (z.darfVerwalten) return einst.offen.includes(kennung);
    return geraet[`${bereich?.id}:k:${kennung}`] ?? false;
  }

  $effect(() => {
    const id = bereich?.id;
    if (id && !uebersichten[id]) ladeUebersicht(id).catch(() => {});
    if (id && !leseecken[id]) ladeLeseecke(id).catch(() => {});
  });

  // Spieler sehen „Präsentationen“ nur, wenn ihnen eine freigegeben ist
  // (Schritt 11). Die Spielleitung sieht den Eintrag immer: Dort legt sie an.
  let praesentationszahl = $state<Record<string, number>>({});
  $effect(() => {
    const id = bereich?.id;
    if (!id || z.darfVerwalten) return;
    void z.schutz;
    ladePraesentationen(id)
      .then((u) => (praesentationszahl[id] = u.ordner.reduce((n, o) => n + o.praesentationen.length, 0) + u.ohne_ordner.length))
      .catch(() => (praesentationszahl[id] = 0));
  });

  /** Vereinfacht einen Namen für den Vergleich: klein, ohne Umlaute. */
  const grundform = (n: string) => n.trim().toLowerCase().replace(/ä/g, "a").replace(/ö/g, "o").replace(/ü/g, "u");
  /** Stammbäume und Historikbäume stehen da, auch solange sie leer sind: Dort legt man sie an. */
  const immerDa = (n: string) => ["stammbaume", "historikbaume"].includes(grundform(n));

  function gehe(seite: string, ereignis: MouseEvent) {
    if (ereignis.ctrlKey || ereignis.button === 1) z.flaeche.oeffne(seite);
    else z.flaeche.zeige(seite);
  }

  /** Öffnet eine gemerkte Suche (C-03) mit allen ihren Filtern. */
  function oeffneSuche(s: import("../lib/kern").GemerkteSuche, ereignis: MouseEvent) {
    if (!bereich?.id) return;
    suchvorlage.bereich = bereich.id;
    suchvorlage.suche = s;
    gehe(suchseite(bereich.id), ereignis);
  }

  function vergissSuche(name: string) {
    if (bereich) aendereWiki(bereich, { suchen: (einst.suchen ?? []).filter((s) => s.name !== name) });
  }

  function schalteAllgemein() {
    if (!bereich) return;
    if (z.darfVerwalten) aendereWiki(bereich, { allgemein_offen: !einst.allgemein_offen });
    else merke(`${bereich.id}:allgemein`, !allgemeinOffen);
  }

  function schalteKategorie(kennung: string) {
    if (!bereich) return;
    if (!z.darfVerwalten) return merke(`${bereich.id}:k:${kennung}`, !istOffen(kennung));
    const offen = einst.offen.includes(kennung) ? einst.offen.filter((k) => k !== kennung) : [...einst.offen, kennung];
    aendereWiki(bereich, { offen });
  }
</script>

{#snippet eintrag(seite: string, titel: string, zusatz: string, bild?: string)}
  <li>
    <button
      type="button"
      aria-current={z.flaeche.aktiveSeite === seite ? "page" : undefined}
      data-seite={seite}
      onclick={(e) => gehe(seite, e)}
      onauxclick={(e) => e.button === 1 && gehe(seite, e)}
    >
      {#if bild}<span class="symbol" style:--bild={`url("${bild}")`} aria-hidden="true"></span>{/if}
      <span class="name">{titel}</span>
      {#if zusatz}<span class="zusatz">{zusatz}</span>{/if}
    </button>
  </li>
{/snippet}

<nav aria-label="Seitenleiste">
  {#if bereich?.id}
    <div class="suche" role="search">
      <Suchfeld bereich={bereich.id} />
    </div>
    {#if einst.suchen?.length}
      <ul class="gemerkt" aria-label="Gemerkte Suchen">
        {#each einst.suchen as s (s.name)}
          <li>
            <button type="button" onclick={(e) => oeffneSuche(s, e)}>
              <span class="name">{s.name}</span>
            </button>
            {#if z.darfVerwalten}
              <button type="button" class="weg" title="Gemerkte Suche „{s.name}“ vergessen" aria-label="Gemerkte Suche „{s.name}“ vergessen" onclick={() => vergissSuche(s.name)}>×</button>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
  {/if}
  {#if bereich?.id}
    {@const anzahl = leseecken[bereich.id]?.favoriten?.length ?? 0}
    <ul class="lesecke" aria-label="Lese-Ecke">
      {@render eintrag(leseeckenseite(bereich.id), "Lese-Ecke", anzahl ? `${anzahl} gemerkt` : "")}
      {#if z.darfVerwalten || (praesentationszahl[bereich.id] ?? 0) > 0}
        {@render eintrag(praesentationenseite(bereich.id), "Präsentationen", "")}
      {/if}
    </ul>
  {/if}
  {#if bereich}
    <h2 class="klappbar">
      <button type="button" class="pfeil-links" aria-expanded={allgemeinOffen} onclick={schalteAllgemein}>
        <span class="name">Allgemein</span><span aria-hidden="true">{allgemeinOffen ? "▾" : "▸"}</span>
      </button>
    </h2>
  {:else}
    <h2>Allgemein</h2>
  {/if}
  {#if allgemeinOffen}
    <ul>
      <li><button type="button" onclick={() => z.zumMenue()}><span class="name">Hauptmenü</span></button></li>
      {@render eintrag(START, "Übersicht", "")}
      {@render eintrag(EINSTELLUNGEN, "Einstellungen", "")}
      {#if z.darfVerwalten}
        {@render eintrag(GESICHERTES, "Gesichertes", "")}
        {@render eintrag(PAPIERKORB, "Papierkorb", "")}
      {/if}
      {#if z.rolle === "admin"}
        {@render eintrag(FEEDBACK, "Feedback", z.feedbackNeu > 0 ? `${z.feedbackNeu} neu` : "")}
      {/if}
    </ul>
  {/if}

  {#if bereich?.id}
    {@const id = bereich.id}
    <h2 class="bereichsname klappbar">
      <button type="button" class="pfeil-links" aria-expanded={wikiOffen} onclick={() => merke(`${id}:wiki`, !wikiOffen)}>
        <span class="name"><span class="unsichtbar">Wiki von </span>{bereich.name}</span><span aria-hidden="true">{wikiOffen ? "▾" : "▸"}</span>
      </button>
    </h2>
    {#if wikiOffen}
    {#if uebersicht && z.darfVerwalten}
      <div class="neu"><NeuerEintrag bereich={id} kategorien={uebersicht.kategorien.filter((k) => !k.ausgeblendet)} /></div>
    {/if}
    <ul aria-label="Wiki">
      {@render eintrag(`bereich:${id}`, "Dashboard", "")}
      {#each kategorien as k (k.kennung)}
        {@const seite = kategorieseite(id, k.kennung)}
        {@const offen = istOffen(k.kennung)}
        {@const unter = k.unter.filter((u) => u.anzahl > 0 || immerDa(u.name))}
        <li>
          <div class="zeile">
            <button
              type="button"
              aria-current={z.flaeche.aktiveSeite === seite ? "page" : undefined}
              data-seite={seite}
              onclick={(e) => gehe(seite, e)}
              onauxclick={(e) => e.button === 1 && gehe(seite, e)}
            >
              <span class="symbol" style:--bild={`url("${symbol(k.name, null, k.symbol)}")`} aria-hidden="true"></span>
              <span class="name">{k.name}</span>
            </button>
            {#if unter.length > 0}
              <button type="button" class="pfeil" aria-expanded={offen} aria-label={`Unter-Kategorien von ${k.name}`} onclick={() => schalteKategorie(k.kennung)}>
                <span aria-hidden="true">▸</span>
              </button>
            {/if}
          </div>
          {#if offen && unter.length > 0}
            <ul class="unter">
              {#each unter as u (u.name)}
                {@render eintrag(kategorieseite(id, k.kennung, u.name), u.name, "", symbol(k.name, u.name, u.symbol))}
              {/each}
            </ul>
          {/if}
        </li>
      {/each}
      {#if z.darfVerwalten}
        {@render eintrag(aufbauseite(id), "Kategorien und Felder", "")}
        {@render eintrag(listenseite(id), "Listen", "")}
      {/if}
      {#if z.darfVerwalten && !kategorien.some((k) => k.unter.some((u) => grundform(u.name) === "historikbaume"))}
        <!-- Gibt es die Unter-Kategorie noch nicht, legt dieser Eintrag sie an (Schritt 10). -->
        {@render eintrag(historikziel(id), "Historikbäume", "")}
      {/if}
      {#if z.darfVerwalten}
        {@render eintrag(verlinkungsseite(id), "Verlinkung", "")}
      {/if}
      <!-- 0.4.1: unter „Verlinkung“, wie Linus es wollte. -->
      {@render eintrag(statistikseite(id), "Statistiken", "")}
      {@render eintrag(wikieinstellungen(id), "Wiki-Einstellungen", "")}
    </ul>
    {/if}
  {/if}

  <h2 class="klappbar">
    <button type="button" class="pfeil-links" aria-expanded={bereicheOffen} onclick={() => merke("arbeitsbereiche", !bereicheOffen)}>
      <span class="name">Arbeitsbereiche</span><span aria-hidden="true">{bereicheOffen ? "▾" : "▸"}</span>
    </button>
  </h2>
  {#if !bereicheOffen}
    <!-- zugeklappt -->
  {:else if offene.length === 0}
    <p class="leise klein">Noch keiner vorhanden.</p>
  {:else}
    <ul>
      {#each offene as o (o.seite)}
        {@render eintrag(o.seite, o.titel, o.zusatz)}
      {/each}
    </ul>
  {/if}

  {#if z.darfDebug}
    <!-- Nur für den Admin, ganz unten, damit es im Alltag nicht stört. -->
    <ul class="debug">
      <li>
        <button type="button" onclick={() => z.oeffneDebug()}>
          <span class="name">Debug</span>
          {#if z.neueFehler > 0}<span class="zusatz">{z.neueFehler === 1 ? "1 neuer Fehler" : `${z.neueFehler} neue Fehler`}</span>{/if}
        </button>
      </li>
    </ul>
  {/if}
</nav>

<style>
  .neu {
    margin: var(--abstand-1) 0 var(--abstand-2);
  }
  /* Die Suche steht für sich oben und bleibt beim Rollen stehen. */
  .gemerkt li {
    display: flex;
    align-items: center;
  }
  .gemerkt li > button:first-child {
    flex: 1;
  }
  .gemerkt .weg {
    flex: none;
    width: auto;
    padding: 0 var(--abstand-2);
    color: var(--text-leise);
  }
  .suche {
    position: sticky;
    top: calc(-1 * var(--abstand-3));
    z-index: 2;
    margin: calc(-1 * var(--abstand-3)) calc(-1 * var(--abstand-2)) var(--abstand-2);
    padding: var(--abstand-3) var(--abstand-3) var(--abstand-2);
    background: var(--flaeche-1);
    border-bottom: var(--rahmen) solid var(--rand);
    box-shadow: var(--schatten-1);
  }
  nav {
    flex: none;
    width: min(var(--seitenleiste), 40vw);
    padding: var(--abstand-3) var(--abstand-2);
    overflow-y: auto;
    background: color-mix(in oklab, var(--flaeche-1) 80%, transparent);
    border-right: var(--rahmen) solid var(--rand);
  }
  h2 {
    margin: var(--abstand-3) var(--abstand-2) var(--abstand-1);
    font-family: var(--schrift-text);
    font-size: var(--text-klein);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--text-leise);
  }
  h2:first-child {
    margin-top: 0;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  /* Das Debug-Menü steht abgesetzt ganz unten. */
  .debug {
    margin-top: var(--abstand-4);
    padding-top: var(--abstand-2);
    border-top: var(--rahmen) solid var(--rand);
  }
  p {
    margin: 0 var(--abstand-2);
  }
  button {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    width: 100%;
    min-height: var(--ziel);
    padding: var(--abstand-1) var(--abstand-3);
    border: 0;
    border-radius: var(--ecke-1);
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: background var(--tempo);
  }
  button:hover {
    background: var(--flaeche-2);
  }
  button[aria-current="page"] {
    background: var(--flaeche-3);
    box-shadow: inset 3px 0 0 var(--akzent);
  }
  .name {
    flex: 1;
    min-width: 0;
  }
  .symbol {
    flex: none;
    width: 1.15rem;
    height: 1.15rem;
    background: currentColor;
    mask: var(--bild) center / contain no-repeat;
    color: var(--akzent);
  }
  .zeile {
    display: flex;
    align-items: center;
  }
  .zeile > button:first-child {
    flex: 1;
    min-width: 0;
  }
  .pfeil {
    flex: none;
    width: var(--ziel);
    justify-content: center;
    padding: 0;
    color: var(--text-leise);
  }
  .pfeil span {
    display: inline-block;
    transition: transform var(--tempo);
  }
  .pfeil[aria-expanded="true"] span {
    transform: rotate(90deg);
  }
  .unter {
    margin-left: var(--abstand-4);
    border-left: var(--rahmen) solid var(--rand);
  }
  .unter button {
    min-height: 2.25rem;
    font-size: var(--text-klein);
  }
  h2.klappbar {
    margin: var(--abstand-3) 0 var(--abstand-1);
  }
  h2.klappbar button {
    min-height: 2rem;
    padding: var(--abstand-1) var(--abstand-2);
    font-size: inherit;
    letter-spacing: inherit;
    text-transform: inherit;
    color: inherit;
  }
  h2.bereichsname {
    font-family: var(--schrift-titel);
    font-size: var(--text-normal);
    letter-spacing: 0;
    text-transform: none;
    color: var(--text);
  }
  .zusatz {
    font-size: var(--text-klein);
    color: var(--text-leise);
    white-space: nowrap;
  }
</style>
