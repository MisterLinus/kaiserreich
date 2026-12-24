<script lang="ts" module>
  /** Der zuletzt gezeigte Ausschnitt je Baum: „Zurück“ landet wieder dort. */
  const ausschnitte = new Map<string, { links: number; pxJeJahr: number; oben: number }>();
</script>

<script lang="ts">
  // Ein Historikbaum als aufgeschlagenes Buch (Umbau in 0.4.4): Balken auf
  // einem waagerechten Zeitstrahl. Mausrad zoomt vom Jahrtausend bis zum
  // Jahr, Ziehen auf freier Fläche verschiebt in alle Richtungen. Nur nach
  // „Bearbeiten“ legt die Spielleitung Balken an (Doppelklick, langer
  // Fingerdruck, Knopf), zieht sie und verknüpft sie im kleinen Feld. Den
  // Artikel ändert die App nur über „Artikel anpassen“.
  import { sobaldSichtbar } from "../lib/sichtbar";
  import { bildbreite, bildlage, zoomVon } from "../lib/bildlage";
  import Balkenfeld from "../ansichten/Balkenfeld.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import ereignisbild from "../design/wiki/historik/ereignis.png";
  import kriegbild from "../design/wiki/historik/krieg.png";
  import siegelbild from "../design/wiki/historik/siegel.png";
  import {
    dateiUrl,
    fehlertext,
    historikTage,
    ladeHistorikbaum,
    ladeWikiuebersicht,
    neueHistorikzeile,
    setzeArtikelzeit,
    setzeArtikelzeitAusTagen,
    speichereHistorikbaum,
    type Bezug,
    type Historikansicht,
    type Historikbalken,
    type Historikbaum,
    type Historikmarke,
    type Historikzeile,
    type Kurz,
  } from "../lib/kern";
  import {
    GROESST,
    KLEINST,
    NAME_BREIT,
    RASTER_PX,
    UEBER_BALKEN,
    ZEILE_H,
    balkenfarbe,
    freieReihe,
    jahresschritt,
    mitReihen,
    neueZeilenId,
    nimmHistorikSchrittZurueck,
    ordneNamen,
    rasteTagEin,
    reiheDarueber,
    reihenlage,
    verschiebe,
    type Hindernis,
    type Kurzbalken,
    type Namensfassung,
    type Rastziel,
  } from "../lib/historik";
  import { textbreite, vergissTextbreiten } from "../lib/textbreite";
  import { tick } from "svelte";
  import { artikelseite, artikeltitel } from "../lib/wiki.svelte";
  import { dieseAnmeldung } from "../lib/anmelderunde";
  import { nacheinander, UNVERAENDERT } from "../lib/reihe";
  import { holeZustand } from "../lib/zustand.svelte";

  type Props = {
    bereich: string;
    kennung: string;
    /** Nur für die Testansicht: ein erfundener Baum. Dann wird nichts gelesen oder gespeichert. */
    probe?: Historikansicht;
    /** Wie Namen über kurzen Balken stehen. */
    fassung?: Namensfassung;
  };
  let { bereich, kennung, probe, fassung = "versetzt" }: Props = $props();
  const z = holeZustand();
  const spielleitung = $derived(z.darfVerwalten && !probe);

  let baum = $state<Historikansicht | null>(null);
  let fehler = $state<string | null>(null);
  let kalender = $state<Bezug[]>([]);

  async function lade() {
    if (probe) {
      baum = probe;
      return;
    }
    const gilt = dieseAnmeldung();
    try {
      baum = await ladeHistorikbaum(bereich, kennung);
      if (gilt()) artikeltitel[`artikel:${bereich}:${kennung}`] = baum.titel;
      fehler = null;
    } catch (f) {
      fehler = fehlertext(f);
    }
  }

  $effect(() => {
    void lade().then(() =>
      requestAnimationFrame(() => sobaldSichtbar(flaeche, () => {
        const alt = ausschnitte.get(`${bereich}:${kennung}`);
        const start = baum?.roh.start;
        let oben = 0;
        if (alt) ({ links, pxJeJahr, oben } = alt);
        else if (start) {
          // Der gemerkte Standard: dieselbe Mitte, auch in einem anders breiten Fenster.
          pxJeJahr = Math.min(GROESST, Math.max(KLEINST, start.zoom));
          links = start.x - (flaeche?.clientWidth || breite) / pxJeTag / 2;
          oben = lage.y(Math.max(0, start.y));
        } else einpassen();
        steht = true;
        if (oben) void tick().then(() => flaeche && (flaeche.scrollTop = oben));
      })),
    );
    if (probe) return;
    ladeWikiuebersicht(bereich)
      .then((u) => (kalender = u.kalender.filter((k) => spielleitung || !k.nur_spielleitung)))
      .catch(() => {});
  });

  // ---------- Bearbeiten ----------

  let bearbeiten = $state(false);
  let gewaehlt = $state<string | null>(null);
  /** Gerade angelegt und die Zeit noch nicht selbst gesetzt: Verknüpfen übernimmt die des Artikels. */
  let frisch = $state<string | null>(null);

  function schalteBearbeiten() {
    bearbeiten = !bearbeiten;
    gewaehlt = null;
    frisch = null;
  }

  // ---------- Zeitachse: verschieben und zoomen ----------

  let flaeche = $state<HTMLDivElement | null>(null);
  let breite = $state(900);
  /** Eine Zeile Text in Bildpunkten und die Schrift der Namen, zum Ausmessen. */
  let rem = $state(16);
  let schrift = $state("");
  let schriftstand = $state(0);
  /** Der Tag am linken Rand der Zeitachse. */
  let links = $state(0);
  let pxJeJahr = $state(4);
  /** Erst wenn der Ausschnitt steht, merkt ihn sich die Seite. */
  let steht = $state(false);
  const jahreslaenge = $derived(Math.max(1, baum?.jahreslaenge ?? 365));
  const pxJeTag = $derived(pxJeJahr / jahreslaenge);
  const xVon = (tag: number) => (tag - links) * pxJeTag;
  const tagBei = (x: number) => links + x / pxJeTag;

  // Die Breite der Fläche, neu gemessen, wenn sich das Fenster ändert.
  $effect(() => {
    const f = flaeche;
    if (!f) return;
    const miss = () => {
      breite = f.clientWidth || 900;
      rem = parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
      schrift = `600 ${rem}px ${getComputedStyle(f).getPropertyValue("--schrift-titel").trim() || "serif"}`;
    };
    // Im verdeckten Tab gibt es keine Breite: Dann wird beim Aufdecken noch einmal gemessen.
    const neu = () => {
      miss();
      if (!f.clientWidth) sobaldSichtbar(f, miss);
    };
    neu();
    window.addEventListener("resize", neu);
    let da = true;
    // Kommt die Schrift erst jetzt an, sind die Namen anders breit.
    document.fonts?.ready.then(() => {
      if (!da) return;
      vergissTextbreiten();
      schriftstand++;
    });
    return () => {
      da = false;
      window.removeEventListener("resize", neu);
    };
  });

  $effect(() => {
    if (baum && steht) ausschnitte.set(`${bereich}:${kennung}`, { links, pxJeJahr, oben: rollt });
  });

  function einpassen() {
    if (!baum) return;
    const w = Math.max(200, flaeche?.clientWidth || 900);
    const tage = Math.max(jahreslaenge, baum.bis - baum.von);
    pxJeJahr = Math.min(GROESST, Math.max(KLEINST, (w / tage) * jahreslaenge));
    links = baum.von;
    // Fähnchen am rechten Ende brauchen Platz hinter dem letzten Balken.
    const ganz = tage * pxJeTag;
    const drueber = Math.max(0, ...kurze.map((k) => (namen.get(k.id)?.x ?? 0) + k.breit)) - ganz;
    if (drueber > 0) pxJeJahr = Math.max(KLEINST, (pxJeJahr * Math.max(w / 2, w - drueber - 8)) / w);
  }

  /** Merkt Zoom und Stelle im Baum: So öffnet er sich künftig für alle (0.4.5). */
  async function merkeStandard() {
    const start = { x: tagBei(breite / 2), y: lage.stelle(flaeche?.scrollTop ?? 0), zoom: pxJeJahr };
    await aendere("Standard-Ansicht gemerkt", (b) => ({ ...b, start }));
    if (baum?.roh.start?.zoom === start.zoom) z.melde("Dieser Historikbaum öffnet sich ab jetzt so, wie du ihn gerade siehst.");
  }

  /** Verschiebt die Ansicht, aber nie so weit, dass der Strahl ganz verschwindet. */
  function schiebeNach(tag: number) {
    if (!baum) return;
    const halb = breite / pxJeTag / 2;
    links = Math.min(Math.max(tag, baum.von - halb), Math.max(baum.bis - halb, baum.von - halb));
  }

  function zoome(faktor: number, umX?: number) {
    const x = umX ?? breite / 2;
    const tag = tagBei(x);
    pxJeJahr = Math.min(GROESST, Math.max(KLEINST, pxJeJahr * faktor));
    links = tag - x / (pxJeJahr / jahreslaenge);
  }

  function rad(e: WheelEvent) {
    e.preventDefault();
    const r = flaeche?.getBoundingClientRect();
    const x = r ? e.clientX - r.left : undefined;
    if (e.shiftKey || Math.abs(e.deltaX) > Math.abs(e.deltaY)) {
      schiebeNach(links + (e.shiftKey ? e.deltaY : e.deltaX) / pxJeTag);
      return;
    }
    zoome(e.deltaY < 0 ? 1.2 : 1 / 1.2, x);
  }

  function taste(e: KeyboardEvent) {
    if (e.target instanceof HTMLInputElement || e.target instanceof HTMLSelectElement) return;
    const schritt = 80 / pxJeTag;
    if (e.key === "ArrowLeft") schiebeNach(links - schritt);
    else if (e.key === "ArrowRight") schiebeNach(links + schritt);
    else if (e.key === "ArrowUp" && flaeche) flaeche.scrollTop -= ZEILE_H;
    else if (e.key === "ArrowDown" && flaeche) flaeche.scrollTop += ZEILE_H;
    else if (e.key === "+" || e.key === "=") zoome(1.25);
    else if (e.key === "-") zoome(0.8);
    else if (e.key === "0") einpassen();
    else return;
    e.preventDefault();
  }

  // ---------- Scrollleiste (Schritt 9) ----------
  // Sie zeigt, wo die Ansicht im ganzen Zeitraum des Baums steht. Der Schieber
  // lässt sich ziehen, ein Klick in die Leiste springt an diese Stelle.

  const sichtbar = $derived(Math.max(1, breite / pxJeTag));
  /** Der ganze Zeitraum mit etwas Rand, dazu immer der sichtbare Ausschnitt. */
  const spanne = $derived.by(() => {
    if (!baum) return { von: 0, bis: 1 };
    const rand = Math.max(jahreslaenge, (baum.bis - baum.von) * 0.05);
    return { von: Math.min(baum.von - rand, links), bis: Math.max(baum.bis + rand, links + sichtbar) };
  });
  const schieber = $derived.by(() => {
    const ganz = Math.max(1, spanne.bis - spanne.von);
    const breit = Math.min(100, Math.max(3, (sichtbar / ganz) * 100));
    return { links: Math.min(100 - breit, ((links - spanne.von) / ganz) * 100), breite: breit };
  });
  let leiste = $state<HTMLDivElement | null>(null);
  let leistenzug = $state<{ x: number; links: number; tageJePx: number } | null>(null);

  function schieberRunter(e: PointerEvent) {
    e.stopPropagation();
    const w = leiste?.clientWidth || 1;
    leistenzug = { x: e.clientX, links, tageJePx: (spanne.bis - spanne.von) / w };
    (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
  }
  function schieberZieht(e: PointerEvent) {
    if (leistenzug) links = leistenzug.links + (e.clientX - leistenzug.x) * leistenzug.tageJePx;
  }
  /** Ein Klick neben den Schieber: Die Ansicht springt mit ihrer Mitte dorthin. */
  function leisteKlick(e: MouseEvent) {
    const r = leiste?.getBoundingClientRect();
    if (!r || r.width === 0) return;
    const tag = spanne.von + ((e.clientX - r.left) / r.width) * (spanne.bis - spanne.von);
    links = tag - sichtbar / 2;
  }
  function leisteTaste(e: KeyboardEvent) {
    if (e.key === "ArrowLeft") links -= sichtbar / 10;
    else if (e.key === "ArrowRight") links += sichtbar / 10;
    else if (e.key === "PageUp") links -= sichtbar;
    else if (e.key === "PageDown") links += sichtbar;
    else return;
    e.preventDefault();
  }

  // Jahresstriche: nur die sichtbaren, und nur so viele, dass sie sich nicht drängen.
  const schrittJahre = $derived(jahresschritt(pxJeJahr));
  const striche = $derived.by(() => {
    if (!baum) return [];
    const von = tagBei(-40);
    const bis = tagBei(breite + 40);
    const passend = baum.jahre.filter((j) => j.tag >= von && j.tag <= bis);
    const mitSchritt = passend.filter((j) => j.jahr % schrittJahre === 0);
    // Zu lange Spannen: Der Kern schickt dann nur jedes zehnte oder hundertste Jahr.
    return (mitSchritt.length ? mitSchritt : passend).slice(0, 400);
  });

  // ---------- Schalter ----------

  let blassAus = $state(false);
  const zeilen = $derived((baum?.zeilen ?? []).filter((z) => !blassAus || !z.nur_spielleitung));

  // ---------- Speichern mit Rückgängig ----------

  /** Alles, was diesen Baum ändert, läuft nacheinander, auch Rückgängig. */
  const inReihe = <T,>(arbeit: () => Promise<T>) => nacheinander(`historik:${bereich}:${kennung}`, arbeit);

  /** Der Baum, wie er gerade gespeichert ist. Die Anzeige zieht gleich mit, denn freie Reihen richten sich nach ihr. */
  async function jetzigerBaum(): Promise<Historikbaum> {
    baum = await ladeHistorikbaum(bereich, kennung);
    return $state.snapshot(baum.roh) as Historikbaum;
  }
  const speichere = (b: Historikbaum) => speichereHistorikbaum(bereich, kennung, b);

  /**
   * Nimmt einen Schritt zurück oder wiederholt ihn. Ist danach nichts anders zu
   * sehen, ist das ein Fehler. Eine Reihe, die nur festgeschrieben wird, zählt nicht.
   */
  const nimm = (schritt: () => { von: Historikbaum; nach: Historikbaum }) =>
    inReihe(async () => {
      const sichtbar = () => JSON.stringify(baum && { ...baum, roh: mitReihen(baum.roh, baum.zeilen) });
      const jetzt = await jetzigerBaum();
      const davor = sichtbar();
      const { von, nach } = schritt();
      await speichere(nimmHistorikSchrittZurueck(jetzt, von, nach));
      await lade();
      if (!fehler && sichtbar() === davor) throw UNVERAENDERT;
    });

  /** Ändert den Baum, wie er jetzt in der Datei steht: Die Anzeige kann älter sein. */
  async function aendere(name: string, aendern: (b: Historikbaum) => Historikbaum) {
    if (!baum || probe) return;
    const gilt = dieseAnmeldung();
    try {
      await inReihe(async () => {
        const vorher = await jetzigerBaum();
        const ziel = aendern(structuredClone(vorher));
        if (JSON.stringify(ziel) === JSON.stringify(vorher)) return;
        await speichere(ziel);
        let nachher = ziel;
        if (gilt())
          z.verlauf.merke({
            name,
            zurueck: () => nimm(() => ({ von: nachher, nach: vorher })),
            wieder: () => nimm(() => ({ von: vorher, nach: nachher })),
          });
        // Der Kern lässt leere Angaben weg. Verglichen wird später mit dem,
        // was wirklich in der Datei steht.
        await lade();
        if (!fehler && baum) nachher = $state.snapshot(baum.roh) as Historikbaum;
      });
    } catch (f) {
      if (gilt()) z.melde(`Der Historikbaum ließ sich nicht ändern: ${fehlertext(f)}`);
      await lade();
    }
  }

  /** Schaltet um, was die Anzeige gerade zeigt; so steht es auch auf dem Knopf. */
  function mitSchalter(feld: "lebensdaten_aus" | "einrasten_aus") {
    const aus = !baum?.roh[feld];
    return (b: Historikbaum) => ({ ...b, [feld]: aus });
  }

  /** Ändert Balken. Dabei bekommt jeder die Reihe fest, in der er zu sehen ist. */
  const aendereBalken = (name: string, aendern: (b: Historikbaum) => Historikbaum) => aendere(name, (b) => aendern(mitReihen(b, baum?.zeilen ?? [])));

  /** Setzt Angaben eines Balkens und sucht ihm eine freie Reihe, wenn er sonst einen anderen verdeckt. */
  const mitAngaben = (id: string, felder: Partial<Historikzeile>) => (b: Historikbaum) => ({
    ...b,
    zeilen: (b.zeilen ?? []).map((z) => {
      if (z.id !== id) return z;
      const neu = { ...z, ...felder };
      return { ...neu, reihe: frei({ id, reihe: neu.reihe ?? 0, von: neu.von ?? null, bis: neu.bis ?? null }) };
    }),
  });

  /** Rückt einen Balken von dort, wo er gerade gespeichert ist. So zählt jeder Tastendruck, auch bei gehaltener Taste. */
  const gerueckt = (id: string, rueckt: (z: Historikzeile) => Partial<Historikzeile>) => (b: Historikbaum) => {
    const da = b.zeilen?.find((z) => z.id === id);
    return da ? mitAngaben(id, rueckt(da))(b) : b;
  };

  const frei = (balken: { id: string; reihe: number; von: number | null; bis: number | null }) => freieReihe(baum?.zeilen ?? [], balken, baum?.gegenwart ?? null);

  // ---------- Balken ziehen ----------

  type Ziehen = {
    id: string;
    teil: "ganz" | "anfang" | "ende";
    startX: number;
    startY: number;
    reihe: number;
    von: number | null;
    bis: number | null;
    bewegt: boolean;
  };
  let ziehen = $state<Ziehen | null>(null);
  /** Vorschau während des Ziehens. */
  let vorschau = $state<{ id: string; reihe: number; von: number | null; bis: number | null } | null>(null);
  let hilfe = $state<number | null>(null);
  let schwenk: { x: number; y: number; links: number; oben: number } | null = null;
  /** Langer Fingerdruck auf freier Fläche legt einen Balken an. */
  let druck: ReturnType<typeof setTimeout> | undefined;
  let schwenkt = $state(false);

  function rastziele(ohne: string): Rastziel[] {
    const aus: Rastziel[] = [];
    for (const j of baum?.jahre ?? []) aus.push({ tag: j.tag, art: "jahr" });
    for (const z of baum?.zeilen ?? []) {
      if (z.id === ohne) continue;
      if (z.von !== null) aus.push({ tag: z.von, art: "balken" });
      if (z.bis !== null) aus.push({ tag: z.bis, art: "balken" });
    }
    for (const z of baum?.zeilen ?? []) for (const m of z.marken) aus.push({ tag: m.tag, art: "ereignis" });
    if (baum?.gegenwart != null) aus.push({ tag: baum.gegenwart, art: "gegenwart" });
    return aus;
  }

  /** Hält den Zeiger fest, damit Ziehen auch außerhalb des Balkens weitergeht. */
  function fange(e: PointerEvent) {
    try {
      (e.currentTarget as Element).setPointerCapture?.(e.pointerId);
    } catch {
      // Ohne aktiven Zeiger (etwa im Test) geht es auch so: Das Fenster hört mit.
    }
  }

  function balkenRunter(e: PointerEvent, z: Historikbalken, teil: Ziehen["teil"]) {
    if (!bearbeiten || e.button !== 0 || z.von === null) return;
    e.stopPropagation();
    fange(e);
    ziehen = { id: z.id, teil, startX: e.clientX, startY: e.clientY, reihe: z.reihe, von: z.von, bis: z.bis, bewegt: false };
  }

  function bewege(e: PointerEvent) {
    if (schwenk) {
      const [dx, dy] = [e.clientX - schwenk.x, e.clientY - schwenk.y];
      if (Math.hypot(dx, dy) > 8) clearTimeout(druck);
      schiebeNach(schwenk.links - dx / pxJeTag);
      if (flaeche) flaeche.scrollTop = schwenk.oben - dy;
      return;
    }
    if (!ziehen || !baum) return;
    let dx = e.clientX - ziehen.startX;
    const dy = e.clientY - ziehen.startY;
    if (!ziehen.bewegt && Math.abs(dx) < 3 && Math.abs(dy) < 6) return;
    ziehen.bewegt = true;
    const reihe = ziehen.teil === "ganz" ? lage.naechste(lage.oben(ziehen.reihe) + dy) : ziehen.reihe;
    // Nur in eine andere Reihe gezogen: Ein kleiner Schlenker ändert die Zeit nicht.
    if (reihe !== ziehen.reihe && Math.abs(dx) < RASTER_PX * 2 && !e.altKey) dx = 0;
    const delta = Math.round(dx / pxJeTag);
    let neu = verschiebe({ von: ziehen.von, bis: ziehen.bis }, ziehen.teil, delta);
    hilfe = null;
    if (dx !== 0 && !e.altKey && !baum.roh.einrasten_aus) {
      const reichweite = RASTER_PX / pxJeTag;
      const ziele = rastziele(ziehen.id);
      // Ganz verschoben: Es rastet das Ende ein, das näher an einem Ziel liegt.
      const kanten: ("anfang" | "ende")[] = ziehen.teil === "ganz" ? ["anfang", "ende"] : [ziehen.teil];
      let best: { d: number; kante: "anfang" | "ende"; tag: number } | null = null;
      for (const k of kanten) {
        const wert = k === "anfang" ? neu.von : neu.bis;
        if (wert === null) continue;
        const r = rasteTagEin(wert, ziele, reichweite);
        if (r.ziel && (!best || Math.abs(r.tag - wert) < best.d)) best = { d: Math.abs(r.tag - wert), kante: k, tag: r.tag };
      }
      if (best) {
        const verschub = best.tag - (best.kante === "anfang" ? neu.von! : neu.bis!);
        neu = ziehen.teil === "ganz" ? verschiebe(neu, "ganz", verschub) : verschiebe(neu, best.kante, verschub);
        hilfe = best.tag;
      }
    }
    vorschau = { id: ziehen.id, ...neu, reihe: frei({ id: ziehen.id, reihe, ...neu }) };
  }

  async function loslassen() {
    clearTimeout(druck);
    if (schwenk) {
      schwenk = null;
      schwenkt = false;
      return;
    }
    const z = ziehen;
    const v = vorschau;
    ziehen = null;
    hilfe = null;
    if (z && !z.bewegt) gewaehlt = z.id;
    if (z?.bewegt && v && (v.von !== z.von || v.bis !== z.bis || v.reihe !== z.reihe)) {
      if (v.von !== z.von || v.bis !== z.bis) frisch = null;
      await aendereBalken("Balken verschoben", mitAngaben(z.id, { von: v.von, bis: v.bis, reihe: v.reihe }));
    }
    vorschau = null;
  }

  function flaecheRunter(e: PointerEvent) {
    if (e.button !== 0) return;
    schwenk = { x: e.clientX, y: e.clientY, links, oben: flaeche?.scrollTop ?? 0 };
    schwenkt = true;
    fange(e);
    clearTimeout(druck);
    if (bearbeiten && e.pointerType === "touch") {
      const ort = stelle(e);
      druck = setTimeout(() => {
        schwenk = null;
        schwenkt = false;
        void legeAn(ort.tag, ort.reihe);
      }, 550);
    }
  }

  // ---------- Balken anlegen ----------

  /** Tag und Reihe unter dem Zeiger. */
  function stelle(e: MouseEvent) {
    const r = blatt?.getBoundingClientRect();
    return { tag: tagBei(e.clientX - (r?.left ?? 0)), reihe: Math.floor(lage.stelle(Math.max(0, e.clientY - (r?.top ?? 0)))) };
  }
  let blatt = $state<HTMLDivElement | null>(null);

  async function legeAn(tag: number, reihe: number) {
    if (!baum) return;
    const jahre = baum.jahre.map((j) => ({ tag: j.tag, art: "jahr" as const }));
    const zumJahr = (t: number) => (baum!.roh.einrasten_aus ? Math.round(t) : rasteTagEin(Math.round(t), jahre, Math.max(jahreslaenge, 60 / pxJeTag)).tag);
    // Vor dem ersten Tag eines Kalenders gibt es kein Datum.
    const erster = jahre.length && jahre[0].tag > baum.von + jahreslaenge ? jahre[0].tag : -Infinity;
    const von = Math.max(erster, zumJahr(tag));
    const dauer = Math.max(1, Math.round(140 / pxJeJahr)) * jahreslaenge;
    const bis = Math.max(von + 1, zumJahr(von + dauer) - 1);
    const id = neueZeilenId();
    const farbe = null;
    await aendereBalken("Balken angelegt", (b) => ({ ...b, zeilen: [...(b.zeilen ?? []), { id, von, bis, farbe, reihe: frei({ id, reihe, von, bis }) }] }));
    if (!baum?.zeilen.some((z) => z.id === id)) return;
    frisch = id;
    gewaehlt = id;
  }

  /** Der Knopf „Balken“: mitten in die Ansicht, in die erste freie Reihe. */
  const legeInDieMitte = () => legeAn(tagBei(breite / 2 - 70), Math.ceil(lage.stelle(flaeche?.scrollTop ?? 0)));

  // ---------- Artikel mitändern ----------

  /** Gibt dem Artikel die Zeit seines Balkens. Nur auf ausdrücklichen Klick (H12). */
  async function passeArtikelAn(b: Historikbalken) {
    if (!b.artikel) return;
    const f = { kennung: b.artikel.kennung, titel: b.artikel.titel, von: b.von, bis: b.bis };
    try {
      const alt = await setzeArtikelzeitAusTagen(bereich, f.kennung, f.von, f.bis);
      await lade();
      z.verlauf.merke({
        name: `Zeit von „${f.titel}“ geändert`,
        zurueck: () => setzeArtikelzeit(bereich, f.kennung, alt).then(lade),
        wieder: () => setzeArtikelzeitAusTagen(bereich, f.kennung, f.von, f.bis).then(lade),
      });
      z.melde(`„${f.titel}“ hat jetzt die Zeit des Balkens. Strg+Z nimmt das zurück.`);
    } catch (e) {
      z.melde(`Die Zeit von „${f.titel}“ ließ sich nicht ändern: ${fehlertext(e)}`);
    }
  }

  // ---------- Das kleine Feld ----------

  const zeile = $derived(gewaehlt ? (baum?.zeilen.find((x) => x.id === gewaehlt) ?? null) : null);
  const rohzeile = $derived(gewaehlt ? (baum?.roh.zeilen?.find((x) => x.id === gewaehlt) ?? null) : null);
  let rollt = $state(0);

  /** Unter dem Balken, sonst darüber; ist beides zu knapp, auf der anderen Seite. */
  const feldort = $derived.by(() => {
    if (!zeile) return "";
    const hoehe = flaeche?.clientHeight || 600;
    const w = Math.min(340, breite - 16);
    const oben = ACHSE + lage.oben(vorschau?.id === zeile.id ? vorschau.reihe : zeile.reihe) - rollt;
    const x1 = zeile.von === null ? 0 : xVon(zeile.von);
    const x2 = zeile.von === null ? 200 : xVon(balkenEnde(zeile, zeile) ?? zeile.von);
    const drunter = hoehe - oben - ZEILE_H - 8;
    const drueber = oben - 8;
    const x = Math.max(8, Math.min(x1, breite - w - 8));
    if (drunter >= 380 || (drunter >= 300 && drunter >= drueber)) return `left:${x}px;width:${w}px;top:${Math.max(8, oben + ZEILE_H)}px;max-height:${Math.min(hoehe - 16, drunter)}px`;
    if (drueber >= 300) return `left:${x}px;width:${w}px;bottom:${Math.max(8, hoehe - oben)}px;max-height:${Math.min(hoehe - 16, drueber)}px`;
    const mitte = (Math.max(0, x1) + Math.min(breite, x2)) / 2;
    return `${mitte < breite / 2 ? "right" : "left"}:8px;width:${w}px;top:8px;max-height:${hoehe - 16}px`;
  });

  async function verknuepfe(b: Historikbalken, a: Kurz) {
    try {
      const vom = await neueHistorikzeile(bereich, a.kennung);
      // Ein frischer Balken springt auf die Zeit des Artikels, eine selbst gesetzte bleibt.
      const springt = vom.von != null && (frisch === b.id || b.von === null);
      await aendereBalken(`„${a.titel}“ verknüpft`, mitAngaben(b.id, { artikel: a.kennung, ...(springt ? { von: vom.von, bis: vom.bis ?? null } : {}) }));
      if (springt) (zeige(vom.von!, vom.bis ?? null), (frisch = null));
    } catch (f) {
      z.melde(fehlertext(f));
    }
  }

  /** Rückt die Ansicht nur dann, wenn der Balken sonst nicht zu sehen wäre. */
  function zeige(von: number, bis: number | null) {
    if (xVon(von) > breite - 60 || xVon(bis ?? baum?.gegenwart ?? von) < 60) schiebeNach(von - (breite * 0.25) / pxJeTag);
  }

  const loese = (b: Historikbalken) => aendereBalken("Verknüpfung gelöst", mitAngaben(b.id, { artikel: null, name: b.fehlt ? (rohzeile?.name ?? null) : b.titel }));

  const achsenkalender = () => baum?.roh.kalender ?? baum?.kalender?.kennung ?? null;

  /** Liefert, was an der Eingabe nicht stimmt, sonst nichts. */
  async function setzeZeit(id: string, textVon: string, textBis: string): Promise<string | null> {
    try {
      const von = textVon.trim() ? await historikTage(bereich, achsenkalender(), textVon) : null;
      const bis = textBis.trim() ? await historikTage(bereich, achsenkalender(), textBis) : null;
      if (von && bis && bis[1] < von[0]) return "Das Ende liegt vor dem Anfang.";
      frisch = null;
      await aendereBalken("Zeit eines Balkens geändert", mitAngaben(id, { von: von?.[0] ?? null, bis: bis?.[1] ?? null }));
      if (von) zeige(von[0], bis?.[1] ?? null);
      return null;
    } catch (f) {
      return fehlertext(f);
    }
  }

  function entferne(id: string) {
    gewaehlt = null;
    void aendereBalken("Balken entfernt", (b) => ({
      ...b,
      zeilen: (b.zeilen ?? []).filter((x) => x.id !== id).map((x) => (x.unter === id ? { ...x, unter: null } : x)),
    }));
  }

  // ---------- Von wann bis wann der Strahl reicht ----------

  let strahlFehler = $state<string | null>(null);
  async function setzeStrahl(feld: "anfang" | "ende", text: string) {
    strahlFehler = null;
    try {
      const tage = text.trim() ? await historikTage(bereich, achsenkalender(), text) : null;
      const wert = tage ? tage[feld === "anfang" ? 0 : 1] : null;
      const [a, b] = feld === "anfang" ? [wert, baum?.roh.ende] : [baum?.roh.anfang, wert];
      if (a != null && b != null && b < a) throw { meldung: "Das Ende des Zeitstrahls liegt vor seinem Anfang." };
      await aendere(feld === "anfang" ? "Anfang des Zeitstrahls gesetzt" : "Ende des Zeitstrahls gesetzt", (x) => ({ ...x, [feld]: wert }));
      einpassen();
    } catch (f) {
      strahlFehler = fehlertext(f);
    }
  }

  /** Mögliche Balken darüber: alle außer dem Balken selbst und denen, die schon unter ihr hängen. */
  function moeglicheOberzeilen(id: string): Historikbalken[] {
    const roh = baum?.roh.zeilen ?? [];
    const darunter = new Set([id]);
    let neu = true;
    while (neu) {
      neu = false;
      for (const z of roh) if (z.unter && darunter.has(z.unter) && !darunter.has(z.id)) (darunter.add(z.id), (neu = true));
    }
    return (baum?.zeilen ?? []).filter((z) => !darunter.has(z.id));
  }

  // ---------- Öffnen ----------

  function oeffne(k: string, e: MouseEvent) {
    const seite = artikelseite(bereich, k);
    if (e.ctrlKey || e.button === 1) z.flaeche.oeffne(seite);
    else z.flaeche.zeige(seite);
  }

  function balkenEnde(z: Historikbalken, v: { von: number | null; bis: number | null }): number | null {
    if (v.bis !== null) return v.bis;
    if (v.von === null) return null;
    // Offen: bis heute, sonst bis zum rechten Rand.
    return Math.max(v.von + 1, baum?.gegenwart ?? tagBei(breite));
  }

  const markenbild = (m: Historikmarke) => (m.art === "krieg" ? kriegbild : ereignisbild);
  const reihenzahl = $derived(Math.max(0, ...zeilen.map((z) => z.reihe + 1), (vorschau?.reihe ?? -1) + 1) + (bearbeiten ? 3 : 0));
  /** Höhe der Achse mit den Jahren. */
  const ACHSE = 44;

  // ---------- Namen über kurzen Balken (0.4.5) ----------
  // Gerechnet wird ab dem Anfang des Baums statt ab dem linken Rand der
  // Ansicht: Beim Verschieben bleibt alles stehen, nur der Zoom ordnet neu.

  const stufenhoehe = $derived(Math.round(Math.max(20, rem * 1.25)));
  const namensbreite = (b: Historikbalken) => (void schriftstand, Math.ceil(textbreite((b.unter ? "↳ " : "") + b.titel, schrift)) + 2);
  /** Alle Balken, auf die ihr Name nicht passt. */
  const kurze = $derived.by((): Kurzbalken[] => {
    const nullpunkt = baum?.von ?? 0;
    return zeilen.flatMap((b) => {
      const ende = b.bis ?? baum?.gegenwart ?? null;
      if (b.von === null || ende === null) return [];
      const breit = Math.max(4, (Math.max(b.von + 1, ende) - b.von) * pxJeTag);
      const name = namensbreite(b);
      if (breit - 34 >= name) return [];
      return [{ id: b.id, reihe: b.reihe, x: (b.von - nullpunkt) * pxJeTag + breit / 2, breit: Math.min(NAME_BREIT, name) + (fassung === "linie" ? 5 : 0) }];
    });
  });
  const namen = $derived.by(() => {
    if (!baum || !kurze.length) return new Map<string, { x: number; stufe: number }>();
    const [von, px] = [baum.von, pxJeTag];
    const reihen = new Set(kurze.map((k) => k.reihe));
    const zeichen: Hindernis[] = zeilen
      .filter((b) => reihen.has(b.reihe))
      .flatMap((b) =>
        b.marken.flatMap((m) => {
          const x = (m.tag - von) * px;
          const mitte = { reihe: b.reihe, von: x - 15, bis: x + 15, hoch: 26 };
          return m.bis === null ? [mitte] : [mitte, { reihe: b.reihe, von: x, bis: (m.bis - von) * px, hoch: 6 }];
        }),
      );
    return ordneNamen(kurze, zeichen, stufenhoehe, [0, (baum.bis - von) * px], fassung);
  });
  const lage = $derived.by(() => {
    const zusatz = new Map<number, number>();
    for (const k of kurze) {
      const n = (namen.get(k.id)?.stufe ?? 0) + 1;
      zusatz.set(k.reihe, Math.max(zusatz.get(k.reihe) ?? 0, n * stufenhoehe + 6 - UEBER_BALKEN));
    }
    return reihenlage(zusatz);
  });
  const kurzeNachId = $derived(new Map(kurze.map((k) => [k.id, k])));

  /** Was zu sehen ist, mit fertigen Orten: Nur das zeichnet die App, damit auch 200 Balken flüssig bleiben. */
  const gezeichnet = $derived.by(() => {
    const links0 = links;
    const aus = zeilen.map((z, i) => {
      const v = vorschau?.id === z.id ? vorschau : { reihe: z.reihe, von: z.von, bis: z.bis };
      const ende = balkenEnde(z, v);
      const ort = v.von === null || ende === null ? null : { x1: xVon(v.von), x2: Math.max(xVon(v.von) + 4, xVon(ende)) };
      return { z, farbe: balkenfarbe(z.farbe, i), offen: v.bis === null, reihe: v.reihe, ort };
    });
    return aus
      .filter((b) => !b.ort || (b.ort.x2 > -400 && b.ort.x1 < breite + 200) || b.z.marken.some((m) => xVon(m.bis ?? m.tag) > -40 && xVon(m.tag) < breite + 40))
      .map((b) => {
        if (!b.ort) return { ...b, links: 0, rechts: 0, innen: true, platz: 0, drueber: null };
        // Über den Rand hinaus gekürzt; so bleibt der Name beim Verschieben am Rand stehen.
        const links = Math.max(b.ort.x1, -60);
        const rechts = Math.max(links + 4, Math.min(b.ort.x2, breite + 60));
        const sichtbar = Math.min(b.ort.x2, breite) - Math.max(b.ort.x1, 0) - 32;
        const kurz = kurzeNachId.get(b.z.id);
        const name = namen.get(b.z.id);
        if (kurz && name && baum) {
          // Beim Ziehen wandert der Name mit seinem Balken.
          const weg = (b.ort.x1 + b.ort.x2) / 2 - ((baum.von - links0) * pxJeTag + kurz.x);
          const x = (baum.von - links0) * pxJeTag + name.x + weg;
          return { ...b, links, rechts, innen: false, platz: 0, drueber: { x, stufe: name.stufe, breit: kurz.breit } };
        }
        const noetig = namensbreite(b.z);
        const naechster = Math.min(breite, ...aus.filter((x) => x.reihe === b.reihe && x.ort && x.ort.x1 >= b.ort!.x2 - 1 && x.z.id !== b.z.id).map((x) => x.ort!.x1));
        const daneben = naechster - b.ort.x2 - 34;
        return { ...b, drueber: null, links, rechts, innen: sichtbar >= noetig || daneben < Math.max(40, sichtbar), platz: daneben };
      });
  });

  /** Tastatur auf einem Balken: Pfeile rücken ihn um ein Jahr oder eine Reihe, mit Umschalt nur sein Ende. */
  function balkenTaste(e: KeyboardEvent, b: Historikbalken) {
    if (!bearbeiten) return;
    const jahr = e.key === "ArrowLeft" ? -jahreslaenge : e.key === "ArrowRight" ? jahreslaenge : 0;
    if (jahr && b.von !== null) {
      const teil = e.shiftKey ? "ende" : "ganz";
      frisch = null;
      void aendereBalken("Balken verschoben", gerueckt(b.id, (x) => verschiebe({ von: x.von ?? null, bis: x.bis ?? null }, teil, jahr)));
    } else if (e.key === "ArrowDown") void aendereBalken("Balken verschoben", gerueckt(b.id, (x) => ({ reihe: (x.reihe ?? b.reihe) + 1 })));
    else if (e.key === "ArrowUp") {
      // Nach oben in die nächste Reihe, in der Platz ist.
      const darueber = (reihe: number) => {
        let r = reihe - 1;
        while (r >= 0 && frei({ ...b, reihe: r }) !== r) r--;
        return r >= 0 ? r : reihe;
      };
      if (darueber(b.reihe) !== b.reihe) void aendereBalken("Balken verschoben", gerueckt(b.id, (x) => ({ reihe: darueber(x.reihe ?? b.reihe) })));
    } else if (e.key === "Delete") entferne(b.id);
    else return;
    e.preventDefault();
    e.stopPropagation();
  }

  function balkenKlick(e: MouseEvent, b: Historikbalken) {
    if (!bearbeiten) {
      if (b.artikel) oeffne(b.artikel.kennung, e);
    } else if (e.detail === 0 || b.von === null) gewaehlt = b.id; // Tastatur; die Maus wählt beim Loslassen.
  }

  const anfangsbuchstabe = (t: string) => t.trim().charAt(0).toUpperCase() || "?";
</script>

<svelte:window onpointermove={bewege} onpointerup={loslassen} onpointercancel={loslassen} />

<div class="historik" class:probe>
  <header class="kopf">
    <div>
      <p class="leise klein">Historikbaum</p>
      <h1 class="titelschrift">{baum?.titel ?? "…"}</h1>
    </div>
    <div class="werkzeuge">
      {#if kalender.length > 1 && bearbeiten}
        <label class="feld leise klein">
          <span>Kalender</span>
          <select
            value={baum?.roh.kalender ?? baum?.kalender?.kennung ?? ""}
            aria-label="Kalender der Zeitachse"
            onchange={(e) => {
              const wert = e.currentTarget.value || null;
              void aendere("Kalender der Zeitachse gewählt", (b) => ({ ...b, kalender: wert }));
            }}
          >
            {#each kalender as k (k.kennung)}<option value={k.kennung}>{k.titel}</option>{/each}
          </select>
        </label>
      {:else if baum?.kalender}
        <span class="leise klein">{baum.kalender.titel}</span>
      {/if}
      {#if spielleitung && baum}
        {#if bearbeiten}<Knopf art="neben" onclick={legeInDieMitte}>Balken</Knopf>{/if}
        <Knopf art={bearbeiten ? "haupt" : "neben"} onclick={schalteBearbeiten}>{bearbeiten ? "Fertig" : "Bearbeiten"}</Knopf>
        <label class="haken leise klein"><input type="checkbox" bind:checked={blassAus} /> Geheimes ausblenden</label>
      {/if}
      <div class="zoom">
        <Knopf art="still" aria-label="Verkleinern" onclick={() => zoome(0.8)}>−</Knopf>
        <Knopf art="still" aria-label="Vergrößern" onclick={() => zoome(1.25)}>+</Knopf>
        <Knopf art="still" onclick={einpassen}>Alles zeigen</Knopf>
        {#if spielleitung && baum}
          <Knopf art="still" title="Dieser Baum öffnet sich dann für alle mit diesem Zoom an dieser Stelle" onclick={() => void merkeStandard()}>Als Standard merken</Knopf>
          {#if baum.roh.start}<Knopf art="still" onclick={() => void aendere("Standard-Ansicht entfernt", (b) => ({ ...b, start: null }))}>Standard entfernen</Knopf>{/if}
        {/if}
      </div>
    </div>
  </header>

  {#if bearbeiten && baum}
    <div class="werkzeuge zeitstrahl">
      <label class="feld klein"><span>Zeitstrahl von</span><input value={baum.anfang_text ?? ""} aria-label="Der Zeitstrahl beginnt" placeholder="von selbst" onchange={(e) => setzeStrahl("anfang", e.currentTarget.value)} /></label>
      <label class="feld klein"><span>bis</span><input value={baum.ende_text ?? ""} aria-label="Der Zeitstrahl endet" placeholder="von selbst" onchange={(e) => setzeStrahl("ende", e.currentTarget.value)} /></label>
      <Knopf
        art="still"
        aria-pressed={!baum?.roh.lebensdaten_aus}
        onclick={() => void aendere(baum?.roh.lebensdaten_aus ? "Geburten und Tode eingeblendet" : "Geburten und Tode ausgeblendet", mitSchalter("lebensdaten_aus"))}
      >
        {baum?.roh.lebensdaten_aus ? "Geburten und Tode zeigen" : "Geburten und Tode ausblenden"}
      </Knopf>
      <Knopf
        art="still"
        aria-pressed={!baum?.roh.einrasten_aus}
        title="Beim Ziehen an Jahren, Ereignissen und anderen Balken einrasten. Alt gedrückt halten schaltet es kurz aus."
        onclick={() => void aendere(baum?.roh.einrasten_aus ? "Einrasten eingeschaltet" : "Einrasten ausgeschaltet", mitSchalter("einrasten_aus"))}
      >
        {baum?.roh.einrasten_aus ? "Einrasten einschalten" : "Einrasten ausschalten"}
      </Knopf>
    </div>
    {#if strahlFehler}<Hinweis art="fehler">{strahlFehler}</Hinweis>{/if}
  {/if}

  {#if fehler}
    <Hinweis art="fehler">{fehler}</Hinweis>
  {:else if baum}
    <div class="buch">
      <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
      <div
        class="flaeche"
        id="historik-{kennung}"
        class:schwenkt
        bind:this={flaeche}
        style:--zeile="{ZEILE_H}px"
        style:--achse="{ACHSE}px"
        tabindex="0"
        role="region"
        aria-label="Zeitstrahl. Mausrad zoomt, Ziehen verschiebt, Pfeiltasten blättern."
        onwheel={rad}
        onkeydown={taste}
        onscroll={() => (rollt = flaeche?.scrollTop ?? 0)}
      >
        <div class="achse" onpointerdown={flaecheRunter} role="presentation">
          <span class="strahl" style:left="{Math.max(-10, xVon(baum.von))}px" style:right="{Math.max(-10, breite - xVon(baum.bis))}px"></span>
          {#each striche as j (j.tag)}
            <span class="strich" style:left="{xVon(j.tag)}px">{j.text}</span>
          {/each}
        </div>
        <!-- Für die Tastatur gibt es den Knopf „Balken“. -->
        <div
          class="blatt"
          bind:this={blatt}
          style:height="{lage.hoehe(reihenzahl)}px"
          onpointerdown={flaecheRunter}
          ondblclick={(e) => {
            const o = stelle(e);
            if (bearbeiten && !(e.target as Element).closest(".balken, .ohnezeit, .marke, .drueber")) void legeAn(o.tag, o.reihe);
          }}
          role="presentation"
        >
          {#each striche as j (j.tag)}
            <span class="gitter" style:left="{xVon(j.tag)}px"></span>
          {/each}
          {#if baum.gegenwart != null}
            <span class="gegenwart" style:left="{xVon(baum.gegenwart)}px" title="Gegenwart"></span>
          {/if}
          {#if hilfe != null}
            <span class="hilfslinie" style:left="{xVon(hilfe)}px"></span>
          {/if}
          {#each gezeichnet as { z, farbe, offen, reihe, ort, links: x1, rechts: x2, innen, platz, drueber } (z.id)}
            {@const oben = lage.oben(reihe)}
            {@const klickbar = bearbeiten || !!z.artikel}
            {@const seite = z.artikel && !bearbeiten ? artikelseite(bereich, z.artikel.kennung) : undefined}
            {@const hinweis = `${z.titel}: ${z.zeit_text}${z.unter ? `, unter ${baum.zeilen.find((o) => o.id === z.unter)?.titel ?? ""}` : ""}`}
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <svelte:element
              this={klickbar ? "button" : "div"}
              type={klickbar ? "button" : undefined}
              class={ort ? "balken" : "ohnezeit"}
              class:ziehbar={bearbeiten}
              class:klickbar
              class:gewaehlt={bearbeiten && gewaehlt === z.id}
              class:geheim={z.nur_spielleitung}
              class:fehlt={z.fehlt}
              style:left="{ort ? x1 : 12}px"
              style:width={ort ? `${x2 - x1}px` : undefined}
              style:top="{oben + 28}px"
              style:--farbe={farbe}
              title={hinweis}
              aria-label={bearbeiten ? `${z.titel} bearbeiten` : klickbar ? z.titel : undefined}
              data-seite={seite}
              onpointerdown={(e: PointerEvent) => balkenRunter(e, z, "ganz")}
              onclick={(e: MouseEvent) => balkenKlick(e, z)}
              onauxclick={(e: MouseEvent) => e.button === 1 && balkenKlick(e, z)}
              onkeydown={(e: KeyboardEvent) => balkenTaste(e, z)}
            >
              {#if ort}
                <span class="band" class:offen={offen && ort.x2 <= breite} style:background-position-x="{ort.x1 - x1}px"></span>
                {#if innen}
                  <span class="titel" style:left="{Math.max(0, -x1) + (ort.x1 > -16 ? 18 : 8)}px" style:right="{Math.max(0, x2 - breite) + (offen ? 4 : 16)}px">{#if z.unter}<span aria-hidden="true">↳ </span>{/if}{z.titel}</span>
                {/if}
                {#if bearbeiten}
                  <span class="griff links" role="presentation" onpointerdown={(e) => balkenRunter(e, z, "anfang")}></span>
                  {#if !offen}<span class="griff rechts" role="presentation" onpointerdown={(e) => balkenRunter(e, z, "ende")}></span>{/if}
                {/if}
              {:else}
                {z.titel} · noch ohne Zeit
              {/if}
            </svelte:element>
            {#if ort}
              {#if drueber}
                {@const top = oben + UEBER_BALKEN - 2 - (drueber.stufe + 1) * stufenhoehe}
                {#if fassung === "linie"}<span class="faden" style:left="{drueber.x}px" style:top="{top + 3}px" style:height="{(drueber.stufe + 1) * stufenhoehe - 1}px"></span>{/if}
                <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
                <span
                  class="titel drueber"
                  class:fehlt={z.fehlt}
                  class:klickbar
                  title={hinweis}
                  data-seite={seite}
                  style:left="{drueber.x + (fassung === "linie" ? 5 : 0)}px"
                  style:top="{top}px"
                  style:line-height="{stufenhoehe}px"
                  style:max-width="{NAME_BREIT}px"
                  onpointerdown={(e) => balkenRunter(e, z, "ganz")}
                  onclick={(e) => balkenKlick(e, z)}
                  onauxclick={(e) => e.button === 1 && balkenKlick(e, z)}>{#if z.unter}<span aria-hidden="true">↳ </span>{/if}{z.titel}</span>
              {:else if !innen}
                <span class="titel daneben" class:fehlt={z.fehlt} style:left="{ort.x2 + 18}px" style:top="{oben + 28}px" style:max-width="{platz}px">{#if z.unter}<span aria-hidden="true">↳ </span>{/if}{z.titel}</span>
              {/if}
              {#each offen ? [ort.x1] : [ort.x1, ort.x2] as x, i (i)}
                {#if x > -20 && x < breite + 20}
                  <span class="siegel" style:left="{x}px" style:top="{oben + 29}px" style:--farbe={farbe}><span class="toenung" style:mask-image="url({siegelbild})"></span><img src={siegelbild} alt="" draggable="false" /></span>
                {/if}
              {/each}
            {/if}
            {#each z.marken as m (`${m.kennung}:${m.art}`)}
              {#if m.bis != null}
                <span class="dauer" style:left="{Math.max(-10, xVon(m.tag))}px" style:top="{oben + 23}px" style:width="{Math.max(2, Math.min(breite + 10, xVon(m.bis)) - Math.max(-10, xVon(m.tag)))}px"></span>
              {/if}
              <button
                type="button"
                class="marke {m.art}"
                style:left="{xVon(m.tag)}px"
                style:top="{oben + 3}px"
                title="{m.titel}: {m.text}"
                aria-label="{m.titel}: {m.text}"
                data-seite={artikelseite(bereich, m.kennung)}
                onpointerdown={(e) => e.stopPropagation()}
                onclick={(e) => oeffne(m.kennung, e)}
                onauxclick={(e) => e.button === 1 && oeffne(m.kennung, e)}
              >
                {#if m.art === "geburt" || m.art === "tod"}
                  {#if m.bild}
                    <img
                      src={dateiUrl(m.bild, bildbreite(96, m.bildmitte))}
                      alt=""
                      draggable="false"
                      class:nah={zoomVon(m.bildmitte) > 1}
                      style={bildlage(m.bildmitte)}
                    />
                  {:else}
                    <span class="initiale">{anfangsbuchstabe(m.titel)}</span>
                  {/if}
                {:else}
                  <img src={markenbild(m)} alt="" draggable="false" />
                {/if}
              </button>
            {/each}
          {/each}
        </div>
      </div>
      {#if baum.zeilen.length === 0}
        <div class="leer">
          <p>{bearbeiten ? "Doppelklick auf eine freie Stelle legt einen Balken an. Mit dem Finger hältst du sie gedrückt." : "Dieser Historikbaum ist noch leer."}</p>
          {#if spielleitung && !bearbeiten}<p>Mit „Bearbeiten“ legst du Balken an und verknüpfst sie mit Artikeln.</p>{/if}
        </div>
      {/if}
      <div class="rahmen"></div>
      {#if bearbeiten && zeile && rohzeile && !ziehen}
        {@const b = zeile}
        <div class="feldplatz">
          <div class="feldhalter" style={feldort}>
            {#key b.id}
              <Balkenfeld
                {bereich}
                balken={b}
                roh={rohzeile}
                oberzeilen={moeglicheOberzeilen(b.id)}
                neu={frisch === b.id}
                onaendern={(name, felder) => void aendereBalken(name, mitAngaben(b.id, felder))}
                onzeit={(von, bis) => setzeZeit(b.id, von, bis)}
                onverknuepfe={(a) => verknuepfe(b, a)}
                onloese={() => void loese(b)}
                onzeitvomartikel={() => void aendereBalken("Zeit vom Artikel übernommen", mitAngaben(b.id, { von: b.artikel_von, bis: b.artikel_bis }))}
                onartikelanpassen={() => void passeArtikelAn(b)}
                onoeffne={(e) => b.artikel && oeffne(b.artikel.kennung, e)}
                onplatz={() => void aendereBalken("Reihe frei gemacht", (x) => reiheDarueber(x, b.id))}
                onentferne={() => entferne(b.id)}
                onschliesse={() => (gewaehlt = null)}
              />
            {/key}
          </div>
        </div>
      {/if}
    </div>
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <div
      class="leiste"
      bind:this={leiste}
      role="scrollbar"
      aria-label="Position im Zeitraum"
      aria-controls="historik-{kennung}"
      aria-orientation="horizontal"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(schieber.links)}
      tabindex="0"
      data-testid="zeitleiste"
      onclick={leisteKlick}
      onkeydown={leisteTaste}
    >
      <span
        class="schieber"
        class:zieht={leistenzug}
        role="presentation"
        style:left="{schieber.links}%"
        style:width="{schieber.breite}%"
        onclick={(e) => e.stopPropagation()}
        onpointerdown={schieberRunter}
        onpointermove={schieberZieht}
        onpointerup={() => (leistenzug = null)}
        onpointercancel={() => (leistenzug = null)}
      ></span>
    </div>
    <p class="leise klein hilfe">
      Mausrad zoomt, Umschalt und Mausrad oder Ziehen auf freier Fläche verschiebt.{bearbeiten ? " Doppelklick legt einen Balken an. Balken und ihre Enden lassen sich ziehen; Alt gedrückt halten verhindert das Einrasten." : ""}
    </p>
  {/if}
</div>

<style>
  .historik {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    height: calc(100svh - 9rem);
    min-height: 28rem;
  }
  .historik.probe {
    height: 48rem;
  }
  .kopf {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
    align-items: flex-end;
    justify-content: space-between;
  }
  h1 {
    margin: 0;
    font-family: var(--schrift-titel);
    font-size: var(--text-gross);
  }
  p {
    margin: 0;
  }
  .werkzeuge,
  .zoom {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: center;
  }
  .feld {
    display: inline-flex;
    gap: var(--abstand-1);
    align-items: center;
  }
  .hilfe {
    user-select: none;
  }
  .feld input {
    width: 9rem;
  }
  .zeitstrahl {
    padding-block: var(--abstand-1);
  }
  /* Das Buch liegt fest: Kachel unten, Rahmen oben, dazwischen Jahre und Balken. */
  .buch {
    --falz: linear-gradient(90deg, transparent calc(50% - 45px), var(--buch-falz) 50%, transparent calc(50% + 45px));
    --dicke: 0.5;
    --seite: 52px;
    --kopf: 17px;
    --fuss: 25px;
    position: relative;
    flex: 1;
    min-height: 0;
    overflow: hidden;
    border-radius: var(--ecke-1);
    background:
      var(--falz),
      var(--buchseite) 0 0 / 512px var(--buchgrund);
    box-shadow: var(--schatten-2);
  }
  .rahmen {
    position: absolute;
    inset: 0;
    border: 0 solid transparent;
    border-image: var(--buchrahmen) 150 190 / calc(150px * var(--dicke)) calc(190px * var(--dicke)) round;
    pointer-events: none;
  }
  /* Ohne Buchrahmen (Gestaltungsmenü) reicht ein schmaler Rand. */
  :global(:root[data-ohne~="buch"]) .buch {
    --seite: 8px;
    --kopf: 4px;
    --fuss: 6px;
    border: var(--rahmen) solid var(--rand);
  }
  @media (max-width: 900px) {
    .buch {
      --dicke: 0.28;
      --seite: 28px;
      --kopf: 9px;
      --fuss: 14px;
    }
  }
  .flaeche,
  .feldplatz {
    position: absolute;
    inset: var(--kopf) var(--seite) var(--fuss);
  }
  .feldplatz {
    pointer-events: none;
  }
  .feldhalter {
    position: absolute;
    z-index: 6;
    overflow: auto;
    scrollbar-width: thin;
    border-radius: var(--ecke-2);
    pointer-events: auto;
  }
  /* Vorschläge stehen im Feld, statt an seinem Rand abgeschnitten zu werden. */
  .feldhalter :global(.wahl .liste) {
    position: static;
    max-height: 11rem;
    margin-top: var(--abstand-1);
    box-shadow: none;
  }
  .leer {
    position: absolute;
    inset: 40% 15% auto;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    font-size: var(--text-gross);
    text-align: center;
    pointer-events: none;
  }
  .flaeche {
    /* Bleibt samt Achse unter dem Buchrahmen. */
    z-index: 0;
    overflow: hidden auto;
    scrollbar-width: thin;
    touch-action: none;
    user-select: none;
  }
  .leiste {
    position: relative;
    flex: none;
    height: 0.75rem;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-1);
    cursor: pointer;
  }
  .leiste:focus-visible {
    outline: var(--fokusbreite) solid var(--fokus);
  }
  .schieber {
    position: absolute;
    top: 0;
    bottom: 0;
    border-radius: var(--ecke-rund);
    background: var(--akzent);
    opacity: 0.75;
    cursor: grab;
    touch-action: none;
  }
  .schieber:hover,
  .schieber.zieht {
    opacity: 1;
  }
  .schieber.zieht {
    cursor: grabbing;
  }
  .flaeche:focus-visible {
    outline: var(--fokusbreite) solid var(--fokus);
  }
  .flaeche.schwenkt {
    cursor: grabbing;
  }
  .achse {
    position: sticky;
    top: 0;
    z-index: 3;
    overflow: hidden;
    height: var(--achse);
    background:
      var(--falz),
      var(--buchseite) calc(-1 * var(--seite)) calc(-1 * var(--kopf)) / 512px var(--buchgrund);
    cursor: grab;
  }
  .strahl {
    position: absolute;
    bottom: 5px;
    height: 3px;
    border-radius: 2px;
    background: var(--text);
  }
  .strich {
    position: absolute;
    bottom: 5px;
    height: 26px;
    padding-left: 5px;
    border-left: 2px solid var(--text);
    font-size: var(--text-klein);
    line-height: 1;
    white-space: nowrap;
  }
  .blatt {
    position: relative;
    box-sizing: border-box;
    min-height: calc(100% - var(--achse));
    overflow: hidden;
    cursor: grab;
  }
  .gitter {
    position: absolute;
    top: 0;
    bottom: 0;
    border-left: var(--rahmen) solid color-mix(in srgb, var(--text) 16%, transparent);
    pointer-events: none;
  }
  .gegenwart {
    position: absolute;
    top: 0;
    bottom: 0;
    z-index: 2;
    border-left: 2px solid var(--akzent-stark);
    pointer-events: none;
  }
  .hilfslinie {
    position: absolute;
    top: 0;
    bottom: 0;
    z-index: 4;
    border-left: 1.5px dashed var(--akzent);
    pointer-events: none;
  }
  .balken {
    position: absolute;
    height: 28px;
    padding: 0;
    border: none;
    background: none;
    color: var(--band-text);
    font: inherit;
    text-align: left;
    cursor: inherit;
  }
  .klickbar {
    cursor: pointer;
  }
  .balken.ziehbar {
    cursor: move;
  }
  .band {
    position: absolute;
    inset: 0;
    background: var(--buchband) 0 0 / auto 28px repeat-x;
    background-color: color-mix(in oklab, var(--farbe) 72%, var(--band-toenung));
    box-shadow: var(--schatten-1);
  }
  .geheim .band {
    background-image: repeating-linear-gradient(135deg, transparent 0 9px, color-mix(in srgb, var(--band-text) 13%, transparent) 9px 11px), var(--buchband);
    background-size: auto, auto 28px;
  }
  .band.offen {
    mask-image: linear-gradient(90deg, black calc(100% - 40px), transparent);
  }
  .klickbar:hover .band {
    filter: brightness(1.08);
  }
  .gewaehlt .band,
  .balken:focus-visible .band {
    outline: 2px solid var(--text);
    outline-offset: 2px;
  }
  .balken:focus-visible {
    outline: none;
  }
  .titel {
    position: absolute;
    top: 0;
    overflow: hidden;
    font-family: var(--schrift-titel);
    font-size: 1rem;
    font-weight: 600;
    line-height: 28px;
    text-overflow: ellipsis;
    white-space: nowrap;
    pointer-events: none;
  }
  .titel.daneben {
    color: var(--text);
  }
  .titel.drueber {
    z-index: 2;
    color: var(--text);
    pointer-events: auto;
  }
  .faden {
    position: absolute;
    border-left: 1.5px solid color-mix(in srgb, var(--text) 60%, transparent);
    pointer-events: none;
  }
  .fehlt,
  .fehlt .titel {
    font-style: italic;
  }
  .ohnezeit {
    position: absolute;
    height: 28px;
    padding: 0 var(--abstand-2);
    border: var(--rahmen) dashed var(--text);
    border-radius: var(--ecke-1);
    background: none;
    color: var(--text);
    font: inherit;
    font-size: var(--text-klein);
    line-height: 26px;
  }
  .griff {
    position: absolute;
    top: -4px;
    bottom: -4px;
    width: 14px;
    cursor: col-resize;
  }
  .griff.links {
    left: -7px;
  }
  .griff.rechts {
    right: -7px;
  }
  .siegel {
    position: absolute;
    width: 26px;
    height: 26px;
    margin-left: -13px;
    pointer-events: none;
  }
  .siegel img,
  .toenung {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  .toenung {
    background: var(--farbe);
    mask-size: contain;
    mask-repeat: no-repeat;
    mask-position: center;
  }
  .siegel img {
    mix-blend-mode: multiply;
    opacity: 0.9;
  }
  .dauer {
    position: absolute;
    height: 3px;
    border-radius: 2px;
    background: var(--warnung);
    opacity: 0.7;
    pointer-events: none;
  }
  .marke {
    position: absolute;
    z-index: 2;
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    margin-left: -13px;
    padding: 0;
    border: none;
    border-radius: 50%;
    background: none;
    cursor: pointer;
  }
  .marke img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  .marke.geburt,
  .marke.tod {
    overflow: hidden;
    background: var(--flaeche-2);
  }
  .marke.geburt img,
  .marke.tod img {
    object-fit: cover;
  }
  /* Mit Zoom muss das Bild genau so groß sein wie sein Rahmen. */
  .marke img.nah {
    position: absolute;
    inset: 0;
  }
  .marke.geburt {
    border: 2px solid var(--auf-akzent);
  }
  .marke.tod {
    border: 2px solid var(--gefahr);
  }
  .marke.tod img,
  .marke.tod .initiale {
    filter: grayscale(1);
    opacity: 0.75;
  }
  .marke:focus-visible {
    outline: var(--fokusbreite) solid var(--fokus);
  }
  .initiale {
    font-family: var(--schrift-titel);
    font-size: 13px;
    font-weight: 700;
  }
  input:not([type="checkbox"]):not([type="radio"]),
  select {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .haken {
    display: inline-flex;
    gap: var(--abstand-2);
    align-items: center;
    cursor: pointer;
  }
</style>
