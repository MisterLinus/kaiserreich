<script lang="ts" module>
  // Was der Leser umschaltet, gilt in diesem Fenster für alle Artikel.
  // Ob Inhalt und Steckbrief offen sind, merkt sich dieses Gerät (0.5.7).
  const ANSICHT = "kaiserreich.artikelansicht";
  function liesAnsicht(): { inhalt: boolean; steckbrief: boolean } {
    try {
      const x = JSON.parse(globalThis.localStorage?.getItem(ANSICHT) ?? "{}");
      return { inhalt: x.inhalt !== false, steckbrief: x.steckbrief !== false };
    } catch {
      return { inhalt: true, steckbrief: true };
    }
  }
  const leser = $state({ ...liesAnsicht(), lesemodus: false, leisteVorher: true });
  function schalteTeil(teil: "inhalt" | "steckbrief") {
    leser[teil] = !leser[teil];
    try {
      localStorage.setItem(ANSICHT, JSON.stringify({ inhalt: leser.inhalt, steckbrief: leser.steckbrief }));
    } catch {
      // Ohne Speicher gilt es bis zum Neustart.
    }
  }
  /** Ausschnitt jeder Karte, solange das Fenster offen ist. */
  const kartenausschnitt = new Map<string, { zoom: number; x: number; y: number }>();
</script>

{#snippet mitgliedertabelle(liste: Mitglied[])}
  {@const mitRolle = liste.some((m) => m.rolle)}
  {@const mitZeit = liste.some((m) => m.zeit)}
  <LebendeListe
    {bereich}
    spalten={["Über", ...(mitRolle ? ["Rolle"] : []), ...(mitZeit ? ["Zeit"] : [])]}
    zeilen={mitgliederzeilen(liste, mitRolle, mitZeit)}
    {gehe}
  />
{/snippet}

<script lang="ts">
  // Die Leseansicht eines Artikels im Aufbau „Foliant“: links das
  // nummerierte Inhaltsverzeichnis, in der Mitte der Text, rechts Bild und
  // Steckbrief. Ist der Platz knapp, rutschen die Spalten untereinander.
  // Der Lesemodus klappt Seitenleiste, Inhalt und Steckbrief ein, damit
  // der Text in die Breite geht.
  import Geheimtruhe from "../ansichten/Geheimtruhe.svelte";
  import { bildbreite, bildlage, istQuadratisch } from "../lib/bildlage";
  import Bildansicht from "../ansichten/Bildansicht.svelte";
  import Datumsfenster from "../ansichten/Datumsfenster.svelte";
  import Mondzeichen from "../ansichten/Mondzeichen.svelte";
  import Monatsblatt from "../ansichten/Monatsblatt.svelte";
  import Kachel from "../ansichten/Kachel.svelte";
  import LebendeListe from "../ansichten/LebendeListe.svelte";
  import LeseeckeArtikel from "../ansichten/LeseeckeArtikel.svelte";
  import SpielernotizenArtikel from "../ansichten/SpielernotizenArtikel.svelte";
  import Kommentare from "../ansichten/Kommentare.svelte";
  import PraesentationenArtikel from "../ansichten/PraesentationenArtikel.svelte";
  import StammbaumAnlegen from "../ansichten/StammbaumAnlegen.svelte";
  import { aendereLeseecke, ladeLeseecke, leseecken, lesefolge, setzeLeseecke } from "../lib/leseecke.svelte";
  import { geordnet } from "../lib/leseordner";
  import Hinweis from "../design/Hinweis.svelte";
  import Raetselhaken from "../ansichten/Raetselhaken.svelte";
  import Auftragsdialog from "../ansichten/ki/Auftragsdialog.svelte";
  import Blickwinkel from "../ansichten/ki/Blickwinkel.svelte";
  import FuerKiDialog from "../ansichten/FuerKiDialog.svelte";
  import KiExport from "../ansichten/KiExport.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Merkwahl from "../ansichten/Merkwahl.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { dateiUrl, fehlertext, ladeArtikelansicht, oeffneAdresse, type Absatzanzeige, type Ansicht, type Feldwert, type Kiwunsch, type Knoten, type Listenzeile, type Mitglied } from "../lib/kern";
  import {
    artikelseite,
    artikeltitel,
    bearbeitungsseite,
    kalenderseite,
    kalenderansicht,
    besucht,
    bildausschnitt,
    doppelseite,
    initiale,
    istUeberblick,
    kategorieseite,
    merkeBesuch,
    platzhalterbild,
    schmuckteil,
    stammbaumseite,
    historikseite,
    standart,
    lesestand,
    leseeckenseite,
    suchseite,
    suchvorlage,
    uebersichten,
    weltjahr,
    wikieinstellungenVon,
    SPIELKATEGORIEN,
  } from "../lib/wiki.svelte";
  import { angefangen } from "../lib/angefangen.svelte";
  import Rueckfrage from "../ansichten/Rueckfrage.svelte";
  import { imBereich } from "../lib/imbereich";
  import { ERSETZEN_FRAGE, LEEREN_FRAGE, wartendesEinfuegen, zwischenablage } from "../lib/leeren";
  import { medienbilder } from "../lib/medienbilder";
  import { bogenliste } from "../lib/bogenliste.svelte";
  import { bogenseite } from "../lib/seiten";
  import { zuCharakter, zuKampagne } from "../lib/zucharakter.svelte";
  import { holeZustand } from "../lib/zustand.svelte";
  import { istAktiv, Lesezaehler } from "../lib/lesezaehler";
  import { LEERE_SUCHE, meldeGelesen, vergissEntwurf } from "../lib/kern";
  import { istVorn } from "../lib/tasten";
  import { tick, untrack } from "svelte";
  import { ersteStelle, rolleZuStelle } from "../lib/seitensuche";

  let { bereich, kennung: gefragt }: { bereich: string; kennung: string } = $props();
  const z = holeZustand();
  const einst = $derived(wikieinstellungenVon(z.bereiche.find((b) => b.id === bereich)));
  let a = $state<Ansicht | null>(null);
  // Ein zusammengeführter Artikel (0.4.3) erscheint als der, in dem er aufging.
  const kennung = $derived(a?.frueher?.includes(gefragt) ? a.kennung : gefragt);
  const seite = $derived(artikelseite(bereich, kennung));

  let fehler = $state<string | null>(null);
  let textfeld = $state<HTMLElement | null>(null);
  /** So viele Erwähnungen stehen zuerst da; der Rest lässt sich aufklappen. */
  const ERWAEHNUNGEN_ZUERST = 10;
  /** Die Seite, auf der alle Erwähnungen aufgeklappt sind. */
  let alleErwaehnungen = $state<string | null>(null);

  // Schritt 13: still mitzählen, wie lange dieser Artikel wirklich gelesen wird.
  $effect(() => {
    const b = bereich;
    const k = kennung;
    const zaehler = new Lesezaehler((sekunden, neu) => void (async () => meldeGelesen(b, k, sekunden, neu))().catch(() => {}));
    const uhr = setInterval(() => zaehler.sekunde(istAktiv(textfeld ?? undefined)), 1000);
    return () => {
      clearInterval(uhr);
      zaehler.ende();
    };
  });

  // Gibt es zu diesem Artikel einen Charakterbogen, führt ein Knopf dorthin (0.6.5).
  $effect(() => {
    if (z.darfPenPaper) return untrack(() => bogenliste.oeffne(z.darfRegeln));
  });

  /** Die Seite, deren Öffnen schon als Besuch zählt. */
  let besuchtAls = "";
  $effect(() => {
    let aktuell = true;
    void lesestand(bereich);
    void weltjahr.stand;
    Promise.resolve(ladeArtikelansicht(bereich, kennung))
      .then((ansicht) => {
        if (!aktuell || !ansicht) return;
        // Meist hat sich ein anderer Artikel geändert: Dann bleibt hier alles, wie es ist.
        if (JSON.stringify(ansicht) !== JSON.stringify(a)) a = ansicht;
        fehler = null;
        // Nur das Öffnen ist ein Besuch, das Neuladen nicht.
        if (besuchtAls !== seite) merkeBesuch(seite, ansicht.titel);
        else artikeltitel[seite] = ansicht.titel;
        besuchtAls = seite;
      })
      .catch((e) => aktuell && (fehler = fehlertext(e)));
    return () => (aktuell = false);
  });

  /** Das Menü „…“ steht offen. */
  let menueOffen = $state(false);

  // ---------- Leeren ----------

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

  /** Bis die Zwischenablage gelesen ist, hätte der Fokus im zugeklappten Menü
      keinen Platz mehr, und die Rückfrage wüsste nicht, wohin zurück. */
  function leereUndFuegeEin(e: MouseEvent) {
    const menue = (e.currentTarget as HTMLElement).closest("details")!;
    menue.open = false;
    menue.querySelector("summary")!.focus();
    void frageLeeren(true);
  }

  // Angefangenes, das noch nicht mit „Fertig“ im Wiki steht (0.6.10).
  $effect(() => {
    const b = bereich;
    if (z.darfVerwalten) untrack(() => void angefangen.lade(b));
  });
  const hatEntwurf = $derived(z.darfVerwalten && !leser.lesemodus && angefangen.hat(bereich, kennung));
  let entwurfWeg = $state(false);
  async function verwirfEntwurf() {
    entwurfWeg = false;
    await vergissEntwurf(bereich, kennung).catch((f) => z.melde(`Der Entwurf ließ sich nicht verwerfen: ${fehlertext(f)}`, null, "fehler"));
    await angefangen.lade(bereich);
  }

  /** Öffnet den Editor. Erst dort wird der Haupttext geleert oder ersetzt, und zwar im Entwurf: Im Wiki gilt es mit „Fertig“ (0.6.11). */
  function leereText() {
    const frage = leerfrage;
    leerfrage = null;
    if (!a || !frage) return;
    wartendesEinfuegen.set(bearbeitungsseite(bereich, kennung), frage.text ?? "");
    z.flaeche.zeige(bearbeitungsseite(bereich, kennung));
  }

  /** Ein Feld „Titel“ steht als Untertitel unter dem Namen. */
  const untertitel = $derived(a?.felder.find((f) => f.kennung === "titel")?.werte.map((w) => w.text).join(", ") ?? "");
  const felder = $derived(a?.felder.filter((f) => f.kennung !== "titel" && f.werte.length > 0) ?? []);
  const pfadBesuch = $derived(besucht.filter((b) => b.seite !== seite).slice(-4));
  // Das Alter steht unter dem Volk, ohne Volk am Ende der Felder.
  const altersplatz = $derived(a?.alter ? (felder.find((f) => f.kennung === "volk" || f.name.toLowerCase() === "volk")?.kennung ?? null) : null);
  const altersText = $derived(
    a?.alter ? `${a.alter.ungefaehr ? "etwa " : ""}${a.alter.jahre} ${a.alter.jahre === 1 ? "Jahr" : "Jahre"}${a.alter.im_jahr ? ` im Jahr ${a.alter.im_jahr}` : ""}` : "",
  );
  const bearbeitet = $derived.by(() => {
    const tag = a?.inhalt_geaendert ? new Date(a.inhalt_geaendert) : null;
    return tag && !Number.isNaN(tag.getTime()) ? tag.toLocaleDateString("de-DE", { day: "numeric", month: "long", year: "numeric" }) : null;
  });
  const steckbriefDa = $derived(leser.steckbrief && (!leser.lesemodus || !!einst.steckbrief_im_lesemodus));
  const inhaltDa = $derived(leser.inhalt && !leser.lesemodus && (a?.inhalt.length ?? 0) > 1);
  const platz = $derived(a ? platzhalterbild(a.kategorie ?? a.typ, uebersichten[bereich]?.kategorien.find((k) => k.name === (a!.kategorie ?? a!.typ) || k.kennung === a!.typ)?.symbol) : null);
  /** Nummern im Inhalt: 01, 02 für die oberste Ebene, a, b darunter. */
  const marken = $derived.by(() => {
    const liste = a?.inhalt ?? [];
    const oben = Math.min(...liste.map((u) => u.ebene));
    let n = 0;
    let unter = 0;
    return liste.map((u) => {
      if (u.ebene <= oben) {
        n++;
        unter = 0;
        return String(n).padStart(2, "0");
      }
      return String.fromCharCode(97 + (unter++ % 26));
    });
  });
  const textlaenge = $derived(a?.absaetze.reduce((n, x) => n + x.html.length, 0) ?? 0);

  function gehe(ziel: string, ereignis: MouseEvent) {
    if (ereignis.ctrlKey || ereignis.button === 1) z.flaeche.oeffne(ziel);
    else z.flaeche.zeige(ziel);
  }

  /** Verweise im Text führen zu Artikeln; Adressen nach draußen öffnen sich im Browser. */
  /** Der Dialog „Neuer Stammbaum“ ist offen. */
  let baumAnlegen = $state(false);
  /** „Präsentation dazulegen“ ist offen. */
  let praesentationWaehlen = $state(false);
  let kiauftrag = $state(false);
  /** Womit der Auftragsdialog schon ausgefüllt ist. */
  let kiwunsch = $state.raw<Partial<Kiwunsch>>({});
  let fuerki = $state(false);
  let blickwinkel = $state(false);
  /** Das Bild, das gerade groß zu sehen ist. */
  let grossbild = $state<{ pfad: string; titel: string; ausschnitt?: { x: number; y: number }; quadrat?: boolean } | null>(null);

  // ---------- Lese-Ecke ----------
  $effect(() => {
    if (!leseecken[bereich]) ladeLeseecke(bereich).catch(() => {});
  });

  /** Die Mitglieder als Zeilen einer Tabelle: Über, Rolle und Zeit. */
  function mitgliederzeilen(liste: Mitglied[], mitRolle: boolean, mitZeit: boolean): Listenzeile[] {
    const zelle = (text: string | null, geheim = false): Feldwert[] =>
      text ? [{ text, verweis: null, fehlt: false, rolle: null, zeit: null, nur_spielleitung: geheim }] : [];
    return liste.map((m) => ({
      artikel: m.artikel,
      zellen: [zelle(m.feld, m.nur_spielleitung), ...(mitRolle ? [zelle(m.rolle)] : []), ...(mitZeit ? [zelle(m.zeit)] : [])],
    }));
  }

  function klickImText(ereignis: MouseEvent) {
    const bild = (ereignis.target as HTMLElement | null)?.closest?.("img[data-pfad]") as HTMLImageElement | null;
    if (bild && !bild.closest("a")) {
      ereignis.preventDefault();
      grossbild = { pfad: bild.dataset.pfad!, titel: bild.alt || a?.titel || "Bild" };
      return;
    }
    const link = (ereignis.target as HTMLElement | null)?.closest?.("a");
    if (!link) return;
    if (link.dataset.artikel) {
      ereignis.preventDefault();
      if (link.classList.contains("im-papierkorb")) {
        z.melde(`${link.title}. Auf der Seite „Papierkorb“ lässt er sich zurückholen.`);
        return;
      }
      if (link.classList.contains("fehlt")) {
        z.melde("Diesen Artikel gibt es (noch) nicht.");
        return;
      }
      gehe(artikelseite(bereich, link.dataset.artikel), ereignis);
    } else if (link.dataset.extern) {
      ereignis.preventDefault();
      oeffneAdresse(link.getAttribute("href") ?? "").catch((f) => z.melde(fehlertext(f), null, "fehler"));
    }
  }

  /** Der Abschnitt, der gerade oben im Blick ist; das Inhaltsverzeichnis hebt ihn hervor. */
  let sichtbar = $state<string | null>(null);
  function verfolge(feld: HTMLElement, _absaetze: unknown) {
    let beobachter: IntersectionObserver | null = null;
    const starte = () => {
      beobachter?.disconnect();
      if (typeof IntersectionObserver === "undefined") return;
      const koepfe = [...feld.querySelectorAll<HTMLElement>("h2[id], h3[id], h4[id]")];
      sichtbar = koepfe[0]?.id ?? null;
      const oben = new Map<string, number>();
      beobachter = new IntersectionObserver(
        (eintraege) => {
          for (const e of eintraege) oben.set(e.target.id, e.isIntersecting ? e.boundingClientRect.top : Number.NaN);
          // Der oberste sichtbare Kopf; ist keiner sichtbar, bleibt der letzte.
          const sicht = koepfe.filter((k) => Number.isFinite(oben.get(k.id) ?? Number.NaN));
          if (sicht.length) sichtbar = sicht[0].id;
        },
        { rootMargin: "0px 0px -55% 0px" },
      );
      koepfe.forEach((k) => beobachter!.observe(k));
    };
    queueMicrotask(starte);
    return { update: () => queueMicrotask(starte), destroy: () => beobachter?.disconnect() };
  }

  function springe(anker: string) {
    sichtbar = anker;
    rolleZu(`#${CSS.escape(anker)}`, "start");
  }

  function rolleZu(auswahl: string, block: ScrollLogicalPosition) {
    const ziel = textfeld?.querySelector(auswahl);
    // Liegt das Ziel in einem eingeklappten Beitrag, klappt er auf.
    const beitrag = ziel?.closest("details");
    if (beitrag) beitrag.open = true;
    ziel?.scrollIntoView?.({ behavior: "smooth", block });
  }

  // Eine Fundstelle der KI führt gleich zu ihrem Absatz.
  $effect(() => {
    const ziel = z.absatzziel;
    if (!ziel || !textfeld || ziel.seite !== artikelseite(bereich, gefragt)) return;
    // Beim Wechsel steht hier kurz noch der vorige Artikel.
    if (a?.kennung !== gefragt && !a?.frueher?.includes(gefragt)) return;
    z.absatzziel = null;
    rolleZu(`[data-absatz="${CSS.escape(ziel.absatz)}"]`, "center");
  });

  // Ein Texttreffer der Wikisuche öffnet den Artikel an der Fundstelle (0.6.16).
  $effect(() => {
    const ziel = z.suchziel;
    if (!ziel || !textfeld || ziel.seite !== artikelseite(bereich, gefragt)) return;
    if (a?.kennung !== gefragt && !a?.frueher?.includes(gefragt)) return;
    z.suchziel = null;
    const feld = textfeld;
    void tick().then(() => {
      const stelle = ersteStelle(feld, ziel.text);
      if (!stelle) return;
      for (let d = stelle.einheit.closest("details"); d; d = d.parentElement?.closest("details") ?? null) d.open = true;
      const kann = typeof CSS !== "undefined" && "highlights" in CSS && typeof Highlight !== "undefined";
      if (kann) CSS.highlights.set("seitensuche-jetzt", new Highlight(stelle.range));
      rolleZuStelle(stelle, false);
      // Bilder darüber laden nach und schieben den Text. Wer selbst rollt, geht vor.
      let selbst = false;
      const merke = () => (selbst = true);
      const arten = ["wheel", "pointerdown", "keydown"] as const;
      for (const x of arten) window.addEventListener(x, merke, { passive: true, once: true });
      const nach = [250, 700, 1500].map((ms) => setTimeout(() => !selbst && feld.isConnected && rolleZuStelle(stelle, false), ms));
      nach.push(setTimeout(() => {
        for (const x of arten) window.removeEventListener(x, merke);
        if (kann && !z.seitensuche) CSS.highlights.delete("seitensuche-jetzt");
      }, 6000));
    });
  });

  /** Die Absätze, zu Beiträgen gebündelt. Ein Beitrag reicht bis zum
      nächsten Beitrag oder zur nächsten mindestens gleich hohen Überschrift. */
  type Stueck = { beitrag: false; x: Absatzanzeige; i: number } | { beitrag: true; kopf: Absatzanzeige | null; teile: { x: Absatzanzeige; i: number }[]; i: number };
  const stuecke = $derived.by(() => {
    const aus: Stueck[] = [];
    let offen: Extract<Stueck, { beitrag: true }> | null = null;
    let ebene = 0;
    (a?.absaetze ?? []).forEach((x, i) => {
      if (x.beitrag) {
        offen = { beitrag: true, kopf: x.ueberschrift ? x : null, teile: x.ueberschrift ? [] : [{ x, i }], i };
        ebene = x.ueberschrift?.ebene ?? 99;
        aus.push(offen);
        return;
      }
      if (offen && x.ueberschrift && x.ueberschrift.ebene <= ebene) offen = null;
      if (offen) offen.teile.push({ x, i });
      else aus.push({ beitrag: false, x, i });
    });
    return aus;
  });

  /** Welche Beiträge aufgeklappt sind (nach ihrer Stelle im Text). */
  let offeneBeitraege = $state<Record<number, boolean>>({});
  /** Anker im Inhalt, die zu einem Beitrag gehören, aber nicht seine Überschrift sind. */
  const ankerImBeitrag = $derived.by(() => {
    const m = new Map<string, number>();
    for (const s of stuecke) if (s.beitrag) for (const t of s.teile) if (t.x.ueberschrift) m.set(t.x.ueberschrift.anker, s.i);
    return m;
  });
  /** Ein eingeklappter Beitrag steht im Inhalt nur mit seiner Überschrift. */
  const imInhalt = (anker: string) => {
    const b = ankerImBeitrag.get(anker);
    return b === undefined || !!offeneBeitraege[b];
  };

  function schalteLesemodus() {
    if (!leser.lesemodus) {
      leser.leisteVorher = z.seitenleiste;
      z.seitenleiste = false;
    } else {
      z.seitenleiste = leser.leisteVorher;
    }
    leser.lesemodus = !leser.lesemodus;
  }

  // Das Tastenkürzel meint den Artikel, der gerade vorn ist (0.5.7).
  let lesemodusRuf = untrack(() => z.lesemodusRuf);
  $effect(() => {
    const jetzt = z.lesemodusRuf;
    if (jetzt === lesemodusRuf) return;
    lesemodusRuf = jetzt;
    if (z.flaeche.aktiveSeite === seite && istVorn(rahmen)) untrack(schalteLesemodus);
  });
  let rahmen = $state<HTMLElement | null>(null);

  // ---------- Vorheriger und Nächster im Ordner (0.5.7) ----------
  const folge = $derived.by(() => {
    const wo = lesefolge.ordner;
    const ecke = leseecken[bereich];
    if (!wo || wo.bereich !== bereich || !ecke) return null;
    const ordner = ecke.ordner?.find((o) => o.name === wo.name);
    if (!ordner) return null;
    const liste = geordnet(ordner, ecke.artikel);
    const i = liste.findIndex((x) => x.kennung === kennung);
    return i < 0 || liste.length < 2 ? null : { name: ordner.name, stelle: i + 1, anzahl: liste.length, vorher: liste[i - 1], nachher: liste[i + 1] };
  });

  // ---------- Beiträge und Schlagworte (0.5.7) ----------
  const beitragszahl = $derived(stuecke.filter((s) => s.beitrag).length);
  const alleOffen = $derived(stuecke.every((s) => !s.beitrag || offeneBeitraege[s.i]));
  function klappeAlle(auf: boolean) {
    textfeld?.querySelectorAll<HTMLDetailsElement>("details.beitrag").forEach((d) => (d.open = auf));
  }
  /** Alle Artikel mit diesem Tag oder Schlagwort. */
  function zeigeTag(tag: string, ereignis: MouseEvent) {
    suchvorlage.bereich = bereich;
    suchvorlage.suche = { name: tag, anfrage: { ...LEERE_SUCHE, tags: [tag] }, alle_bereiche: false };
    gehe(suchseite(bereich), ereignis);
  }

  /** Der Text eines Absatzes, mit einem Umbruch je sichtbarer Zeile. */
  function zeilentext(absatz: HTMLElement): string {
    const kopie = absatz.cloneNode(true) as HTMLElement;
    kopie.querySelectorAll("br").forEach((br) => br.replaceWith("\u0000"));
    return (kopie.textContent ?? "").replace(/\s+/g, " ").replaceAll("\u0000", "\n");
  }

  /** Setzt den ersten Buchstaben des ersten richtigen Textabsatzes als Zierbuchstaben. Ein Überblick davor bleibt ohne. */
  function zierbuchstabe(feld: HTMLElement, aktiv: boolean) {
    const setze = (an: boolean) => {
      feld.querySelector(".initiale")?.remove();
      feld.querySelector(".mit-initiale")?.classList.remove("mit-initiale");
      if (!an) return;
      const absatz = [...feld.querySelectorAll<HTMLParagraphElement>(".absatz > p")].find((p) => !istUeberblick(zeilentext(p)));
      const knoten = absatz?.firstChild;
      if (!absatz || !knoten || knoten.nodeType !== Node.TEXT_NODE) return;
      const z0 = initiale(knoten.textContent ?? "");
      if (!z0) return;
      const bild = document.createElement("span");
      bild.className = "initiale";
      bild.setAttribute("aria-hidden", "true");
      bild.style.setProperty("--bild", `url("${z0.url}")`);
      bild.style.setProperty("--verhaeltnis", String(z0.verhaeltnis));
      absatz.classList.add("mit-initiale");
      absatz.prepend(bild);
    };
    setze(aktiv);
    return { update: (an: boolean) => setze(an) };
  }

  const wertText = (w: Feldwert) => [w.rolle, w.ehemalig ? "ehemalig" : null, w.zeit].filter(Boolean).join(", ");

  // ---------- Karten ----------
  function karte(feld: HTMLElement, schluessel: string) {
    const bild = feld.querySelector<HTMLElement>(".kartenbild")!;
    const stand = kartenausschnitt.get(schluessel) ?? { zoom: 1, x: 0, y: 0 };
    const zeige = () => {
      bild.style.transform = `translate(${stand.x}px, ${stand.y}px) scale(${stand.zoom})`;
      kartenausschnitt.set(schluessel, { ...stand });
    };
    const rad = (e: WheelEvent) => {
      e.preventDefault();
      const vorher = stand.zoom;
      stand.zoom = Math.min(8, Math.max(1, stand.zoom * (e.deltaY < 0 ? 1.15 : 1 / 1.15)));
      const r = feld.getBoundingClientRect();
      const mx = e.clientX - r.left - stand.x;
      const my = e.clientY - r.top - stand.y;
      stand.x -= mx * (stand.zoom / vorher - 1);
      stand.y -= my * (stand.zoom / vorher - 1);
      if (stand.zoom === 1) stand.x = stand.y = 0;
      zeige();
    };
    let zug: { x: number; y: number } | null = null;
    const runter = (e: PointerEvent) => {
      if ((e.target as HTMLElement).closest("button")) return;
      zug = { x: e.clientX - stand.x, y: e.clientY - stand.y };
      feld.setPointerCapture(e.pointerId);
    };
    const bewege = (e: PointerEvent) => {
      if (!zug) return;
      stand.x = e.clientX - zug.x;
      stand.y = e.clientY - zug.y;
      zeige();
    };
    const hoch = () => (zug = null);
    const knopf = (e: Event) => {
      const art = (e.target as HTMLElement).closest<HTMLElement>("[data-zoom]")?.dataset.zoom;
      if (!art) return;
      if (art === "zurueck") Object.assign(stand, { zoom: 1, x: 0, y: 0 });
      else stand.zoom = Math.min(8, Math.max(1, stand.zoom * (art === "rein" ? 1.4 : 1 / 1.4)));
      if (stand.zoom === 1) stand.x = stand.y = 0;
      zeige();
    };
    feld.addEventListener("wheel", rad, { passive: false });
    feld.addEventListener("pointerdown", runter);
    feld.addEventListener("pointermove", bewege);
    feld.addEventListener("pointerup", hoch);
    feld.addEventListener("click", knopf);
    zeige();
    return {
      destroy() {
        feld.removeEventListener("wheel", rad);
        feld.removeEventListener("pointerdown", runter);
        feld.removeEventListener("pointermove", bewege);
        feld.removeEventListener("pointerup", hoch);
        feld.removeEventListener("click", knopf);
      },
    };
  }
</script>

{#snippet verweis(ziel: { kennung: string; titel: string }, text?: string)}
  {@const s = artikelseite(bereich, ziel.kennung)}
  <a class="verweis" href="#{s}" onclick={(e) => (e.preventDefault(), gehe(s, e))} onauxclick={(e) => e.button === 1 && (e.preventDefault(), gehe(s, e))}>{text ?? ziel.titel}</a>
{/snippet}

{#snippet ordnerfolge(wo: string)}
  {#if folge}
    <nav class="folge" aria-label={`Im Ordner blättern, ${wo}`}>
      <span class="leise klein">Ordner <a href="#{leseeckenseite(bereich, folge.name)}" onclick={(e) => (e.preventDefault(), gehe(leseeckenseite(bereich, folge!.name), e))}>{folge.name}</a>, {folge.stelle} von {folge.anzahl}</span>
      <span class="schritte">
        <Knopf art="still" disabled={!folge.vorher} title={folge.vorher?.titel} onclick={(e: MouseEvent) => gehe(artikelseite(bereich, folge!.vorher.kennung), e)}><Zeichen name="links" /> Vorheriger</Knopf>
        <Knopf art="still" disabled={!folge.nachher} title={folge.nachher?.titel} onclick={(e: MouseEvent) => gehe(artikelseite(bereich, folge!.nachher.kennung), e)}>Nächster <Zeichen name="rechts" /></Knopf>
      </span>
    </nav>
  {/if}
{/snippet}

{#snippet alterszeile()}
  <dt>{a?.alter?.beim_tod ? "Alter beim Tod" : "Alter"}</dt>
  <dd class="alter">{altersText}</dd>
{/snippet}

{#snippet baum(knoten: Knoten[])}
  <ul class="baum">
    {#each knoten as k (k.artikel.kennung)}
      <li>
        {@render verweis(k.artikel)}
        {#if k.kinder.length > 0}{@render baum(k.kinder)}{/if}
      </li>
    {/each}
  </ul>
{/snippet}

{#snippet absatz(x: Absatzanzeige)}
  <section class="absatz" data-absatz={x.id} class:geheim={x.nur_spielleitung} class:ausser-zeit={x.ausser_zeit != null}>
    {#if x.nur_spielleitung}<p class="sl-marke"><Zeichen name="schloss" /> Nur Spielleitung</p>{/if}
    {#if x.ausser_zeit != null}<p class="zeit-marke">Nicht im gewählten Weltjahr{x.ausser_zeit ? ` (${x.ausser_zeit})` : ""}</p>{/if}
    {#if x.liste}
      <LebendeListe
        {bereich}
        ueberschrift={x.liste.abfrage.ueberschrift}
        form={x.liste.abfrage.form}
        spalten={x.liste.spalten.map((s) => s.name)}
        zeilen={x.liste.zeilen}
        {gehe}
      />
    {:else}
      {@html x.html}
    {/if}
  </section>
{/snippet}

{#if fehler}
  <Hinweis art="fehler">{fehler}</Hinweis>
{:else if !a}
  <p class="leise">Lade …</p>
{:else}
  <div class="artikel" bind:this={rahmen} class:lesemodus={leser.lesemodus} style:--lesegrad={einst.schriftgrad / 100}>
    <div class="kopfleiste foliant-holz">
      <nav class="krumen" aria-label="Pfad">
        <a href="#bereich:{bereich}" onclick={(e) => (e.preventDefault(), gehe(`bereich:${bereich}`, e))}>Wiki</a>
        {#if a.kategorie}
          <span aria-hidden="true">›</span>
          <a href="#{kategorieseite(bereich, a.typ)}" onclick={(e) => (e.preventDefault(), gehe(kategorieseite(bereich, a!.typ), e))}>{a.kategorie}</a>
        {/if}
        {#if a.unter}
          <span aria-hidden="true">›</span>
          <a href="#{kategorieseite(bereich, a.typ, a.unter)}" onclick={(e) => (e.preventDefault(), gehe(kategorieseite(bereich, a!.typ, a!.unter), e))}>{a.unter}</a>
        {/if}
        {#each a.pfad as p (p.kennung)}
          <span aria-hidden="true">›</span>
          {@render verweis(p)}
        {/each}
      </nav>
      <div class="schalter">
        {#if !leser.lesemodus}
          {#if a.inhalt.length > 1}
            <Knopf art="still" aria-pressed={leser.inhalt} onclick={() => schalteTeil("inhalt")}>Inhalt</Knopf>
          {/if}
          <Knopf art="still" aria-pressed={leser.steckbrief} onclick={() => schalteTeil("steckbrief")}>Steckbrief</Knopf>
        {/if}
        <Merkwahl {bereich} {kennung} />
        {#if z.darfPenPaper}
          {#each (bogenliste.karten ?? []).filter((k) => k.artikel === `${bereich}/${kennung}`) as k (k.id)}<Knopf art="holz" onclick={(e: MouseEvent) => gehe(bogenseite(k.id), e)}><Zeichen name="person" /> Charakterbogen</Knopf>{/each}
          <Knopf art="still" onclick={() => zuCharakter.frage(bereich, [{ kennung, titel: a!.titel }])}>Zu Charakter hinzufügen</Knopf>
          {#if z.darfRegeln}<Knopf art="still" onclick={() => zuKampagne.frage(bereich, [{ kennung, titel: a!.titel }])}>Zu Kampagne hinzufügen</Knopf>{/if}
        {/if}
        {#if a.ist_stammbaum}
          <Knopf art="holz" data-seite={stammbaumseite(bereich, kennung)} onclick={(e: MouseEvent) => gehe(stammbaumseite(bereich, kennung), e)}><Zeichen name="baum" /> Stammbaum öffnen</Knopf>
        {:else if a.ist_historik}
          <Knopf art="holz" data-seite={historikseite(bereich, kennung)} onclick={(e: MouseEvent) => gehe(historikseite(bereich, kennung), e)}>Historikbaum öffnen</Knopf>
        {:else if a.typ === "familien" && !leser.lesemodus && z.darfVerwalten}
          <Knopf art="still" onclick={() => (baumAnlegen = true)}><Zeichen name="baum" /> Stammbaum anlegen</Knopf>
        {/if}
        {#if a.ist_kalender}
          <Knopf art="holz" data-seite={kalenderansicht(bereich, kennung)} onclick={(e: MouseEvent) => gehe(kalenderansicht(bereich, kennung), e)}>Kalender öffnen</Knopf>
        {/if}
        {#if a.ist_kalender && z.darfVerwalten && !leser.lesemodus}
          <Knopf art="still" data-seite={kalenderseite(bereich, kennung)} onclick={(e: MouseEvent) => gehe(kalenderseite(bereich, kennung), e)}>Kalender bearbeiten</Knopf>
        {/if}
        {#if !leser.lesemodus && z.darfVerwalten}
          <Knopf art="holz" data-seite={bearbeitungsseite(bereich, kennung)} onclick={(e: MouseEvent) => gehe(bearbeitungsseite(bereich, kennung), e)}><Zeichen name="stift" /> Bearbeiten</Knopf>
          {#if z.darfVerwalten}
            <details class="mehr" bind:open={menueOffen}>
              <summary aria-label="Weitere Schritte für diesen Artikel" title="Mehr">…</summary>
              <div class="mehrliste foliant-farben" use:imBereich={menueOffen}>
                {#if !a.ist_stammbaum}
                  {#if a.bild}
                    <Knopf art="still" onclick={(e: MouseEvent) => ((e.currentTarget as HTMLElement).closest("details")!.open = false, gehe(bildausschnitt(bereich, kennung), e))}>Bildausschnitt ändern</Knopf>
                  {/if}
                  <Knopf art="still" onclick={(e: MouseEvent) => ((e.currentTarget as HTMLElement).closest("details")!.open = false, gehe(doppelseite(bereich, kennung), e))}>Mit anderem Artikel zusammenführen</Knopf>
                  <Knopf art="still" onclick={(e: MouseEvent) => ((e.currentTarget as HTMLElement).closest("details")!.open = false, frageLeeren(false))}>Artikel leeren</Knopf>
                  <Knopf art="still" onclick={leereUndFuegeEin}>Leeren und aus Zwischenablage einfügen</Knopf>
                {/if}
                <Knopf art="still" onclick={() => ((menueOffen = false), (praesentationWaehlen = true))}>Präsentation dazulegen …</Knopf>
                {#if einst.raetsel !== false && SPIELKATEGORIEN.includes(a.typ)}
                  <Raetselhaken {bereich} {kennung} offen={menueOffen} />
                {/if}
                {#if z.mitKi}
                  <Knopf art="still" onclick={() => ((menueOffen = false), (kiwunsch = {}), (kiauftrag = true))}>KI-Auftrag …</Knopf>
                  <Knopf art="still" onclick={() => ((menueOffen = false), (blickwinkel = true))}>Blickwinkel …</Knopf>
                  <!-- „Geheimes mitnehmen“ gilt nur für den Export darunter. -->
                  <hr />
                {/if}
                <Knopf art="still" onclick={() => ((menueOffen = false), (fuerki = true))}>Für KI zusammenstellen …</Knopf>
                <KiExport {bereich} {kennung} beitraege={a.absaetze.some((x) => x.beitrag)} offen={menueOffen} onfertig={() => (menueOffen = false)} />
              </div>
            </details>
          {/if}
        {/if}
        <Knopf art="holz" aria-pressed={leser.lesemodus} onclick={schalteLesemodus}>
          {leser.lesemodus ? "Lesemodus beenden" : "Lesemodus"}
        </Knopf>
      </div>
    </div>
    {#if pfadBesuch.length > 0}
      <p class="besucht">
        Zuvor gelesen:
        {#each pfadBesuch as b, i (b.seite)}
          {#if i > 0}<span aria-hidden="true">{" · "}</span>{/if}
          <a href="#{b.seite}" onclick={(e) => (e.preventDefault(), gehe(b.seite, e))}>{b.titel}</a>
        {/each}
      </p>
    {/if}

    {@render ordnerfolge("oben")}

    {#if a.nur_spielleitung}
      <div class="sl-streifen" role="note"><Zeichen name="schloss" /> Nur für die Spielleitung</div>
    {/if}

    <div class="spalten" class:ohne-inhalt={!inhaltDa} class:ohne-steckbrief={!steckbriefDa}>
      {#if inhaltDa}
        <nav class="inhalt" aria-label="Inhalt">
          <h2>Inhalt · {a.inhalt.length}</h2>
          <ol>
            {#each a.inhalt as u, i (u.anker)}
              {#if imInhalt(u.anker)}
              <li class="ebene-{u.ebene}" class:aktiv={sichtbar === u.anker}><span class="nummer">{marken[i]}</span> <a href="#{u.anker}" onclick={(e) => (e.preventDefault(), springe(u.anker))}>{u.text}</a></li>
              {/if}
            {/each}
          </ol>
        </nav>
      {/if}

      <article class="text" style:font-size="calc(var(--text-normal) * var(--lesegrad))">
        {#if hatEntwurf}
          <Hinweis art="info">
            Du hast an diesem Artikel etwas angefangen, das noch nicht im Wiki steht.
            <Knopf art="neben" data-seite={bearbeitungsseite(bereich, kennung)} onclick={(e: MouseEvent) => gehe(bearbeitungsseite(bereich, kennung), e)}>Weiterschreiben</Knopf>
            <Knopf art="still" onclick={() => (entwurfWeg = true)}>Entwurf verwerfen</Knopf>
          </Hinweis>
        {/if}
        {#if entwurfWeg}
          <Rueckfrage
            titel="Entwurf verwerfen?"
            text="Alles, was du seit dem letzten „Fertig“ an diesem Artikel geändert hast, geht verloren. Im Wiki bleibt er, wie er ist."
            knopf="Entwurf verwerfen"
            gefahr
            onja={verwirfEntwurf}
            onnein={() => (entwurfWeg = false)}
          />
        {/if}
        <header class="titelkopf">
          <h1 class="titelschrift">{a.titel}<Geheimtruhe artikel={a} gross /></h1>
          {#if untertitel}<p class="untertitel">{untertitel}</p>{/if}
          {#if a.namen?.length}<p class="auch">Auch: {a.namen.join(", ")}</p>{/if}
          {#if a.zeithinweis}<p class="zeithinweis" role="note">Im gewählten Weltjahr gibt es dies nicht: {a.zeithinweis}</p>{/if}
          {#each a.zeit as zeile (zeile.art)}
            <p class="zeit">
              <span class="art">{zeile.art}</span>
              <Datumsfenster {zeile} />{#if zeile.rhythmus}{` ${zeile.rhythmus}`}{/if}{#if zeile.kalender}<span class="kalender">{` (${zeile.kalender})`}</span>{/if}{#each (zeile.vollmonde ?? []).filter((m) => z.darfVerwalten || !m.nur_spielleitung) as m (m.name)}<span class="vollmond"><Mondzeichen name={m.name} farbe={m.farbe} bild={m.bild} /></span>{/each}
            </p>
          {/each}
          <span class="foliant-ornament titelzier" aria-hidden="true"></span>
        </header>

        {#if beitragszahl > 1}
          <p class="alleklappen"><Knopf art="still" onclick={() => klappeAlle(!alleOffen)}>{alleOffen ? "Alle zuklappen" : "Alle aufklappen"}</Knopf></p>
        {/if}
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <div class="koerper" style:--trennlinie={`url("${schmuckteil("trennlinie")}")`} bind:this={textfeld} onclick={klickImText} use:zierbuchstabe={einst.initialen && textlaenge > 600} use:medienbilder={a.absaetze} use:verfolge={a.absaetze}>
          {#each stuecke as s (s.i)}
            {#if s.beitrag}
              <details class="beitrag" data-absatz={s.kopf?.id} class:geheim={(s.kopf ?? s.teile[0]?.x)?.nur_spielleitung} ontoggle={(e) => (offeneBeitraege = { ...offeneBeitraege, [s.i]: e.currentTarget.open })}>
                <summary>
                  {#if s.kopf}
                    {@html s.kopf.html}
                  {:else}
                    <span class="beitragsname">Beitrag</span>
                  {/if}
                  {#if (s.kopf ?? s.teile[0]?.x)?.nur_spielleitung}<span class="sl-marke klein"><Zeichen name="schloss" /> Nur Spielleitung</span>{/if}
                </summary>
                {#each s.teile as t (t.x.id ?? t.i)}
                  {@render absatz(t.x)}
                {/each}
              </details>
            {:else}
              {@render absatz(s.x)}
            {/if}
          {:else}
            <div class="leer">
              <span class="feder" style:--bild={`url("${schmuckteil("feder")}")`} aria-hidden="true"></span>
              <p class="leise">Zu diesem Artikel steht noch kein Text da.</p>
            </div>
          {/each}
        </div>

        {@render ordnerfolge("unten")}

        {#each a.untereintraege as g (g.name)}
          <section class="untereintraege">
            <h2>{g.name}</h2>
            <div class="kleinraster">
              {#each g.eintraege as k (k.artikel.kennung)}
                <div>
                  <Kachel {bereich} artikel={k.artikel} kategorie={g.name} klein />
                  {#if k.kinder.length > 0}{@render baum(k.kinder)}{/if}
                </div>
              {/each}
            </div>
          </section>
        {/each}

        {#if a.karten.length > 0}
          <section class="karten">
            <span class="trennlinie" style:--bild={`url("${schmuckteil("trennlinie")}")`} aria-hidden="true"></span>
            <h2>Karten</h2>
            {#each a.karten as k (k.kennung)}
              <figure>
                {#if k.bild}
                  <div class="kartenfeld" use:karte={`${seite}|${k.kennung}`}>
                    <img class="kartenbild" src={dateiUrl(k.bild)} alt={`Karte: ${k.titel}`} draggable="false" />
                    <div class="kartenknoepfe">
                      <button type="button" data-zoom="rein" aria-label="Näher heran">+</button>
                      <button type="button" data-zoom="raus" aria-label="Weiter weg">−</button>
                      <button type="button" data-zoom="zurueck" aria-label="Ganze Karte">⤢</button>
                    </div>
                  </div>
                {/if}
                <figcaption>
                  {@render verweis(k)}
                  {#if k.nur_spielleitung}<span class="leise klein">{" · Nur Spielleitung"}</span>{/if}
                </figcaption>
              </figure>
            {/each}
          </section>
        {/if}

        {#if a.mitglieder && a.mitglieder.length > 0}
          {@const aktuelle = a.mitglieder.filter((m) => !m.ehemalig)}
          {@const ehemalige = a.mitglieder.filter((m) => m.ehemalig)}
          <section class="mitglieder" aria-labelledby="mitglieder-titel">
            <span class="trennlinie" style:--bild={`url("${schmuckteil("trennlinie")}")`} aria-hidden="true"></span>
            <h2 id="mitglieder-titel">Mitglieder <span class="zahl">{`· ${aktuelle.length}`}</span></h2>
            {#if aktuelle.length > 0}{@render mitgliedertabelle(aktuelle)}{:else}<p class="leise">Zurzeit keine.</p>{/if}
            {#if ehemalige.length > 0}
              <h3>Ehemalige Mitglieder <span class="zahl">{`· ${ehemalige.length}`}</span></h3>
              {@render mitgliedertabelle(ehemalige)}
            {/if}
          </section>
        {/if}

        {#if (a.stammbaeume ?? []).length > 0}
          <section class="stammbaeume" aria-labelledby="stammbaeume-titel">
            <span class="trennlinie" style:--bild={`url("${schmuckteil("trennlinie")}")`} aria-hidden="true"></span>
            <h2 id="stammbaeume-titel">Stammbäume <span class="zahl">{`· ${a.stammbaeume!.length}`}</span></h2>
            <ul class="baumliste">
              {#each a.stammbaeume! as b (b.kennung)}
                <li>
                  <Zeichen name="baum" />
                  <a href="#{stammbaumseite(bereich, b.kennung)}" onclick={(e) => (e.preventDefault(), gehe(stammbaumseite(bereich, b.kennung), e))}>{b.titel}</a>
                </li>
              {/each}
            </ul>
          </section>
        {/if}

        <PraesentationenArtikel {bereich} {kennung} lesemodus={leser.lesemodus} bind:waehlt={praesentationWaehlen} />

        {#if a.erwaehnungen.length > 0}
          {@const n = a.erwaehnungen.length}
          {@const alle = alleErwaehnungen === seite}
          <section class="erwaehnt" aria-labelledby="erwaehnt-titel">
            <span class="trennlinie" style:--bild={`url("${schmuckteil("trennlinie")}")`} aria-hidden="true"></span>
            <h2 id="erwaehnt-titel">Wird erwähnt in <span class="zahl">{`· ${n}`}</span></h2>
            <ul class="erwaehnungen">
              {#each alle ? a.erwaehnungen : a.erwaehnungen.slice(0, ERWAEHNUNGEN_ZUERST) as e (e.kennung)}
                <li>
                  {@render verweis(e)}
                  {#if e.kategorie}<span class="leise klein">{` · ${e.kategorie}${e.unter ? ` › ${e.unter}` : ""}`}</span>{/if}
                  {#if e.nur_spielleitung}<span class="sl-wort"><Zeichen name="schloss" /> Nur Spielleitung</span>{/if}
                </li>
              {/each}
            </ul>
            {#if n > ERWAEHNUNGEN_ZUERST}
              <Knopf art="still" aria-expanded={alle} onclick={() => (alleErwaehnungen = alle ? null : seite)}>
                {alle ? "Weniger anzeigen" : `Alle ${n} anzeigen`}
              </Knopf>
            {/if}
          </section>
        {/if}

        {#if z.rolle === "admin"}<SpielernotizenArtikel {bereich} {kennung} frueher={a.frueher} />{/if}
        <Kommentare {bereich} {kennung} />
        <LeseeckeArtikel {bereich} {kennung} frueher={a.frueher} titel={a.titel} knapp={leser.lesemodus} />
      </article>

      {#if steckbriefDa}
        <aside class="steckbrief" aria-label="Steckbrief">
          <div class="portraet" class:quadrat={a.bild && istQuadratisch(a.bildmass)}>
            {#each ["lo", "ro", "lu", "ru"] as ecke (ecke)}
              <span class="ecke {ecke}" style:--bild={`url("${schmuckteil("rahmen-ecke")}")`} aria-hidden="true"></span>
            {/each}
            {#if a.bild}
              <button type="button" class="vergroessern" aria-label={`Bild von ${a.titel} groß ansehen`} onclick={() => (grossbild = { pfad: a!.bild!, titel: a!.titel, ausschnitt: a!.bildmitte ?? { x: 50, y: 30 }, quadrat: istQuadratisch(a!.bildmass) })}>
                <img
                  src={dateiUrl(a.bild, bildbreite(480, a.bildmitte))}
                  alt={a.titel}
                  style={bildlage(a.bildmitte)}
                />
              </button>
            {:else if platz}
              <span class="platzhalter" style:--bild={`url("${platz}")`} aria-hidden="true"></span>
            {/if}
          </div>
          <span class="foliant-ornament steckbriefzier" aria-hidden="true"></span>
          <h2>Steckbrief</h2>
          <dl>
            {#if a.stand}
              <dt>Stand</dt>
              <dd><span class="stand {standart(a.stand)}">{a.stand}</span></dd>
            {/if}
            {#each felder as f (f.kennung)}
              <dt>{f.name}</dt>
              <dd>
                {#each f.werte as w, i (i)}
                  <span class="wert" class:geheim={w.nur_spielleitung} class:ausser-zeit={w.ausser_zeit}>
                    {#if w.verweis}{@render verweis(w.verweis, w.text)}{:else if w.fehlt}<span class="fehlt">{w.text}</span>{:else}{w.text}{/if}
                    {#if wertText(w)}<span class="leise klein">{` (${wertText(w)})`}</span>{/if}
                    {#if w.nur_spielleitung}<span class="sl-klein" title="Nur Spielleitung"><Zeichen name="schloss" /></span>{/if}
                  </span>
                {/each}
              </dd>
              {#if f.kennung === altersplatz}{@render alterszeile()}{/if}
            {/each}
            {#if a.alter && !altersplatz}{@render alterszeile()}{/if}
            {#each a.beziehungen as b, i (i)}
              <dt>{b.art}</dt>
              <dd class:geheim={b.nur_spielleitung} class:ausser-zeit={b.ausser_zeit}>
                {@render verweis(b.ziel)}
                {#if b.name || b.zeit}<span class="leise klein">{` (${[b.name, b.zeit].filter(Boolean).join(", ")})`}</span>{/if}
                {#if b.nur_spielleitung}<span class="sl-klein" title="Nur Spielleitung"><Zeichen name="schloss" /></span>{/if}
              </dd>
            {/each}
          </dl>
          {#if a.tags.length > 0}
            <ul class="tags" aria-label="Tags">
              {#each a.tags as t (t)}<li><button type="button" title={`Alle Artikel mit „${t}“`} onclick={(e) => zeigeTag(t, e)}>{t}</button></li>{/each}
            </ul>
          {/if}
          {#if a.schlagworte?.length}
            <ul class="tags schlagworte" aria-label="Schlagworte">
              {#each a.schlagworte as t (t)}<li><button type="button" title={`Alle Artikel mit „${t}“`} onclick={(e) => zeigeTag(t, e)}>{t}</button></li>{/each}
            </ul>
          {/if}
          {#if a.ist_kalender}<Monatsblatt {bereich} {kennung} stand={a} />{/if}
          {#if bearbeitet}<p class="bearbeitet leise klein" data-testid="letzte-bearbeitung">Zuletzt bearbeitet am {bearbeitet}</p>{/if}
        </aside>
      {/if}
    </div>
  </div>
  {#if leerfrage}
    <Rueckfrage
      {...leerfrage.text === null ? LEEREN_FRAGE : ERSETZEN_FRAGE}
      knopf={leerfrage.text === null ? "Haupttext leeren" : "Leeren und einfügen"}
      gefahr
      onja={leereText}
      onnein={() => (leerfrage = null)}
    />
  {/if}
  {#if kiauftrag && z.mitKi}
    <Auftragsdialog {bereich} wunsch={{ ...kiwunsch, artikel: kennung }} artikeltitel={a?.titel} onschliessen={() => (kiauftrag = false)} />
  {/if}
  {#if blickwinkel && a && z.mitKi}
    <Blickwinkel {bereich} {kennung} titel={a.titel} onschliessen={() => (blickwinkel = false)} onauftrag={(w) => ((blickwinkel = false), (kiwunsch = w), (kiauftrag = true))} />
  {/if}
  {#if fuerki && a}
    <FuerKiDialog {bereich} {kennung} titel={a.titel} onschliessen={() => (fuerki = false)} />
  {/if}
  {#if grossbild}
    <Bildansicht {bereich} pfad={grossbild.pfad} titel={grossbild.titel} ausschnitt={grossbild.ausschnitt ?? null} quadrat={grossbild.quadrat} onschliessen={() => (grossbild = null)} />
  {/if}
  {#if baumAnlegen}
    <StammbaumAnlegen
      {bereich}
      familie={kennung}
      vorschlag="Stammbaum {a.titel}"
      onabbrechen={() => (baumAnlegen = false)}
      onfertig={(k) => {
        baumAnlegen = false;
        z.flaeche.zeige(stammbaumseite(bereich, k));
      }}
    />
  {/if}
{/if}

<style>
  .artikel {
    font-variant-numeric: lining-nums;
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  /* Pfad und Knöpfe stehen auf einer eigenen Leiste, wie im Foliant-Entwurf. */
  .kopfleiste {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-2);
    padding: var(--abstand-1) var(--abstand-2) var(--abstand-1) var(--abstand-4);
  }
  .kopfleiste .schalter :global(button) {
    min-height: 2.25rem;
  }
  .krumen {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1) var(--abstand-2);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .krumen a,
  .besucht a {
    color: var(--text-leise);
  }
  /* Zeitfilter: was nicht zum gewählten Weltjahr passt, steht blass da. */
  .ausser-zeit {
    opacity: 0.45;
  }
  .zeit-marke {
    margin: 0;
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .zeithinweis {
    margin: var(--abstand-2) 0 0;
    font-style: italic;
    color: var(--text-leise);
  }
  .schalter {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .besucht {
    margin: calc(-1 * var(--abstand-2)) 0 0;
    font-size: 0.8rem;
    color: var(--text-leise);
  }
  .sl-streifen {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    padding: var(--abstand-2) var(--abstand-4);
    border-left: 4px solid var(--warnung);
    border-radius: var(--ecke-1);
    background: color-mix(in oklab, var(--warnung) 14%, var(--flaeche-1));
    color: var(--warnung);
    font-weight: 600;
  }

  /* ---------- Spalten ---------- */
  .spalten {
    display: grid;
    grid-template-columns: 14rem minmax(0, 1fr) 19rem;
    grid-template-areas: "inhalt text steckbrief";
    gap: 0;
    align-items: start;
  }
  /* Feine Linien trennen Inhalt, Text und Steckbrief. */
  .spalten > .text {
    align-self: stretch;
    padding: 0 var(--abstand-6);
  }
  .spalten:not(.ohne-inhalt) > .text {
    border-left: var(--rahmen) solid var(--rand);
  }
  .spalten:not(.ohne-steckbrief) > .text {
    border-right: var(--rahmen) solid var(--rand);
  }
  .spalten > .inhalt {
    padding-right: var(--abstand-4);
  }
  .spalten > .steckbrief {
    padding-left: var(--abstand-5);
  }
  .spalten.ohne-inhalt {
    grid-template-columns: minmax(0, 1fr) 18rem;
    grid-template-areas: "text steckbrief";
  }
  .spalten.ohne-steckbrief {
    grid-template-columns: 13rem minmax(0, 1fr);
    grid-template-areas: "inhalt text";
  }
  .spalten.ohne-inhalt.ohne-steckbrief {
    grid-template-columns: minmax(0, 1fr);
    grid-template-areas: "text";
  }
  .inhalt {
    grid-area: inhalt;
    position: sticky;
    top: 0;
    max-height: calc(100vh - 7rem);
    overflow-y: auto;
  }
  .text {
    grid-area: text;
    min-width: 0;
  }
  .steckbrief {
    grid-area: steckbrief;
  }
  @container (width < 75rem) {
    .spalten,
    .spalten.ohne-steckbrief {
      grid-template-columns: minmax(0, 1fr) 16rem;
      grid-template-areas: "inhalt inhalt" "text steckbrief";
      row-gap: var(--abstand-5);
    }
    .spalten:not(.ohne-inhalt) > .text {
      border-left: 0;
      padding-left: 0;
    }
    .spalten.ohne-steckbrief {
      grid-template-columns: minmax(0, 1fr);
      grid-template-areas: "inhalt" "text";
    }
    .inhalt {
      position: static;
      max-height: none;
    }
    .inhalt ol {
      columns: 2 14rem;
    }
  }
  @container (width < 46rem) {
    .spalten > .text {
      border: 0 !important;
      padding: 0;
    }
    .spalten > .steckbrief {
      padding-left: 0;
    }
    .spalten,
    .spalten.ohne-inhalt,
    .spalten.ohne-steckbrief {
      grid-template-columns: minmax(0, 1fr);
      grid-template-areas: none;
      row-gap: 0;
    }
    /* Erst der Titel, dann der Steckbrief mit kleinem Bild, dann der Text (0.4.7). */
    .spalten > .text {
      display: contents;
    }
    .spalten > .text > :global(*) {
      order: 4;
      min-width: 0;
    }
    .spalten > .text > .titelkopf {
      order: 1;
    }
    .spalten > .steckbrief {
      grid-area: auto;
      order: 2;
      margin-bottom: var(--abstand-5);
    }
    .spalten > .inhalt {
      grid-area: auto;
      order: 3;
      margin-bottom: var(--abstand-5);
      padding-right: 0;
    }
    .steckbrief .portraet {
      float: left;
      width: min(9rem, 38%);
      box-sizing: border-box;
      margin: 0 var(--abstand-4) var(--abstand-3) 0;
    }
    .steckbrief .steckbriefzier {
      display: none;
    }
  }

  /* ---------- Inhaltsverzeichnis ---------- */
  .inhalt h2,
  .steckbrief h2 {
    margin: 0 0 var(--abstand-2);
    font-family: var(--schrift-text);
    font-size: 0.75rem;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: var(--akzent-text);
  }
  .inhalt ol {
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: var(--text-klein);
  }
  /* Nummer und Text stehen in zwei Spalten, damit lange Titel sauber umbrechen. */
  .inhalt li {
    display: grid;
    break-inside: avoid;
    grid-template-columns: 2em minmax(0, 1fr);
    gap: var(--abstand-1);
    margin-bottom: var(--abstand-1);
    padding: 0.3em var(--abstand-2);
    border: var(--rahmen) solid transparent;
    border-radius: var(--ecke-1);
    line-height: 1.35;
  }
  .inhalt li.aktiv {
    border-color: var(--akzent);
    background: var(--foliant-wahl, var(--flaeche-2));
  }
  .inhalt li.aktiv a {
    color: var(--akzent-text);
  }
  .inhalt li.ebene-3,
  .inhalt li.ebene-4 {
    margin-left: var(--abstand-3);
  }
  .nummer {
    color: var(--akzent-text);
    font-variant-numeric: tabular-nums lining-nums;
  }
  .inhalt a {
    color: var(--text);
    text-decoration: none;
  }
  .inhalt a:hover {
    color: var(--akzent-text);
    text-decoration: underline;
  }

  /* ---------- Text ---------- */
  .titelkopf {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: var(--abstand-1);
    margin-bottom: var(--abstand-5);
  }
  h1 {
    margin: 0;
    font-family: var(--schrift-titel);
    font-size: calc(var(--text-haupttitel) * 1.1);
    font-weight: 600;
    line-height: 1.15;
  }
  .untertitel {
    margin: 0;
    font-family: var(--schrift-titel);
    font-style: italic;
    font-size: var(--text-gross);
    color: var(--text-leise);
  }
  .zeit {
    margin: 0;
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .zeit .art {
    font-weight: 600;
    color: var(--text);
  }
  .vollmond {
    margin-left: var(--abstand-1);
  }
  .titelzier {
    width: min(26rem, 90%);
    margin-top: var(--abstand-3);
  }
  .steckbriefzier {
    margin-bottom: var(--abstand-3);
  }
  .trennlinie,
  .feder {
    display: block;
    background: var(--akzent);
    mask: var(--bild) center / contain no-repeat;
  }
  .trennlinie {
    width: min(20rem, 80%);
    height: 1.4rem;
    margin: var(--abstand-6) auto var(--abstand-3);
    background: var(--text-leise);
  }
  .feder {
    width: 3rem;
    height: 3rem;
    margin: 0 auto;
    background: var(--text-leise);
  }
  .leer {
    text-align: center;
    padding: var(--abstand-5);
  }
  .koerper {
    max-width: var(--textbreite);
    font-size: 1.07em;
    line-height: calc(1.7 * var(--zeilenfaktor));
  }
  /* Ein Beitrag steht in einem Kasten und ist zu Beginn eingeklappt. */
  .mehr {
    position: relative;
  }
  .mehr summary {
    list-style: none;
    cursor: pointer;
    min-height: var(--ziel);
    min-width: var(--ziel);
    display: grid;
    place-items: center;
    border-radius: var(--ecke-1);
    color: var(--text-leise);
  }
  .mehr summary::-webkit-details-marker {
    display: none;
  }
  .mehr summary:hover,
  .mehr[open] summary {
    background: var(--flaeche-2);
    color: var(--text);
  }
  .mehrliste {
    position: absolute;
    right: 0;
    top: 100%;
    z-index: 20;
    display: flex;
    flex-direction: column;
    align-items: stretch;
    box-sizing: border-box;
    width: max-content;
    padding: var(--abstand-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: var(--text);
    box-shadow: var(--schatten-2);
  }
  .mehrliste hr {
    width: 100%;
    margin: var(--abstand-1) 0;
    border: 0;
    border-top: var(--rahmen) solid var(--rand);
  }
  /* Neben der Seitenleiste ist bei großer Schrift wenig Platz. */
  .mehrliste :global(.knopf) {
    white-space: normal;
  }
  .beitrag {
    margin: var(--abstand-4) 0;
    border: var(--rahmen) solid color-mix(in oklab, var(--akzent) 45%, var(--rand));
    border-radius: var(--ecke-2);
    background: color-mix(in oklab, var(--akzent) 5%, transparent);
  }
  .beitrag > :global(*:not(summary)) {
    padding-inline: var(--abstand-4);
  }
  .beitrag[open] {
    padding-bottom: var(--abstand-3);
  }
  .beitrag summary {
    display: flex;
    align-items: center;
    gap: var(--abstand-3);
    padding: var(--abstand-2) var(--abstand-4);
    cursor: pointer;
    list-style: none;
  }
  .beitrag summary::-webkit-details-marker {
    display: none;
  }
  .beitrag summary::before {
    content: "▸";
    color: var(--akzent-text);
    transition: transform var(--tempo);
  }
  .beitrag[open] summary::before {
    transform: rotate(90deg);
  }
  .beitrag summary :global(h1),
  .beitrag summary :global(h2),
  .beitrag summary :global(h3),
  .beitrag summary :global(h4) {
    margin: 0;
    font-size: var(--text-normal);
  }
  .beitrag.geheim {
    border-color: var(--warnung);
  }
  .beitragsname {
    font-family: var(--schrift-titel);
  }
  .absatz.geheim {
    padding: var(--abstand-1) var(--abstand-4);
    border-left: 3px solid var(--warnung);
    background: color-mix(in oklab, var(--warnung) 7%, transparent);
  }
  .sl-marke {
    display: flex;
    align-items: center;
    gap: var(--abstand-1);
    margin: var(--abstand-2) 0 0;
    font-size: 0.75rem;
    font-weight: 600;
    color: var(--warnung);
  }
  .koerper :global(h2),
  .untereintraege h2,
  .karten h2,
  .mitglieder h2,
  .stammbaeume h2,
  .erwaehnt h2 {
    margin: var(--abstand-6) 0 var(--abstand-3);
    padding-bottom: var(--abstand-1);
    font-family: var(--schrift-titel);
    font-size: 1.45em;
    font-weight: 600;
    /* Regalbrett mit Goldfaden */
    border-bottom: 2px solid var(--rand);
    box-shadow: 0 1px 0 var(--akzent);
  }
  .koerper :global(h3) {
    margin: var(--abstand-5) 0 var(--abstand-2);
    font-family: var(--schrift-titel);
    font-size: 1.2em;
  }
  .koerper :global(h4) {
    margin: var(--abstand-4) 0 var(--abstand-2);
    font-size: 1em;
  }
  /* Trennlinien aus dem Text werden zum Zierstrich. */
  .koerper :global(hr) {
    width: min(16rem, 60%);
    height: 1.2rem;
    margin: var(--abstand-5) auto;
    border: 0;
    background: var(--text-leise);
    mask: var(--trennlinie) center / contain no-repeat;
    opacity: 0.7;
  }
  .koerper :global(blockquote) {
    margin: var(--abstand-4) 0;
    padding: var(--abstand-2) var(--abstand-4);
    border-left: 3px solid var(--akzent);
    font-style: italic;
    color: var(--text-leise);
  }
  .koerper :global(table) {
    border-collapse: collapse;
    margin: var(--abstand-4) 0;
  }
  .koerper :global(th),
  .koerper :global(td) {
    padding: var(--abstand-1) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
  }
  .koerper :global(img) {
    max-width: 100%;
  }
  .koerper :global(img[data-pfad]) {
    cursor: zoom-in;
  }
  /* Verweise sind immer fein unterstrichen, fehlende gestrichelt. */
  .artikel :global(a.verweis),
  .koerper :global(a.extern) {
    color: var(--akzent-text);
    text-decoration: underline;
    text-decoration-thickness: 1px;
    text-underline-offset: 0.18em;
  }
  .koerper :global(a.verweis.fehlt),
  .fehlt {
    color: var(--text-leise);
    text-decoration: underline dashed;
    text-decoration-thickness: 1px;
    text-underline-offset: 0.18em;
  }
  /* Der Absatz mit dem Zierbuchstaben ist mindestens so hoch wie dieser, damit
     nichts Folgendes um ihn herumfließt. */
  .koerper :global(p.mit-initiale) {
    display: flow-root;
  }
  .koerper :global(.initiale) {
    float: left;
    height: calc(2 * 1.7em + 0.2em);
    width: calc((2 * 1.7em + 0.2em) * var(--verhaeltnis));
    margin: 0.3em var(--abstand-2) 0 0;
    background: var(--akzent);
    mask: var(--bild) center / contain no-repeat;
  }
  .koerper :global(p.mit-initiale::first-letter) {
    /* Der Buchstabe steckt im Zierbild; im Text bleibt er für Vorleseprogramme. */
    font-size: 0;
  }

  /* ---------- Wird erwähnt in ---------- */
  .stern.an {
    color: var(--akzent);
  }
  .stern.an :global(svg) {
    fill: currentColor;
  }
  .baumliste {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-4);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .baumliste li {
    display: inline-flex;
    gap: var(--abstand-1);
    align-items: center;
  }
  .stammbaeume .zahl,
  .mitglieder .zahl,
  .erwaehnt .zahl {
    font-family: var(--schrift-text);
    font-size: var(--text-normal);
    font-weight: 400;
    color: var(--text-leise);
  }
  .erwaehnungen {
    margin: 0 0 var(--abstand-3);
    padding: 0;
    list-style: none;
    columns: 2 18rem;
    column-gap: var(--abstand-6);
  }
  .erwaehnungen li {
    break-inside: avoid;
    padding: var(--abstand-1) 0;
  }
  .sl-wort {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-1);
    margin-left: var(--abstand-2);
    font-size: 0.75rem;
    font-weight: 600;
    color: var(--warnung);
  }

  /* ---------- Untereinträge und Karten ---------- */
  .kleinraster {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(8rem, 1fr));
    gap: var(--abstand-3);
  }
  .baum {
    margin: var(--abstand-1) 0 0;
    padding-left: var(--abstand-4);
    font-size: var(--text-klein);
  }
  figure {
    margin: 0 0 var(--abstand-5);
  }
  .kartenfeld {
    position: relative;
    overflow: hidden;
    height: min(34rem, 70vh);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-3);
    cursor: grab;
    touch-action: none;
  }
  .kartenbild {
    width: 100%;
    height: 100%;
    object-fit: contain;
    transform-origin: 0 0;
    user-select: none;
  }
  .kartenknoepfe {
    position: absolute;
    top: var(--abstand-2);
    right: var(--abstand-2);
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .kartenknoepfe button {
    width: var(--ziel);
    height: var(--ziel);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: var(--text);
    font: inherit;
    font-size: var(--text-gross);
    cursor: pointer;
  }
  figcaption {
    margin-top: var(--abstand-1);
    text-align: center;
    font-size: var(--text-klein);
  }

  /* ---------- Steckbrief ---------- */
  .portraet {
    position: relative;
    aspect-ratio: 4 / 5;
    margin-bottom: var(--abstand-4);
    padding: var(--abstand-2);
    border: 4px double var(--akzent);
    background: var(--flaeche-3);
  }
  .portraet.quadrat {
    aspect-ratio: 1;
  }
  .vergroessern {
    position: absolute;
    inset: var(--abstand-2);
    overflow: hidden;
    padding: 0;
    border: 0;
    background: none;
    cursor: zoom-in;
  }
  .portraet img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .portraet .platzhalter {
    position: absolute;
    inset: 22%;
    background: var(--text-leise);
    mask: var(--bild) center / contain no-repeat;
    opacity: 0.55;
  }
  .ecke {
    position: absolute;
    z-index: 1;
    width: 1.6rem;
    height: 1.6rem;
    background: var(--akzent);
    mask: var(--bild) center / contain no-repeat;
  }
  .ecke.lo {
    top: -0.55rem;
    left: -0.55rem;
  }
  .ecke.ro {
    top: -0.55rem;
    right: -0.55rem;
    transform: scaleX(-1);
  }
  .ecke.lu {
    bottom: -0.55rem;
    left: -0.55rem;
    transform: scaleY(-1);
  }
  .ecke.ru {
    bottom: -0.55rem;
    right: -0.55rem;
    transform: scale(-1, -1);
  }
  /* Der Steckbrief als Tabelle mit feinen Linien, wie im Foliant-Entwurf. */
  dl {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 0 var(--abstand-4);
    margin: 0;
    font-size: var(--text-klein);
    border-top: var(--rahmen) solid var(--rand);
  }
  dt,
  dd {
    padding: var(--abstand-2) 0;
    border-bottom: var(--rahmen) solid var(--rand);
  }
  dt {
    color: var(--text-leise);
  }
  dd {
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 0.15rem;
  }
  dd.geheim,
  .wert.geheim {
    color: var(--warnung);
  }
  .sl-klein {
    display: inline-flex;
    vertical-align: middle;
    color: var(--warnung);
  }
  .stand {
    font-weight: 600;
  }
  .stand.alt {
    color: var(--warnung);
  }
  .stand.neu {
    color: var(--erfolg);
  }
  .stand.sonst {
    color: var(--info);
  }
  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
    margin: var(--abstand-4) 0 0;
    padding: 0;
    list-style: none;
  }
  .bearbeitet {
    margin: var(--abstand-3) 0 0;
    text-align: center;
  }
  .tags.schlagworte {
    margin-top: var(--abstand-2);
  }
  .schlagworte li {
    border-style: dashed;
  }
  .auch {
    margin: var(--abstand-1) 0 0;
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .folge {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-2);
  }
  .schritte {
    display: inline-flex;
    gap: var(--abstand-1);
  }
  .alleklappen {
    margin: 0 0 var(--abstand-2);
    text-align: right;
  }
  .tags button {
    padding: 0.1rem var(--abstand-2);
    border: 0;
    border-radius: inherit;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .tags button:hover {
    color: var(--text);
    text-decoration: underline;
  }
  .tags li {
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    font-size: 0.75rem;
    color: var(--text-leise);
  }
</style>
