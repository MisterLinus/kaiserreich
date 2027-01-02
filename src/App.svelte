<script lang="ts">
  // Der Rahmen der App: Fensterleiste oben, Seitenleiste links, daneben die
  // Arbeitsfläche mit Tabs und, wenn geteilt, zwei Hälften.
  import { wacheUeberLieferungen } from "./lib/lieferungswache.svelte";
  import { tick } from "svelte";
  import { dialogfokus, sichtbar } from "./design/dialogfokus";
  import Hinweis from "./design/Hinweis.svelte";
  import Knopf from "./design/Knopf.svelte";
  import Anmeldung from "./rahmen/Anmeldung.svelte";
  import Torszene from "./rahmen/Torszene.svelte";
  import { tor } from "./lib/tor.svelte";
  import Einrichtung from "./rahmen/Einrichtung.svelte";
  import Bildschirmschoner from "./rahmen/Bildschirmschoner.svelte";
  import Fensterleiste from "./rahmen/Fensterleiste.svelte";
  import Spieleransicht from "./rahmen/Spieleransicht.svelte";
  import Escmenue from "./rahmen/Escmenue.svelte";
  import Hauptmenue from "./rahmen/Hauptmenue.svelte";
  import Menuemusik from "./rahmen/Menuemusik.svelte";
  import PenPaperLeiste from "./rahmen/PenPaperLeiste.svelte";
  import Seitenleiste from "./rahmen/Seitenleiste.svelte";
  import Schnellansicht from "./ansichten/Schnellansicht.svelte";
  import Tabgeist from "./rahmen/Tabgeist.svelte";
  import Tableiste from "./rahmen/Tableiste.svelte";
  import Teiler from "./rahmen/Teiler.svelte";
  import Seite from "./seiten/Seite.svelte";
  import Seitensuche from "./ansichten/Seitensuche.svelte";
  import Artikelblick from "./ansichten/Artikelblick.svelte";
  import Beutefrage from "./ansichten/Beutefrage.svelte";
  import ZuCharakterFenster from "./ansichten/ZuCharakterFenster.svelte";
  import ZuKampagneFenster from "./ansichten/ZuKampagneFenster.svelte";
  import { bogenordner } from "./lib/bogenordner.svelte";
  import { seitenblick } from "./lib/seitenblick.svelte";
  import { zuCharakter, zuKampagne } from "./lib/zucharakter.svelte";
  import { kampagnen } from "./lib/kampagnen.svelte";
  import { spielerwelt } from "./lib/spielerwelt.svelte";
  import Merkfenster from "./rahmen/Merkfenster.svelte";
  import Rechtsklickmenue from "./rahmen/Rechtsklickmenue.svelte";
  import { freigabesatz } from "./lib/kommentarfreigaben";
  import { platz } from "./lib/ort";
  import type { Rechtsklick } from "./lib/rechtsklick";
  import Suchfeld from "./ansichten/Suchfeld.svelte";
  import Ungespeichertfrage from "./ansichten/Ungespeichertfrage.svelte";
  import TauschMeldung from "./ansichten/TauschMeldung.svelte";
  import { meldeFehler, meldeUngespeichert, setzeNutzungsbereich } from "./lib/kern";
  import { anzahltext } from "./lib/livehinweise";
  import { alleSeiten, EINSTELLUNGEN, istPenPaper, leseTischseite, seitentitel } from "./lib/seiten";
  import { ladeLeseecke, leseecken } from "./lib/leseecke.svelte";
  import { artikelseite, bereichDerSeite, leseWikiseite, spielergeraet } from "./lib/wiki.svelte";
  import { BEFEHLE, belegung, GESPERRT, schreibformat, seitenbefehl, tasteAus } from "./lib/tasten";
  import { bogenliste } from "./lib/bogenliste.svelte";
  import { regelbuch } from "./lib/regelbuch.svelte";
  import { neues } from "./lib/neues.svelte";
  import { ungespeichert } from "./lib/ungespeichert.svelte";
  import { setzeZustand, Zustand } from "./lib/zustand.svelte";

  const z = setzeZustand(new Zustand());
  const f = $derived(z.flaeche);

  // Spieler stellen das Lesen auf ihrem Gerät ein (0.4.1).
  $effect(() => {
    spielergeraet.an = !!z.schutz?.spieler && !z.schutz?.ansicht;
  });
  $effect(() => {
    z.lade();
    return () => z.beende();
  });
  // Legt ein Kampagnenprojekt etwas in den Eingang, erfährt es die Spielleitung überall (0.6.12).
  $effect(() => {
    if (!z.darfVerwalten) return;
    return wacheUeberLieferungen((satz) => z.melde(satz, null, "info"));
  });

  // Wer gerade schaut. Wechselt das, bleibt vom Regelwerk und den Bögen des
  // vorigen nichts im Fenster (0.6.13: auch von und zu „Ansehen als …“).
  const schauender = $derived(z.gesperrt ? "" : JSON.stringify([z.schutz?.spieler?.konto ?? "", z.schutz?.ansicht?.art ?? "", z.schutz?.ansicht?.kennung ?? ""]));
  let zuletzt = "";
  $effect(() => {
    if (z.darfPenPaper && schauender === zuletzt) return;
    zuletzt = schauender;
    regelbuch.vergiss();
    bogenliste.vergiss();
    kampagnen.vergiss();
    neues.schauer = z.schutz?.spieler || z.schutz?.ansicht ? schauender : "";
    spielerwelt.vergiss();
    zuKampagne.schliesse();
    seitenblick.schliesse();
    zuCharakter.schliesse();
    bogenordner.vergiss();
  });

  const titel = $derived(
    !z.bereit
      ? "Kaiserreich"
      : z.gesperrt
        ? "Kaiserreich – Anmeldung"
        : `Kaiserreich – ${z.ansicht === "menue" ? "Hauptmenü" : seitentitel(f.aktiveSeite, z.bereiche, z.mitKi)}`,
  );

  // Das Testprotokoll liegt außerhalb der App und führt von dort zu einer Karte.
  $effect(() => {
    const beiZiel = (e: Event) => {
      if (z.mitKi) z.oeffneEinstellungen((e as CustomEvent<string>).detail);
      else z.melde("Das geht nur angemeldet und nicht in der Spieleransicht.", null, "info");
    };
    window.addEventListener("kaiserreich-einstellung", beiZiel);
    return () => window.removeEventListener("kaiserreich-einstellung", beiZiel);
  });

  // Merkt sich kurz nach jeder Änderung, welche Tabs offen sind.
  $effect(() => {
    if (!z.begonnen) return;
    JSON.stringify(f.abbild());
    const warten = setTimeout(() => z.sichereSitzung(), 300);
    return () => clearTimeout(warten);
  });
  $effect(() => {
    document.title = titel;
  });

  // Der Kern fragt vor dem Schließen nur nach, wenn hier etwas offen ist.
  const etwasOffen = $derived(ungespeichert.offen().length > 0);
  let gemeldetOffen = false;
  $effect(() => {
    if (etwasOffen === gemeldetOffen) return;
    gemeldetOffen = etwasOffen;
    Promise.resolve(meldeUngespeichert(etwasOffen)).catch(() => {});
  });

  // Ein Vollbild in einem verdeckten Tab fängt sonst alle Klicks ab.
  $effect(() => {
    void [z.ansicht, ...f.bereiche.map((b) => b.aktiv)];
    void tick().then(() => {
      if (document.fullscreenElement?.closest("[hidden]")) void document.exitFullscreen?.();
    });
  });

  // Für die Nutzungszeit: welcher Arbeitsbereich in diesem Fenster vorn ist.
  const vorn = $derived(
    z.bereit && !z.gesperrt && z.ansicht === "arbeit" ? bereichDerSeite(f.aktiveSeite) : null,
  );
  $effect(() => {
    if (!z.bereit) return;
    Promise.resolve(setzeNutzungsbereich(vorn)).catch(() => {});
  });

  // Die Schnellsuche sucht im Wiki, das vorn ist; gibt es nur eines, in diesem.
  const suchbereich = $derived(vorn ?? (z.bereiche.length === 1 ? z.bereiche[0].id : null));
  $effect(() => {
    if (z.schnellsuche && (!suchbereich || z.ansicht !== "arbeit")) {
      z.schnellsuche = false;
      if (z.ansicht === "arbeit") z.melde("Die Schnellsuche sucht in einem Wiki. Öffne zuerst eine Seite eines Arbeitsbereichs.");
    }
  });

  /** Ein Fenster, das zu sehen ist und Tasten für sich beansprucht. */
  const offenesFenster = (ausser = "") => [...document.querySelectorAll(`[aria-modal=true]${ausser}`)].some(sichtbar);
  // Kommt mit einem Tab ein Fenster zum Vorschein, läge die Schnellsuche darunter.
  $effect(() => {
    void f.bereiche.map((b) => b.aktiv);
    void tick().then(() => {
      if (z.schnellsuche && offenesFenster(":not(.schnellsuche)")) z.schnellsuche = false;
    });
  });

  // Fehler der Oberfläche landen im Fehlerbericht auf diesem Gerät.
  $effect(() => {
    let gemeldet = 0;
    const halteFest = (meldung: string, details: string | null) => {
      // Nie mehr als eine Handvoll je Fenster, damit ein Fehler in einer Schleife nichts überschwemmt.
      if (gemeldet++ >= 50 || !meldung) return;
      Promise.resolve(meldeFehler(meldung.slice(0, 2000), details?.slice(0, 8000) ?? null)).catch(() => {});
    };
    const beiFehler = (e: ErrorEvent) => {
      // Nur ein Hinweis des Browsers: Er misst die Größe erst im nächsten Bild fertig. Kein Fehler der App.
      if (e.message?.startsWith("ResizeObserver loop")) return;
      halteFest(e.message || String(e.error ?? "Unbekannter Fehler"), (e.error as Error | undefined)?.stack ?? (e.filename ? `${e.filename}:${e.lineno}` : null));
    };
    const beiAbsage = (e: PromiseRejectionEvent) => {
      const grund = e.reason as { meldung?: string; art?: string; message?: string; stack?: string } | string | undefined;
      // Was der Kern ablehnt (falsches Passwort und Ähnliches), zeigt die Oberfläche selbst. Das ist kein Fehler der App.
      if (typeof grund === "object" && grund !== null && "art" in grund) return;
      halteFest(typeof grund === "object" && grund !== null ? (grund.message ?? String(grund)) : String(grund ?? "Unbekannter Fehler"), typeof grund === "object" ? (grund?.stack ?? null) : null);
    };
    window.addEventListener("error", beiFehler);
    window.addEventListener("unhandledrejection", beiAbsage);
    return () => {
      window.removeEventListener("error", beiFehler);
      window.removeEventListener("unhandledrejection", beiAbsage);
    };
  });

  /** Ein Update ist da und der Hinweis dazu wurde noch nicht weggeklickt. */
  const updateHinweis = $derived(
    z.hauptfenster && !z.einrichtung && z.update?.angebot && !z.update.laeuft && z.updateSpaeter !== z.update.angebot.version ? z.update.angebot : null,
  );
  /** Neue Fehler: ein kleiner Hinweis unten rechts, nur für den Admin, abschaltbar. */
  const fehlerHinweis = $derived(z.hauptfenster && !z.einrichtung && z.fehlerhinweis && z.darfDebug && z.neueFehler > 0);

  const tasten = $derived(
    belegung([...BEFEHLE, ...alleSeiten(z.bereiche).map((s) => seitenbefehl(s.seite, s.titel))], z.kuerzel),
  );

  function taste(ereignis: KeyboardEvent) {
    // Solange der Einrichtungsassistent offen ist, ruhen die Tastenkürzel.
    // Gesperrt gibt es nur die Anmeldung.
    if (z.nimmtTasteAuf || !z.bereit || z.einrichtung || z.gesperrt || tor.laeuft) return;
    // Die erste Taste beendet nur den Bildschirmschoner und tut sonst nichts.
    if (z.schonerAktiv) {
      z.schonerAktiv = false;
      ereignis.preventDefault();
      ereignis.stopPropagation();
      return;
    }
    // Ebenso im Kino-Modus des Hauptmenüs.
    if (z.kinoAktiv) {
      z.kinoAktiv = false;
      ereignis.preventDefault();
      ereignis.stopPropagation();
      return;
    }
    const gedrueckt = tasteAus(ereignis);
    if (!gedrueckt) return;
    // Schreibkürzel gehen in einem Textfeld des Editors vor (Schritt 12d+).
    const feld = (ereignis.target as HTMLElement | null)?.closest?.(".schreibfeld textarea");
    const format = feld ? schreibformat(gedrueckt, z.kuerzel) : null;
    if (feld && format) {
      ereignis.preventDefault();
      ereignis.stopPropagation();
      feld.dispatchEvent(new CustomEvent("schreibbefehl", { detail: format }));
      return;
    }
    let befehl = tasten.get(gedrueckt);
    if (!befehl && gedrueckt === "Strg+Umschalt+Z") befehl = "bearbeiten.wieder";
    // In Textfeldern gehören Rückgängig und Wiederholen dem Schreiben.
    const schreibt = !!(ereignis.target as HTMLElement | null)?.closest?.("input, textarea, [contenteditable]");
    if (schreibt && (befehl === "bearbeiten.zurueck" || befehl === "bearbeiten.wieder")) return;
    if (befehl) {
      ereignis.preventDefault();
      // Hinter einem offenen Fenster geht keine Schnellsuche auf.
      if (befehl === "wiki.suche" && offenesFenster()) return;
      if (!ereignis.repeat) z.fuehreAus(befehl);
    } else if (GESPERRT.has(gedrueckt)) {
      ereignis.preventDefault();
    }
  }

  /** Ob das Menü offen ist, das Esc in einem Arbeitsbereich zeigt. */
  let escMenue = $state(false);

  /** Esc holt das Menü nach vorn, wenn es gerade nichts anderes schließt:
      kein Textfeld, kein offenes Fenster, keine Liste und kein Vollbild. */
  function esc(ereignis: KeyboardEvent) {
    if (ereignis.key !== "Escape" || ereignis.defaultPrevented) return;
    if (escMenue) {
      escMenue = false;
      return;
    }
    if (!z.bereit || z.gesperrt || tor.laeuft || z.einrichtung || z.schonerAktiv || z.ansicht !== "arbeit" || z.schnellsuche) return;
    if (document.fullscreenElement) return;
    const ziel = ereignis.target as HTMLElement | null;
    if (ziel?.closest?.("input, textarea, select, [contenteditable], [role=dialog], [role=listbox], [role=menu], .hintergrund")) return;
    if ([...document.querySelectorAll("[role=dialog], [aria-modal=true], .hintergrund")].some(sichtbar)) return;
    escMenue = true;
  }

  /** Die Seitentasten der Maus gehen im Tab zurück und vor. */
  /**
   * Mittelklick (Mausrad drücken) auf einen Verweis öffnet ihn in einem neuen
   * Tab dahinter, überall im Fenster (Schritt 9). Ein Griff für alle Ansichten:
   * Verweise im Fließtext, im Steckbrief, bei Beziehungen, in Kacheln und
   * Listen. Er läuft vor den Griffen der einzelnen Ansichten, damit nichts
   * doppelt aufgeht.
   */
  function mittelklick(ereignis: MouseEvent) {
    if (ereignis.button !== 1 || !z.bereit || z.gesperrt || z.einrichtung) return;
    const ziel = mittelziel(ereignis.target);
    if (ziel === undefined) return;
    ereignis.preventDefault();
    ereignis.stopPropagation();
    if (ziel) z.flaeche.oeffne(ziel, z.flaeche.fokus, false);
  }

  /** Die Seite hinter einem Verweis, `null` für einen Verweis ins Leere, `undefined` für keinen Verweis. */
  function mittelziel(ziel: EventTarget | null): string | null | undefined {
    // Alles, was einen Tab öffnen kann, trägt seine Seite in data-seite
    // (Knöpfe der Seitenleiste, Treffer, Personen im Stammbaum …).
    const knopf = (ziel as HTMLElement | null)?.closest?.<HTMLElement>("[data-seite]");
    if (knopf) return knopf.dataset.seite || null;
    const a = (ziel as HTMLElement | null)?.closest?.("a");
    if (!a) return undefined;
    if (a.dataset.artikel) {
      // Verweise im Fließtext tragen nur die Kennung; die Welt ist die des Tabs.
      const welt = a.closest<HTMLElement>("[data-welt]")?.dataset.welt;
      if (!welt) return undefined;
      return a.classList.contains("fehlt") || a.classList.contains("im-papierkorb") ? null : artikelseite(welt, a.dataset.artikel);
    }
    const href = a.getAttribute("href") ?? "";
    // Seiten heißen „art:welt:…“; „#abschnitt“ springt nur innerhalb der Seite.
    return href.startsWith("#") && href.includes(":") ? decodeURI(href.slice(1)) : undefined;
  }

  function maustaste(ereignis: MouseEvent) {
    // Gedrücktes Mausrad über einem Verweis: kein Bildlauf-Kreuz, der Klick folgt.
    if (ereignis.button === 1 && ereignis.type === "mousedown" && mittelziel(ereignis.target) !== undefined) ereignis.preventDefault();
    if (ereignis.button !== 3 && ereignis.button !== 4) return;
    ereignis.preventDefault();
    if (ereignis.type !== "mouseup" || !z.bereit || z.einrichtung || z.gesperrt) return;
    z.fuehreAus(ereignis.button === 3 ? "tab.zurueck" : "tab.vor");
  }

  /** Das Rechtsklick-Menü des eingebauten Browsers bleibt Textfeldern vorbehalten. */
  function kontextmenue(ereignis: MouseEvent) {
    const ziel = ereignis.target as HTMLElement | null;
    if (ziel?.closest?.("input, textarea, [contenteditable]")) return;
    ereignis.preventDefault();
    rechtsklick = null;
    if (!z.bereit || z.gesperrt || z.einrichtung || z.ansicht !== "arbeit") return;
    const { clientX: x, clientY: y } = ereignis;
    const f = z.flaeche;
    const tab = ziel?.closest?.<HTMLElement>("[data-tab]");
    if (tab) {
      const nr = Number(tab.dataset.tab);
      const index = Number(tab.closest<HTMLElement>("[data-bereich]")?.dataset.bereich ?? 0);
      const angeheftet = f.bereiche[index]?.tabs.find((t) => t.nr === nr)?.angeheftet;
      rechtsklick = {
        name: "Menü zum Tab",
        x,
        y,
        punkte: [
          { text: angeheftet ? "Tab lösen" : "Tab anheften", zeichen: "nadel", tu: () => f.hefte(index, nr) },
          { text: "In die andere Hälfte schieben", zeichen: "hinueber", tu: () => f.hinueber(index, nr) },
          { text: "In ein eigenes Fenster", zeichen: "loesen", tu: () => void z.loese(index, nr) },
          ...(angeheftet ? [] : [{ text: "Tab schließen", zeichen: "schliessen" as const, tu: () => f.schliesse(index, nr) }]),
          ...(f.schliessbar(index, nr, "andere").length ? [{ text: "Andere schließen", zeichen: "schliessen" as const, tu: () => f.schliesseMehrere(index, nr, "andere") }] : []),
          ...(f.schliessbar(index, nr, "rechts").length ? [{ text: "Rechts davon schließen", zeichen: "schliessen" as const, tu: () => f.schliesseMehrere(index, nr, "rechts") }] : []),
        ],
      };
      return;
    }
    const seite = mittelziel(ereignis.target);
    if (!seite) return;
    const wiki = leseWikiseite(seite);
    const artikel = wiki?.art === "artikel" ? wiki : null;
    if (artikel && !leseecken[artikel.bereich]) ladeLeseecke(artikel.bereich).catch(() => {});
    const gemerkt = !!artikel && (leseecken[artikel.bereich]?.favoriten?.includes(artikel.kennung) ?? false);
    rechtsklick = {
      name: "Menü zum Verweis",
      x,
      y,
      punkte: [
        { text: "In neuem Tab öffnen", zeichen: "plus", tu: () => f.oeffne(seite, f.fokus, false) },
        { text: "Daneben öffnen", zeichen: "teilen", tu: () => f.daneben(seite) },
        ...(artikel
          ? [
              { text: gemerkt ? "Aus den Favoriten nehmen" : "Zu den Favoriten", zeichen: "stern" as const, tu: () => void z.merkeFavorit(artikel.bereich, artikel.kennung) },
              { text: "In Ordner legen …", zeichen: "ordner" as const, tu: () => (merkziel = { bereich: artikel.bereich, kennung: artikel.kennung, x, y }) },
            ]
          : []),
      ],
    };
  }
  let rechtsklick = $state.raw<Rechtsklick | null>(null);
  /** Der Artikel, für den nach dem Rechtsklick gerade Ordner gewählt werden (0.5.7). */
  let merkziel = $state.raw<{ bereich: string; kennung: string; x: number; y: number } | null>(null);

  // Der Ladebalken erscheint erst, wenn das Einlesen länger als eine Sekunde dauert.
  let ladebalken = $state(false);
  $effect(() => {
    if (!z.wikiLaden) {
      ladebalken = false;
      return;
    }
    if (ladebalken) return;
    const uhr = setTimeout(() => (ladebalken = true), 1000);
    return () => clearTimeout(uhr);
  });

</script>

<svelte:window onkeydown={esc} onkeydowncapture={taste} oncontextmenu={kontextmenue} onmousedowncapture={maustaste} onmouseupcapture={maustaste} onauxclickcapture={mittelklick} />

<div class="rahmen">
  <Fensterleiste {titel} />
  {#if !z.gesperrt && !tor.laeuft}<Spieleransicht />{/if}
  {#if z.bereit && !z.gesperrt && !tor.laeuft}<Schnellansicht />{/if}

  {#if z.fehler}
    <main class="meldung"><Hinweis art="fehler">Der Kern antwortet nicht: {z.fehler}</Hinweis></main>
  {:else if !z.bereit}
    <main class="meldung"><p class="leise">Lade …</p></main>
  {:else if z.gesperrt || tor.laeuft}
    <!-- Das Tor von Graugraben steht hinter der Anmeldung und öffnet sich danach. -->
    <Torszene><Anmeldung /></Torszene>
  {:else}
    {#if z.hauptfenster}
      <Menuemusik />
    {/if}
    {#if z.hauptfenster && z.darfVerwalten}
      <TauschMeldung />
    {/if}
    {#if ladebalken && z.wikiLaden}
      <!-- Schmal und oben: Klicken geht trotzdem, nichts wird gesperrt. -->
      <div class="ladebalken" role="progressbar" aria-label="Wiki wird geladen" aria-valuemin={0} aria-valuemax={z.wikiLaden.gesamt} aria-valuenow={z.wikiLaden.fertig} data-testid="ladebalken">
        <span class="spur" style:--anteil={`${(100 * z.wikiLaden.fertig) / z.wikiLaden.gesamt}%`}></span>
        <span class="text">Wiki wird geladen: {z.wikiLaden.fertig.toLocaleString("de-DE")} von {z.wikiLaden.gesamt.toLocaleString("de-DE")}</span>
      </div>
    {/if}
    {#if z.archivLaden && !(ladebalken && z.wikiLaden)}
      <div class="ladebalken" role="progressbar" aria-label="Neuer Wiki-Stand wird geladen" aria-valuemin={0} aria-valuemax={z.archivLaden.gesamt} aria-valuenow={z.archivLaden.fertig} data-testid="archivbalken">
        <span class="spur" style:--anteil={`${(100 * z.archivLaden.fertig) / z.archivLaden.gesamt}%`}></span>
        <span class="text">Neuer Wiki-Stand vom Server: {z.archivLaden.fertig.toLocaleString("de-DE")} von {z.archivLaden.gesamt.toLocaleString("de-DE")} Teilen</span>
      </div>
    {/if}
    {#if z.geraeteLaden && !(ladebalken && z.wikiLaden) && !z.archivLaden}
      <div class="ladebalken" role="progressbar" aria-label="Abgleich mit deinen anderen Geräten" aria-valuemin={0} aria-valuemax={z.geraeteLaden.gesamt} aria-valuenow={z.geraeteLaden.fertig} data-testid="geraetebalken">
        <span class="spur" style:--anteil={`${(100 * z.geraeteLaden.fertig) / z.geraeteLaden.gesamt}%`}></span>
        <span class="text">Abgleich mit deinen anderen Geräten: {z.geraeteLaden.fertig.toLocaleString("de-DE")} von {z.geraeteLaden.gesamt.toLocaleString("de-DE")} Dateien</span>
      </div>
    {/if}
    {#if z.ansicht === "menue"}
      <Hauptmenue />
    {/if}
    {#if z.meldung}
      <!-- Was gerade nicht geklappt hat, steht für alle Seiten an einer Stelle. -->
      <div class="meldungsleiste">
        <Hinweis art="fehler">{z.meldung}</Hinweis>
        <Knopf art="still" onclick={() => (z.meldung = null)}>Schließen</Knopf>
      </div>
    {/if}
    {#if z.notiz}
      <!-- Schwebt unten, damit beim Erscheinen nichts verrutscht. -->
      <div class="meldungsleiste notiz" data-testid="notiz">
        <Hinweis art={z.notizArt}>{z.notiz}</Hinweis>
        {#if z.notizZiel}
          <Knopf art="haupt" onclick={() => ((z.notiz = null), z.notizZiel?.tu())}>{z.notizZiel.text}</Knopf>
        {:else if z.notizArt !== "fehler" && z.verlauf.naechsterZurueck && !z.notiz.startsWith("Rückgängig")}
          <Knopf art="still" onclick={() => z.zurueck()}>Rückgängig</Knopf>
        {/if}
        <Knopf art="still" aria-label="Nachricht schließen" onclick={() => (z.notiz = null)}>Schließen</Knopf>
      </div>
    {/if}
    {#if updateHinweis || z.kommentarfreigaben.length > 0 || (z.absturzHinweis && z.hauptfenster && !z.einrichtung) || fehlerHinweis || z.neueInhalte.length > 0 || z.livehinweise.length > 0 || (z.nachtragHinweis && !z.einrichtung)}
      <!-- Benachrichtigungen stehen unten rechts und verdecken nichts Wichtiges. -->
      <aside class="benachrichtigungen" aria-label="Benachrichtigungen">
        {#if z.neueInhalte.length > 0}
          <!-- Schritt 12d: Bleibt stehen, bis der Spieler sie anklickt oder schließt. -->
          <div class="benachrichtigung" data-testid="neue-inhalte" role="status">
            <p><strong>Neue Inhalte verfügbar.</strong> {anzahltext(z.neueInhalte.length)}.</p>
            <p class="leise klein">Nach einem Klick auf „Ansehen“ zeigt die App neue Inhalte gleich als Hinweis an.</p>
            <div class="reihe">
              <Knopf art="haupt" onclick={() => z.zeigeNeueInhalte()}>Ansehen</Knopf>
              <Knopf art="still" onclick={() => z.schliesseNeueInhalte()}>Schließen</Knopf>
            </div>
          </div>
        {/if}
        {#each z.livehinweise as h (h.nr)}
          <div class="benachrichtigung live" data-testid="livehinweis" role="status">
            <button type="button" class="ziel" onclick={() => z.folgeHinweis(h)}>
              {#if h.artikel}
                <strong>{h.artikel.titel}</strong>
                <span class="leise klein">{h.artikel.art === "neu" ? "ist neu für dich" : "wurde geändert"}</span>
              {:else}
                <strong>{anzahltext(h.anzahl)}</strong>
                <span class="leise klein">Zu „Neu für dich“</span>
              {/if}
            </button>
            <Knopf art="still" aria-label="Hinweis schließen" onclick={() => z.schliesseHinweis(h.nr)}>Schließen</Knopf>
          </div>
        {/each}
        {#if z.nachtragHinweis && !z.einrichtung}
          <!-- Schritt 15: Nach einem Update gibt es neue Punkte im Einrichtungsassistenten. -->
          <div class="benachrichtigung" data-testid="nachtrag-hinweis" role="status">
            <p><strong>Neue Einstellungen seit dem Update.</strong> Der Einrichtungsassistent zeigt nur die neuen Punkte.</p>
            <div class="reihe">
              <Knopf art="haupt" onclick={() => z.oeffneEinrichtung({ art: "nachtrag" })}>Einrichten</Knopf>
              <Knopf art="still" onclick={() => (z.nachtragHinweis = false)}>Später</Knopf>
            </div>
          </div>
        {/if}
        {#if z.kommentarfreigaben.length}
          <div class="benachrichtigung" data-testid="kommentar-hinweis" role="status">
            <p><strong>{freigabesatz(z.kommentarfreigaben)}</strong> Andere Spieler sehen ihn jetzt auch.</p>
            <div class="reihe">
              <Knopf art="haupt" onclick={() => z.schliesseKommentarhinweis(true)}>Ansehen</Knopf>
              <Knopf art="still" onclick={() => z.schliesseKommentarhinweis(false)}>Schließen</Knopf>
            </div>
          </div>
        {/if}
        {#if updateHinweis}
          <div class="benachrichtigung" data-testid="update-hinweis" role="status">
            <p><strong>Version {updateHinweis.version} ist da.</strong> Du nutzt Version {z.update?.version}.</p>
            <div class="reihe">
              <Knopf
                art="haupt"
                onclick={() => {
                  // Wer nachsieht, braucht den Hinweis nicht mehr.
                  z.updateSpaeter = updateHinweis.version;
                  z.oeffneEinstellungen("updates");
                }}>Ansehen</Knopf
              >
              <Knopf art="still" onclick={() => (z.updateSpaeter = updateHinweis.version)}>Später</Knopf>
            </div>
          </div>
        {/if}
        {#if fehlerHinweis}
          <div class="benachrichtigung" data-testid="fehler-hinweis" role="status">
            <p>
              <strong>{z.neueFehler === 1 ? "Gerade ist ein Fehler aufgetreten." : `Gerade sind ${z.neueFehler} Fehler aufgetreten.`}</strong>
              Einzelheiten stehen im Debug-Menü.
            </p>
            <div class="reihe">
              <Knopf onclick={() => z.oeffneDebug()}>Ansehen</Knopf>
              <Knopf art="still" onclick={() => z.vergissNeueFehler()}>Schließen</Knopf>
            </div>
          </div>
        {/if}
        {#if z.absturzHinweis}
          <div class="benachrichtigung" data-testid="absturz-hinweis" role="status">
            <p><strong>Die App wurde beim letzten Mal unerwartet beendet.</strong> Einzelheiten stehen im Fehlerbericht.</p>
            <div class="reihe">
              <Knopf onclick={() => z.oeffneEinstellungen("fehlerbericht")}>Fehlerbericht ansehen</Knopf>
              <Knopf art="still" onclick={() => (z.absturzHinweis = false)}>Schließen</Knopf>
            </div>
          </div>
        {/if}
      </aside>
    {/if}
    <!-- Die Arbeitsfläche bleibt hinter dem Hauptmenü bestehen, damit nichts verloren geht. -->
    <div class="mitte foliant-farben" class:penpaper={z.darfPenPaper && istPenPaper(f.aktiveSeite)} hidden={z.ansicht === "menue"}>
      {#if z.darfPenPaper && istPenPaper(f.aktiveSeite)}
        {#if !leseTischseite(f.aktiveSeite)}<PenPaperLeiste />{/if}
      {:else if z.seitenleiste}
        <Seitenleiste />
      {/if}
      <main class="flaeche">
        {#each f.bereiche as bereich, index (index)}
          {#if index === 1}
            <Teiler anteil={f.anteil} onanteil={(p) => f.setzeAnteil(p)} />
          {/if}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div
            class="bereich"
            class:fensterfarben={bereich.tabs.some((t) => t.nr === bereich.aktiv && (t.seite === EINSTELLUNGEN || leseWikiseite(t.seite)?.art === "wikieinstellungen"))}
            style:flex-grow={f.geteilt ? (index === 0 ? f.anteil : 100 - f.anteil) : 1}
            data-testid={`bereich-${index}`}
            data-bereich={index}
            data-aktiv={!f.geteilt || f.fokus === index}
            onpointerdowncapture={() => (f.fokus = index)}
            onfocusin={() => (f.fokus = index)}
          >
            <Tableiste {index} />
            {#each bereich.tabs as tab (tab.nr)}
              <div class="inhalt" role="tabpanel" data-welt={bereichDerSeite(tab.seite)} aria-label={seitentitel(tab.seite, z.bereiche, z.mitKi)} hidden={tab.nr !== bereich.aktiv} use:platz={{ flaeche: f, nr: tab.nr, seite: tab.seite, stand: tab.stand }}>
                {#if z.seitensuche && tab.nr === bereich.aktiv && (f.fokus === index || !f.geteilt)}
                  <Seitensuche
                    wurzel={() => document.querySelector<HTMLElement>(`[data-bereich="${index}"] > .inhalt:not([hidden]) > .seite`)}
                    ruf={z.seitensucheRuf}
                    onschliessen={() => (z.seitensuche = false)}
                  />
                {/if}
                {#key `${tab.seite} ${tab.stand}`}
                  <Seite seite={tab.seite} tab={tab.nr} />
                {/key}
              </div>
            {/each}
          </div>
        {/each}
      </main>
      <Tabgeist />
      {#if seitenblick.ziel && z.darfPenPaper && istPenPaper(f.aktiveSeite)}<Artikelblick />{/if}
    </div>
    <div class="bogenstil"><Beutefrage /></div>
    {#if zuCharakter.auftrag && z.darfPenPaper}
      <div class="bogenstil">{#key zuCharakter.auftrag}<ZuCharakterFenster />{/key}</div>
    {/if}
    {#if zuKampagne.auftrag && z.darfRegeln}
      <div class="bogenstil">{#key zuKampagne.auftrag}<ZuKampagneFenster />{/key}</div>
    {/if}
    {#if z.schnellsuche && suchbereich && z.ansicht === "arbeit"}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div class="schleier" use:dialogfokus={() => (z.schnellsuche = false)} onclick={(e) => e.target === e.currentTarget && (z.schnellsuche = false)}>
        <div class="schnellsuche" data-zuerst role="dialog" aria-modal="true" aria-label="Schnellsuche">
          <Suchfeld bereich={suchbereich} mitZuletzt onfertig={() => (z.schnellsuche = false)} />
        </div>
      </div>
    {/if}
    {#if merkziel}
      {#key merkziel}<Merkfenster {...merkziel} onzu={() => (merkziel = null)} />{/key}
    {/if}
    {#if rechtsklick}
      {#key rechtsklick}<Rechtsklickmenue menue={rechtsklick} onzu={() => (rechtsklick = null)} />{/key}
    {/if}
    {#if escMenue && z.ansicht === "arbeit"}
      <Escmenue onschliessen={() => (escMenue = false)} />
    {/if}
    {#if z.einrichtung}
      <Einrichtung />
    {/if}
    <Bildschirmschoner />
    <Ungespeichertfrage />
  {/if}
</div>

<style>
  .ladebalken {
    position: fixed;
    top: var(--testband);
    left: 0;
    right: 0;
    z-index: 50;
    pointer-events: none;
    display: flex;
    justify-content: center;
  }
  .ladebalken .spur {
    position: absolute;
    top: 0;
    left: 0;
    height: 3px;
    width: var(--anteil);
    background: var(--akzent);
    transition: width 0.15s linear;
  }
  .ladebalken .text {
    margin-top: 4px;
    padding: 0.1rem 0.6rem;
    font-size: 0.75rem;
    border-radius: 0.4rem;
    background: var(--flaeche-1);
    color: var(--text-leise);
  }
  .schleier {
    position: fixed;
    inset: var(--testband) 0 0 0;
    z-index: 50;
    display: flex;
    justify-content: center;
    align-items: flex-start;
    padding-top: 14vh;
    background: var(--schleier);
  }
  .schnellsuche {
    width: min(40rem, 92vw);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  .rahmen {
    position: relative;
    display: flex;
    flex-direction: column;
    height: calc(100vh - var(--testband));
    overflow: hidden;
  }
  .meldung {
    padding: var(--abstand-6) var(--abstand-5);
  }
  .meldungsleiste {
    display: flex;
    align-items: center;
    gap: var(--abstand-3);
    padding: var(--abstand-2) var(--abstand-4);
    border-bottom: var(--rahmen) solid var(--rand);
    background: var(--flaeche-1);
  }
  .notiz {
    position: fixed;
    left: 50%;
    bottom: var(--abstand-5);
    transform: translateX(-50%);
    z-index: 30;
    width: max-content;
    max-width: min(46rem, calc(100vw - 2 * var(--abstand-5)));
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    box-shadow: var(--schatten-2);
  }
  /* Solange sie da steht, lässt sich die Seite so weit rollen, dass nichts darunter liegen bleibt (0.6.28). */
  .rahmen:has(> .notiz) .inhalt::after {
    content: "";
    display: block;
    height: 6rem;
  }
  .benachrichtigungen {
    position: fixed;
    right: var(--abstand-5);
    bottom: var(--abstand-5);
    z-index: 29;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    width: min(24rem, calc(100vw - 2 * var(--abstand-5)));
  }
  .benachrichtigung {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    padding: var(--abstand-4);
    border: var(--rahmen) solid var(--akzent);
    border-radius: var(--ecke-2);
    background: linear-gradient(var(--flaeche-1), var(--flaeche-1)), var(--flaeche-0);
    box-shadow: var(--schatten-2);
  }
  .benachrichtigung.live {
    flex-direction: row;
    align-items: center;
    padding: var(--abstand-3);
  }
  .benachrichtigung .ziel {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0.1rem;
    border: none;
    background: none;
    padding: 0;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .benachrichtigung .ziel strong {
    color: var(--akzent);
  }
  .benachrichtigung .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .meldungsleiste :global(.hinweis) {
    flex: 1;
    margin: 0;
  }
  .mitte {
    display: flex;
    flex: 1;
    min-height: 0;
  }
  .mitte[hidden] {
    display: none;
  }
  @media (max-width: 40rem) {
    .meldungsleiste {
      flex-wrap: wrap;
    }
    .meldungsleiste :global(.hinweis) {
      flex-basis: 100%;
    }
    .mitte.penpaper:not([hidden]) {
      flex-direction: column;
    }
    .mitte.penpaper .flaeche {
      min-height: 0;
    }
  }
  .flaeche {
    display: flex;
    flex: 1;
    min-width: 0;
  }
  .bereich {
    display: flex;
    flex-direction: column;
    flex-basis: 0;
    min-width: 0;
  }
  .inhalt {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overflow-x: clip;
    scrollbar-gutter: stable;
  }
  .inhalt[hidden] {
    display: none;
  }
</style>
