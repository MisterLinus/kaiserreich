<script lang="ts">
  // Die Seitenleiste führt zu den Seiten der App. Ein Klick zeigt die Seite
  // im aktuellen Tab; mit Strg oder der mittleren Maustaste entsteht ein
  // neuer Tab. Phase 4, Schritt A (Probe): feste Ordnung in Gruppen –
  // Suche, Wiki (Dashboard, Lese-Ecke mit Ordnern, Präsentationen,
  // Statistiken, Kategorien), Werkzeuge (nur Spielleitung), Arbeitsbereiche,
  // Allgemein und ganz unten Debug. Jede Gruppe lässt sich einklappen; das
  // merkt sich das Gerät. Die Breite zieht man am rechten Rand.
  import Geheimtruhe from "../ansichten/Geheimtruhe.svelte";
  import { bereichsseite, EINSTELLUNGEN, FEEDBACK, GESICHERTES, historikziel, PAPIERKORB, START } from "../lib/seiten";
  import { artikelseite, suchseite, suchvorlage, aendereWiki, aufbauseite, doppelseite, kalenderansicht, leseeckenseite, kiseite, praesentationenseite, raetselseite, SPIELE, SPIELKATEGORIEN, spieleseite, type Spielname, statistikseite, listenseite, verlinkungsseite, bereichDerSeite, kategorieseite, ladeUebersicht, symbol, uebersichten, wikieinstellungen, wikieinstellungenVon } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";
  import NeuerEintrag from "../ansichten/NeuerEintrag.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { istEnde, lausche } from "../ansichten/ki/texte";
  import Suchfeld from "../ansichten/Suchfeld.svelte";
  import Ordnerzeichen from "../ansichten/Ordnerzeichen.svelte";
  import { geteilteSeite, hatNeues } from "../lib/teilen";
  import { ladeLeseecke, legeAb, leseecken, lesefolge } from "../lib/leseecke.svelte";
  import { beginneZiehen, FAVORITEN, kinder, ueberZiel } from "../lib/leseordner";
  import { ladePraesentationen, type Leseordner } from "../lib/kern";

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

  // Die Zahl am Posteingang der KI (0.5.0). Ohne KI fragt niemand danach.
  $effect(() => {
    const id = bereich?.id;
    if (!id || !z.mitKi) return;
    z.ladeKioffen(id);
    return lausche((n) => {
      if (n.bereich === id && istEnde(n)) z.ladeKioffen(id);
    });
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

  // Das Kürzel „Neuer Eintrag“ klappt die Werkzeuge auf, damit das Formular da ist (0.5.7).
  $effect(() => {
    if (!z.neuWunsch) return;
    if (!bereich?.id || !z.darfVerwalten) z.neuWunsch = false;
    else if (!gruppeOffen("werkzeuge")) schalteGruppe("werkzeuge");
  });

  function gehe(seite: string, ereignis: MouseEvent) {
    // Kein eigener Tab: Der Befehl legt die Unter-Kategorie an und öffnet sie.
    if (seite.startsWith("historikbaeume:")) return void z.fuehreAus(`seite:${seite}`);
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

  /** Ist eine Gruppe offen? Ab Werk ja; das Gerät merkt sich, was zu ist. */
  const gruppeOffen = (name: string) => geraet[`gruppe:${name}`] ?? true;
  const schalteGruppe = (name: string) => merke(`gruppe:${name}`, !gruppeOffen(name));
  const leseeckeOffen = $derived(!!bereich?.id && (geraet[`${bereich.id}:leseecke`] ?? false));
  const leseordner = $derived(bereich?.id ? (leseecken[bereich.id]?.ordner ?? []) : []);
  /** Ist ein Ordner oder sind die Favoriten in der Lese-Ecke aufgeklappt (0.5.1)? */
  const ordnerOffen = (name: string) => geraet[`${bereich?.id}:o:${name}`] ?? false;
  const schalteOrdner = (name: string) => merke(`${bereich?.id}:o:${name}`, !ordnerOffen(name));
  /** Ab der dritten Ebene klappt nichts mehr auf: Dort führt der Klick auf die Seite des Ordners. */
  const EBENEN = 2;

  // Wie viele Favoriten hier stehen; der Rest ist einen Klick weiter.
  const FAVORITENZAHL = "kaiserreich.seitenleiste.favoriten";
  const FAVORITENZAHLEN = [5, 10, 25, 50];
  function liesFavoritenzahl(): number {
    try {
      const n = Number(localStorage.getItem(FAVORITENZAHL));
      return FAVORITENZAHLEN.includes(n) ? n : 10;
    } catch {
      return 10;
    }
  }
  let favoritenzahl = $state(liesFavoritenzahl());
  function setzeFavoritenzahl(n: number) {
    favoritenzahl = n;
    try {
      localStorage.setItem(FAVORITENZAHL, String(n));
    } catch {
      // Ohne Speicher gilt es bis zum Neustart.
    }
  }

  // ---------- Breite ----------
  const BREITE = "kaiserreich.seitenleiste.breite";
  const MIN = 12;
  const MAX = 28;
  function liesBreite(): number | null {
    try {
      const w = Number(localStorage.getItem(BREITE));
      return w >= MIN && w <= MAX ? w : null;
    } catch {
      return null;
    }
  }
  let breite = $state<number | null>(liesBreite());
  let leiste: HTMLElement | undefined = $state();
  function setzeBreite(rem: number) {
    breite = Math.round(Math.min(MAX, Math.max(MIN, rem)) * 4) / 4;
    try {
      localStorage.setItem(BREITE, String(breite));
    } catch {
      // Ohne Speicher gilt es bis zum Neustart.
    }
  }
  const remPx = () => parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
  function ziehe(e: PointerEvent) {
    if (!leiste) return;
    const griff = e.currentTarget as HTMLElement;
    griff.setPointerCapture?.(e.pointerId);
    const links = leiste.getBoundingClientRect().left;
    const bewege = (m: PointerEvent) => setzeBreite((m.clientX - links) / remPx());
    const ende = () => {
      griff.removeEventListener("pointermove", bewege);
      griff.removeEventListener("pointerup", ende);
    };
    griff.addEventListener("pointermove", bewege);
    griff.addEventListener("pointerup", ende);
  }
  function tasteGriff(e: KeyboardEvent) {
    const jetzt = breite ?? (leiste ? leiste.getBoundingClientRect().width / remPx() : 15);
    if (e.key === "ArrowLeft") setzeBreite(jetzt - 0.5);
    else if (e.key === "ArrowRight") setzeBreite(jetzt + 0.5);
    else if (e.key === "Home") setzeBreite(MIN);
    else if (e.key === "End") setzeBreite(MAX);
    else return;
    e.preventDefault();
  }
</script>

{#snippet eintrag(seite: string, titel: string, zusatz: string | number, zeichen?: import("svelte").ComponentProps<typeof Zeichen>["name"], bild?: string, unterseiten?: string)}
  <li>
    <button
      type="button"
      aria-current={z.flaeche.aktiveSeite === seite ? "page" : unterseiten && z.flaeche.aktiveSeite.startsWith(unterseiten) ? "true" : undefined}
      data-seite={seite}
      onclick={(e) => gehe(seite, e)}
      onauxclick={(e) => e.button === 1 && gehe(seite, e)}
    >
      {#if bild}<span class="symbol" style:--bild={`url("${bild}")`} aria-hidden="true"></span>
      {:else if zeichen}<span class="zeichen"><Zeichen name={zeichen} /></span>{/if}
      <span class="name">{titel}</span>
      {#if zusatz}<span class="zusatz" aria-hidden={typeof zusatz === "number" ? "true" : undefined}>{zusatz}</span>{/if}
    </button>
  </li>
{/snippet}

{#snippet leseartikel(id: string, liste: string[], wo: string)}
  {#each liste as k (k)}
    {@const a = leseecken[id]?.artikel[k]}
    {#if a}
      {@const seite = artikelseite(id, k)}
      <li draggable="true" ondragstart={(e) => beginneZiehen(e, { bereich: id, artikel: k, von: wo })} ondragover={ueberZiel} ondrop={(e) => legeAb(z, id, e, wo, k)}>
        <button type="button" title={a.titel} aria-current={z.flaeche.aktiveSeite === seite ? "page" : undefined} data-seite={seite} onclick={(e) => (wo !== FAVORITEN && (lesefolge.ordner = { bereich: id, name: wo }), gehe(seite, e))} onauxclick={(e) => e.button === 1 && gehe(seite, e)}>
          <span class="name">{a.titel}</span><Geheimtruhe artikel={a} />
        </button>
      </li>
    {/if}
  {/each}
{/snippet}

{#snippet leseteil(id: string, wo: string, titel: string, aussehen: Leseordner | null, anzahl: number, voll: boolean)}
  {@const seite = leseeckenseite(id, wo)}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="zeile" draggable={wo !== FAVORITEN} ondragstart={(e) => beginneZiehen(e, { bereich: id, ordner: wo })} ondragover={ueberZiel} ondrop={(e) => legeAb(z, id, e, wo)}>
    <button type="button" title={titel} aria-current={z.flaeche.aktiveSeite === seite ? "page" : undefined} data-seite={seite} onclick={(e) => gehe(seite, e)} onauxclick={(e) => e.button === 1 && gehe(seite, e)}>
      <span class="zeichen">{#if aussehen}<Ordnerzeichen ordner={aussehen} />{:else}<Zeichen name="stern" />{/if}</span>
      <span class="name">{titel}</span>
      {#if anzahl}<span class="zusatz" aria-hidden="true">{anzahl}</span>{/if}
    </button>
    {#if voll}
      <button type="button" class="pfeil" aria-expanded={ordnerOffen(wo)} aria-label={`Inhalt von ${titel}`} onclick={() => schalteOrdner(wo)}><span aria-hidden="true">▸</span></button>
    {:else}<span class="luecke"></span>{/if}
  </div>
{/snippet}

{#snippet ordnerzeile(id: string, o: Leseordner, tiefe: number)}
  {@const unter = kinder(leseordner, o.name)}
  {@const voll = tiefe < EBENEN && unter.length + o.artikel.length > 0}
  <li>
    {@render leseteil(id, o.name, o.name, o, o.artikel.length, voll)}
    {#if voll && ordnerOffen(o.name)}
      <ul class="unter tiefer" aria-label={`Im Ordner ${o.name}`}>
        {#each unter as u (u.name)}{@render ordnerzeile(id, u, tiefe + 1)}{/each}
        {@render leseartikel(id, o.artikel, o.name)}
      </ul>
    {/if}
  </li>
{/snippet}

{#snippet kopf(titel: string, offen: boolean, onclick: () => void, davor = "")}
  <h2 class="gruppe">
    <button type="button" aria-expanded={offen} {onclick}>
      <span class="name">{#if davor}<span class="unsichtbar">{davor}</span>{/if}{titel}</span><span class="winkel" aria-hidden="true">▸</span>
    </button>
  </h2>
{/snippet}

<div class="leistenrahmen" bind:this={leiste} style:--breite={breite ? `${breite}rem` : null}>
<nav class="leistengemalt" aria-label="Seitenleiste">
  {#if bereich?.id}
    <div class="suche" role="search">
      <Suchfeld bereich={bereich.id} />
    </div>
    {#if z.darfVerwalten && einst.suchen?.length}
      <ul class="gemerkt" aria-label="Gemerkte Suchen">
        {#each einst.suchen as s (s.name)}
          <li>
            <button type="button" onclick={(e) => oeffneSuche(s, e)}>
              <span class="zeichen"><Zeichen name="stern" /></span>
              <span class="name">{s.name}</span>
            </button>
            <button type="button" class="weg" title="Gemerkte Suche „{s.name}“ vergessen" aria-label="Gemerkte Suche „{s.name}“ vergessen" onclick={() => vergissSuche(s.name)}>×</button>
          </li>
        {/each}
      </ul>
    {/if}
  {/if}

  {#if bereich?.id}
    {@const id = bereich.id}
    {@render kopf(bereich.name, wikiOffen, () => merke(`${id}:wiki`, !wikiOffen), "Wiki von ")}
    {#if wikiOffen}
      {@const anzahl = leseecken[id]?.favoriten?.length ?? 0}
      <ul aria-label="Wiki">
        {@render eintrag(`bereich:${id}`, "Dashboard", "", "haus")}
        <li>
          <div class="zeile">
            <button
              type="button"
              aria-current={z.flaeche.aktiveSeite === leseeckenseite(id) ? "page" : undefined}
              data-seite={leseeckenseite(id)}
              onclick={(e) => gehe(leseeckenseite(id), e)}
              onauxclick={(e) => e.button === 1 && gehe(leseeckenseite(id), e)}
            >
              <span class="zeichen"><Zeichen name="buch" /></span>
              <span class="name">Lese-Ecke</span>
              {#if anzahl}<span class="zusatz">{anzahl} gemerkt</span>{/if}
            </button>
            <button type="button" class="pfeil" aria-expanded={leseeckeOffen} aria-label="Favoriten, Notizen und Ordner" onclick={() => merke(`${id}:leseecke`, !leseeckeOffen)}>
              <span aria-hidden="true">▸</span>
            </button>
          </div>
          {#if leseeckeOffen}
            <!-- Mit „:“ davor sind es feste Teile der Seite, keine Ordner. -->
            <ul class="unter" aria-label="In der Lese-Ecke">
              <li>
                {@render leseteil(id, FAVORITEN, "Favoriten", null, anzahl, anzahl > 0)}
                {#if anzahl > 0 && ordnerOffen(FAVORITEN)}
                  {@const favoriten = (leseecken[id]?.favoriten ?? []).filter((k) => leseecken[id]?.artikel[k])}
                  <ul class="unter tiefer" aria-label="Favoriten">
                    {@render leseartikel(id, favoriten.slice(0, favoritenzahl), FAVORITEN)}
                    {#if favoriten.length > favoritenzahl}
                      <li><button type="button" onclick={(e) => gehe(leseeckenseite(id, FAVORITEN), e)}><span class="name leise">Alle {favoriten.length} zeigen</span></button></li>
                    {/if}
                    {#if favoriten.length > FAVORITENZAHLEN[0]}
                      <li>
                        <label class="anzahl">Hier höchstens
                          <select value={favoritenzahl} aria-label="Anzahl der Favoriten in der Seitenleiste" onchange={(e) => setzeFavoritenzahl(Number(e.currentTarget.value))}>
                            {#each FAVORITENZAHLEN as n (n)}<option value={n}>{n}</option>{/each}
                          </select>
                        </label>
                      </li>
                    {/if}
                  </ul>
                {/if}
              </li>
              {@render eintrag(leseeckenseite(id, ":notizen"), "Notizen", leseecken[id]?.notiz?.length ?? 0, "stift")}
              {#each leseecken[id]?.geteilt ?? [] as g (g.name)}
                {@render eintrag(leseeckenseite(id, geteilteSeite(g.name)), g.name, hatNeues(id, g) ? "Neu" : g.artikel.length, "person")}
              {/each}
              {#each kinder(leseordner) as o (o.name)}{@render ordnerzeile(id, o, 0)}{/each}
            </ul>
          {/if}
        </li>
        {#if einst.raetsel !== false && uebersicht?.kategorien.some((k) => SPIELKATEGORIEN.includes(k.kennung))}
          {@const offen = gruppeOffen("spiele")}
          <li>
            <div class="zeile">
              <button
                type="button"
                aria-current={z.flaeche.aktiveSeite === spieleseite(id) ? "page" : undefined}
                data-seite={spieleseite(id)}
                onclick={(e) => gehe(spieleseite(id), e)}
                onauxclick={(e) => e.button === 1 && gehe(spieleseite(id), e)}
              >
                <span class="zeichen"><Zeichen name="wuerfel" /></span>
                <span class="name">Spiele</span>
              </button>
              <button type="button" class="pfeil" aria-expanded={offen} aria-label="Alle Spiele zeigen" onclick={() => schalteGruppe("spiele")}>
                <span aria-hidden="true">▸</span>
              </button>
            </div>
            {#if offen}
              <ul class="unter" aria-label="Spiele">
                {@render eintrag(raetselseite(id), "Kaiserle", "", "wuerfel")}
                {#each Object.entries(SPIELE) as [spiel, name] (spiel)}{@render eintrag(spieleseite(id, spiel as Spielname), name, "", "wuerfel")}{/each}
              </ul>
            {/if}
          </li>
        {/if}
        {#if z.darfVerwalten || (praesentationszahl[id] ?? 0) > 0}
          {@render eintrag(praesentationenseite(id), "Präsentationen", "", "tafel")}
        {/if}
        {@render eintrag(statistikseite(id), "Statistiken", "", "balken")}
        {#if z.mitKi}
          {@const offen = gruppeOffen("ki")}
          {@const punkte = z.kioffen[id] ?? 0}
          <li>
            <div class="zeile">
              <button type="button" aria-expanded={offen} onclick={() => schalteGruppe("ki")}>
                <span class="zeichen"><Zeichen name="ki" /></span>
                <span class="name">KI</span>
                <span class="pfeil" class:auf={offen} aria-hidden="true"><span>▸</span></span>
              </button>
            </div>
            {#if offen}
              <ul class="unter" aria-label="KI">
                {@render eintrag(kiseite(id), "Übersicht", "", undefined, undefined, kiseite(id, "profil-"))}
                {@render eintrag(kiseite(id, "auftraege"), "Aufträge", "")}
                {@render eintrag(kiseite(id, "posteingang"), "Posteingang", punkte ? `${punkte} offen` : "")}
                {@render eintrag(kiseite(id, "entscheidungen"), "Entscheidungen", "")}
                {@render eintrag(kiseite(id, "verlauf"), "Verlauf", "")}
                {@render eintrag(kiseite(id, "bildangaben"), "Bildangaben", "")}
              </ul>
            {/if}
          </li>
        {/if}
        {#if !z.darfVerwalten}{@render eintrag(wikieinstellungen(id), "Wiki-Einstellungen", "", "zahnrad")}{/if}
      </ul>

      <h3 class="untertitel"><span>Kategorien</span></h3>
      <ul aria-label="Kategorien">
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
                <span class="zusatz zahl" aria-hidden="true">{k.anzahl}</span>
              </button>
              {#if unter.length > 0}
                <button type="button" class="pfeil" aria-expanded={offen} aria-label={`Unter-Kategorien von ${k.name}`} onclick={() => schalteKategorie(k.kennung)}>
                  <span aria-hidden="true">▸</span>
                </button>
              {:else}
                <span class="luecke"></span>
              {/if}
            </div>
            {#if offen && unter.length > 0}
              <ul class="unter">
                {#each unter as u (u.name)}
                  {@render eintrag(kategorieseite(id, k.kennung, u.name), u.name, u.anzahl, undefined, symbol(k.name, u.name, u.symbol))}
                {/each}
              </ul>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}

    {#if z.darfVerwalten}
      {@render kopf("Werkzeuge", gruppeOffen("werkzeuge"), () => schalteGruppe("werkzeuge"))}
      {#if gruppeOffen("werkzeuge")}
        {#if uebersicht}
          <div class="neu"><NeuerEintrag bereich={id} kategorien={uebersicht.kategorien.filter((k) => !k.ausgeblendet)} /></div>
        {/if}
        <ul aria-label="Werkzeuge">
          {@render eintrag(aufbauseite(id), "Kategorien und Felder", "", "raster")}
          {@render eintrag(listenseite(id), "Listen", "", "liste")}
          {@render eintrag(verlinkungsseite(id), "Verlinkung", "", "verweis")}
          {@render eintrag(doppelseite(id), "Doppeltes aufräumen", "", "fenster")}
          {#if einst.standardkalender}
            {@render eintrag(kalenderansicht(id, einst.standardkalender), "Kalender", "", "kalender")}
          {/if}
          {#if !kategorien.some((k) => k.unter.some((u) => grundform(u.name) === "historikbaume"))}
            <!-- Gibt es die Unter-Kategorie noch nicht, legt dieser Eintrag sie an (Schritt 10). -->
            {@render eintrag(historikziel(id), "Historikbäume", "", "baum")}
          {/if}
          {@render eintrag(wikieinstellungen(id), "Wiki-Einstellungen", "", "zahnrad")}
        </ul>
      {/if}
    {/if}
  {/if}

  {@render kopf("Arbeitsbereiche", bereicheOffen, () => merke("arbeitsbereiche", !bereicheOffen))}
  {#if !bereicheOffen}
    <!-- zugeklappt -->
  {:else if offene.length === 0}
    <p class="leise klein">Noch keiner vorhanden.</p>
  {:else}
    <ul aria-label="Arbeitsbereiche">
      {#each offene as o (o.seite)}
        {@render eintrag(o.seite, o.titel, o.zusatz, "karte")}
      {/each}
    </ul>
  {/if}

  {@render kopf("Allgemein", allgemeinOffen, schalteAllgemein)}
  {#if allgemeinOffen}
    <ul aria-label="Allgemein">
      <li><button type="button" onclick={() => z.zumMenue()}><span class="zeichen"><Zeichen name="tor" /></span><span class="name">Hauptmenü</span></button></li>
      {@render eintrag(START, "Übersicht", "", "raster")}
      {@render eintrag(EINSTELLUNGEN, "Einstellungen", "", "zahnrad")}
      {#if z.darfVerwalten}
        {@render eintrag(GESICHERTES, "Gesichertes", "", "truhe")}
        {@render eintrag(PAPIERKORB, "Papierkorb", "", "papierkorb")}
      {/if}
      {#if z.rolle === "admin"}
        {@render eintrag(FEEDBACK, "Postfach", z.postNeu > 0 ? `${z.postNeu} neu` : "", "sprechblase")}
      {/if}
    </ul>
  {/if}

  {#if z.darfDebug}
    <!-- Nur für den Admin, ganz unten, damit es im Alltag nicht stört. -->
    <ul class="debug">
      <li>
        <button type="button" onclick={() => z.oeffneDebug()}>
          <span class="zeichen"><Zeichen name="kaefer" /></span>
          <span class="name">Debug</span>
          {#if z.neueFehler > 0}<span class="zusatz">{z.neueFehler === 1 ? "1 neuer Fehler" : `${z.neueFehler} neue Fehler`}</span>{/if}
        </button>
      </li>
    </ul>
  {/if}

</nav>
<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div
  class="griff"
  role="separator"
  aria-orientation="vertical"
  aria-label="Breite der Seitenleiste"
  aria-valuemin={MIN}
  aria-valuemax={MAX}
  aria-valuenow={breite ?? 15}
  tabindex="0"
  title="Ziehen ändert die Breite"
  onpointerdown={ziehe}
  onkeydown={tasteGriff}
  ondblclick={() => {
    breite = null;
    try {
      localStorage.removeItem(BREITE);
    } catch {
      // egal
    }
  }}
></div>
</div>

<style>
  /* Phase 4, Schritt A (Probe): ein erster Fantasy-Look in den Farben des
     Folianten. Hell auf Pergament, dunkel wie altes Holz; Goldlinien
     trennen die Gruppen, jedes Ziel hat sein Zeichen. */
  .leistenrahmen {
    position: relative;
    flex: none;
    display: flex;
    width: min(var(--breite, var(--seitenleiste)), 45vw);
  }
  nav {
    flex: 1;
    min-width: 0;
    padding: var(--abstand-3) var(--abstand-2) var(--abstand-4);
    overflow-y: auto;
    background: var(--leistengrund);
    border-right: 3px double color-mix(in oklab, var(--akzent) 70%, var(--rand));
    font-family: var(--schrift-foliant);
  }
  .neu {
    margin: var(--abstand-1) var(--abstand-1) var(--abstand-2);
  }
  /* Die Suche steht für sich oben und bleibt beim Rollen stehen. */
  .suche {
    position: sticky;
    top: calc(-1 * var(--abstand-3));
    z-index: 2;
    margin: calc(-1 * var(--abstand-3)) calc(-1 * var(--abstand-2)) var(--abstand-2);
    padding: var(--abstand-3) var(--abstand-3) var(--abstand-2);
    background: var(--suchgrund, color-mix(in oklab, var(--akzent) 7%, var(--flaeche-0)));
    border-bottom: var(--rahmen) solid color-mix(in oklab, var(--akzent) 45%, var(--rand));
    box-shadow: var(--schatten-1);
  }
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
  /* Gruppenköpfe: Kapitälchen in Gold, darunter eine feine Goldlinie mit
     einer Raute in der Mitte. */
  h2.gruppe {
    position: relative;
    margin: var(--abstand-4) 0 var(--abstand-1);
    padding-bottom: 0.35rem;
    font: inherit;
  }
  h2.gruppe:first-of-type {
    margin-top: var(--abstand-1);
  }
  h2.gruppe::before {
    content: "";
    position: absolute;
    left: var(--abstand-2);
    right: var(--abstand-2);
    bottom: 3px;
    height: 1px;
    background: linear-gradient(90deg, transparent, var(--akzent) 20% calc(50% - 9px), transparent calc(50% - 9px) calc(50% + 9px), var(--akzent) calc(50% + 9px) 80%, transparent);
    opacity: 0.75;
  }
  h2.gruppe::after {
    content: "";
    position: absolute;
    left: calc(50% - 3px);
    bottom: 0;
    width: 6px;
    height: 6px;
    background: var(--akzent);
    transform: rotate(45deg);
  }
  h2.gruppe button {
    min-height: 2rem;
    padding: var(--abstand-1) var(--abstand-2);
    font-variant: small-caps;
    font-weight: 700;
    font-size: 1.02rem;
    letter-spacing: 0.08em;
    color: var(--akzent-text);
  }
  h2.gruppe button:hover {
    background: transparent;
    color: var(--akzent-stark);
  }
  .winkel {
    display: inline-block;
    font-size: 0.8em;
    transition: transform var(--tempo);
  }
  h2.gruppe button[aria-expanded="true"] .winkel {
    transform: rotate(90deg);
  }
  .untertitel {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    margin: var(--abstand-3) var(--abstand-2) var(--abstand-1);
    font: inherit;
    font-size: var(--text-klein);
    font-style: italic;
    color: var(--text-leise);
  }
  .untertitel::before,
  .untertitel::after {
    content: "";
    flex: 1;
    height: 1px;
    background: color-mix(in oklab, var(--akzent) 40%, transparent);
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
    border-top: var(--rahmen) dashed color-mix(in oklab, var(--akzent) 45%, var(--rand));
  }
  p {
    margin: 0 var(--abstand-2);
  }
  button {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    width: 100%;
    min-height: 2.35rem;
    padding: var(--abstand-1) var(--abstand-3);
    border: 0;
    border-radius: var(--ecke-1);
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: 1.02rem;
    text-align: left;
    cursor: pointer;
    transition: background var(--tempo), color var(--tempo);
  }
  button:hover {
    background: color-mix(in oklab, var(--akzent) 12%, transparent);
  }
  /* Der aktive Punkt: warme Fläche, Goldleiste links mit Raute. */
  button[aria-current] {
    background: linear-gradient(90deg, color-mix(in oklab, var(--akzent) 24%, transparent), color-mix(in oklab, var(--akzent) 6%, transparent));
    box-shadow: inset 3px 0 0 var(--akzent);
    font-weight: 600;
  }
  button[aria-current]::before {
    content: "";
    position: absolute;
    left: -3px;
    top: 50%;
    width: 7px;
    height: 7px;
    background: var(--akzent-stark);
    transform: translateY(-50%) rotate(45deg);
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .zeichen,
  .symbol {
    flex: none;
    display: inline-flex;
    width: 1.15rem;
    height: 1.15rem;
    align-items: center;
    justify-content: center;
    color: var(--akzent);
  }
  .symbol {
    background: currentColor;
    mask: var(--bild) center / contain no-repeat;
  }
  .zeile {
    display: flex;
    align-items: center;
  }
  .zeile > button:first-child {
    flex: 1;
    min-width: 0;
  }
  /* Schmaler Pfeil, wenig Rand: So passt „Organisationen“ auch neben einen Rollbalken. */
  .zeile > button:first-child {
    padding-right: var(--abstand-1);
  }
  .pfeil {
    flex: none;
    width: 1.5rem;
    justify-content: center;
    padding: 0;
    color: var(--text-leise);
  }
  /* Ohne Unter-Kategorien bleibt der Platz frei, damit die Zahlen fluchten. */
  .luecke {
    flex: none;
    width: 1.5rem;
  }
  .pfeil span {
    display: inline-block;
    transition: transform var(--tempo);
  }
  span.pfeil {
    display: flex;
    pointer-events: none;
  }
  .pfeil.auf span,
  .pfeil[aria-expanded="true"] span {
    transform: rotate(90deg);
  }
  .unter {
    margin: 0 0 var(--abstand-1) 1.4rem;
    border-left: 1px solid color-mix(in oklab, var(--akzent) 45%, transparent);
  }
  .unter button {
    min-height: 2rem;
    font-size: var(--text-klein);
  }
  /* In der Lese-Ecke rückt jede Ebene nur wenig ein, damit Titel lesbar bleiben. */
  .tiefer {
    margin-left: 0.9rem;
  }
  .anzahl {
    display: flex;
    gap: var(--abstand-2);
    align-items: center;
    padding: var(--abstand-1) var(--abstand-3);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .anzahl select {
    padding: 0.1rem var(--abstand-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .name.leise {
    color: var(--text-leise);
  }
  .zusatz {
    font-size: var(--text-klein);
    color: var(--text-leise);
    white-space: nowrap;
  }
  .zahl {
    font-variant-numeric: oldstyle-nums;
  }
  /* Der Griff am rechten Rand ändert die Breite; Doppelklick setzt sie zurück. */
  .griff {
    position: absolute;
    top: 0;
    right: 0;
    bottom: 0;
    width: 6px;
    cursor: col-resize;
    touch-action: none;
  }
  .griff:hover,
  .griff:focus-visible {
    background: color-mix(in oklab, var(--akzent) 45%, transparent);
    outline: none;
  }
</style>
