<script lang="ts">
  // Der Editor eines Artikels. Oben stehen Titel, Speicherstand und die
  // Knöpfe, darunter die Angaben des Kopfes und der Text. Der Text ist in
  // Absätze geteilt: Jeder steht formatiert da und wird beim Anklicken zu
  // Markdown, das man bearbeitet. Ein Klick auf „Quelltext“ zeigt den ganzen
  // Text als Markdown. Zwei Sekunden nach der letzten Änderung wird
  // gespeichert, mit Strg+S sofort. Bis dahin liegt der Stand zusätzlich im
  // Fenster, damit nach einem Absturz nichts verloren ist.
  // Erkannte Artikelnamen sind in den formatierten Absätzen leise
  // unterstrichen; ein Klick setzt den Verweis, bei gleichen Namen steht die
  // Wahl in einem kleinen Menü, mit Rechtsklick auch „nie vorschlagen“.
  import Ausschnittwahl from "../ansichten/Ausschnittwahl.svelte";
  import Datumsauswahl from "../ansichten/Datumsauswahl.svelte";
  import { getContext, onDestroy, onMount, untrack } from "svelte";
  import Artikelwahl from "../ansichten/Artikelwahl.svelte";
  import Listenformular from "../ansichten/Listenformular.svelte";
  import Rueckfrage from "../ansichten/Rueckfrage.svelte";
  import { ersetzeAlle, ersetzstellen } from "../lib/seitensuche";
  import { mitbringsel, type Mitbringsel } from "../lib/mitbringsel.svelte";
  import { hakeGemerkteAb, merkeEreignis, vergissEreignisse } from "../lib/ereignismerker";
  import { angefangen } from "../lib/angefangen.svelte";
  import { ERSETZEN_FRAGE, LEEREN_FRAGE, wartendesEinfuegen, zwischenablage } from "../lib/leeren";
  import Schreibfeld from "../ansichten/Schreibfeld.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Freigabewahl from "../design/Freigabewahl.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import {
    ersetzeBytes,
    fehlertext,
    holeAusPapierkorb,
    ladeVerlinkung,
    ladeVorschlaege,
    istListe,
    listenabfrage,
    listenblock,
    type Abfrage,
    speichereVerlinkung,
    ladeEntwurf,
    ladeBasis,
    hoere,
    ladeFormular,
    ladeVorschau,
    ladeWikiuebersicht,
    legeArtikelAn,
    loescheArtikel,
    speichereEntwurf,
    sichereArtikeltext,
    merkeLeise,
    waehleBild,
    zufallsdatum,
    type Entwurf,
    type Freigabe,
    type Formular,
    type Formularfeld,
    type KernFehler,
    type Kurz,
    type Neuziel,
    type Uebersicht,
    type Vorschlaege,
    type Vorschlag,
    type Werteingabe,
    ladeBildpfad,
    ladeBildstellen,
    merkeEntwurf,
    probiereEntwurf,
    legeEntwurfBeiseite,
    holeEntwurf,
    vergissEntwurf,
  } from "../lib/kern";
  import { medienbilder } from "../lib/medienbilder";
  import { bereiteVor, einfuegetext, ersteFundstellen, lohntAufbau } from "../lib/einfuegen";
  import { artikelseite, artikeltitel, bearbeitungsseite, kategorieseite, ladeUebersicht, stosseLesenAn, stosseTextAn, textstaende, ZEITFILTER_AN } from "../lib/wiki.svelte";
  import { ungespeichert } from "../lib/ungespeichert.svelte";
  import { dieseAnmeldung } from "../lib/anmelderunde";
  import { nacheinander } from "../lib/reihe";
  import { packeEntwuerfe, zerlegeEntwuerfe } from "../lib/rettung";
  import { holeZustand } from "../lib/zustand.svelte";
  import { alsBlock, ausAbsaetzen, ausBlock } from "../lib/fliesstext";
  import { leereUeberschriften } from "../lib/leereUeberschriften";
  import { istVorn, SCHREIBBEFEHLE, tasteAus, tasteFuer, type Format } from "../lib/tasten";

  let { bereich, kennung }: { bereich: string; kennung: string } = $props();

  /** Wo das Bild sonst noch benutzt wird; erst beim Überfahren geholt. */
  let bildstellen = $state<{ bild: string; text: string } | null>(null);
  async function zeigeBildstellen(bild: string) {
    if (bildstellen?.bild === bild) return;
    try {
      const stellen = await ladeBildstellen(bereich, bild);
      bildstellen = {
        bild,
        text: stellen.length === 0 ? "Noch nirgends benutzt." : `Benutzt in: ${stellen.map((st) => st.titel).join(", ")}`,
      };
    } catch {
      bildstellen = null;
    }
  }
  const z = holeZustand();
  /** Ob noch die Anmeldung gilt, unter der dieser Editor aufging. */
  const gilt = dieseAnmeldung();
  /** Der Name im Tab. Antwortet der Kern erst nach einem Wechsel der Anmeldung, bleibt er weg. */
  const merkeTitel = (titel: string) => {
    if (gilt()) artikeltitel[artikelseite(bereich, kennung)] = titel;
  };
  // Die Seite entsteht für jeden Artikel neu (siehe Seite.svelte).
  const ablage = untrack(() => `kaiserreich.entwurf:${bereich}:${kennung}`);
  /** So viele Schritte lassen sich im Editor zurücknehmen. */
  const SCHRITTE = 20;

  type Block = { schluessel: number; id: string | null; text: string; nur_spielleitung: boolean; beitrag: boolean; freigabe: Freigabe | null };
  let naechster = 0;
  const block = (id: string | null, text: string, nur_spielleitung = false, beitrag = false, freigabe: Freigabe | null = null): Block => ({
    schluessel: ++naechster,
    id,
    text,
    nur_spielleitung,
    beitrag,
    freigabe,
  });

  let e = $state<Entwurf | null>(null);
  let bloecke = $state<Block[]>([]);
  /** Überschriften, unter denen Spieler nichts sehen (0.5.6). */
  const leereKoepfe = $derived(e ? leereUeberschriften({ nur_spielleitung: e.nur_spielleitung, freigabe: e.freigabe ?? null }, bloecke) : new Map());
  let tagsText = $state("");
  let namenText = $state("");
  let schlagworteText = $state("");
  let uebersicht = $state<Uebersicht | null>(null);
  let formular = $state<Formular | null>(null);
  let modus = $state<"bloecke" | "quelltext">("bloecke");
  let quelltext = $state("");
  // Fließtext (0.6.5): ein Block, Enter macht nur eine neue Zeile. Hat der
  // Artikel trotz Angabe mehrere Absätze (etwa aus dem Quelltext oder einer
  // älteren Version), gilt die gewöhnliche Ansicht mit ihren Schlössern.
  const fliesst = $derived(!!e?.fliesstext && modus === "bloecke" && bloecke.length <= 1);
  /** Was im Schreibfeld steht, samt Leerzeilen am Ende. */
  let fliessroh = $state("");
  /** Warum sich der Fließtext hier nicht einschalten lässt, sonst leer. */
  const keinFliesstext = $derived.by(() => {
    if (bloecke.some((b) => b.beitrag)) return "Der Artikel hat Beiträge. Sie brauchen einzelne Absätze.";
    if (bloecke.some((b) => istListe(b.text))) return "Der Artikel hat eine lebende Liste. Sie braucht einen eigenen Absatz.";
    const sicht = (b: Block) => JSON.stringify([b.nur_spielleitung, b.nur_spielleitung ? b.freigabe : null]);
    if (bloecke.some((b) => sicht(b) !== sicht(bloecke[0]))) return "Manche Absätze sind geheim und andere nicht. In einem Block wäre das nicht mehr zu trennen.";
    return "";
  });
  function schalteFliesstext() {
    if (!e || modus !== "bloecke") return;
    if (!fliesst && keinFliesstext) return void z.melde(keinFliesstext);
    aktiv = null;
    if (fliesst) {
      const b = bloecke[0];
      e.fliesstext = false;
      if (!b) return;
      const teile = zerlege(ausBlock(b.text)).map(alsBlock);
      bloecke = teile.map((t, i) => (i === 0 ? { ...b, text: t } : block(null, t, b.nur_spielleitung, false, b.freigabe)));
      return;
    }
    e.fliesstext = true;
    const text = alsBlock(ausAbsaetzen(bloecke.map((b) => b.text)));
    if (text) bloecke = [{ ...bloecke[0], text }];
  }
  function beginneAbsatz(b: Block) {
    fliessroh = ausBlock(b.text);
    aktiv = b.schluessel;
  }
  let aktiv = $state<number | null>(null);
  let html = $state<Record<string, string>>({});
  let ladefehler = $state<string | null>(null);
  let status = $state<"gespeichert" | "ungespeichert" | "speichert" | "fehler">("gespeichert");
  /** „Kleine Änderung, kein Hinweis“ (Schritt 12d): gilt für jedes Speichern, solange angehakt. */
  let leise = $state(false);
  /** Höhe der Kopfzeile: Die Werkzeugleiste klebt direkt darunter, auch wenn der Kopf umbricht (Schritt 12d+). */
  let kopfhoehe = $state(56);
  // Auf breiten Fenstern stehen die Angaben neben dem Text (0.6.11). Gemessen
  // wird der Platz der Seite, nicht des Fensters: In einer geteilten Ansicht ist er halb so groß.
  let platz = $state(0);
  function miss(knoten: HTMLElement) {
    if (typeof ResizeObserver === "undefined") return;
    const b = new ResizeObserver(() => (platz = knoten.clientWidth));
    b.observe(knoten);
    return { destroy: () => b.disconnect() };
  }
  const weit = $derived(platz >= 86 * (parseFloat(getComputedStyle(document.documentElement).fontSize) || 16));
  let kopf = $state<HTMLElement | null>(null);
  $effect(() => {
    const k = kopf;
    if (!k || typeof ResizeObserver === "undefined") return;
    const beobachter = new ResizeObserver(() => (kopfhoehe = k.offsetHeight));
    beobachter.observe(k);
    return () => beobachter.disconnect();
  });
  let speicherfehler = $state<string | null>(null);
  // Eine Zeile, deren Zeit der Kern nicht lesen konnte, ist rot markiert (B-29).
  let konflikt = $state(false);
  let gespeichertStand = $state("");
  /** Der Stand, der zuletzt sicher als Entwurf abgelegt wurde (0.6.10). */
  let entwurfStand = $state("");
  /** Beim Öffnen lag schon ein Entwurf da, mit dem es weitergeht. */
  let fortgesetzt = $state(false);
  /** Die Absätze, aus denen der Quelltext entstand. */
  let vorQuelltext = $state.raw<Entwurf["absaetze"] | null>(null);
  /** Rettungsentwürfe, über die noch nicht entschieden ist, der älteste zuerst. Gefragt wird nach dem ersten. */
  let offene = $state.raw<string[]>([]);
  /** Passt er zur Datei, lässt er sich einfach wiederherstellen. Hat sich die
      Datei inzwischen geändert, wird verglichen, verworfen wird nichts. */
  const passt = $derived(offene.length > 0 && (JSON.parse(offene[0]) as Entwurf).basis === e?.basis);
  const wiederherstellbar = $derived(passt ? offene[0] : null);
  const konfliktEntwurf = $derived(passt ? null : (offene[0] ?? null));
  /** Nach „Beide behalten“: die neu angelegte Kopie. */
  let kopie = $state<{ kennung: string; titel: string } | null>(null);
  let merkUhrEntwurf: ReturnType<typeof setTimeout> | undefined;
  /** Hält den ungespeicherten Stand kurz nach der letzten Änderung fest. */
  function haltefest() {
    clearTimeout(merkUhrEntwurf);
    merkUhrEntwurf = setTimeout(() => void rette(), 400);
  }
  /**
   * Hält fest, was jetzt nirgends sonst steht: die Entwürfe, nach denen noch
   * gefragt wird, und den ungespeicherten Stand. Gibt es beides nicht, ist
   * auch kein Rettungsentwurf mehr nötig.
   */
  async function rette(): Promise<boolean> {
    clearTimeout(merkUhrEntwurf);
    // Solange unbekannt ist, was in der Rettungsdatei steht, wird sie nicht überschrieben.
    if (rettungUnlesbar && !(await leseRettung())) return false;
    const jetzt = e ? stand() : "";
    const paket = packeEntwuerfe([...offene, ...(jetzt !== gespeichertStand ? [jetzt] : [])]);
    const tun = async () => (paket === null ? vergissEntwurf(bereich, kennung) : merkeEntwurf(bereich, kennung, paket));
    return nacheinander(`entwurf:${bereich}:${kennung}`, tun).then(
      () => {
        entwurfStand = jetzt;
        // Nur beim ersten Mal und am Ende ändert sich die Liste „Angefangen“.
        if (angefangen.hat(bereich, kennung) !== (paket !== null)) void angefangen.lade(bereich);
        if (status === "fehler" && !konflikt && !speicherfehler) status = "ungespeichert";
        return true;
      },
      () => {
        if (stand() !== gespeichertStand) status = "fehler";
        return false;
      },
    );
  }
  /** Im Datenordner liegt noch ein Entwurf, der nicht mehr zu dem passt, was hier steht (0.6.11). */
  const entwurfUeberholt = () => entwurfStand !== "" && entwurfStand !== stand();
  /** Die Rettungsdatei ließ sich nicht lesen. */
  let rettungUnlesbar = $state(false);
  /** Schaut nach früheren Rettungsentwürfen. Liefert, ob sich die Datei lesen ließ. */
  async function leseRettung(): Promise<boolean> {
    try {
      // Frühere Fassungen hielten den Entwurf offen im Fenster fest. Er zieht
      // jetzt in den Datenordner um, wo er mitverschlüsselt wird.
      const alt = await holeEntwurf(bereich, kennung);
      let gefunden = zerlegeEntwuerfe(alt);
      const lokal = localStorage.getItem(ablage);
      if (lokal) {
        // Aus dem Fenster verschwindet er erst, wenn er sicher im Datenordner
        // liegt. Liegt dort schon ein anderer, bleiben beide (0.6.11).
        const beide = [...new Set([...gefunden, ...zerlegeEntwuerfe(lokal)])];
        const paket = packeEntwuerfe(beide);
        try {
          if (paket !== null && beide.length > gefunden.length) await merkeEntwurf(bereich, kennung, paket);
          localStorage.removeItem(ablage);
        } catch {
          // Dann bleibt er, wo er ist, und es wird trotzdem nach ihm gefragt.
        }
        gefunden = beide;
      }
      offene = [...new Set([...gefunden, ...offene])];
      rettungUnlesbar = false;
    } catch {
      rettungUnlesbar = true;
    }
    return !rettungUnlesbar;
  }
  let legtBeiseite = $state(false);
  /**
   * Der Ausweg bei einer beschädigten Rettungsdatei: Sie kommt beiseite und
   * bleibt erhalten. Lässt sie sich inzwischen lesen, wird stattdessen
   * nach ihren Entwürfen gefragt.
   */
  async function legeRettungBeiseite() {
    if (legtBeiseite) return;
    legtBeiseite = true;
    try {
      if (!(await leseRettung())) {
        const ort = await nacheinander(`entwurf:${bereich}:${kennung}`, () => legeEntwurfBeiseite(bereich, kennung));
        rettungUnlesbar = false;
        if (ort) z.melde(`Die beschädigte Rettungsdatei ist nicht gelöscht. Sie liegt jetzt hier: ${ort}`);
      }
      await rette();
    } catch (f) {
      z.melde(`Die Rettungsdatei ließ sich nicht beiseitelegen: ${fehlertext(f)}`, null, "fehler");
    } finally {
      legtBeiseite = false;
    }
  }
  /** Der Text eines Entwurfs zum Vergleichen. */
  const textVon = (x: Entwurf) => (x.quelltext !== null && x.quelltext !== undefined ? x.quelltext : x.absaetze.map((a) => a.text).join("\n\n"));
  let schreibfelder = $state<Record<number, Schreibfeld | undefined>>({});
  let quellfeld = $state<Schreibfeld | undefined>();

  // Was seit dem Öffnen nur für die Spielleitung war. Im Quelltext hängt das
  // Geheimnis am Text: Der Kern hält damit auch geheim, was ausgeschnitten,
  // gespeichert und erst danach wieder eingefügt wurde.
  let geheime = $state.raw<string[]>([]);
  /** Was nach dem letzten Speichern geheim ist, zum Anzeigen im Quelltext. */
  let geheimeJetzt = $state.raw<string[]>([]);
  function merkeGeheime(texte: string[]) {
    geheimeJetzt = texte;
    const neu = texte.filter((t) => t.trim() && !geheime.includes(t));
    if (neu.length) geheime = [...geheime, ...neu];
  }
  const anfang = (t: string) => {
    const eins = t.replace(/\s+/g, " ").trim();
    return eins.length > 70 ? `${eins.slice(0, 70)} …` : eins;
  };

  // ---------- Laden ----------

  function uebernimm(neu: Entwurf) {
    e = neu;
    bloecke = neu.absaetze.map((a) => block(a.id, a.text, a.nur_spielleitung, !!a.beitrag, a.freigabe ?? null));
    tagsText = neu.tags.join(", ");
    namenText = (neu.weitere_namen ?? []).join(", ");
    schlagworteText = (neu.schlagworte ?? []).join(", ");
    quelltext = bloecke.map((b) => b.text).join("\n\n");
    vorQuelltext = null;
    merkeGeheime(neu.absaetze.filter((a) => a.nur_spielleitung).map((a) => a.text));
    gespeichertStand = stand();
    merkeTitel(neu.titel);
  }

  $effect(() => {
    untrack(async () => {
      try {
        const [neu, u] = await Promise.all([ladeEntwurf(bereich, kennung), ladeWikiuebersicht(bereich)]);
        // Erst nach dem Rettungsentwurf schauen, dann lässt sich schreiben:
        // Sonst könnte das erste Getippte ihn ersetzen.
        await leseRettung();
        uebersicht = u;
        uebernimm(neu);
        beginneVerlauf();
        const alle = offene;
        offene = alle.filter((x) => x !== gespeichertStand);
        if (offene.length < alle.length) void rette();
        // Ein Entwurf zur selben Fassung: Genau dort geht es weiter (0.6.10).
        if (offene.length === 1 && passt) {
          const alt = JSON.parse(offene[0]) as Entwurf;
          offene = [];
          zeigeStand(alt, ausschnittVon(alt));
          entwurfStand = stand();
          fortgesetzt = true;
          status = "ungespeichert";
          beginneVerlauf();
        }
        formular = await ladeFormular(bereich, neu.typ);
      } catch (f) {
        ladefehler = fehlertext(f);
      }
    });
  });

  // Ändert sich der Text von außen (Strg+Z nach dem Leeren), lädt der Editor neu.
  let textstand = untrack(() => textstaende[`${bereich}:${kennung}`] ?? 0);
  $effect(() => {
    const jetzt = textstaende[`${bereich}:${kennung}`] ?? 0;
    if (jetzt === textstand) return;
    textstand = jetzt;
    untrack(() => void neuLaden());
  });

  // Die Felder hängen an der Kategorie.
  let geladenFuer = "";
  $effect(() => {
    const typ = e?.typ;
    if (!typ || typ === geladenFuer) return;
    if (!geladenFuer) {
      geladenFuer = typ;
      return;
    }
    geladenFuer = typ;
    ladeFormular(bereich, typ).then(
      (f) => (formular = f),
      () => {},
    );
  });

  // ---------- Aus dem Zwischenspeicher einer Kampagne (0.6.9) ----------

  /** Angehängt, aber noch nicht gespeichert. `stand` ist der Editor kurz danach. */
  /** Mehrere nacheinander gehören zusammen: Gespeichert oder verworfen werden sie gemeinsam (0.6.11). */
  let wartet = $state.raw<{ ms: Mitbringsel[]; stand: string; bloecke: number[] } | null>(null);
  $effect(() => {
    const m = e ? mitbringsel.get(bearbeitungsseite(bereich, kennung)) : undefined;
    if (!m) return;
    untrack(() => {
      mitbringsel.delete(bearbeitungsseite(bereich, kennung));
      if (modus === "quelltext") return void z.melde("Der Editor zeigt gerade den Quelltext. Wechsle zu den Absätzen und übernimm das Ereignis noch einmal.");
      const { weitere = [], ...erstes } = m;
      const schluessel: number[] = [];
      for (const x of [erstes, ...weitere]) {
        const neu = block(null, x.text, x.geheim && !x.neu);
        bloecke = x.neu ? [neu] : [...bloecke.filter((b) => b.text.trim() || b.id), neu];
        // Ein neuer Artikel ist bis zum Speichern geheim. Danach gilt der Schalter (0.6.11).
        if (x.neu) e!.nur_spielleitung = x.geheim;
        schluessel.push(neu.schluessel);
        if (x.aus) merkeEreignis(bereich, kennung, x.aus.kampagne, x.aus.ereignis, x.text);
      }
      wartet = { ms: [...(wartet?.ms ?? []), erstes, ...weitere], stand: stand(), bloecke: [...(wartet?.bloecke ?? []), ...schluessel] };
    });
  });
  async function behalteMitgebrachtes() {
    const w = wartet;
    if (!w) return;
    wartet = null;
    // Erst wenn der Artikel gespeichert ist, wird abgehakt: dann alle, sonst keines.
    if (await speichereAlles(false)) for (const m of w.ms) await m.onfertig().catch(() => {});
    else wartet = wartet ?? w;
  }
  async function verwirfMitgebrachtes() {
    const w = wartet;
    if (!w) return;
    bloecke = bloecke.filter((b) => !w.bloecke.includes(b.schluessel));
    wartet = null;
    vergissEreignisse(bereich, kennung);
    if (w.ms.some((m) => m.neu)) await loesche();
  }

  // ---------- Was gespeichert wird ----------

  const liste = (text: string) =>
    text
      .split(",")
      .map((t) => t.trim())
      .filter(Boolean);

  function nutzlast(): Entwurf {
    const x = e!;
    return {
      ...x,
      tags: liste(tagsText),
      weitere_namen: liste(namenText),
      schlagworte: liste(schlagworteText),
      absaetze: bloecke.map((b) => ({ id: b.id, text: b.text, nur_spielleitung: b.nur_spielleitung, freigabe: b.freigabe, beitrag: b.beitrag })),
      quelltext: modus === "quelltext" ? quelltext : null,
      geheime_texte: modus === "quelltext" ? geheime : [],
      vor_quelltext: modus === "quelltext" ? vorQuelltext : null,
      namen: {},
    };
  }
  const stand = () => (e ? JSON.stringify(nutzlast()) : "");

  // ---------- Speichern ----------

  let laeuft = false;
  let nochmal = false;
  let lauf: Promise<void> = Promise.resolve();

  function speichere(erzwingen = false): Promise<void> {
    if (laeuft) {
      nochmal = true;
      return lauf;
    }
    lauf = schreibe(erzwingen);
    return lauf;
  }

  /** Speichert alles, was jetzt dasteht, auch wenn gerade schon eins läuft. */
  async function speichereAlles(hakeNach = true): Promise<boolean> {
    for (let i = 0; i < 5; i++) {
      await (laeuft ? lauf : speichere());
      if (!laeuft && stand() === gespeichertStand) {
        // Ereignisse, die mit einem Entwurf hereinkamen, stehen jetzt im Artikel (0.6.13).
        if (!hakeNach) vergissEreignisse(bereich, kennung);
        else if (await hakeGemerkteAb(bereich, kennung, textVon(nutzlast()))) z.melde("Gespeichert. Das Ereignis steht jetzt unter „Im Wiki“.");
        return true;
      }
      if (status === "fehler") break;
    }
    // Wenigstens der Entwurf ist auf dem letzten Stand.
    if (e) await rette();
    return false;
  }

  /** Legt den Entwurf ab, ohne den Artikel zu ändern. */
  async function sichereEntwurf(): Promise<boolean> {
    await (laeuft ? lauf : undefined);
    if (stand() === entwurfStand || (stand() === gespeichertStand && !entwurfUeberholt())) return true;
    await rette();
    return stand() === entwurfStand;
  }

  // Beim Verlassen der Seite und beim Schließen kommt der Stand in den
  // Entwurf. Im Artikel steht er erst mit „Fertig“ (0.6.10).
  /** Der Stand, mit dem der Artikel in den Papierkorb kam. */
  let geloeschtBei: string | null = null;
  /** Der Editor ist zu; Rückgängig wirkt dann auf den gespeicherten Artikel. */
  let zu = false;
  const abmelden = ungespeichert.melde(getContext<number>("tab") ?? 0, {
    name: () => `Artikel „${e?.titel ?? ""}“`,
    // Auch wer alles zurückgeändert hat, muss den alten Entwurf noch loswerden (0.6.11).
    offen: () => !!e && !(wartet && stand() === wartet.stand) && stand() !== geloeschtBei && stand() !== entwurfStand && (stand() !== gespeichertStand || entwurfUeberholt()),
    sichere: sichereEntwurf,
    still: true,
  });
  onDestroy(() => {
    // Nichts angefasst und nicht gespeichert: Ein eigens angelegter Artikel geht wieder.
    if (wartet?.ms.some((m) => m.neu) && stand() === wartet.stand) void loescheArtikel(bereich, kennung).then(() => ladeUebersicht(bereich)).catch(() => {});
    zu = true;
    abmelden();
    clearTimeout(merkUhrEntwurf);
    clearTimeout(merkUhr);
  });

  /** Der Haupttext, wie er im Wiki steht, ist geleert oder ganz ersetzt: Keiner seiner Absätze ist noch da. */
  function hauptWeg(last: Entwurf): boolean {
    if (last.quelltext !== null && last.quelltext !== undefined) return false;
    let alt: Entwurf["absaetze"];
    try {
      alt = (JSON.parse(gespeichertStand) as Entwurf).absaetze.filter((a) => !a.beitrag && a.text.trim());
    } catch {
      return false;
    }
    const jetzt = new Set(last.absaetze.filter((a) => !a.beitrag).map((a) => a.id));
    return alt.length > 0 && !alt.some((a) => a.id && jetzt.has(a.id));
  }

  async function schreibe(erzwingen: boolean) {
    if (!e) return;
    const last = nutzlast();
    const json = JSON.stringify(last);
    if (json === gespeichertStand && !erzwingen) {
      status = "gespeichert";
      // Steht wieder da, was im Wiki steht, ist ein älterer Entwurf überholt (0.6.11).
      if (entwurfUeberholt()) await rette();
      return;
    }
    const gesendet = bloecke.map((b) => b.schluessel);
    laeuft = true;
    status = "speichert";
    try {
      // Bleibt vom bisherigen Haupttext kein Absatz stehen, kommt er vorher in den Papierkorb (0.6.11).
      if (hauptWeg(last)) await sichereArtikeltext(bereich, kennung);
      const g = await speichereEntwurf(bereich, last, erzwingen, leise && z.darfVerwalten);
      // Steht hier genau der letzte Schritt, ändert das Speichern nur seine Angaben.
      if (merkUhr !== undefined && stand() === json) halteSchrittFest(json);
      const imSchritt = verlauf[schritt] === stand();
      e.basis = g.basis;
      // Neue Absätze behalten ihre ID beim nächsten Speichern.
      gesendet.forEach((s, i) => {
        const b = bloecke.find((x) => x.schluessel === s);
        if (b && b.id === null && g.ids[i]) b.id = g.ids[i];
      });
      // Nicht festgeschriebene Schlagworte hat das Skript neu vorgeschlagen.
      const worte = last.schlagworte_fest ? last.schlagworte : (g.schlagworte ?? last.schlagworte);
      if (!e.schlagworte_fest && worte && liste(schlagworteText).join(",") === (last.schlagworte ?? []).join(",")) {
        schlagworteText = worte.join(", ");
      }
      if (g.geheime_texte) merkeGeheime(g.geheime_texte);
      if (JSON.stringify(vorQuelltext) === JSON.stringify(last.vor_quelltext ?? null)) vorQuelltext = null;
      fortgesetzt = false;
      gespeichertStand = JSON.stringify({ ...last, vor_quelltext: null, geheime_texte: last.quelltext === null ? [] : geheime, schlagworte: worte, basis: g.basis, absaetze: last.absaetze.map((a, i) => ({ ...a, id: a.id ?? g.ids[i] ?? null })) });
      if (imSchritt) verlauf[schritt] = stand();
      merkeTitel(last.titel);
      // Kategorie oder Unter-Kategorie gewechselt: Die Zahlen der Seitenleiste stimmen nicht mehr.
      if (g.verschoben) ladeUebersicht(bereich).catch(() => {});
      konflikt = false;
      fremd = null;
      speicherfehler = null;
      status = stand() === gespeichertStand ? "gespeichert" : "ungespeichert";
      if (status === "gespeichert") void rette();
      stosseLesenAn(bereich);
    } catch (f) {
      status = "fehler";
      konflikt = (f as KernFehler)?.art === "artikel_geaendert";
      speicherfehler = fehlertext(f);
    } finally {
      laeuft = false;
      if (nochmal) {
        nochmal = false;
        void speichere();
      }
    }
  }

  // Kurz nach jeder Änderung kommt der Stand in den Entwurf. Den Artikel
  // schreibt erst „Fertig“ oder Strg+S (0.6.10).
  $effect(() => {
    if (!e) return;
    const jetzt = stand();
    if (jetzt === gespeichertStand) {
      // Zurückgeändert: Der Entwurf von eben darf später nicht wiederkommen (0.6.11).
      if (untrack(() => entwurfStand !== "" && entwurfStand !== jetzt)) haltefest();
      return;
    }
    if (wartet) {
      if (jetzt === wartet.stand) return void untrack(() => (status = "ungespeichert"));
      // Ab hier schreibt man selbst weiter: Dann gehört es zum Entwurf.
    }
    untrack(() => {
      if (status !== "fehler") status = "ungespeichert";
      merkeSchritt(jetzt);
    });
    haltefest();
  });

  // Strg+S speichert nur den Editor, der vorn ist, nie einen in einem
  // verdeckten Tab oder in der anderen Hälfte (B-33, U-10).
  let anker = $state<HTMLElement | null>(null);
  function taste(ereignis: KeyboardEvent) {
    if (tasteAus(ereignis) !== "Strg+S" || !istVorn(anker)) return;
    ereignis.preventDefault();
    if (wartet) return void behalteMitgebrachtes();
    void speichere();
  }

  /** Holt den Artikel aus der Datei. Hat der Editor inzwischen selbst gespeichert, noch einmal. */
  async function holeFassung(): Promise<Entwurf> {
    for (;;) {
      while (laeuft) await lauf;
      const vorher = e?.basis;
      const neu = await ladeEntwurf(bereich, kennung);
      if (!laeuft && e?.basis === vorher) return neu;
    }
  }

  async function neuLaden() {
    try {
      const neu = await holeFassung();
      // Was hier nicht gespeichert ist, geht beim Neuladen nicht verloren: Es
      // steht danach zum Vergleich bereit.
      const mein = e && stand() !== gespeichertStand ? stand() : null;
      konflikt = false;
      fremd = null;
      speicherfehler = null;
      if (mein && neu.basis === e?.basis) {
        // In der Datei steht nichts Neues: Dann geht es hier einfach weiter.
        status = "ungespeichert";
        void rette();
        return;
      }
      status = "gespeichert";
      uebernimm(neu);
      // Schritte von vorher würden die geladene Fassung überschreiben.
      beginneVerlauf();
      if (mein && mein !== gespeichertStand) {
        offene = [...offene, mein];
        void rette();
      }
    } catch (f) {
      speicherfehler = fehlertext(f);
    }
  }

  // Kommt über den Abgleich eine neue Fassung von einem anderen Gerät,
  // sagt der Editor es sofort und nicht erst beim Speichern (0.4.3).
  let fremd = $state<"neu" | "weg" | null>(null);
  async function pruefeFassung() {
    if (!e || laeuft || konflikt) return;
    const meine = e.basis;
    const jetzt = await ladeBasis(bereich, kennung).catch(() => undefined);
    // Hat der Editor inzwischen selbst gespeichert, sagt die Antwort nichts.
    if (jetzt === undefined || laeuft || e?.basis !== meine) return;
    fremd = jetzt === null ? "weg" : jetzt !== meine ? "neu" : null;
  }
  onMount(() => {
    const ab = hoere<null>("arbeitsbereiche", () => void pruefeFassung());
    return () => void ab?.then((f) => f?.()).catch(() => {});
  });

  /** Über den ersten Entwurf ist entschieden. Gibt es noch einen, folgt die Frage danach. */
  function entschieden() {
    offene = offene.slice(1);
    void rette();
  }

  /** Einem Entwurf ohne eigene Wahl gilt der Ausschnitt aus der Datei, sofern das Bild dasselbe ist. */
  const ausschnittVon = (alt: Entwurf) => (alt.bildmitte_neu || !e || alt.bild !== e.bild ? {} : { bildmitte: e.bildmitte ?? null });

  /**
   * Zeigt einen früheren Stand des Editors, und zwar in der Ansicht, in der er
   * entstand. Im Quelltext stehen Änderungen nur dort, in den Absätzen nur
   * da: In der anderen Ansicht fehlten sie.
   */
  function zeigeStand(alt: Entwurf, dazu: Partial<Entwurf>) {
    e = { ...alt, ...dazu, basis: e!.basis, namen: e!.namen };
    bloecke = alt.absaetze.map((a) => block(a.id, a.text, a.nur_spielleitung, !!a.beitrag, a.freigabe ?? null));
    tagsText = alt.tags.join(", ");
    namenText = (alt.weitere_namen ?? []).join(", ");
    schlagworteText = (alt.schlagworte ?? []).join(", ");
    const roh = alt.quelltext ?? null;
    modus = roh === null ? "bloecke" : "quelltext";
    quelltext = roh ?? bloecke.map((b) => b.text).join("\n\n");
    vorQuelltext = alt.vor_quelltext ?? null;
    const geheim = (alt.geheime_texte ?? []).filter((t) => !geheime.includes(t));
    if (geheim.length) geheime = [...geheime, ...geheim];
    aktiv = null;
  }

  /** Übernimmt den Entwurf auf den Stand der Datei; das nächste Speichern schreibt ihn. */
  function entwurfUebernehmen() {
    if (!offene.length || !e) return;
    const alt = JSON.parse(offene[0]) as Entwurf;
    // Was gerade dasteht, bleibt als Schritt zum Zurücknehmen.
    halteSchrittFest(stand());
    zeigeStand(alt, ausschnittVon(alt));
    entschieden();
  }

  /** Legt den Entwurf als eigenen Artikel mit „(Entwurf)“ im Titel an; die Datei bleibt, wie sie ist. */
  async function beideBehalten() {
    if (!konfliktEntwurf || !e) return;
    const alt = JSON.parse(konfliktEntwurf) as Entwurf;
    try {
      const titel = `${alt.titel} (Entwurf)`;
      const neueKennung = await legeArtikelAn(bereich, titel, alt.typ, alt.unter);
      const frisch = await ladeEntwurf(bereich, neueKennung);
      await speichereEntwurf(bereich, {
        ...alt,
        kennung: neueKennung,
        basis: frisch.basis,
        bildmitte_neu: !!alt.bildmitte,
        titel,
        absaetze: alt.absaetze.map((a) => ({ ...a, id: null })),
        namen: {},
      });
      entschieden();
      stosseLesenAn(bereich);
      kopie = { kennung: neueKennung, titel };
      ladeUebersicht(bereich).catch(() => {});
    } catch (f) {
      speicherfehler = fehlertext(f);
    }
  }

  async function fertig() {
    if (wartet) await behalteMitgebrachtes();
    if (await speichereAlles()) z.flaeche.zeige(artikelseite(bereich, kennung));
  }

  // ---------- Rückgängig im Editor ----------

  let verlauf: string[] = [];
  let schritt = 0;
  let merkUhr: ReturnType<typeof setTimeout> | undefined;
  let kannZurueck = $state(false);
  let kannWieder = $state(false);

  /** Der Verlauf beginnt mit dem, was jetzt dasteht. */
  function beginneVerlauf() {
    clearTimeout(merkUhr);
    merkUhr = undefined;
    verlauf = [stand()];
    schritt = 0;
    kannZurueck = false;
    kannWieder = false;
  }

  /** Hält einen Stand fest, sobald eine Weile nichts geändert wurde. */
  function merkeSchritt(jetzt: string) {
    clearTimeout(merkUhr);
    merkUhr = undefined;
    // Nach einem Sprung und nach dem Speichern steht hier noch derselbe Schritt.
    if (verlauf[schritt] === jetzt) return;
    merkUhr = setTimeout(() => halteSchrittFest(jetzt), 700);
  }

  function halteSchrittFest(jetzt: string) {
    clearTimeout(merkUhr);
    merkUhr = undefined;
    if (verlauf[schritt] === jetzt) return;
    verlauf = [...verlauf.slice(0, schritt + 1), jetzt].slice(-(SCHRITTE + 1));
    schritt = verlauf.length - 1;
    kannZurueck = schritt > 0;
    kannWieder = false;
  }

  function springe(richtung: -1 | 1) {
    // Frisch Getipptes wird erst zum eigenen Schritt.
    if (merkUhr !== undefined) halteSchrittFest(stand());
    const ziel = schritt + richtung;
    if (ziel < 0 || ziel >= verlauf.length) return;
    schritt = ziel;
    const alt = JSON.parse(verlauf[ziel]) as Entwurf;
    // Der Ausschnitt kann schon gespeichert sein: Dann muss auch der alte wieder in die Datei.
    const anders = alt.bild !== e!.bild || JSON.stringify(alt.bildmitte ?? null) !== JSON.stringify(e!.bildmitte ?? null);
    const bildmitte_neu = !!alt.bildmitte_neu || !!e!.bildmitte_neu || anders;
    zeigeStand(alt, { bildmitte_neu });
    // Fingerabdruck und Namen sind die von jetzt: So ist es derselbe Schritt und kein neuer.
    verlauf[schritt] = stand();
    kannZurueck = schritt > 0;
    kannWieder = schritt < verlauf.length - 1;
  }

  // ---------- Absätze ----------

  // Formatierte Ansicht: das HTML der Absätze, die gerade nicht bearbeitet werden.
  $effect(() => {
    const fehlt = bloecke.filter((b) => b.schluessel !== aktiv && b.text.trim() && !(b.text in html)).map((b) => b.text);
    if (fehlt.length === 0) return;
    ladeVorschau(bereich, fehlt).then(
      (liste) => {
        const neu = { ...html };
        fehlt.forEach((t, i) => (neu[t] = liste[i] ?? ""));
        html = neu;
      },
      () => {},
    );
  });

  // ---------- Verweis-Vorschläge ----------

  let vorschlaege = $state<Vorschlaege | null>(null);
  /** Die Texte, zu denen die Vorschläge gehören. */
  let vorschlagTexte = $state<string[]>([]);
  let menue = $state<{ v: Vorschlag; x: number; y: number; mitAusnahme: boolean } | null>(null);

  $effect(() => {
    if (modus !== "bloecke") return;
    const texte = bloecke.map((b) => b.text);
    // Erst nach einer kurzen Ruhe, also wenn ein Absatz verlassen ist.
    if (aktiv !== null) return;
    const uhr = setTimeout(() => {
      Promise.resolve(ladeVorschlaege(bereich, kennung, texte)).then(
        (v) => {
          vorschlaege = v ?? null;
          vorschlagTexte = texte;
          if (v) verlinkeEingefuegtes(v, texte);
        },
        () => {},
      );
    }, 400);
    return () => clearTimeout(uhr);
  });

  /** Das HTML eines Absatzes mit markierten Namen, wenn es noch zum Text passt. */
  function markiert(i: number, b: Block): string | null {
    const h = vorschlaege?.html[String(i)];
    return h !== undefined && vorschlagTexte[i] === b.text ? h : null;
  }

  function vorschlagAus(ereignis: MouseEvent): Vorschlag | null {
    const stelle = (ereignis.target as HTMLElement | null)?.closest?.("[data-vorschlag]") as HTMLElement | null;
    if (!stelle || !vorschlaege) return null;
    return vorschlaege.vorschlaege.find((v) => String(v.nr) === stelle.dataset.vorschlag) ?? null;
  }

  /** Ein Klick auf einen markierten Namen: Verweis setzen oder wählen lassen. */
  function klickeVorschlag(ereignis: MouseEvent, mitAusnahme: boolean): boolean {
    const v = vorschlagAus(ereignis);
    if (!v) return false;
    ereignis.preventDefault();
    ereignis.stopPropagation();
    if (v.ziele.length === 1 && !mitAusnahme) nimmVorschlag(v, v.ziele[0]);
    else menue = { v, x: ereignis.clientX, y: ereignis.clientY, mitAusnahme };
    return true;
  }

  // ---------- Eingefügten Text umwandeln ----------

  /** Blöcke aus eingefügtem Text, deren Namen gleich verlinkt werden. */
  let autoVerlinken = new Set<number>();

  /** Mehrere Absätze oder Kanka-Verweise: umwandeln und gleich in Blöcke teilen. */
  function einfuegenIn(schluessel: number, roh: string, html: string | null): string | null {
    const text = einfuegetext(roh, html);
    if (!lohntAufbau(text)) return text === roh ? null : text;
    const umgewandelt = bereiteVor(text, (k) => e?.namen?.[k] ?? null);
    // Im Fließtext bleibt alles in einem Block, und man schreibt weiter.
    if (fliesst) return umgewandelt;
    // Nach dem Einfügen wird der Block verlassen: Er teilt sich in Absätze,
    // die Namen darin werden verlinkt.
    autoVerlinken.add(schluessel);
    setTimeout(() => {
      if (aktiv === schluessel) verlasse(schluessel);
    });
    return umgewandelt;
  }

  /** Setzt in den eingefügten Absätzen je Artikel den ersten Verweis. */
  function verlinkeEingefuegtes(v: Vorschlaege, texte: string[]) {
    if (autoVerlinken.size === 0) return;
    const absaetze = new Set(bloecke.map((b, i) => (autoVerlinken.has(b.schluessel) ? i : -1)).filter((i) => i >= 0));
    autoVerlinken = new Set();
    if (absaetze.size === 0) return;
    const schon = [...bloecke.filter((_, i) => !absaetze.has(i)).map((b) => b.text).join("\n").matchAll(/\]\(artikel:([a-z0-9]+)\)/g)].map((m) => m[1]);
    const nimm = ersteFundstellen(v.vorschlaege, absaetze, schon);
    // Von hinten nach vorn, damit die Stellen davor gültig bleiben.
    nimm.sort((a, b) => b.absatz - a.absatz || b.start - a.start);
    for (const x of nimm) {
      const b = bloecke[x.absatz];
      if (!b || texte[x.absatz] !== b.text) continue;
      b.text = ersetzeBytes(b.text, x.start, x.ende, `[${x.text}](artikel:${x.ziele[0].kennung})`);
      if (e) e.namen = { ...e.namen, [x.ziele[0].kennung]: x.ziele[0].titel };
    }
    if (nimm.length) z.melde(nimm.length === 1 ? "Eingefügt, 1 Name verlinkt." : `Eingefügt, ${nimm.length} Namen verlinkt. Je Artikel nur die erste Stelle.`);
  }

  function nimmVorschlag(v: Vorschlag, ziel: Kurz) {
    menue = null;
    const b = bloecke[v.absatz];
    if (!b || vorschlagTexte[v.absatz] !== b.text) return;
    b.text = ersetzeBytes(b.text, v.start, v.ende, `[${v.text}](artikel:${ziel.kennung})`);
    if (e) e.namen = { ...e.namen, [ziel.kennung]: ziel.titel };
    z.melde(`Verweis auf „${ziel.titel}“ gesetzt.`);
  }

  async function nieVorschlagen(v: Vorschlag) {
    menue = null;
    try {
      const l = await ladeVerlinkung(bereich);
      await speichereVerlinkung(bereich, { ...l, ausnahmen: [...(l.ausnahmen ?? []), v.text] });
      vorschlaege = vorschlaege && { ...vorschlaege, vorschlaege: vorschlaege.vorschlaege.filter((x) => x.nr !== v.nr) };
      vorschlagTexte = [];
      bloecke = [...bloecke];
      z.melde(`„${v.text}“ wird nicht mehr vorgeschlagen. Ändern lässt sich das auf der Seite „Verlinkung“.`);
    } catch (f) {
      z.melde(`Das ging nicht: ${fehlertext(f)}`, null, "fehler");
    }
  }

  /** Zerlegt Text an Leerzeilen in Absätze, außer in Codeblöcken. */
  function zerlege(text: string): string[] {
    const teile: string[] = [];
    let jetzt: string[] = [];
    let zaun: string | null = null;
    for (const zeile of text.split("\n")) {
      const z = /^ {0,3}(`{3,}|~{3,})/.exec(zeile);
      if (zaun) {
        jetzt.push(zeile);
        if (zeile.trim().startsWith(zaun)) zaun = null;
      } else if (zeile.trim() === "") {
        if (jetzt.length) teile.push(jetzt.join("\n"));
        jetzt = [];
      } else {
        if (z) zaun = z[1];
        jetzt.push(zeile);
      }
    }
    if (jetzt.length) teile.push(jetzt.join("\n"));
    return teile;
  }

  /** Nach dem Bearbeiten: Leerzeilen teilen den Block, ein leerer verschwindet. */
  function verlasse(schluessel: number) {
    if (aktiv !== schluessel) return;
    aktiv = null;
    const i = bloecke.findIndex((b) => b.schluessel === schluessel);
    if (i < 0) return;
    const b = bloecke[i];
    if (fliesst && b.text.trim()) return;
    const teile = zerlege(b.text);
    if (teile.length === 0) bloecke.splice(i, 1);
    else if (teile.length > 1 || teile[0] !== b.text) {
      const neue = teile.slice(1).map((t) => block(null, t, b.nur_spielleitung, false, b.freigabe));
      if (autoVerlinken.has(schluessel)) neue.forEach((n) => autoVerlinken.add(n.schluessel));
      bloecke.splice(i, 1, { ...b, text: teile[0] }, ...neue);
    }
  }

  function neuerBlock(an: number) {
    const b = block(null, "");
    fliessroh = "";
    bloecke.splice(an, 0, b);
    aktiv = b.schluessel;
  }

  function verschiebe(i: number, um: -1 | 1) {
    const j = i + um;
    if (j < 0 || j >= bloecke.length) return;
    const [b] = bloecke.splice(i, 1);
    bloecke.splice(j, 0, b);
  }

  function entferne(i: number) {
    bloecke.splice(i, 1);
    aktiv = null;
  }

  /**
   * Wechselt zwischen formatierter Ansicht und Quelltext. Der Wechsel ist kein
   * eigener Schritt: Der jetzige Schritt gilt danach in der neuen Ansicht.
   */
  async function schalteModus() {
    const von = modus;
    // Der Kern rechnet den Stand durch, schreibt aber nichts (0.6.10):
    // Schlösser aus den Absätzen gelten auch im Quelltext, und auf dem
    // Rückweg bekommt jeder Absatz seine ID.
    aktiv = null;
    if (!e) return;
    try {
      let vorher = stand();
      let neu = await probiereEntwurf(bereich, nutzlast());
      // Wer inzwischen weitergeschrieben hat, verliert nichts.
      while (stand() !== vorher) {
        vorher = stand();
        neu = await probiereEntwurf(bereich, nutzlast());
      }
      if (modus !== von) return;
      const unveraendert = vorher === gespeichertStand;
      merkeGeheime(neu.absaetze.filter((a) => a.nur_spielleitung).map((a) => a.text));
      if (von === "bloecke") {
        quelltext = bloecke.map((b) => b.text).join("\n\n");
        vorQuelltext = unveraendert ? null : neu.absaetze;
        modus = "quelltext";
      } else {
        bloecke = neu.absaetze.map((a) => block(a.id, a.text, a.nur_spielleitung, !!a.beitrag, a.freigabe ?? null));
        vorQuelltext = null;
        modus = "bloecke";
      }
      if (unveraendert) gespeichertStand = stand();
      verlauf[schritt] = stand();
      speicherfehler = null;
    } catch (f) {
      speicherfehler = fehlertext(f);
    }
  }

  const aktivesFeld = () => (modus === "quelltext" ? quellfeld : aktiv !== null ? schreibfelder[aktiv] : undefined);

  function werkzeug(art: Format) {
    const feld = aktivesFeld();
    if (feld) feld.formatiere(art);
    else z.melde("Klicke erst in einen Absatz.");
  }

  /** Die Taste eines Schreibkürzels für den Tooltip, etwa „ (Strg+I)“. */
  const kuerzel = (format: Format) => {
    const b = SCHREIBBEFEHLE.find((x) => x.format === format);
    const t = b ? tasteFuer(b, z.kuerzel) : "";
    return t ? ` (${t})` : "";
  };

  /** Die Überschriften-Auswahl in der Werkzeugleiste (Schritt 12d+). */
  let stufenwahl = $state(false);
  const STUFENWAHL: { format: Format; name: string; klasse: string }[] = [
    { format: "ueberschrift1", name: "Überschrift 1", klasse: "h2" },
    { format: "ueberschrift2", name: "Überschrift 2", klasse: "h3" },
    { format: "ueberschrift3", name: "Überschrift 3", klasse: "h4" },
    { format: "normal", name: "Normaler Text", klasse: "p" },
  ];
  function waehleStufe(format: Format) {
    stufenwahl = false;
    werkzeug(format);
  }

  /** Setzt eine Trennlinie als eigenen Absatz hinter den gerade bearbeiteten (sonst ans Ende). */
  function trennlinie() {
    if (modus === "quelltext") {
      quellfeld?.fuegeEin("\n\n---\n\n");
      return;
    }
    if (fliesst) {
      const feld = aktivesFeld();
      if (feld) feld.fuegeEin("\n---\n");
      else z.melde("Klicke erst in den Text.");
      return;
    }
    const i = aktiv !== null ? bloecke.findIndex((b) => b.schluessel === aktiv) : -1;
    const vorher = bloecke.length;
    // Beim Verlassen kann sich der Absatz teilen oder verschwinden: hinter das, was von ihm bleibt.
    if (aktiv !== null) verlasse(aktiv);
    const ziel = i < 0 ? bloecke.length : i + 1 + (bloecke.length - vorher);
    bloecke.splice(ziel, 0, block(null, "---"));
  }

  async function bild() {
    let feld = aktivesFeld();
    if (!feld) {
      neuerBlock(bloecke.length);
      await Promise.resolve();
    }
    try {
      const pfad = await waehleBild(bereich);
      if (!pfad) return;
      feld = aktivesFeld();
      const name = pfad.split("/").pop()?.replace(/\.[^.]+$/, "") ?? "Bild";
      feld?.fuegeEin(`![${name}](${pfad})`);
    } catch (f) {
      z.melde(`Das Bild ließ sich nicht einfügen: ${fehlertext(f)}`, null, "fehler");
    }
  }

  // ---------- Lebende Listen ----------

  /** Das offene Listenformular: wohin die Liste kommt und welcher Block sie schon ist. */
  let listenformular = $state<{ an: number; abfrage: Abfrage; schluessel: number | null } | null>(null);

  function neueListe() {
    const i = aktiv === null ? -1 : bloecke.findIndex((b) => b.schluessel === aktiv);
    listenformular = { an: i < 0 ? bloecke.length : i + 1, abfrage: {}, schluessel: null };
  }

  async function bearbeiteListe(b: Block) {
    let abfrage: Abfrage = {};
    try {
      abfrage = await listenabfrage(b.text);
    } catch (f) {
      z.melde(`Die Liste ist nicht lesbar und beginnt neu: ${fehlertext(f)}`, null, "fehler");
    }
    listenformular = { an: bloecke.indexOf(b), abfrage, schluessel: b.schluessel };
  }

  async function listeFertig(abfrage: Abfrage) {
    const ziel = listenformular;
    listenformular = null;
    if (!ziel) return;
    const text = await listenblock(abfrage);
    if (modus === "quelltext") {
      quelltext = quelltext.trimEnd() ? `${quelltext.trimEnd()}\n\n${text}` : text;
      return;
    }
    const vorhanden = bloecke.find((b) => b.schluessel === ziel.schluessel);
    if (vorhanden) vorhanden.text = text;
    else bloecke.splice(Math.min(ziel.an, bloecke.length), 0, block(null, text));
    aktiv = null;
  }

  /** Verweisziele im ganzen Text, für den Hinweis „schon verlinkt“. */
  const verlinkt = $derived(
    [...(modus === "quelltext" ? quelltext : bloecke.map((b) => b.text).join("\n")).matchAll(/\]\(artikel:([a-z0-9]+)\)/g)].map((m) => m[1]),
  );

  /** Legt einen neuen Artikel in derselben Kategorie an, zum Verlinken. */
  /** Orte für per @ neu angelegte Artikel: der des Artikels zuerst, dann alle Kategorien und Unter-Kategorien. */
  const neuziele = $derived.by<Neuziel[]>(() => {
    if (!e || !uebersicht) return [];
    const alle: Neuziel[] = uebersicht.kategorien.flatMap((k) => [
      { typ: k.kennung, unter: null, name: k.name },
      ...k.unter.map((u) => ({ typ: k.kennung, unter: u.name, name: `${k.name} › ${u.name}` })),
    ]);
    const vorn = (z: Neuziel) => (z.typ === e!.typ ? (z.unter === (e!.unter || null) ? 0 : 1) : 2);
    return alle.map((z, i) => [z, i] as const).sort((a, b) => vorn(a[0]) - vorn(b[0]) || a[1] - b[1]).map(([z]) => z);
  });

  async function legeNeuAn(titel: string, ziel: Neuziel | null): Promise<Kurz | null> {
    if (!e) return null;
    try {
      const neu = await legeArtikelAn(bereich, titel, ziel?.typ ?? e.typ, ziel?.unter ?? null);
      merkeAnlegen(neu, titel);
      ladeUebersicht(bereich).catch(() => {});
      stosseLesenAn(bereich);
      z.melde(`„${titel}“ ist angelegt.`);
      return { kennung: neu, titel } as Kurz;
    } catch (f) {
      z.melde(`Der Artikel ließ sich nicht anlegen: ${fehlertext(f)}`, null, "fehler");
      return null;
    }
  }

  function merkeAnlegen(neu: string, titel: string) {
    let eintrag = "";
    z.verlauf.merke({
      name: `Artikel „${titel}“ angelegt`,
      zurueck: async () => {
        eintrag = await loescheArtikel(bereich, neu);
        stosseLesenAn(bereich);
      },
      wieder: async () => {
        await holeAusPapierkorb(eintrag);
        stosseLesenAn(bereich);
      },
    });
  }

  // ---------- Kopf ----------

  const kategorie = $derived(uebersicht?.kategorien.find((k) => k.kennung === e?.typ) ?? null);
  const neuesterStand = $derived(formular?.staende.at(-1) ?? null);
  const felddefs = $derived(formular?.felder ?? []);
  const weitere = $derived(e ? e.felder.filter((f) => !felddefs.some((d) => d.kennung === f.kennung) && f.werte.length > 0) : []);
  const kalender = $derived(e?.kalender ?? uebersicht?.standardkalender ?? null);

  function feld(kennung: string) {
    let f = e!.felder.find((x) => x.kennung === kennung);
    if (!f) {
      e!.felder.push({ kennung, werte: [] });
      f = e!.felder[e!.felder.length - 1];
    }
    return f;
  }
  const leererWert = (geheim = false): Werteingabe => ({ wert: "", rolle: null, von: null, bis: null, nur_spielleitung: geheim });

  /** Eine Mitgliedschaft: ein Verweis auf Organisationen. Sie trägt den Haken „Ehemalig“ (0.4.8). */
  const istMitgliedschaft = (d: Formularfeld) => d.art === "verweis" && d.ziel.includes("organisationen");
  /** Bei welchen Mitgliedschaften „Zeitraum angeben“ aufgeklappt ist. */
  let offeneZeiten = $state<Record<string, boolean>>({});
  const zeitraumtext = (w: Werteingabe) => (w.von || w.bis ? `Zeitraum: ${[w.von && `von ${w.von}`, w.bis && `bis ${w.bis}`].filter(Boolean).join(" ")}` : "Zeitraum angeben");

  /** Der Bildausschnitt gleich am Bild (0.4.8). */
  let ausschnittOffen = $state(false);
  /** Der volle Pfad des Bilds: Mit der Angabe aus dem Entwurf allein lädt es nicht (0.5.1). */
  let ausschnittbild = $state.raw<{ bild: string; pfad: string | null } | null>(null);
  $effect(() => {
    const bild = e?.bild;
    if (!ausschnittOffen || !bild) return;
    ladeBildpfad(bereich, bild)
      .catch(() => null)
      .then((pfad) => {
        if (e?.bild === bild) ausschnittbild = { bild, pfad };
      });
  });

  function setzeVerweis(d: Formularfeld, i: number, a: Kurz) {
    const f = feld(d.kennung);
    e!.namen[a.kennung] = a.titel;
    if (i < f.werte.length) f.werte[i].wert = a.kennung;
    else f.werte.push({ ...leererWert(d.geheim), wert: a.kennung });
  }

  async function zufall(welches: "von" | "bis") {
    if (!e) return;
    const jahr = (welches === "von" ? e.von : e.bis)?.trim();
    if (!jahr) {
      z.melde("Trag erst das Jahr ein, dann würfelt der Knopf Monat und Tag.");
      return;
    }
    if (!kalender) {
      z.melde("Wähle erst einen Kalender, damit Monate und Tage stimmen.");
      return;
    }
    try {
      // Der Tod nie vor der Geburt, die Geburt nie nach dem Tod (B-45).
      const datum = await zufallsdatum(bereich, kalender, jahr, welches === "bis" ? e.von : null, welches === "von" ? e.bis : null);
      if (welches === "von") e.von = datum;
      else e.bis = datum;
    } catch (f) {
      z.melde(fehlertext(f), null, "fehler");
    }
  }

  async function bildWaehlen() {
    try {
      const pfad = await waehleBild(bereich);
      if (pfad && e && pfad !== e.bild) {
        // Der alte Ausschnitt passt nicht zum neuen Bild.
        Object.assign(e, { bild: pfad, bildmitte: null, bildmitte_neu: true });
      }
    } catch (f) {
      z.melde(`Das Bild ließ sich nicht übernehmen: ${fehlertext(f)}`, null, "fehler");
    }
  }

  // ---------- Löschen ----------

  // ---------- Suchen und Ersetzen (Strg+H) ----------

  let ersetzenOffen = $state(false);
  let suchText = $state("");
  let durchText = $state("");
  let suchfeld = $state<HTMLInputElement | undefined>();
  /** Die Texte, in denen gesucht wird: im Quelltext der ganze Quelltext. */
  const suchtexte = () => (modus === "quelltext" ? [quelltext] : bloecke.map((b) => b.text));
  const stellen = $derived(ersetzenOffen ? ersetzstellen(suchtexte(), suchText) : []);
  /** Die ersten Stellen als Vorschau: Text davor, Fund, Text danach. */
  const vorschau = $derived(
    stellen.slice(0, 30).map((s) => {
      const t = suchtexte()[s.absatz] ?? "";
      return { s, vor: t.slice(Math.max(0, s.start - 40), s.start), fund: t.slice(s.start, s.ende), nach: t.slice(s.ende, s.ende + 40) };
    }),
  );

  let ersetzenRuf = untrack(() => z.ersetzenRuf);
  $effect(() => {
    const jetzt = z.ersetzenRuf;
    if (jetzt === ersetzenRuf) return;
    ersetzenRuf = jetzt;
    if (!z.darfVerwalten || z.flaeche.aktiveSeite !== bearbeitungsseite(bereich, kennung) || !istVorn(anker)) return;
    ersetzenOffen = true;
    queueMicrotask(() => (suchfeld?.focus(), suchfeld?.select()));
  });

  /** Setzt die Texte der Absätze (nach ihrem Schlüssel). */
  function setzeTexte(texte: Map<number, string>) {
    for (const b of bloecke) if (texte.has(b.schluessel)) b.text = texte.get(b.schluessel)!;
  }

  /**
   * Setzt nur die Absätze von `von` auf `nach`, die seither unverändert
   * sind. So nimmt Rückgängig genau das Ersetzen zurück, spätere Arbeit bleibt.
   * Ist der Editor zu, gilt das für den gespeicherten Artikel. Passt nichts
   * mehr, sagt ein Fehler das: Rückgängig meldet nur, was wirklich geschah.
   */
  async function tauscheTexte(von: Map<number, string>, nach: Map<number, string>) {
    const neuerText = (schluessel: number | undefined, text: string) => {
      const alt = schluessel === undefined ? undefined : von.get(schluessel);
      return alt !== undefined && alt.trim() === text.trim() && nach.get(schluessel!) !== alt ? nach.get(schluessel!)! : null;
    };
    let getauscht = 0;
    if (!zu && modus === "bloecke") {
      for (const b of bloecke) {
        const text = neuerText(b.schluessel, b.text);
        if (text === null) continue;
        b.text = text;
        getauscht++;
      }
    } else if (zu && (await holeEntwurf(bereich, kennung))) {
      // Der Editor ist zu, seine Arbeit liegt im Entwurf, zuletzt der jüngste (0.6.10).
      const alle = zerlegeEntwuerfe(await holeEntwurf(bereich, kennung));
      const letzter = JSON.parse(alle[alle.length - 1]) as Entwurf;
      const absaetze = letzter.absaetze.map((a, i) => {
        const text = neuerText(bloecke[i]?.schluessel, a.text);
        if (text === null) return a;
        getauscht++;
        return { ...a, text };
      });
      const paket = packeEntwuerfe([...alle.slice(0, -1), JSON.stringify({ ...letzter, absaetze })]);
      if (getauscht && paket) {
        await merkeEntwurf(bereich, kennung, paket);
        stosseTextAn(bereich, kennung);
      }
    } else if (zu) {
      const nachId = new Map(bloecke.map((b) => [b.id, b.schluessel]));
      const jetzt = await ladeEntwurf(bereich, kennung);
      const absaetze = jetzt.absaetze.map((a) => {
        const text = neuerText(a.id === null ? undefined : nachId.get(a.id), a.text);
        if (text === null) return a;
        getauscht++;
        return { ...a, text };
      });
      if (getauscht) {
        await speichereEntwurf(bereich, { ...jetzt, absaetze }, false, leise && z.darfVerwalten);
        stosseTextAn(bereich, kennung);
      }
    }
    if (!getauscht) throw ANDERS;
  }
  const ANDERS = { art: "seither_geaendert", meldung: "Der Text wurde seither geändert oder steht in einer anderen Ansicht." };

  function tauscheQuelltext(von: string, nach: string) {
    if (zu) throw { art: "editor_zu", meldung: "Im Quelltext geht das nur, solange der Editor offen ist." };
    if (modus !== "quelltext" || quelltext !== von) throw ANDERS;
    quelltext = nach;
  }

  function ersetze() {
    const liste = stellen;
    if (!liste.length) return;
    const n = liste.length;
    const wort = suchText;
    const name = `${n === 1 ? "1 Stelle" : `${n} Stellen`} ersetzt`;
    aktiv = null;
    if (modus === "quelltext") {
      const alt = quelltext;
      const neu = ersetzeAlle([alt], liste, durchText)[0];
      quelltext = neu;
      z.verlauf.merke({
        name,
        zurueck: async () => tauscheQuelltext(neu, alt),
        wieder: async () => tauscheQuelltext(alt, neu),
      });
      z.melde(`„${wort}“ an ${n === 1 ? "1 Stelle" : `${n} Stellen`} ersetzt. Strg+Z nimmt alles zurück.`);
      return;
    }
    const alt = new Map(bloecke.map((b) => [b.schluessel, b.text]));
    const neuTexte = ersetzeAlle(bloecke.map((b) => b.text), liste, durchText);
    const neu = new Map(bloecke.map((b, i) => [b.schluessel, neuTexte[i]]));
    setzeTexte(neu);
    z.verlauf.merke({
      name,
      zurueck: async () => tauscheTexte(neu, alt),
      wieder: async () => tauscheTexte(alt, neu),
    });
    z.melde(`„${wort}“ an ${n === 1 ? "1 Stelle" : `${n} Stellen`} ersetzt. Strg+Z nimmt alles zurück.`);
  }

  // ---------- Leeren ----------

  /** Wonach gerade gefragt wird; beim Ersetzen mit dem Text aus der Zwischenablage. */
  let leerfrage = $state<{ text: string | null } | null>(null);

  async function frageLeeren(ersetzen: boolean) {
    if (!ersetzen) {
      leerfrage = { text: null };
      return;
    }
    const text = await zwischenablage();
    if (!text.trim()) {
      z.melde("In der Zwischenablage steht kein Text.");
      return;
    }
    leerfrage = { text };
  }

  /** Setzt eingefügten Text vor die Beiträge, geteilt in Absätze und verlinkt. */
  function fuegeAlsHaupttextEin(text: string) {
    const umgewandelt = bereiteVor(text, (k) => e?.namen?.[k] ?? null);
    if (modus === "quelltext") {
      // Im Quelltext steht der neue Text vorn, die Beiträge bleiben dahinter.
      quelltext = quelltext.trim() ? `${umgewandelt}\n\n${quelltext}` : umgewandelt;
      return;
    }
    if (fliesst && bloecke.length === 0) {
      bloecke = [block(null, alsBlock(ausAbsaetzen(zerlege(umgewandelt))))];
      return;
    }
    const b = block(null, umgewandelt);
    bloecke.splice(0, 0, b);
    aktiv = b.schluessel;
    autoVerlinken.add(b.schluessel);
    verlasse(b.schluessel);
  }

  /** Stellt einen Stand des Entwurfs wieder her, auch wenn der Editor schon zu ist. */
  async function setzeStand(json: string) {
    if (!zu) return zeigeStand(JSON.parse(json) as Entwurf, {});
    await (json === gespeichertStand ? vergissEntwurf(bereich, kennung) : merkeEntwurf(bereich, kennung, json));
    stosseTextAn(bereich, kennung);
  }

  /** Nimmt den Haupttext aus dem Entwurf; Beiträge bleiben. */
  function leereHaupttext() {
    const beitraege = bloecke.findIndex((b) => b.beitrag);
    bloecke = beitraege < 0 ? [] : bloecke.slice(beitraege);
  }

  // „Artikel leeren“ und „Leeren und aus Zwischenablage einfügen“ von der
  // Artikelseite: Der Editor tut es hier im Entwurf, auch wenn er schon offen
  // war oder ein Entwurf dalag (0.6.11).
  $effect(() => {
    const seite = bearbeitungsseite(bereich, kennung);
    if (!e || !wartendesEinfuegen.has(seite)) return;
    untrack(() => {
      const text = wartendesEinfuegen.get(seite) || null;
      wartendesEinfuegen.delete(seite);
      void leereImEntwurf(text);
    });
  });
  const leereText = () => {
    const frage = leerfrage;
    leerfrage = null;
    return frage ? leereImEntwurf(frage.text) : Promise.resolve();
  };
  /** Leert den Haupttext im Entwurf, mit `text` ersetzt es ihn. */
  async function leereImEntwurf(text: string | null) {
    const frage = { text };
    if (!e) return;
    // Geleert wird nur der Entwurf; im Wiki steht der Text bis „Fertig“.
    if (modus === "quelltext") {
      await schalteModus();
      if (modus !== ("bloecke" as typeof modus)) return;
    }
    if (merkUhr !== undefined) halteSchrittFest(stand());
    aktiv = null;
    const vorher = stand();
    leereHaupttext();
    if (frage.text !== null) fuegeAlsHaupttextEin(frage.text);
    const nachher = stand();
    z.verlauf.merke({ name: frage.text === null ? "Haupttext geleert" : "Haupttext ersetzt", zurueck: () => setzeStand(vorher), wieder: () => setzeStand(nachher) });
    z.melde(`Der Haupttext ist im Entwurf ${frage.text === null ? "geleert" : "ersetzt"}. Strg+Z holt ihn zurück, im Wiki ändert sich erst mit „Fertig“ etwas. Danach liegt der frühere Text im Papierkorb.`);
  }

  /** Fragt, ob der Entwurf weg soll. */
  let verwerfen = $state(false);
  async function verwirfEntwurf() {
    verwerfen = false;
    try {
      const neu = await holeFassung();
      modus = "bloecke";
      konflikt = false;
      fremd = null;
      speicherfehler = null;
      wartet = null;
      uebernimm(neu);
      status = "gespeichert";
      fortgesetzt = false;
      beginneVerlauf();
      if (await rette()) z.melde("Der Entwurf ist verworfen. Hier steht wieder die Fassung aus dem Wiki.");
      else speicherfehler = "Der Entwurf ließ sich nicht löschen. Hier steht die Fassung aus dem Wiki, aber beim nächsten Öffnen fragt die App wieder nach ihm.";
    } catch (f) {
      speicherfehler = fehlertext(f);
    }
  }

  async function loesche() {
    if (!e) return;
    const titel = e.titel;
    const typ = e.typ;
    const nachher = () => {
      ladeUebersicht(bereich).catch(() => {});
      stosseLesenAn(bereich);
    };
    try {
      // Ein Entwurf bleibt liegen: Kommt der Artikel zurück, ist er wieder da.
      await rette();
      const eintrag = await loescheArtikel(bereich, kennung);
      geloeschtBei = stand();
      localStorage.removeItem(ablage);
      let wieder = eintrag;
      z.verlauf.merke({
        name: `Artikel „${titel}“ gelöscht`,
        zurueck: async () => {
          await holeAusPapierkorb(wieder);
          geloeschtBei = null;
          nachher();
        },
        wieder: async () => {
          wieder = await loescheArtikel(bereich, kennung);
          nachher();
        },
      });
      z.melde(`„${titel}“ liegt im Papierkorb. Strg+Z holt den Artikel zurück.`);
      nachher();
      z.flaeche.zeige(kategorieseite(bereich, typ));
    } catch (f) {
      z.melde(`Der Artikel ließ sich nicht löschen: ${fehlertext(f)}`, null, "fehler");
    }
  }

  const statustext = $derived(
    status === "gespeichert" ? "Gespeichert" : status === "speichert" ? "Speichert …" : status === "ungespeichert" ? "Entwurf, noch nicht im Wiki" : "Nicht gespeichert",
  );
</script>

<svelte:window onkeydown={taste} />
<span bind:this={anker} style="display: none"></span>

{#if ladefehler}
  <Hinweis art="fehler">{ladefehler}</Hinweis>
{:else if !e || !uebersicht}
  <p class="leise">Lade …</p>
{:else}
  <div class="mass" use:miss></div>
  <div class="editor" class:weit style:--kopfhoehe={`${kopfhoehe}px`}>
    <header class="kopf" bind:this={kopf}>
      <label class="titel">
        <span class="unsichtbar">Titel</span>
        <input bind:value={e.titel} aria-label="Titel" placeholder="Titel" />
      </label>
      <!-- Neben dem Titel und mit fester Breite: Sonst schöbe der längere Text die Knöpfe in eine neue Zeile (0.4.7). -->
      <p class="status" class:fehler={status === "fehler"} role="status" aria-live="polite">{statustext}</p>
      <div class="knoepfe">
        <Knopf art="still" disabled={!kannZurueck} onclick={() => springe(-1)} aria-label="Im Editor rückgängig"><Zeichen name="zurueck" /></Knopf>
        <Knopf art="still" disabled={!kannWieder} onclick={() => springe(1)} aria-label="Im Editor wiederholen"><Zeichen name="wieder" /></Knopf>
        {#if z.darfVerwalten}
          <label class="leise-wahl" title="Die Spieler bekommen die Änderung trotzdem, nur ohne Hinweis.">
            <input type="checkbox" bind:checked={leise} onchange={() => merkeLeise(kennung, leise).catch(() => {})} data-testid="kleine-aenderung" />
            Kleine Änderung, kein Hinweis
          </label>
          <Knopf art="still" onclick={() => frageLeeren(false)} title="Nur den Haupttext löschen; Beiträge und Angaben bleiben">Leeren</Knopf>
          <Knopf art="still" onclick={() => frageLeeren(true)} title="Den Haupttext durch den Text aus der Zwischenablage ersetzen">Leeren und einfügen</Knopf>
        {/if}
        {#if status === "ungespeichert" || status === "fehler"}<Knopf art="still" onclick={() => (verwerfen = true)} title="Zurück zur Fassung aus dem Wiki">Entwurf verwerfen</Knopf>{/if}
        <Knopf art="gefahr" onclick={loesche}><Zeichen name="papierkorb" /> Löschen</Knopf>
        <Knopf art="haupt" onclick={fertig} title="Übernimmt den Entwurf ins Wiki. Strg+S tut dasselbe, ohne den Editor zu schließen.">Fertig</Knopf>
      </div>
    </header>

    {#if leerfrage}
      <Rueckfrage
        titel={leerfrage.text === null ? LEEREN_FRAGE.titel : ERSETZEN_FRAGE.titel}
        text={`${leerfrage.text === null ? "Der Haupttext wird geleert" : "Der Haupttext wird durch den Text aus der Zwischenablage ersetzt"}. Titel, Beiträge, Bild, Steckbrief und alle Angaben bleiben. Das gilt nur für deinen Entwurf: Im Wiki ändert sich erst mit „Fertig“ etwas.`}
        knopf={leerfrage.text === null ? "Haupttext leeren" : "Leeren und einfügen"}
        gefahr
        onja={leereText}
        onnein={() => (leerfrage = null)}
      />
    {/if}

    {#if verwerfen}
      <Rueckfrage
        titel="Entwurf verwerfen?"
        text="Alles, was du seit dem letzten „Fertig“ an diesem Artikel geändert hast, geht verloren. Im Wiki bleibt er, wie er ist."
        knopf="Entwurf verwerfen"
        gefahr
        onja={verwirfEntwurf}
        onnein={() => (verwerfen = false)}
      />
    {/if}
    {#if fortgesetzt && status !== "gespeichert"}
      <Hinweis art="info">Hier geht es mit deinem Entwurf weiter. Im Wiki steht noch die Fassung davor.</Hinweis>
    {/if}
    {#if rettungUnlesbar}
      <Hinweis art="warnung">
        Der Rettungsentwurf dieses Artikels lässt sich gerade nicht lesen. Er bleibt liegen; bis dahin hält die App keinen neuen fest. Gespeichert wird wie sonst.
        Bleibt das so, ist die Datei wohl beschädigt. Dann kannst du sie beiseitelegen; gelöscht wird sie nicht.
        <Knopf art="neben" onclick={legeRettungBeiseite} disabled={legtBeiseite}>Beiseitelegen</Knopf>
      </Hinweis>
    {/if}
    {#if wartet}
      <Hinweis art="warnung">
        {wartet.ms.length > 1 ? `${wartet.ms.length} Texte aus der Kampagne stehen am Ende des Artikels, sind` : `Der Text aus der Kampagne steht ${wartet.ms[0].neu ? "im neuen Artikel" : "als letzter Absatz im Artikel"}, ist`} aber noch nicht gespeichert.{wartet.ms.every((m) => m.geheim) ? (wartet.ms.length > 1 ? " Sie sind nur für dich sichtbar." : " Er ist nur für dich sichtbar.") : wartet.ms[0].neu ? " Nach dem Speichern sehen ihn alle." : ""} Änderst du hier etwas, wird daraus ein Entwurf. Ins Wiki kommt er mit „Fertig“.
        <div class="mitgebracht"><Knopf art="haupt" onclick={behalteMitgebrachtes}>Speichern</Knopf><Knopf onclick={verwirfMitgebrachtes}>{wartet.ms.some((m) => m.neu) ? "Artikel doch nicht anlegen" : "Doch nicht"}</Knopf></div>
      </Hinweis>
    {/if}
    {#if wiederherstellbar}
      <Hinweis art="warnung">
        Hier gibt es Änderungen, die beim letzten Mal nicht mehr gespeichert wurden.
        <Knopf art="neben" onclick={entwurfUebernehmen}>Wiederherstellen</Knopf>
        <Knopf art="still" onclick={entschieden}>Verwerfen</Knopf>
      </Hinweis>
    {/if}
    {#if konfliktEntwurf && e}
      {@const deiner = JSON.parse(konfliktEntwurf) as Entwurf}
      <section class="vergleich" aria-label="Entwurf vergleichen" data-testid="entwurf-vergleich">
        <p>
          Hier liegt ein ungespeicherter Entwurf, aber der Artikel wurde inzwischen geändert. Vergleiche und entscheide, was
          bleibt.
        </p>
        <div class="spalten">
          <div>
            <h3>In der Datei</h3>
            <pre data-testid="vergleich-datei">{e.titel}

{textVon(nutzlast())}</pre>
          </div>
          <div>
            <h3>Dein Entwurf</h3>
            <pre data-testid="vergleich-entwurf">{deiner.titel}

{textVon(deiner)}</pre>
          </div>
        </div>
        <div class="reihe">
          <Knopf art="still" onclick={entschieden}>Datei behalten</Knopf>
          <Knopf art="neben" onclick={entwurfUebernehmen}>Entwurf übernehmen</Knopf>
          <Knopf art="neben" onclick={beideBehalten}>Beide behalten</Knopf>
        </div>
      </section>
    {/if}
    {#if kopie}
      <Hinweis art="erfolg">
        Dein Entwurf steht jetzt als eigener Artikel „{kopie.titel}“.
        <Knopf art="neben" data-seite={kopie ? bearbeitungsseite(bereich, kopie.kennung) : undefined} onclick={() => kopie && z.flaeche.oeffne(bearbeitungsseite(bereich, kopie.kennung))}>Öffnen</Knopf>
      </Hinweis>
    {/if}
    {#if fremd && !speicherfehler}
      <Hinweis art="warnung">
        {fremd === "neu"
          ? "Von einem anderen Gerät ist gerade eine neue Fassung dieses Artikels gekommen. Du siehst hier noch die vorige."
          : "Diesen Artikel gibt es nicht mehr: Er wurde auf einem anderen Gerät weggeräumt. Dein Text steht noch hier."}
        {#if fremd === "neu"}<Knopf art="neben" onclick={neuLaden}>Neue Fassung laden</Knopf>{/if}
        <Knopf art="still" onclick={() => (fremd = null)}>Später</Knopf>
      </Hinweis>
    {/if}
    {#if speicherfehler}
      <Hinweis art="fehler">
        {speicherfehler}
        {#if konflikt}
          <Knopf art="neben" onclick={neuLaden}>Neu laden</Knopf>
          <Knopf art="still" onclick={() => speichere(true)}>Trotzdem speichern</Knopf>
        {/if}
      </Hinweis>
    {/if}

    {#if ersetzenOffen}
      <section class="ersetzen" aria-label="Suchen und Ersetzen">
        <div class="ersetzfelder">
          <label><span>Suchen</span><input bind:this={suchfeld} bind:value={suchText} onkeydown={(x) => x.key === "Escape" && (x.preventDefault(), x.stopPropagation(), (ersetzenOffen = false))} /></label>
          <label><span>Ersetzen durch</span><input bind:value={durchText} onkeydown={(x) => x.key === "Escape" && (x.preventDefault(), x.stopPropagation(), (ersetzenOffen = false))} /></label>
          <span class="leise" role="status">{suchText ? (stellen.length === 1 ? "1 Stelle" : `${stellen.length} Stellen`) : ""}</span>
          <Knopf art="haupt" disabled={!stellen.length} onclick={ersetze}>{stellen.length ? `Alle ${stellen.length} ersetzen` : "Alle ersetzen"}</Knopf>
          <Knopf art="still" onclick={() => (ersetzenOffen = false)} aria-label="Suchen und Ersetzen schließen"><Zeichen name="schliessen" /></Knopf>
        </div>
        {#if vorschau.length}
          <ol class="ersetzvorschau" aria-label="Vorschau">
            {#each vorschau as v (`${v.s.absatz}:${v.s.start}`)}
              <li>…{v.vor}<del>{v.fund}</del><ins>{durchText}</ins>{v.nach}…</li>
            {/each}
            {#if stellen.length > vorschau.length}<li class="leise">und {stellen.length - vorschau.length} weitere</li>{/if}
          </ol>
        {/if}
      </section>
    {/if}

    <details class="angaben" open>
      <summary>Angaben</summary>
      <div class="raster">
        <label>
          <span>Kategorie</span>
          <select bind:value={e.typ}>
            {#each uebersicht.kategorien as k (k.kennung)}
              <option value={k.kennung}>{k.name}</option>
            {/each}
            {#if !uebersicht.kategorien.some((k) => k.kennung === e!.typ)}
              <option value={e.typ}>{e.typ}</option>
            {/if}
          </select>
        </label>
        <label>
          <span>Unter-Kategorie</span>
          <input
            value={e.unter ?? ""}
            oninput={(x) => (e!.unter = (x.target as HTMLInputElement).value || null)}
            list="unter-vorschlaege"
            placeholder="keine"
          />
          <datalist id="unter-vorschlaege">
            {#each kategorie?.unter ?? [] as u (u.name)}
              {#if u.name}<option value={u.name}></option>{/if}
            {/each}
          </datalist>
        </label>
        <div class="feldgruppe">
          <span class="beschriftung">Gehört zu</span>
          {#if e.uebergeordnet}
            <span class="marke">
              {e.namen[e.uebergeordnet] ?? e.uebergeordnet}
              <button type="button" aria-label="Oberartikel entfernen" onclick={() => (e!.uebergeordnet = null)}><Zeichen name="schliessen" /></button>
            </span>
          {:else}
            <Artikelwahl
              {bereich}
              beschriftung="Oberartikel wählen"
              ohne={[kennung]}
              onwahl={(a) => {
                e!.namen[a.kennung] = a.titel;
                e!.uebergeordnet = a.kennung;
              }}
            />
          {/if}
        </div>
        <label>
          <span>Stand</span>
          <span class="reihe">
            <select value={e.stand ?? ""} onchange={(x) => (e!.stand = (x.target as HTMLSelectElement).value || null)}>
              <option value="">ohne</option>
              {#each formular?.staende ?? [] as s (s)}
                <option value={s}>{s}</option>
              {/each}
              {#if e.stand && !(formular?.staende ?? []).includes(e.stand)}<option value={e.stand}>{e.stand}</option>{/if}
            </select>
            {#if neuesterStand && e.stand !== neuesterStand}
              <Knopf art="still" onclick={() => (e!.stand = neuesterStand)}>Stand auf {neuesterStand} setzen</Knopf>
            {/if}
          </span>
        </label>
        <label class="haken">
          <input type="checkbox" bind:checked={e.nur_spielleitung} />
          <Zeichen name="schloss" /> Ganzer Artikel nur für die Spielleitung
        </label>
        <Freigabewahl geheim={e.nur_spielleitung} bind:freigabe={e.freigabe} beschriftung="Den Artikel trotzdem sehen" />
        <label class="breit">
          <span>Tags, mit Komma getrennt</span>
          <input bind:value={tagsText} placeholder="etwa Händlerin, Nordreich" />
        </label>
        <label class="breit">
          <span>Weitere Namen, mit Komma getrennt</span>
          <input bind:value={namenText} placeholder="etwa Beiname oder Kurzform" />
        </label>
        <div class="feldgruppe breit">
          <span class="beschriftung" id="schlagworte-name">Schlagworte, mit Komma getrennt</span>
          <span class="reihe">
            <input
              class="wachsen"
              aria-labelledby="schlagworte-name"
              bind:value={schlagworteText}
              oninput={() => (e!.schlagworte_fest = true)}
              placeholder="entstehen beim Speichern von selbst"
            />
            <label class="haken">
              <input type="checkbox" bind:checked={e.schlagworte_fest} />
              <Zeichen name="schloss" /> Festgeschrieben
            </label>
          </span>
          <span class="leise klein">{e.schlagworte_fest ? "Das Skript ändert sie nicht." : "Das Skript schlägt sie beim Speichern neu vor."}</span>
        </div>
        {#if ZEITFILTER_AN}
          <label class="haken breit">
            <input type="checkbox" bind:checked={e.zeitlos} />
            Zeitlos: gilt in jedem Weltjahr, der Zeitfilter blendet nichts davon aus
          </label>
        {/if}
        {#if e.typ === "familien" || e.typ === "organisationen"}
          <label class="haken breit">
            <input type="checkbox" checked={!e.mitglieder_verbergen} onchange={(x) => (e!.mitglieder_verbergen = !x.currentTarget.checked)} />
            Mitglieder unten im Artikel zeigen
          </label>
        {/if}
        <div class="feldgruppe">
          <span class="beschriftung">Bild</span>
          <span class="reihe">
            {#if e.bild}<span
                class="leise klein pfad"
                role="note"
                title={bildstellen?.bild === e.bild ? bildstellen.text : "Wo benutzt? Kurz warten …"}
                onmouseenter={() => e && e.bild && zeigeBildstellen(e.bild)}>{e.bild}</span
              >{/if}
            <Knopf art="still" onclick={bildWaehlen}><Zeichen name="bild" /> {e.bild ? "Anderes Bild" : "Bild wählen"}</Knopf>
            {#if e.bild}
              <Knopf art="still" aria-expanded={ausschnittOffen} onclick={() => (ausschnittOffen = !ausschnittOffen)}>Bildausschnitt ändern</Knopf>
              <Knopf art="still" onclick={() => (e!.bild = null)}>Entfernen</Knopf>
            {/if}
          </span>
          {#if e.bild && ausschnittOffen}
            <div class="ausschnittwahl">
              {#if ausschnittbild?.bild !== e.bild}
                <p class="leise klein">Lade das Bild …</p>
              {:else if !ausschnittbild.pfad}
                <p class="leise klein">Dieses Bild lässt sich nicht laden.</p>
              {:else}
                <Ausschnittwahl
                  bild={ausschnittbild.pfad}
                  titel={e.titel}
                  mitte={e.bildmitte ?? null}
                  hinweis={e.bildmitte ? "" : " (Vorgabe)"}
                  onwahl={(m) => Object.assign(e!, { bildmitte: m, bildmitte_neu: true })}
                />
                <p class="leise klein">Der Ausschnitt gilt, sobald du den Artikel speicherst.</p>
              {/if}
            </div>
          {/if}
        </div>
      </div>

      <fieldset class="zeit">
        <legend>Zeit</legend>
        <label>
          <span>Beginn (Geburt, Gründung)</span>
          <span class="reihe">
            <input value={e.von ?? ""} oninput={(x) => (e!.von = (x.target as HTMLInputElement).value || null)} placeholder="etwa 3. Demes 1186, 3.7.1186 oder 200 v.d.g.K" />
            <Datumsauswahl {bereich} {kalender} beschriftung="Beginn wählen" onwahl={(t) => (e!.von = t)} />
            <Knopf art="still" onclick={() => zufall("von")}>Zufallsdatum</Knopf>
          </span>
        </label>
        <label>
          <span>Ende (Tod, Untergang)</span>
          <span class="reihe">
            <input value={e.bis ?? ""} oninput={(x) => (e!.bis = (x.target as HTMLInputElement).value || null)} placeholder="leer, wenn es noch besteht" />
            <Datumsauswahl {bereich} {kalender} beschriftung="Ende wählen" onwahl={(t) => (e!.bis = t)} />
            <Knopf art="still" onclick={() => zufall("bis")}>Zufallsdatum</Knopf>
          </span>
        </label>
        <label>
          <span>Kalender</span>
          <select value={e.kalender ?? ""} onchange={(x) => (e!.kalender = (x.target as HTMLSelectElement).value || null)}>
            <option value="">Standard{uebersicht.standardkalender ? ` (${uebersicht.kalender.find((k) => k.kennung === uebersicht!.standardkalender)?.titel ?? ""})` : ""}</option>
            {#each uebersicht.kalender as k (k.kennung)}
              <option value={k.kennung}>{k.titel}</option>
            {/each}
          </select>
        </label>
      </fieldset>

      {#if felddefs.length > 0}
        <fieldset class="felder">
          <legend>Felder</legend>
          {#each felddefs as d (d.kennung)}
            {@const f = e.felder.find((x) => x.kennung === d.kennung)}
            {@const werte = f && f.werte.length > 0 ? f.werte : [leererWert(d.geheim)]}
            <div class="feld" role="group" aria-label={d.name}>
              <span class="beschriftung">{d.name}</span>
              <div class="werte">
                {#each werte as w, i (i)}
                  {@const zeitfehler = !!speicherfehler && [w.wert.trim(), e.namen[w.wert]].some((n) => n && speicherfehler!.startsWith(`Im Feld „${d.name}“ ist die Zeit bei „${n}“`))}
                  <div class="wert" class:zeitfehler data-testid={zeitfehler ? "zeitfehler" : undefined}>
                    {#if d.art === "verweis"}
                      {#if w.wert}
                        <span class="marke">{e.namen[w.wert] ?? w.wert}</span>
                      {:else}
                        <Artikelwahl {bereich} beschriftung={d.name} kategorie={d.ziel.length === 1 ? d.ziel[0] : null} ohne={[kennung]} onwahl={(a) => setzeVerweis(d, i, a)} />
                      {/if}
                    {:else if d.art === "auswahl"}
                      <select aria-label={d.name} value={w.wert} onchange={(x) => (feld(d.kennung).werte[i] ??= leererWert(d.geheim)).wert = (x.target as HTMLSelectElement).value}>
                        <option value="">–</option>
                        {#each d.optionen as o (o)}<option value={o}>{o}</option>{/each}
                        {#if w.wert && !d.optionen.includes(w.wert)}<option value={w.wert}>{w.wert}</option>{/if}
                      </select>
                    {:else}
                      <input
                        aria-label={d.name}
                        value={w.wert}
                        inputmode={d.art === "zahl" ? "decimal" : undefined}
                        placeholder={d.art === "datum" ? "etwa 3.7.1215" : undefined}
                        list={d.vorschlaege.length > 0 ? `vorschlag-${d.kennung}` : undefined}
                        oninput={(x) => ((feld(d.kennung).werte[i] ??= leererWert(d.geheim)).wert = (x.target as HTMLInputElement).value)}
                      />
                    {/if}
                    {#if d.mit_rolle}
                      <input
                        class="klein"
                        aria-label={`${d.name}: Rolle`}
                        placeholder="Rolle"
                        value={w.rolle ?? ""}
                        oninput={(x) => ((feld(d.kennung).werte[i] ??= leererWert(d.geheim)).rolle = (x.target as HTMLInputElement).value || null)}
                      />
                    {/if}
                    {#if istMitgliedschaft(d) && w.wert}
                      <label class="haken">
                        <input
                          type="checkbox"
                          aria-label={`${d.name}: ehemalig`}
                          checked={!!w.ehemalig}
                          onchange={(x) => ((feld(d.kennung).werte[i] ??= leererWert(d.geheim)).ehemalig = (x.target as HTMLInputElement).checked)}
                        />
                        Ehemalig
                      </label>
                    {/if}
                    {#if d.mit_zeit && istMitgliedschaft(d)}
                      <Knopf art="still" aria-expanded={!!offeneZeiten[`${d.kennung}:${i}`] || zeitfehler} onclick={() => (offeneZeiten[`${d.kennung}:${i}`] = !offeneZeiten[`${d.kennung}:${i}`])}>{zeitraumtext(w)}</Knopf>
                    {/if}
                    {#if d.mit_zeit && (!istMitgliedschaft(d) || offeneZeiten[`${d.kennung}:${i}`] || zeitfehler)}
                      <input
                        class="klein"
                        aria-label={`${d.name}: von`}
                        placeholder="von"
                        value={w.von ?? ""}
                        oninput={(x) => ((feld(d.kennung).werte[i] ??= leererWert(d.geheim)).von = (x.target as HTMLInputElement).value || null)}
                      />
                      <input
                        class="klein"
                        aria-label={`${d.name}: bis`}
                        placeholder="bis"
                        value={w.bis ?? ""}
                        oninput={(x) => ((feld(d.kennung).werte[i] ??= leererWert(d.geheim)).bis = (x.target as HTMLInputElement).value || null)}
                      />
                    {/if}
                    <label class="schloss" title="Nur für die Spielleitung">
                      <input
                        type="checkbox"
                        aria-label={`${d.name}: nur für die Spielleitung`}
                        checked={w.nur_spielleitung}
                        onchange={(x) => ((feld(d.kennung).werte[i] ??= leererWert(d.geheim)).nur_spielleitung = (x.target as HTMLInputElement).checked)}
                      />
                      <Zeichen name="schloss" />
                    </label>
                    <Freigabewahl
                      geheim={w.nur_spielleitung}
                      freigabe={w.freigabe ?? null}
                      beschriftung="Den Wert trotzdem sehen"
                      onaendern={(fg) => ((feld(d.kennung).werte[i] ??= leererWert(d.geheim)).freigabe = fg)}
                    />
                    {#if f && i < f.werte.length}
                      <button type="button" class="weg" aria-label={`${d.name}: Wert entfernen`} onclick={() => f.werte.splice(i, 1)}><Zeichen name="schliessen" /></button>
                    {/if}
                  </div>
                {/each}
                {#if d.mehrfach && f && f.werte.length > 0}
                  <Knopf art="still" onclick={() => f.werte.push(leererWert(d.geheim))}><Zeichen name="plus" /> Weiterer Wert</Knopf>
                {/if}
              </div>
              {#if d.vorschlaege.length > 0}
                <datalist id={`vorschlag-${d.kennung}`}>
                  {#each d.vorschlaege.slice(0, 200) as v (v.wert)}<option value={v.wert}>{v.anzahl}×</option>{/each}
                </datalist>
              {/if}
            </div>
          {/each}
        </fieldset>
      {/if}

      {#if weitere.length > 0}
        <fieldset class="felder">
          <legend>Weitere Angaben</legend>
          <p class="leise klein">Diese Angaben gehören zu keinem Feld der Kategorie. Sie bleiben erhalten.</p>
          {#each weitere as f (f.kennung)}
            <div class="feld" role="group" aria-label={f.kennung}>
              <span class="beschriftung">{f.kennung}</span>
              <div class="werte">
                {#each f.werte as w, i (i)}
                  <div class="wert">
                    <input aria-label={f.kennung} bind:value={w.wert} />
                    <button type="button" class="weg" aria-label={`${f.kennung}: Wert entfernen`} onclick={() => f.werte.splice(i, 1)}><Zeichen name="schliessen" /></button>
                  </div>
                {/each}
              </div>
            </div>
          {/each}
        </fieldset>
      {/if}

      <fieldset class="karten">
        <legend>Karten</legend>
        <div class="reihe">
          {#each e.karten as k, i (k)}
            <span class="marke">
              {e.namen[k] ?? k}
              <button type="button" aria-label={`Karte ${e.namen[k] ?? k} lösen`} onclick={() => e!.karten.splice(i, 1)}><Zeichen name="schliessen" /></button>
            </span>
          {/each}
          <Artikelwahl
            {bereich}
            beschriftung="Karte verknüpfen"
            platzhalter="Karte suchen …"
            ohne={[kennung, ...e.karten]}
            onwahl={(a) => {
              e!.namen[a.kennung] = a.titel;
              e!.karten.push(a.kennung);
            }}
          />
        </div>
      </fieldset>
    </details>

    <div class="werkzeuge" role="toolbar" aria-label="Text formatieren" style:top={`${kopfhoehe}px`}>
      <Knopf art="still" onmousedown={(x: MouseEvent) => x.preventDefault()} onclick={() => werkzeug("fett")} aria-label="Fett" title={`Fett${kuerzel("fett")}`}><b>F</b></Knopf>
      <Knopf art="still" onmousedown={(x: MouseEvent) => x.preventDefault()} onclick={() => werkzeug("kursiv")} aria-label="Kursiv" title={`Kursiv${kuerzel("kursiv")}`}><i>K</i></Knopf>
      <div class="stufen">
        <Knopf
          art="still"
          onmousedown={(x: MouseEvent) => x.preventDefault()}
          onclick={() => (stufenwahl = !stufenwahl)}
          aria-haspopup="menu"
          aria-expanded={stufenwahl}
          title="Überschrift wählen">Überschrift ▾</Knopf
        >
        {#if stufenwahl}
          <div class="stufenhintergrund" role="presentation" onclick={() => (stufenwahl = false)}></div>
          <div class="stufenliste" role="menu" aria-label="Überschrift wählen">
            {#each STUFENWAHL as st (st.format)}
              <button
                type="button"
                role="menuitem"
                class={`stufe ${st.klasse}`}
                onmousedown={(x) => x.preventDefault()}
                onclick={() => waehleStufe(st.format)}
                title={`${st.name}${kuerzel(st.format)}`}>{st.name}</button
              >
            {/each}
          </div>
        {/if}
      </div>
      <Knopf art="still" onmousedown={(x: MouseEvent) => x.preventDefault()} onclick={() => werkzeug("liste")} title={`Aufzählung${kuerzel("liste")}`}>Aufzählung</Knopf>
      <Knopf art="still" onmousedown={(x: MouseEvent) => x.preventDefault()} onclick={() => werkzeug("mittig")} title="Mittig: setzt den Absatz oder die markierten Zeilen in die Mitte. Nochmal klicken nimmt es zurück">Mittig</Knopf>
      <Knopf art="still" onmousedown={(x: MouseEvent) => x.preventDefault()} onclick={() => werkzeug("gedicht")} title="Gedicht: Jede Zeile bleibt für sich und steht mittig. Nochmal klicken nimmt es zurück">Gedicht</Knopf>
      <Knopf art="still" onmousedown={(x: MouseEvent) => x.preventDefault()} onclick={trennlinie} title="Trennlinie hinter dem Absatz einfügen">― Trennlinie</Knopf>
      {#if !fliesst}<Knopf art="still" onmousedown={(x: MouseEvent) => x.preventDefault()} onclick={neueListe} title="Lebende Liste einfügen: Artikel nach Kategorie und Feldern, hält sich selbst aktuell"><Zeichen name="liste" /> Liste</Knopf>{/if}
      <Knopf art="still" onmousedown={(x: MouseEvent) => x.preventDefault()} onclick={() => werkzeug("verweis")} title={`Verweis auf einen Artikel${kuerzel("verweis")}`}><Zeichen name="verweis" /> Verweis</Knopf>
      <Knopf art="still" onmousedown={(x: MouseEvent) => x.preventDefault()} onclick={bild}><Zeichen name="bild" /> Bild</Knopf>
      <span class="trenner"></span>
      {#if modus === "bloecke"}<Knopf art={fliesst ? "haupt" : "still"} aria-pressed={fliesst} title={!fliesst && keinFliesstext ? keinFliesstext : "Der ganze Text ist ein Block. Enter macht nur eine neue Zeile, kein neuer Absatz entsteht."} onclick={schalteFliesstext}>Fließtext</Knopf>{/if}
      {#if !fliesst}<Knopf art="still" aria-pressed={modus === "quelltext"} onclick={schalteModus}>Quelltext</Knopf>{/if}
    </div>
    <p class="leise klein tipp">Tipp: Mit „@“ und einem Titel verlinkst du einen Artikel. Bilder lassen sich auch einfügen oder hineinziehen.</p>

    {#if modus === "quelltext"}
      <Schreibfeld
        bind:this={quellfeld}
        {bereich}
        bind:wert={quelltext}
        beschriftung="Quelltext"
        {verlinkt}
        onneu={legeNeuAn}
        {neuziele}
        zeilen={16}
        oneinfuegen={(t, h) => {
          const text = einfuegetext(t, h);
          return lohntAufbau(text) ? bereiteVor(text, (k) => e?.namen?.[k] ?? null) : text === t ? null : text;
        }}
      />
      <div class="geheimliste" data-testid="geheim-im-quelltext">
        {#if geheimeJetzt.length}
          <p><Zeichen name="schloss" /> <strong>{geheimeJetzt.length === 1 ? "1 Absatz ist" : `${geheimeJetzt.length} Absätze sind`} nur für die Spielleitung</strong></p>
          <ul>
            {#each geheimeJetzt as t, i (i)}<li>{anfang(t)}</li>{/each}
          </ul>
          <p class="leise klein">Sie bleiben geheim, auch wenn du sie verschiebst oder änderst. Freigeben kannst du sie in der Absatzansicht am Schloss.</p>
        {:else}
          <p class="leise klein">Kein Absatz ist nur für die Spielleitung. Einzelne Absätze sperrst du in der Absatzansicht am Schloss.</p>
        {/if}
      </div>
    {:else}
      <div class="text" use:medienbilder={html}>
        {#each bloecke as b, i (b.schluessel)}
          <section class="block" class:geheim={b.nur_spielleitung} class:beitrag={b.beitrag} class:aktiv={aktiv === b.schluessel}>
            {#if aktiv === b.schluessel}
              <Schreibfeld
                bind:this={schreibfelder[b.schluessel]}
                {bereich}
                bind:wert={() => (fliesst ? fliessroh : b.text), (t) => (fliesst ? ((fliessroh = t), (b.text = alsBlock(t))) : (b.text = t))}
                beschriftung={fliesst ? "Text" : `Absatz ${i + 1}`}
                zeilen={fliesst ? 16 : 3}
                {verlinkt}
                onneu={legeNeuAn}
                {neuziele}
                autofokus
                onverlassen={() => verlasse(b.schluessel)}
                oneinfuegen={(t, h) => einfuegenIn(b.schluessel, t, h)}
              />
              <div class="blockleiste">
                <label class="haken">
                  <input type="checkbox" bind:checked={b.nur_spielleitung} />
                  <Zeichen name="schloss" /> Nur Spielleitung
                </label>
                <Freigabewahl geheim={b.nur_spielleitung} bind:freigabe={b.freigabe} beschriftung="Den Absatz trotzdem sehen" />
                {#if !fliesst}<label class="haken" title="Ein Beitrag steht beim Lesen in einem eigenen Kasten und ist zu Beginn eingeklappt.">
                  <input type="checkbox" bind:checked={b.beitrag} />
                  Beitrag beginnt hier
                </label>
                <Knopf art="still" onmousedown={(x: MouseEvent) => x.preventDefault()} onclick={() => verschiebe(i, -1)} disabled={i === 0}>Nach oben</Knopf>
                <Knopf art="still" onmousedown={(x: MouseEvent) => x.preventDefault()} onclick={() => verschiebe(i, 1)} disabled={i === bloecke.length - 1}>Nach unten</Knopf>
                <Knopf art="still" onmousedown={(x: MouseEvent) => x.preventDefault()} onclick={() => entferne(i)}>Absatz löschen</Knopf>{/if}
              </div>
            {:else}
              {#if b.nur_spielleitung}<p class="sl-marke"><Zeichen name="schloss" /> Nur Spielleitung</p>{/if}
              {#if b.beitrag}<p class="beitrag-marke">Beitrag beginnt hier</p>{/if}
              {@const mit = markiert(i, b)}
              {#if istListe(b.text)}
                <button type="button" class="anzeige" aria-label={`Liste in Absatz ${i + 1} bearbeiten`} onclick={() => bearbeiteListe(b)}>
                  {#if b.text in html}{@html html[b.text]}{:else}<span class="roh">Lebende Liste</span>{/if}
                </button>
                <div class="blockleiste">
                  <label class="haken">
                    <input type="checkbox" bind:checked={b.nur_spielleitung} />
                    <Zeichen name="schloss" /> Nur Spielleitung
                  </label>
                  <Freigabewahl geheim={b.nur_spielleitung} bind:freigabe={b.freigabe} beschriftung="Die Liste trotzdem sehen" />
                  <Knopf art="still" onclick={() => verschiebe(i, -1)} disabled={i === 0}>Nach oben</Knopf>
                  <Knopf art="still" onclick={() => verschiebe(i, 1)} disabled={i === bloecke.length - 1}>Nach unten</Knopf>
                  <Knopf art="still" onclick={() => entferne(i)}>Liste löschen</Knopf>
                </div>
              {:else}
              <button
                type="button"
                class="anzeige"
                aria-label={fliesst ? "Text bearbeiten" : `Absatz ${i + 1} bearbeiten`}
                onclick={(ev) => klickeVorschlag(ev, false) || beginneAbsatz(b)}
                oncontextmenu={(ev) => klickeVorschlag(ev, true)}
              >
                {#if mit !== null}{@html mit}{:else if b.text in html}{@html html[b.text]}{:else}<span class="roh">{b.text}</span>{/if}
              </button>
              {/if}
            {/if}
            {#if leereKoepfe.has(i)}
              {@const fuer = leereKoepfe.get(i)}
              <div class="leerkopf" role="note">
                <span>{fuer ? "Nicht alle Spieler sehen, was darunter steht. Die übrigen sehen nur diese Überschrift." : "Alles darunter ist geheim. Spieler sehen nur diese Überschrift."}</span>
                <Knopf
                  onmousedown={(x: MouseEvent) => x.preventDefault()}
                  onclick={() => ((b.freigabe = fuer ? $state.snapshot(fuer) : null), (b.nur_spielleitung = true))}
                >{fuer ? "Überschrift genauso freigeben" : "Überschrift auch geheim halten"}</Knopf>
              </div>
            {/if}
            {#if !fliesst}<button type="button" class="einfuegen" aria-label={`Neuer Absatz nach Absatz ${i + 1}`} onclick={() => neuerBlock(i + 1)}><Zeichen name="plus" /></button>{/if}
          </section>
        {/each}
        {#if !fliesst || bloecke.length === 0}<Knopf art="neben" onclick={() => neuerBlock(bloecke.length)}><Zeichen name="plus" /> {fliesst ? "Text schreiben" : "Absatz hinzufügen"}</Knopf>{/if}
      </div>
    {/if}
  </div>
{/if}

{#if menue}
  {@const m = menue}
  <!-- Ein Klick daneben schließt das Menü. -->
  <div class="menuehintergrund" role="presentation" onclick={() => (menue = null)} oncontextmenu={(ev) => (ev.preventDefault(), (menue = null))}></div>
  <div
    class="vorschlagsmenue"
    role="menu"
    tabindex="-1"
    aria-label={`Verweis für „${m.v.text}“`}
    style:left={`${m.x}px`}
    style:top={`${m.y + 8}px`}
    onkeydown={(ev) => ev.key === "Escape" && (ev.stopPropagation(), (menue = null))}
  >
    {#each m.v.ziele as ziel (ziel.kennung)}
      <button type="button" role="menuitem" onclick={() => nimmVorschlag(m.v, ziel)}>
        Verweis auf „{ziel.titel}“ <span class="leise klein">{ziel.unter ?? ziel.typ}</span>
      </button>
    {/each}
    <button type="button" role="menuitem" onclick={() => nieVorschlagen(m.v)}>„{m.v.text}“ nie vorschlagen</button>
  </div>
{/if}

{#if listenformular}
  <Listenformular
    {bereich}
    abfrage={listenformular.abfrage}
    titel={listenformular.schluessel === null ? "Lebende Liste einfügen" : "Lebende Liste bearbeiten"}
    knopf={listenformular.schluessel === null ? "Einfügen" : "Übernehmen"}
    onfertig={listeFertig}
    onabbrechen={() => (listenformular = null)}
  />
{/if}

<style>
  .mitgebracht {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    margin-top: var(--abstand-2);
  }
  .ersetzen {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
  }
  .ersetzfelder {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2);
  }
  .ersetzfelder label {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .ersetzfelder input {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .ersetzvorschau {
    margin: 0;
    padding-left: var(--abstand-4);
    max-height: 12rem;
    overflow: auto;
    font-size: var(--text-klein);
  }
  .ersetzvorschau del {
    color: var(--text-leise);
  }
  .ersetzvorschau ins {
    text-decoration: none;
    font-weight: 600;
  }
  .anzeige :global(.vorschlag) {
    text-decoration: underline dotted var(--akzent);
    text-decoration-thickness: 2px;
    text-underline-offset: 3px;
    cursor: pointer;
  }
  .anzeige :global(.vorschlag:hover) {
    background: var(--flaeche-3);
  }
  .menuehintergrund {
    position: fixed;
    inset: var(--testband) 0 0 0;
    z-index: 40;
  }
  .vorschlagsmenue {
    position: fixed;
    z-index: 41;
    display: flex;
    flex-direction: column;
    min-width: 16rem;
    padding: var(--abstand-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  .vorschlagsmenue button {
    display: flex;
    gap: var(--abstand-2);
    align-items: baseline;
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: 0;
    border-radius: var(--ecke-1);
    background: none;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .vorschlagsmenue button:hover,
  .vorschlagsmenue button:focus-visible {
    background: var(--flaeche-3);
  }
  .wachsen {
    flex: 1 1 14rem;
  }
  .editor {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
    max-width: calc(var(--lesebreite) + 12rem);
    margin: 0 auto;
  }
  /* Auf breiten Fenstern stehen die Angaben rechts neben dem Text und rollen
     für sich (0.6.11). Die Zeilen des Rasters haben dort keinen Abstand, weil
     die Angaben über alle reichen; den Abstand tragen die Teile selbst. */
  .mass {
    height: 0;
  }
  .editor.weit {
    display: grid;
    grid-template-columns: minmax(0, 68rem) minmax(22rem, 30rem);
    justify-content: center;
    align-items: start;
    column-gap: var(--abstand-5);
    row-gap: 0;
    max-width: none;
  }
  .editor.weit > :global(*) {
    grid-column: 1;
    margin-bottom: var(--abstand-4);
  }
  .editor.weit > .kopf {
    grid-column: 1 / -1;
  }
  .editor.weit > .angaben {
    grid-column: 2;
    grid-row: 2 / span 60;
    position: sticky;
    top: calc(var(--kopfhoehe, 4rem) + var(--abstand-2));
    max-height: calc(100vh - var(--kopfhoehe, 4rem) - 9rem);
    overflow-y: auto;
    margin-bottom: 0;
    padding: 0 var(--abstand-3) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .kopf {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
    align-items: center;
    justify-content: space-between;
    position: sticky;
    top: 0;
    z-index: 5;
    padding: var(--abstand-2) 0;
    background: var(--flaeche-0);
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .titel {
    flex: 1 1 18rem;
  }
  .titel input {
    width: 100%;
    padding: var(--abstand-1) var(--abstand-2);
    border: var(--rahmen) solid transparent;
    border-radius: var(--ecke-1);
    background: none;
    color: var(--text);
    font-family: var(--schrift-titel);
    font-size: var(--text-titel);
  }
  .titel input:hover,
  .titel input:focus {
    border-color: var(--rand);
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: center;
  }
  .status {
    flex: none;
    width: 12rem;
    margin: 0;
    text-align: right;
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .status.fehler {
    color: var(--warnung);
  }
  .leise-wahl {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-1);
    min-height: var(--ziel);
    font-size: var(--text-klein);
    color: var(--text-leise);
    cursor: pointer;
  }
  .unsichtbar {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
  .angaben > summary {
    cursor: pointer;
    font-weight: 600;
    padding: var(--abstand-2) 0;
  }
  .raster {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(15rem, 1fr));
    gap: var(--abstand-3);
    margin-bottom: var(--abstand-3);
  }
  .raster > label:not(.haken),
  .zeit label,
  .feldgruppe {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .breit {
    grid-column: 1 / -1;
  }
  .beschriftung {
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  input:not([type="checkbox"]),
  select {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
    min-width: 0;
  }
  input.klein {
    width: 8rem;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: center;
  }
  .reihe > input {
    flex: 1 1 10rem;
  }
  .haken {
    display: inline-flex;
    flex-direction: row;
    align-items: center;
    gap: var(--abstand-2);
    font-size: var(--text-klein);
    color: var(--text);
    cursor: pointer;
  }
  fieldset {
    margin: 0 0 var(--abstand-3);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
  }
  legend {
    padding: 0 var(--abstand-2);
    font-weight: 600;
  }
  .zeit {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(16rem, 1fr));
    gap: var(--abstand-3);
  }
  .felder {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  .feld {
    display: grid;
    grid-template-columns: minmax(7rem, 11rem) 1fr;
    gap: var(--abstand-2);
    align-items: start;
  }
  .feld > .beschriftung {
    padding-top: var(--abstand-2);
  }
  .werte {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    align-items: flex-start;
  }
  .wert {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
    align-items: center;
  }
  /* Die Wahl des Ausschnitts braucht die ganze Breite, sonst bleibt vom Bild nur ein Streifen. */
  .feldgruppe:has(> .ausschnittwahl) {
    grid-column: 1 / -1;
  }
  .ausschnittwahl {
    margin-top: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
  }
  .schloss {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-1);
    color: var(--text-leise);
    cursor: pointer;
  }
  .marke {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-1);
    padding: var(--abstand-1) var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-2);
    color: var(--text);
    font-size: var(--text-normal);
  }
  .marke button,
  .weg {
    display: inline-flex;
    padding: 0;
    border: 0;
    background: none;
    color: var(--text-leise);
    cursor: pointer;
  }
  .pfad {
    overflow-wrap: anywhere;
  }
  .stufen {
    position: relative;
  }
  .stufenhintergrund {
    position: fixed;
    inset: var(--testband) 0 0 0;
    z-index: 5;
  }
  .stufenliste {
    position: absolute;
    top: calc(100% + var(--abstand-1));
    left: 0;
    z-index: 6;
    display: flex;
    flex-direction: column;
    min-width: 14rem;
    padding: var(--abstand-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  .stufe {
    margin: 0;
    padding: var(--abstand-2) var(--abstand-3);
    border: 0;
    border-radius: var(--ecke-1);
    background: none;
    color: var(--text);
    text-align: left;
    cursor: pointer;
  }
  .stufe:hover,
  .stufe:focus-visible {
    background: var(--flaeche-2);
  }
  /* Vorschau in der Schrift des Artikels (wie .koerper h2, h3, h4). */
  .stufe.h2 {
    font-family: var(--schrift-titel);
    font-size: 1.45em;
    font-weight: 600;
  }
  .stufe.h3 {
    font-family: var(--schrift-titel);
    font-size: 1.2em;
  }
  .stufe.h4 {
    font-size: 1em;
    font-weight: 700;
  }
  .stufe.p {
    font-size: var(--text-normal);
  }
  .werkzeuge {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
    align-items: center;
    position: sticky;
    top: 3.5rem;
    z-index: 4;
    padding: var(--abstand-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
  }
  .trenner {
    flex: 1;
  }
  .tipp {
    margin: 0;
  }
  .text {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    font-family: var(--schrift-text);
  }
  .block {
    position: relative;
    padding: var(--abstand-1) var(--abstand-2);
    border-radius: var(--ecke-1);
  }
  .block.geheim {
    box-shadow: inset 3px 0 0 var(--warnung);
  }
  .block.beitrag {
    border-top: 2px solid color-mix(in oklab, var(--akzent) 60%, transparent);
  }
  .beitrag-marke {
    margin: 0;
    font-size: 0.75rem;
    font-weight: 600;
    color: var(--akzent-text);
  }
  .anzeige {
    display: block;
    width: 100%;
    padding: var(--abstand-1);
    border: var(--rahmen) solid transparent;
    border-radius: var(--ecke-1);
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: text;
  }
  .anzeige:hover {
    border-color: var(--rand);
    background: var(--flaeche-1);
  }
  .anzeige :global(img.bild) {
    max-width: 100%;
    border-radius: var(--ecke-1);
  }
  .anzeige :global(p) {
    margin: 0;
  }
  .roh {
    white-space: pre-wrap;
  }
  .einfuegen {
    position: absolute;
    left: 50%;
    bottom: calc(-1 * var(--abstand-2));
    z-index: 2;
    display: inline-flex;
    padding: 1px;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-1);
    color: var(--text-leise);
    cursor: pointer;
    opacity: 0;
  }
  .block:hover .einfuegen,
  .einfuegen:focus-visible {
    opacity: 1;
  }
  .blockleiste {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
    align-items: center;
    margin-top: var(--abstand-1);
  }
  .leerkopf {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
    padding: var(--abstand-1) var(--abstand-3);
    border-left: 3px solid var(--warnung);
    font-size: var(--text-klein);
  }
  .sl-marke {
    display: inline-flex;
    gap: var(--abstand-1);
    align-items: center;
    margin: 0;
    font-size: 0.75rem;
    font-weight: 600;
    color: var(--warnung);
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
  .vergleich {
    border: 1px solid var(--rand, currentColor);
    border-radius: 0.5rem;
    padding: 0.75rem;
    margin-block: 0.5rem;
  }
  .vergleich .spalten {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.75rem;
  }
  .vergleich pre {
    white-space: pre-wrap;
    max-height: 20rem;
    overflow: auto;
    font-family: inherit;
    font-size: 0.9em;
  }
  .wert.zeitfehler input.klein {
    border-color: var(--gefahr);
    background: color-mix(in srgb, var(--gefahr) 10%, transparent);
  }
  .geheimliste {
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
  }
  .geheimliste p,
  .geheimliste ul {
    margin: 0;
  }
  .geheimliste ul {
    padding: var(--abstand-2) 0 var(--abstand-2) var(--abstand-5);
  }
</style>
