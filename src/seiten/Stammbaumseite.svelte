<script lang="ts" module>
  /** Der zuletzt gezeigte Ausschnitt je Baum: „Zurück“ landet wieder dort. */
  const ausschnitte = new Map<string, { tx: number; ty: number; s: number }>();
</script>

<script lang="ts">
  // Ein Stammbaum zum Ansehen und Bearbeiten. Die Fläche lässt sich mit
  // Maus, Tastatur und Finger verschieben und zoomen. Ein Klick auf eine
  // Person öffnet ihren Artikel. Nach „Bearbeiten“ verschiebt Ziehen sie, Ziehen am Punkt
  // unter dem Rahmen knüpft eine Linie zu einer anderen Person. Über das
  // Zahnrad an einer Person geht alles auch ohne Ziehen.
  import { sobaldSichtbar } from "../lib/sichtbar";
  import { bildbreite, bildlage, zoomVon } from "../lib/bildlage";
  import Artikelwahl from "../ansichten/Artikelwahl.svelte";
  import KiExport from "../ansichten/KiExport.svelte";
  import Rahmenwahl from "../ansichten/Rahmenwahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Rueckfrage from "../ansichten/Rueckfrage.svelte";
  import { dialogfokus } from "../design/dialogfokus";
  import Knopf from "../design/Knopf.svelte";
  import Freigabewahl from "../design/Freigabewahl.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { baumAlsBild } from "../lib/baumbild";
  import {
    dateiUrl,
    fehlertext,
    knuepfeLinie,
    knuepfeNeueLinie,
    ladeStammbaum,
    legeArtikelAn,
    loeseLinie,
    setzeRahmen,
    speichereBild,
    speichereStammbaum,
    wandlePlatzhalter,
    type Baumansicht,
    type Baumknoten,
    type Baumperson,
    type Baumpfeil,
    type Baumverbindung,
    type Freigabe,
    type Kurz,
    type Linienart,
    type Stammbaum,
  } from "../lib/kern";
  import { rahmen as rahmenVon, rahmenbild } from "../lib/rahmen";
  import pfeilbild from "../design/wiki/historik/pfeil.png";
  import { PERSON_H, RAHMEN_B, RAHMEN_H, baumMarken, linienmitte, linienstil, linienweg, nimmSchrittZurueck, ordneNachGenerationen, rasteEin, umriss, type Hilfslinie } from "../lib/stammbaum";
  import { artikelseite, artikeltitel, ladeUebersicht, stammbaumseite, uebersichten } from "../lib/wiki.svelte";
  import { dieseAnmeldung } from "../lib/anmelderunde";
  import { nacheinander, UNVERAENDERT } from "../lib/reihe";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich, kennung }: { bereich: string; kennung: string } = $props();
  const z = holeZustand();

  let baum = $state<Baumansicht | null>(null);
  let fehler = $state<string | null>(null);

  async function lade() {
    const gilt = dieseAnmeldung();
    try {
      baum = await ladeStammbaum(bereich, kennung);
      if (gilt()) artikeltitel[`artikel:${bereich}:${kennung}`] = baum.titel;
      fehler = null;
    } catch (f) {
      fehler = fehlertext(f);
    }
  }
  $effect(() => {
    void lade().then(() =>
      requestAnimationFrame(() => sobaldSichtbar(flaeche, () => {
        // Ein leerer Baum ist gerade angelegt: Da geht es gleich ans Bearbeiten.
        if (baum && baum.personen.length === 0) bearbeiten = true;
        const alt = ausschnitte.get(`${bereich}:${kennung}`);
        // Spieler öffnen den Baum immer beim Familienoberhaupt, die
        // Spielleitung an der Stelle, an der sie zuletzt war.
        const oberhaupt = baum?.roh.oberhaupt && ort.get(baum.roh.oberhaupt) ? baum.roh.oberhaupt : null;
        const start = baum?.roh.start;
        if (alt && (start || !(oberhaupt && z.rolle === "spieler"))) ({ tx, ty, s } = alt);
        else if (start) {
          // Der gemerkte Standard: dieselbe Mitte, auch in einem anders großen Fenster.
          const r = flaeche?.getBoundingClientRect();
          s = Math.min(GROESST, Math.max(KLEINST, start.zoom));
          tx = (r?.width || 800) / 2 - start.x * s;
          ty = (r?.height || 600) / 2 - start.y * s;
        }
        else if (oberhaupt) zentriere(oberhaupt);
        else einpassen(true);
        ausschnittSteht = true;
        // Über einen Verweis-Pfeil gekommen: das Paar zeigen.
        const marke = baumMarken.get(`${bereich}:${kennung}`);
        if (marke) {
          baumMarken.delete(`${bereich}:${kennung}`);
          zeigePaar(marke, 6000);
        }
      })),
    );
    if (!uebersichten[bereich]) ladeUebersicht(bereich).catch(() => {});
  });

  /** Verschoben und geändert wird erst nach „Bearbeiten“, wie im Historikbaum (0.5.1). */
  let bearbeiten = $state(false);
  const aendert = $derived(z.darfVerwalten && bearbeiten);

  const ort = $derived(new Map((baum?.personen ?? []).map((p) => [p.id, p])));

  // ---------- Ansicht: verschieben und zoomen ----------

  let flaeche = $state<HTMLDivElement | null>(null);
  let tx = $state(0);
  let ty = $state(0);
  let s = $state(1);
  const KLEINST = 0.15;
  const GROESST = 3;
  /** Breite einer Kachel des Hintergrundmusters bei 100 %. */
  const KACHEL = 800;
  const rest = (v: number) => (((v % (KACHEL * s)) + KACHEL * s) % (KACHEL * s)) - KACHEL * s;

  function zoome(faktor: number, um?: { x: number; y: number }) {
    const r = flaeche?.getBoundingClientRect();
    const px = um?.x ?? (r ? r.width / 2 : 0);
    const py = um?.y ?? (r ? r.height / 2 : 0);
    const neu = Math.min(GROESST, Math.max(KLEINST, s * faktor));
    tx = px - ((px - tx) * neu) / s;
    ty = py - ((py - ty) * neu) / s;
    s = neu;
  }

  /** Merkt Zoom und Stelle im Baum: So öffnet er sich künftig für alle (0.4.5). */
  async function merkeStandard() {
    const r = flaeche?.getBoundingClientRect();
    const start = { x: ((r?.width || 800) / 2 - tx) / s, y: ((r?.height || 600) / 2 - ty) / s, zoom: s };
    await aendereBaum("Standard-Ansicht gemerkt", (b) => ({ ...b, start }));
    if (baum?.roh.start?.zoom === start.zoom) z.melde("Dieser Stammbaum öffnet sich ab jetzt so, wie du ihn gerade siehst.");
  }

  /** Zeigt eine Person groß genug in der Mitte und hebt sie kurz hervor. */
  let markiert = $state<string[]>([]);
  let markierZeit: ReturnType<typeof setTimeout> | undefined;
  function zeigePerson(id: string) {
    zeigePaar([id]);
  }
  /** Stellt eine Person in lesbarer Größe in die Mitte, ohne sie hervorzuheben. */
  function zentriere(id: string) {
    const p = ort.get(id);
    if (!p || !flaeche) return;
    const r = flaeche.getBoundingClientRect();
    s = Math.max(s, 0.9);
    tx = (r.width || 800) / 2 - p.x * s;
    ty = (r.height || 600) / 2 - (p.y + RAHMEN_H / 2) * s;
  }

  async function setzeOberhaupt(id: string | null) {
    const titel = id ? (ort.get(id)?.titel ?? "") : "";
    await aendereBaum(id ? `„${titel}“ ist Familienoberhaupt` : "Kein Familienoberhaupt mehr", (b) => ({ ...b, oberhaupt: id }));
  }

  /** Zeigt eine Person oder ein Paar in der Mitte und hebt sie hervor. */
  function zeigePaar(ids: string[], dauer = 2500) {
    const ps = ids.map((i) => ort.get(i)).filter((p): p is Baumknoten => !!p);
    if (!ps.length || !flaeche) return;
    const r = flaeche.getBoundingClientRect();
    s = Math.max(s, 0.9);
    const mx = ps.reduce((a, p) => a + p.x, 0) / ps.length;
    const my = ps.reduce((a, p) => a + p.y, 0) / ps.length;
    tx = (r.width || 800) / 2 - mx * s;
    ty = (r.height || 600) / 2 - (my + RAHMEN_H / 2) * s;
    markiert = ps.map((p) => p.id);
    clearTimeout(markierZeit);
    markierZeit = setTimeout(() => (markiert = []), dauer);
  }

  // ---------- Im Baum suchen ----------
  let baumsuche = $state("");
  const vergleichsform = (t: string) =>
    t
      .toLocaleLowerCase("de")
      .normalize("NFD")
      .replace(/[\u0300-\u036f]/g, "")
      .split(/[^\p{L}\p{N}]+/u)
      .filter(Boolean);
  const baumtreffer = $derived.by(() => {
    const woerter = vergleichsform(baumsuche);
    if (!woerter.length) return [];
    return (baum?.personen ?? [])
      .map((p) => {
        const t = vergleichsform(p.titel);
        if (!woerter.every((w) => t.some((x) => x.startsWith(w)))) return null;
        // Genaue Wörter zählen mehr als Anfänge.
        return { p, punkte: woerter.filter((w) => t.includes(w)).length * 2 + (t.join(" ") === woerter.join(" ") ? 10 : 0) };
      })
      .filter((x) => x !== null)
      .sort((a, b) => b.punkte - a.punkte || a.p.titel.localeCompare(b.p.titel, "de"))
      .map((x) => x.p)
      .slice(0, 8);
  });
  function sucheImBaum(e: SubmitEvent) {
    e.preventDefault();
    if (baumtreffer[0]) zeigePerson(baumtreffer[0].id);
  }

  /**
   * Zeigt den ganzen Baum. Beim Öffnen eines großen Baums, der so winzig
   * würde, steht stattdessen die oberste Person in lesbarer Größe oben in der Mitte.
   */
  function einpassen(beimOeffnen = false) {
    if (!flaeche || !baum) return;
    const r = flaeche.getBoundingClientRect();
    const u = umriss(baum.personen);
    const breite = r.width || 800;
    const hoehe = r.height || 600;
    const ganz = Math.min(1.2, Math.max(KLEINST, Math.min(breite / u.b, hoehe / u.h)));
    if (beimOeffnen && ganz < 0.5 && baum.personen.length) {
      const oben = Math.min(...baum.personen.map((p) => p.y));
      const reihe = baum.personen.filter((p) => p.y === oben).sort((a, b) => a.x - b.x);
      const erste = reihe[Math.floor((reihe.length - 1) / 2)];
      s = 0.8;
      tx = breite / 2 - erste.x * s;
      ty = 40 - erste.y * s;
      return;
    }
    s = ganz;
    tx = (breite - u.b * s) / 2 - u.x * s;
    ty = (hoehe - u.h * s) / 2 - u.y * s;
  }

  /** Bildschirmpunkt (in der Fläche) zu Baumpunkt. */
  function welt(clientX: number, clientY: number) {
    const r = flaeche!.getBoundingClientRect();
    return { x: (clientX - r.left - tx) / s, y: (clientY - r.top - ty) / s };
  }

  const zeiger = new Map<number, { x: number; y: number }>();
  let schwenk = $state<{ x: number; y: number; tx: number; ty: number } | null>(null);
  let zange: { abstand: number; s: number } | null = null;

  function flaecheRunter(e: PointerEvent) {
    const frei = e.target === flaeche || (e.target as HTMLElement).classList?.contains("ebene");
    // Beim Lesen fasst man den Baum überall an, auch auf einer Person.
    if (!frei && (aendert || e.button !== 0)) return;
    gezogen = false;
    zeiger.set(e.pointerId, { x: e.clientX, y: e.clientY });
    // Auf einer Person erst nach dem ersten Ruck festhalten, sonst käme der Klick nicht an.
    if (frei) flaeche?.setPointerCapture?.(e.pointerId);
    if (zeiger.size === 1) schwenk = { x: e.clientX, y: e.clientY, tx, ty };
    if (zeiger.size === 2) {
      const [a, b] = [...zeiger.values()];
      zange = { abstand: Math.hypot(a.x - b.x, a.y - b.y), s };
      schwenk = null;
    }
  }
  function flaecheZiehen(e: PointerEvent) {
    if (verschieben || knuepfen) return ziehen(e);
    if (!zeiger.has(e.pointerId)) return;
    zeiger.set(e.pointerId, { x: e.clientX, y: e.clientY });
    if (zange && zeiger.size === 2) {
      const [a, b] = [...zeiger.values()];
      const r = flaeche!.getBoundingClientRect();
      const mitte = { x: (a.x + b.x) / 2 - r.left, y: (a.y + b.y) / 2 - r.top };
      zoome((zange.s * Math.hypot(a.x - b.x, a.y - b.y)) / zange.abstand / s, mitte);
    } else if (schwenk) {
      if (!gezogen && Math.hypot(e.clientX - schwenk.x, e.clientY - schwenk.y) < 4) return;
      if (!gezogen) flaeche?.setPointerCapture?.(e.pointerId);
      gezogen = true;
      tx = schwenk.tx + e.clientX - schwenk.x;
      ty = schwenk.ty + e.clientY - schwenk.y;
    }
  }
  function flaecheHoch(e: PointerEvent) {
    if (verschieben || knuepfen) return loslassen(e);
    zeiger.delete(e.pointerId);
    if (zeiger.size < 2) zange = null;
    if (zeiger.size === 0) schwenk = null;
    // Der Klick folgt sofort auf das Loslassen; alles Spätere zählt wieder.
    if (gezogen) setTimeout(() => (gezogen = false));
  }
  function rad(e: WheelEvent) {
    e.preventDefault();
    const r = flaeche!.getBoundingClientRect();
    zoome(Math.exp(-e.deltaY * 0.0015), { x: e.clientX - r.left, y: e.clientY - r.top });
  }
  function taste(e: KeyboardEvent) {
    if (e.target !== flaeche) return;
    const schritt = 60;
    const aktion: Record<string, () => void> = {
      ArrowLeft: () => (tx += schritt),
      ArrowRight: () => (tx -= schritt),
      ArrowUp: () => (ty += schritt),
      ArrowDown: () => (ty -= schritt),
      "+": () => zoome(1.2),
      "=": () => zoome(1.2),
      "-": () => zoome(1 / 1.2),
      "0": () => einpassen(),
    };
    if (aktion[e.key]) {
      e.preventDefault();
      aktion[e.key]();
    }
  }

  // ---------- Personen verschieben, Linien ziehen ----------

  let verschieben = $state<{ id: string; dx: number; dy: number; start: { x: number; y: number }; ort: { x: number; y: number } | null } | null>(null);
  let knuepfen = $state<{ von: string; x: number; y: number } | null>(null);
  /** Nach einem Ziehen löst das Loslassen keinen Klick aus. */
  let gezogen = false;
  /** Hilfslinien, solange eine Person eingerastet ist. */
  let hilfen = $state<Hilfslinie[]>([]);
  /** Einrasten reicht 8 Bildpunkte weit, gleich wie stark gezoomt ist. */
  const RASTER_PX = 8;

  function personRunter(e: PointerEvent, p: Baumknoten) {
    // 0.4.1: Spieler sehen den Baum nur an; ziehen und ändern kann die Spielleitung.
    if (e.button !== 0 || !aendert) return;
    e.stopPropagation();
    const w = welt(e.clientX, e.clientY);
    verschieben = { id: p.id, dx: w.x - p.x, dy: w.y - p.y, start: { x: e.clientX, y: e.clientY }, ort: null };
    gezogen = false;
    flaeche?.setPointerCapture?.(e.pointerId);
  }
  function griffRunter(e: PointerEvent, p: Baumknoten) {
    if (!aendert) return;
    e.stopPropagation();
    e.preventDefault();
    const w = welt(e.clientX, e.clientY);
    knuepfen = { von: p.id, x: w.x, y: w.y };
    flaeche?.setPointerCapture?.(e.pointerId);
  }
  function ziehen(e: PointerEvent) {
    const w = welt(e.clientX, e.clientY);
    if (knuepfen) {
      knuepfen = { ...knuepfen, x: w.x, y: w.y };
      return;
    }
    if (!verschieben || !baum) return;
    if (!verschieben.ort && Math.hypot(e.clientX - verschieben.start.x, e.clientY - verschieben.start.y) < 4) return;
    const p = baum.personen.find((x) => x.id === verschieben!.id);
    if (p) {
      const roh = { x: Math.round(w.x - verschieben.dx), y: Math.round(w.y - verschieben.dy) };
      // Alt gedrückt oder der Schalter aus: Die Person bleibt, wo sie ist.
      if (e.altKey || baum.roh.einrasten_aus) {
        hilfen = [];
        p.x = roh.x;
        p.y = roh.y;
      } else {
        const r = rasteEin(p.id, roh, baum.personen, baum.linien, RASTER_PX / s);
        hilfen = r.hilfen;
        p.x = Math.round(r.x);
        p.y = Math.round(r.y);
      }
      verschieben.ort = { x: p.x, y: p.y };
    }
  }
  function loslassen(e: PointerEvent) {
    if (knuepfen) {
      const ziel = (document.elementFromPoint?.(e.clientX, e.clientY) as HTMLElement | null)?.closest<HTMLElement>("[data-person]")?.dataset.person;
      const von = knuepfen.von;
      knuepfen = null;
      if (ziel && ziel !== von) linieWaehlen = { von, nach: ziel };
      return;
    }
    hilfen = [];
    if (verschieben?.ort) {
      gezogen = true;
      const { id, ort } = verschieben;
      const { x, y } = ort;
      void aendereBaum("Person verschoben", (b) => ({ ...b, personen: (b.personen ?? []).map((p) => (p.id === id ? { ...p, x, y } : p)) }));
    }
    verschieben = null;
  }

  // Jeder neue Ausschnitt wird gemerkt, sobald der erste steht.
  let ausschnittSteht = $state(false);
  $effect(() => {
    const jetzt = { tx, ty, s };
    if (ausschnittSteht) ausschnitte.set(`${bereich}:${kennung}`, jetzt);
  });

  function oeffne(p: Baumknoten, e: MouseEvent, ausFenster = false) {
    if (gezogen && !ausFenster) {
      gezogen = false;
      return;
    }
    if (p.platzhalter) {
      if (aendert) gewaehlt = p.id;
      else if (z.darfVerwalten) z.melde(`„${p.titel}“ ist ein Platzhalter ohne Artikel. Mit „Bearbeiten“ kannst du ihn ändern.`);
      return;
    }
    if (p.im_papierkorb) {
      z.melde(`„${p.titel}“ liegt im Papierkorb. Auf der Seite „Papierkorb“ lässt sich der Artikel zurückholen.`);
      return;
    }
    const seite = artikelseite(bereich, p.id);
    if (e.ctrlKey || e.button === 1) z.flaeche.oeffne(seite);
    else z.flaeche.zeige(seite);
  }

  /** „Artikel öffnen“ im Fenster einer Person: schließt das Fenster und öffnet den Artikel. */
  function oeffneAusFenster(p: Baumknoten, e: MouseEvent) {
    gewaehlt = null;
    // Der Knopf im Fenster ist ein eigener Klick: Ein früheres Ziehen zählt nicht.
    gezogen = false;
    oeffne(p, e, true);
  }

  // ---------- Speichern mit Rückgängig ----------

  /** Alles, was diesen Baum ändert, läuft nacheinander, auch Rückgängig. Danach zeigt die Seite den neuen Stand. */
  const reihe = $derived(`stammbaum:${bereich}:${kennung}`);
  /** Nimmt einen Schritt zurück oder wiederholt ihn. Ändert sich dabei nichts, ist das ein Fehler und kein Erfolg. */
  const inReihe = (arbeit: () => Promise<unknown>) =>
    nacheinander(reihe, async () => {
      const davor = JSON.stringify(await ladeStammbaum(bereich, kennung));
      await arbeit();
      await lade();
      if (!fehler && JSON.stringify(baum) === davor) throw UNVERAENDERT;
    });

  /**
   * `tun` liefert `false`, wenn es nichts zu ändern gab: Dann entsteht kein
   * Schritt. `danach` läuft, wenn die Seite den neuen Stand geladen hat.
   */
  async function schritt(name: string, tun: () => Promise<unknown>, zurueck: () => Promise<unknown>, wieder = tun, danach = () => {}) {
    const gilt = dieseAnmeldung();
    try {
      await nacheinander(reihe, async () => {
        if ((await tun()) === false) return;
        if (gilt()) z.verlauf.merke({ name, zurueck: () => inReihe(zurueck), wieder: () => inReihe(wieder) });
        await lade();
        danach();
      });
    } catch (f) {
      if (gilt()) z.melde(`Der Stammbaum ließ sich nicht ändern: ${fehlertext(f)}`);
      await lade();
    }
  }

  /** Der Baum, wie er gerade gespeichert ist. */
  const jetzigerBaum = async () => structuredClone((await ladeStammbaum(bereich, kennung)).roh);
  const speichere = (b: Stammbaum) => speichereStammbaum(bereich, kennung, b);

  /**
   * Ändert den Baum, wie er jetzt in der Datei steht, nicht die Anzeige: Sie
   * kann älter sein. Rückgängig und Wiederholen fassen nur diesen Schritt an;
   * was sonst am Baum geändert wurde, bleibt stehen.
   */
  async function aendereBaum(name: string, aendern: (b: Stammbaum) => Stammbaum) {
    if (!baum) return;
    let vorher: Stammbaum;
    let nachher: Stammbaum;
    await schritt(
      name,
      async () => {
        vorher = await jetzigerBaum();
        const ziel = aendern(structuredClone(vorher));
        if (JSON.stringify(ziel) === JSON.stringify(vorher)) return false;
        await speichere(ziel);
        nachher = ziel;
      },
      async () => speichere(nimmSchrittZurueck(await jetzigerBaum(), nachher, vorher)),
      async () => speichere(nimmSchrittZurueck(await jetzigerBaum(), vorher, nachher)),
      // Der Kern räumt beim Speichern auf (Linien ohne Person, leere Angaben).
      // Verglichen wird später mit dem, was wirklich in der Datei steht.
      () => {
        if (!fehler && baum) nachher = $state.snapshot(baum.roh) as Stammbaum;
      },
    );
  }

  // ---------- Werkzeuge ----------

  let hinzufuegen = $state(false);
  let neuerName = $state("");
  let standardWahl = $state(false);
  let gewaehlt = $state<string | null>(null);
  let gewaehlteLinie = $state<Baumverbindung | null>(null);
  let linieWaehlen = $state<{ von: string; nach: string } | null>(null);
  let exportiert = $state(false);

  /** Die Mitte der sichtbaren Fläche im Baum, für neue Personen. */
  function sichtmitte() {
    const r = flaeche?.getBoundingClientRect();
    if (!r || !r.width) return { x: 0, y: 0 };
    return welt(r.left + r.width / 2, r.top + r.height / 3);
  }

  async function nimmAuf(id: string, name: string | null = null) {
    const m = sichtmitte();
    const frei = (baum?.personen ?? []).filter((p) => Math.abs(p.y - m.y) < 100).length;
    await aendereBaum(name ? "Platzhalter angelegt" : "Person aufgenommen", (b) => ({
      ...b,
      // Hat ein anderes Fenster die Person schon aufgenommen, bleibt sie, wie sie ist.
      personen: b.personen?.some((p) => p.id === id) ? b.personen : [...(b.personen ?? []), { id, name, x: Math.round(m.x + (frei % 4) * 30), y: Math.round(m.y + (frei % 4) * 30) }],
    }));
  }

  function waehleArtikel(a: Kurz) {
    hinzufuegen = false;
    if (ort.has(a.kennung)) return z.melde(`„${a.titel}“ steht schon im Baum.`);
    void nimmAuf(a.kennung);
  }

  /** Die Kategorie für neue Charaktere: Lebewesen, sonst die erste. */
  const charakterkategorie = $derived.by(() => {
    const k = uebersichten[bereich]?.kategorien ?? [];
    return k.find((x) => x.kennung === "lebewesen") ?? k[0] ?? null;
  });

  async function neuerCharakter() {
    const name = neuerName.trim();
    if (!name || !charakterkategorie) return;
    hinzufuegen = false;
    neuerName = "";
    try {
      const id = await legeArtikelAn(bereich, name, charakterkategorie.kennung, null);
      await nimmAuf(id);
      z.melde(`„${name}“ ist als neuer Artikel unter „${charakterkategorie.name}“ angelegt.`);
    } catch (f) {
      z.melde(`Der Charakter ließ sich nicht anlegen: ${fehlertext(f)}`);
    }
  }

  function neuerPlatzhalter() {
    const name = neuerName.trim() || "Unbekannt";
    hinzufuegen = false;
    neuerName = "";
    void nimmAuf(`platz-${Math.random().toString(36).slice(2, 10)}`, name);
  }

  function nimmRaus(p: Baumknoten) {
    gewaehlt = null;
    void aendereBaum(`„${p.titel}“ aus dem Baum genommen`, (b) => ({ ...b, personen: (b.personen ?? []).filter((x) => x.id !== p.id) }));
  }

  /** Der Name eines Platzhalters, der im Feld steht und noch nicht gespeichert ist. */
  let platzname: { p: Baumknoten; name: string } | null = null;
  /** Schließt das Fenster einer Person. Ein gerade getippter Name wird dabei gespeichert. */
  function schliessePerson() {
    gewaehlt = null;
    if (platzname) benenne(platzname.p, platzname.name);
  }

  function benenne(p: Baumknoten, name: string) {
    platzname = null;
    if (!name.trim() || name.trim() === p.titel) return;
    void aendereBaum("Platzhalter umbenannt", (b) => ({ ...b, personen: (b.personen ?? []).map((x) => (x.id === p.id ? { ...x, name: name.trim() } : x)) }));
  }

  function ordne() {
    if (!baum) return;
    const neu = new Map(ordneNachGenerationen($state.snapshot(baum.roh.personen ?? []), baum.linien).map((p) => [p.id, p]));
    // Nur der Platz kommt aus der Anzeige. Namen und Rahmen kann ein anderes Fenster inzwischen geändert haben.
    const anPlatz = (p: Baumperson) => {
      const da = neu.get(p.id);
      return da ? { ...p, x: da.x, y: da.y } : p;
    };
    void aendereBaum("Nach Generationen geordnet", (b) => ({ ...b, personen: (b.personen ?? []).map(anPlatz) })).then(() => requestAnimationFrame(() => einpassen()));
  }

  function waehleStandard(r: string | null) {
    standardWahl = false;
    if (!r) return;
    void aendereBaum("Standardrahmen geändert", (b) => ({ ...b, rahmen: r }));
  }

  /** Der Rahmen eines Platzhalters steht im Baum; beim Umwandeln wird er der Rahmen des Artikels. */
  function waehlePlatzhalterRahmen(p: Baumknoten, r: string | null) {
    void aendereBaum("Rahmen geändert", (b) => ({ ...b, personen: (b.personen ?? []).map((x) => (x.id === p.id ? { ...x, rahmen: r } : x)) }));
  }

  /** Schaltet um, was die Anzeige gerade zeigt; so steht es auch auf dem Knopf. */
  function mitSchalter(feld: "wappen_aus" | "namen_aus" | "einrasten_aus") {
    const aus = !baum?.roh[feld];
    return (b: Stammbaum) => ({ ...b, [feld]: aus });
  }

  function setzeTextgroesse(t: number) {
    void aendereBaum("Schriftgröße geändert", (b) => ({ ...b, textgroesse: t === 100 ? null : t }));
  }

  // ---------- Verweis-Pfeile ----------

  let pfeilZiel = $state("");
  let pfeilPartner = $state("");
  let kinderFrage = $state<{ paar: string[]; ziel: string; kinder: Baumknoten[] } | null>(null);
  const gleichePersonen = (a: string[], b: string[]) => a.length === b.length && a.every((x) => b.includes(x));

  /** Partner einer Person im Baum: über Ehe und andere Linien, die keine Eltern-, Kind- oder Geschwisterlinien sind. */
  function partnerVon(id: string): Baumknoten[] {
    const ids = (baum?.linien ?? [])
      .filter((l) => !l.eltern && !l.art.endsWith("kind") && l.art !== "geschwister" && (l.von === id || l.nach === id))
      .map((l) => (l.von === id ? l.nach : l.von));
    return [...new Set(ids)].map((i) => ort.get(i)).filter((p): p is Baumknoten => !!p);
  }

  // Beim Öffnen des Fensters einer Person: den Zielbaum vorschlagen, wenn die
  // Familie, in die sie einheiratet, genau einen Baum hat.
  $effect(() => {
    const id = gewaehlt;
    pfeilZiel = "";
    pfeilPartner = "";
    const b = baum;
    if (!id || !b) return;
    const p = ort.get(id);
    if (!p) return;
    for (const partner of partnerVon(id)) {
      const haeuser = [partner.haus?.kennung, p.haus?.kennung].filter((h): h is string => !!h && h !== b.roh.familie);
      const passend = (b.baeume ?? []).filter((b) => b.familie && haeuser.includes(b.familie));
      if (passend.length === 1) {
        pfeilZiel = passend[0].kennung;
        pfeilPartner = partner.id;
        return;
      }
    }
  });

  function setzePfeil(p: Baumknoten) {
    if (!pfeilZiel || !baum) return;
    const paar = [p.id, ...(pfeilPartner ? [pfeilPartner] : [])];
    const kinder = [...new Set(baum.linien.filter((l) => l.eltern && paar.includes(l.nach) && !paar.includes(l.von)).map((l) => l.von))]
      .map((i) => ort.get(i))
      .filter((x): x is Baumknoten => !!x);
    gewaehlt = null;
    if (kinder.length) kinderFrage = { paar, ziel: pfeilZiel, kinder };
    else void schreibePfeil(paar, pfeilZiel, []);
  }

  async function schreibePfeil(paar: string[], ziel: string, raus: string[]) {
    kinderFrage = null;
    await aendereBaum("Verweis-Pfeil gesetzt", (b) => ({
      ...b,
      personen: (b.personen ?? []).filter((x) => !raus.includes(x.id)),
      weiter: [...(b.weiter ?? []).filter((w) => !gleichePersonen(w.personen, paar)), { personen: paar, baum: ziel }],
    }));
  }

  function entfernePfeil(v: Baumpfeil) {
    void aendereBaum("Verweis-Pfeil entfernt", (b) => ({ ...b, weiter: (b.weiter ?? []).filter((w) => !(w.baum === v.baum && gleichePersonen(w.personen, v.personen))) }));
  }

  function folgePfeil(v: Baumpfeil, e: MouseEvent) {
    if (v.fehlt) {
      z.melde("Der Stammbaum, in dem es weiterging, ist gelöscht. Über das Zahnrad an der Person lässt sich der Pfeil entfernen.");
      return;
    }
    baumMarken.set(`${bereich}:${v.baum}`, v.personen);
    const seite = stammbaumseite(bereich, v.baum);
    if (e.ctrlKey || e.button === 1) z.flaeche.oeffne(seite);
    else z.flaeche.zeige(seite);
  }

  function waehleRahmen(p: Baumknoten, r: string | null) {
    const vorher = p.eigener_rahmen;
    void schritt(
      "Rahmen geändert",
      () => setzeRahmen(bereich, p.id, r),
      () => setzeRahmen(bereich, p.id, vorher),
    );
  }

  async function wandleUm(p: Baumknoten) {
    if (!charakterkategorie) return;
    const typ = charakterkategorie;
    let vorher: Stammbaum;
    let nachher: Stammbaum;
    let id = "";
    await schritt(
      "Platzhalter umgewandelt",
      async () => {
        vorher = await jetzigerBaum();
        id = await wandlePlatzhalter(bereich, kennung, p.id, typ.kennung, null);
        nachher = await jetzigerBaum();
      },
      async () => speichere(nimmSchrittZurueck(await jetzigerBaum(), nachher, vorher)),
      // Den Artikel gibt es nach dem Rückgängig noch: Er kommt wieder an die Stelle des Platzhalters.
      async () => speichere(nimmSchrittZurueck(await jetzigerBaum(), vorher, nachher)),
    );
    if (!id) return;
    gewaehlt = id;
    z.melde(`„${p.titel}“ ist jetzt ein Artikel unter „${typ.name}“.`);
  }

  // ---------- Linien ----------

  let linienart = $state("");
  let linienname = $state("");
  let geheim = $state(false);
  let freigabe = $state<Freigabe | null>(null);

  /** Die Wahl für eine neue Linie, in Sätzen: „Berta ist Elternteil von Zora“. */
  function moeglichkeiten(a: string, b: string): { wert: string; text: string; art: Linienart; von: string; nach: string }[] {
    const ta = ort.get(a)?.titel ?? "?";
    const tb = ort.get(b)?.titel ?? "?";
    return (baum?.arten ?? []).map((art) =>
      art.gegenstueck
        ? { wert: art.kennung, text: `${tb} ist ${art.name} von ${ta}`, art, von: a, nach: b }
        : { wert: art.kennung, text: `${art.name}: ${ta} und ${tb}`, art, von: a, nach: b },
    );
  }

  $effect(() => {
    if (linieWaehlen) {
      linienart = "";
      linienname = "";
      geheim = false;
      freigabe = null;
    }
  });

  let verwerfen = $state<(() => void) | null>(null);
  /** Ein getippter Name geht nicht ohne Nachfrage verloren. */
  function schliesseNeueLinie() {
    const zu = () => void (linieWaehlen = null);
    if (linienname.trim()) verwerfen = zu;
    else zu();
  }

  /** Die gewählte Linie, wenn sie schon im Baum steht, gleich von welcher Seite sie geknüpft ist. */
  const schonDa = $derived.by(() => {
    const w = linieWaehlen && moeglichkeiten(linieWaehlen.von, linieWaehlen.nach).find((m) => m.wert === linienart);
    if (!w) return null;
    const vergleich = (t: string | null) => (w.art.frei ? (t ?? "").trim().toLowerCase() : "");
    const gegen = w.art.gegenstueck ?? w.wert;
    return (
      (baum?.linien ?? []).find(
        (l) =>
          ((l.von === w.von && l.nach === w.nach && l.art === w.wert) || (l.von === w.nach && l.nach === w.von && l.art === gegen)) &&
          vergleich(l.name) === vergleich(linienname),
      ) ?? null
    );
  });

  function knuepfe(e: SubmitEvent) {
    e.preventDefault();
    if (schonDa) return;
    const w = linieWaehlen && moeglichkeiten(linieWaehlen.von, linieWaehlen.nach).find((m) => m.wert === linienart);
    linieWaehlen = null;
    if (!w) return;
    const name = w.art.frei ? linienname.trim() || null : null;
    const g = geheim;
    const fg = geheim ? freigabe : null;
    void schritt(
      `Linie „${w.art.name}“ geknüpft`,
      () => knuepfeNeueLinie(bereich, kennung, w.von, w.wert, w.nach, name, g, fg),
      () => loeseLinie(bereich, kennung, w.von, w.wert, w.nach, name),
    );
  }

  function loese(l: Baumverbindung) {
    gewaehlteLinie = null;
    void schritt(
      `Linie „${l.artname}“ gelöst`,
      // Der Kern liefert null, wenn es die Linie nicht mehr gab, sonst, ob sie geheim war.
      async () => (await loeseLinie(bereich, kennung, l.von, l.art, l.nach, l.name)) !== null,
      () => knuepfeNeueLinie(bereich, kennung, l.von, l.art, l.nach, l.name, l.nur_spielleitung, l.freigabe ?? null, l.zeit ?? null),
    );
  }

  /** Gibt eine geheime Linie bestimmten Spielern und Gruppen frei. */
  function gibLinieFrei(l: Baumverbindung, fg: Freigabe | null) {
    // Der Dialog bleibt offen, damit man mehrere Spieler nacheinander wählen kann.
    gewaehlteLinie = { ...l, freigabe: fg };
    void schritt(
      "Freigabe der Linie geändert",
      () => knuepfeLinie(bereich, kennung, l.von, l.art, l.nach, l.name, true, fg ?? { spieler: [], gruppen: [] }),
      () => knuepfeLinie(bereich, kennung, l.von, l.art, l.nach, l.name, true, l.freigabe ?? { spieler: [], gruppen: [] }),
    );
  }

  function schalteGeheim(l: Baumverbindung) {
    gewaehlteLinie = null;
    void schritt(
      l.nur_spielleitung ? "Linie für alle" : "Linie nur für die Spielleitung",
      () => knuepfeLinie(bereich, kennung, l.von, l.art, l.nach, l.name, !l.nur_spielleitung),
      () => knuepfeLinie(bereich, kennung, l.von, l.art, l.nach, l.name, l.nur_spielleitung, l.freigabe ?? null),
    );
  }

  const beschreibe = (l: Baumverbindung) => {
    const von = ort.get(l.von)?.titel ?? "?";
    const nach = ort.get(l.nach)?.titel ?? "?";
    const art = l.name ? `${l.artname} (${l.name})` : l.artname;
    return baum?.arten.find((a) => a.kennung === l.art)?.gegenstueck ? `${nach} ist ${art} von ${von}` : `${art}: ${von} und ${nach}`;
  };

  // ---------- Bild ----------

  async function alsBild() {
    if (!baum || exportiert) return;
    exportiert = true;
    try {
      const schrift = getComputedStyle(flaeche ?? document.documentElement).getPropertyValue("--schrift-titel").trim() || "Georgia, serif";
      // Farben wie im hellen Design, damit das Bild auch gedruckt gut aussieht.
      const daten = await baumAlsBild(baum, {
        grund: "#fbf8f1",
        text: "#2a2420",
        leise: "#6f655c",
        akzent: "#8a5a2b",
        warnung: "#9a6a12",
        schrift,
      });
      const pfad = await speichereBild(`${baum.titel}.png`, daten);
      if (pfad) z.melde(`Das Bild ist gespeichert: ${pfad}`);
    } catch (f) {
      z.melde(`Das Bild ließ sich nicht speichern: ${fehlertext(f)}`);
    } finally {
      exportiert = false;
    }
  }

  const person = $derived(gewaehlt ? (ort.get(gewaehlt) ?? null) : null);
  const linienDerPerson = $derived(person ? (baum?.linien ?? []).filter((l) => l.von === person.id || l.nach === person.id) : []);
  let linieZu = $state("");
</script>

<div class="stammbaum">
  <header class="kopf">
    <div class="titelblock">
      {#if baum?.wappen}<img class="grosswappen" src={dateiUrl(baum.wappen, 240)} alt="Wappen {baum.familie?.titel ?? ''}" />{/if}
      <div>
      <h1 class="titelschrift">{baum?.titel ?? "Stammbaum"}</h1>
      {#if baum?.familie}
        <p class="leise klein">
          Familie: <a href="#{artikelseite(bereich, baum.familie.kennung)}" onclick={(e) => (e.preventDefault(), z.flaeche.zeige(artikelseite(bereich, baum!.familie!.kennung)))}>{baum.familie.titel}</a>
        </p>
      {/if}
      </div>
    </div>
    <div class="werkzeuge" role="toolbar" aria-label="Stammbaum">
      <form class="baumsuche" role="search" onsubmit={sucheImBaum}>
        <input type="search" bind:value={baumsuche} aria-label="Person im Baum suchen" placeholder="Im Baum suchen …" list="baumsuche-{kennung}" autocomplete="off"
          oninput={(e) => {
            // Ein Vorschlag aus der Liste zeigt die Person gleich.
            const genau = baum?.personen.find((p) => p.titel === e.currentTarget.value);
            if (genau) zeigePerson(genau.id);
          }} />
        <datalist id="baumsuche-{kennung}">
          {#each baumtreffer as t (t.id)}<option value={t.titel}></option>{/each}
        </datalist>
        {#if baumsuche.trim()}
          <span class="leise klein" aria-live="polite">{baumtreffer.length ? "" : "Niemand im Baum heißt so"}</span>
        {/if}
      </form>
      {#if z.darfVerwalten && baum}
        <Knopf art={bearbeiten ? "haupt" : "neben"} onclick={() => (bearbeiten = !bearbeiten)}>{bearbeiten ? "Fertig" : "Bearbeiten"}</Knopf>
      {/if}
      {#if aendert}
      <Knopf art="neben" onclick={() => (hinzufuegen = true)}><Zeichen name="plus" /> Person hinzufügen</Knopf>
      <Knopf art="still" onclick={ordne} disabled={!baum?.personen.length}>Nach Generationen ordnen</Knopf>
      <Knopf art="still" onclick={() => (standardWahl = true)}>Standardrahmen</Knopf>
      {#if baum?.personen.some((p) => p.haus)}
        <Knopf art="still" aria-pressed={!baum.roh.wappen_aus} onclick={() => void aendereBaum(baum!.roh.wappen_aus ? "Wappen eingeblendet" : "Wappen ausgeblendet", mitSchalter("wappen_aus"))}>
          {baum.roh.wappen_aus ? "Wappen zeigen" : "Wappen ausblenden"}
        </Knopf>
      {/if}
      {#if baum?.linien.some((l) => l.name)}
        <Knopf art="still" aria-pressed={!baum.roh.namen_aus} onclick={() => void aendereBaum(baum!.roh.namen_aus ? "Namen an Linien eingeblendet" : "Namen an Linien ausgeblendet", mitSchalter("namen_aus"))}>
          {baum.roh.namen_aus ? "Namen an Linien zeigen" : "Namen an Linien ausblenden"}
        </Knopf>
      {/if}
      <label class="schriftwahl leise klein">
        <span>Schrift</span>
        <select value={String(baum?.roh.textgroesse ?? 100)} aria-label="Schriftgröße im Baum" onchange={(e) => setzeTextgroesse(Number(e.currentTarget.value))}>
          {#each [70, 85, 100, 120, 140, 170, 200] as t (t)}<option value={String(t)}>{t} %</option>{/each}
        </select>
      </label>
      <Knopf
        art="still"
        aria-pressed={!baum?.roh.einrasten_aus}
        title="Beim Ziehen an Reihen, Eltern und Geschwistern einrasten. Alt gedrückt halten schaltet es kurz aus."
        onclick={() => void aendereBaum(baum!.roh.einrasten_aus ? "Einrasten eingeschaltet" : "Einrasten ausgeschaltet", mitSchalter("einrasten_aus"))}
      >
        {baum?.roh.einrasten_aus ? "Einrasten einschalten" : "Einrasten ausschalten"}
      </Knopf>
      {/if}
      <Knopf art="still" onclick={alsBild} disabled={!baum?.personen.length || exportiert}>Als Bild speichern</Knopf>
      {#if z.darfVerwalten && baum}
        <span class="zoom"><KiExport {bereich} {kennung} /></span>
      {/if}
      <span class="zoom">
        <Knopf art="still" aria-label="Kleiner" onclick={() => zoome(1 / 1.2)}>−</Knopf>
        <span class="leise klein" aria-live="polite">{Math.round(s * 100)} %</span>
        <Knopf art="still" aria-label="Größer" onclick={() => zoome(1.2)}>+</Knopf>
        <Knopf art="still" onclick={() => einpassen()}>Ganzer Baum</Knopf>
        {#if aendert && baum}
          <Knopf art="still" title="Dieser Baum öffnet sich dann für alle mit diesem Zoom an dieser Stelle" onclick={() => void merkeStandard()}>Als Standard merken</Knopf>
          {#if baum.roh.start}<Knopf art="still" onclick={() => void aendereBaum("Standard-Ansicht entfernt", (b) => ({ ...b, start: null }))}>Standard entfernen</Knopf>{/if}
        {/if}
      </span>
    </div>
  </header>

  {#if fehler}<Hinweis art="warnung">{fehler}</Hinweis>{/if}
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div
    class="flaeche"
    class:schwenkt={!!schwenk}
    class:liest={!aendert}
    bind:this={flaeche}
    tabindex="0"
    role="application"
    aria-label="Stammbaum-Fläche. Pfeiltasten verschieben, Plus und Minus zoomen, 0 zeigt den ganzen Baum."
    onpointerdown={flaecheRunter}
    onpointermove={flaecheZiehen}
    onpointerup={flaecheHoch}
    onpointercancel={flaecheHoch}
    onwheel={rad}
    onkeydown={taste}
  >
    <!-- Das Muster hängt am Baum: Es wandert und wächst mit. Verschoben wird nur
         ein Rest der Kachel, so bleibt die Fläche klein und das Ziehen flüssig. -->
    <div class="muster" aria-hidden="true" style:--kachel="{KACHEL * s}px" style:transform="translate({rest(tx)}px, {rest(ty)}px)"></div>
    <div class="ebene" style:transform="translate({tx}px, {ty}px) scale({s})" style:--baumschrift={(baum?.roh.textgroesse ?? 100) / 100}>
      <!-- Der Schein liegt unter den Linien, sonst verblassten ihre Enden. -->
      {#each baum?.personen ?? [] as p (p.id)}
        <span class="schein" style:left="{p.x - RAHMEN_B / 2}px" style:top="{p.y}px" style:width="{RAHMEN_B}px" style:height="{RAHMEN_H}px"></span>
      {/each}
      <svg class="linien" aria-hidden="true">
        {#each baum?.linien ?? [] as l (`${l.von}-${l.art}-${l.nach}-${l.name ?? ""}`)}
          {@const von = ort.get(l.von)}
          {@const nach = ort.get(l.nach)}
          {#if von && nach}
            {@const stil = linienstil(l)}
            {@const weg = linienweg(l, von, nach)}
            <g class="linie" class:geheim={l.nur_spielleitung} class:ehe={l.art === "ehe"}>
              <path d={weg} class="spur" stroke-width={stil.doppelt ? stil.breite * 3 : stil.breite} stroke-dasharray={stil.muster} stroke-linecap={stil.muster === "1 6" ? "round" : "butt"} />
              {#if stil.doppelt}<path d={weg} class="innen" stroke-width={stil.breite} />{/if}
              <path d={weg} class="treffer" role="presentation" onpointerdown={(e) => aendert && e.stopPropagation()} onclick={() => aendert && (gewaehlteLinie = l)} />
              {#if l.name && !baum?.roh.namen_aus}
                {@const m = linienmitte(l, von, nach)}
                <text x={m.x} y={m.y - 6} text-anchor="middle">{l.name}</text>
              {/if}
            </g>
          {/if}
        {/each}
        {#each hilfen as h, i (i)}
          <line class="hilfe" x1={h.x1} y1={h.y1} x2={h.x2} y2={h.y2} />
        {/each}
        {#if knuepfen}
          {@const von = ort.get(knuepfen.von)}
          {#if von}<line class="neu" x1={von.x} y1={von.y + RAHMEN_H + 6} x2={knuepfen.x} y2={knuepfen.y} />{/if}
        {/if}
      </svg>

      {#each baum?.personen ?? [] as p (p.id)}
        {@const r = rahmenVon(p.rahmen)}
        <div class="person" class:markiert={markiert.includes(p.id)} class:zieht={verschieben?.id === p.id} class:platzhalter={p.platzhalter} class:imkorb={p.im_papierkorb} style:left="{p.x - RAHMEN_B / 2}px" style:top="{p.y}px" data-person={p.id}>
          <button
            type="button"
            class="karte"
            aria-label={p.platzhalter ? `Platzhalter ${p.titel}${aendert ? " bearbeiten" : ""}` : p.im_papierkorb ? `${p.titel}, im Papierkorb` : `${p.titel} öffnen`}
            data-seite={p.platzhalter || p.im_papierkorb ? undefined : artikelseite(bereich, p.id)}
            onpointerdown={(e) => personRunter(e, p)}
            onclick={(e) => oeffne(p, e)}
            onauxclick={(e) => e.button === 1 && oeffne(p, e)}
          >
            <span class="bildfeld" style:width="{RAHMEN_B}px" style:height="{RAHMEN_H}px">
              <span class="fenster" style:left="{r.oeffnung.x}%" style:top="{r.oeffnung.y}%" style:width="{r.oeffnung.b}%" style:height="{r.oeffnung.h}%">
                {#if p.artikel?.bild}
                  <img src={dateiUrl(p.artikel.bild, bildbreite(240, p.artikel.bildmitte))} alt="" draggable="false" class:nah={zoomVon(p.artikel.bildmitte) > 1} style={bildlage(p.artikel.bildmitte)} />
                {:else}
                  <span class="anfang" aria-hidden="true">{p.platzhalter ? "?" : p.titel.slice(0, 1).toUpperCase()}</span>
                {/if}
              </span>
              <img class="rahmenbild" src={rahmenbild(p.rahmen)} alt="" draggable="false" />
            </span>
            <span class="name">{#if baum?.roh.oberhaupt === p.id}<span class="krone" title="Familienoberhaupt" aria-label="Familienoberhaupt">♛</span> {/if}{p.titel}</span>
            {#if p.im_papierkorb}<span class="korbhinweis"><Zeichen name="papierkorb" /> im Papierkorb</span>{/if}
          </button>
          {#if p.haus && !baum?.roh.wappen_aus}
            <a
              class="hauswappen"
              href="#{artikelseite(bereich, p.haus.kennung)}"
              title="Haus: {p.haus.titel}"
              aria-label="Haus: {p.haus.titel}"
              onpointerdown={(e) => e.stopPropagation()}
              onclick={(e) => (e.preventDefault(), z.flaeche.zeige(artikelseite(bereich, p.haus!.kennung)))}
            >
              {#if p.haus.bild}<img src={dateiUrl(p.haus.bild, 240)} alt="" draggable="false" />{:else}{p.haus.titel.slice(0, 1).toUpperCase()}{/if}
            </a>
          {/if}
          {#if p.symbole.length}
            <span class="symbole">
              <!-- Der Schlüssel trägt die Stelle mit, damit ein doppeltes Zeichen nie den ganzen Baum anhält. -->
              {#each p.symbole as sy, i (`${i}:${sy.kennung}`)}
                <a
                  class="symbol"
                  href="#{artikelseite(bereich, sy.kennung)}"
                  title="{sy.feld}: {sy.titel}"
                  aria-label="{sy.feld}: {sy.titel}"
                  onpointerdown={(e) => e.stopPropagation()}
                  onclick={(e) => (e.preventDefault(), z.flaeche.zeige(artikelseite(bereich, sy.kennung)))}
                >
                  {#if sy.bild}<img src={dateiUrl(sy.bild, 240)} alt="" draggable="false" />{:else}{sy.titel.slice(0, 1).toUpperCase()}{/if}
                </a>
              {/each}
            </span>
          {/if}
          {#if !p.im_papierkorb && aendert}
          <button type="button" class="zahnrad" aria-label="{p.titel}: Rahmen, Linien und mehr" title="Rahmen, Linien und mehr" onpointerdown={(e) => e.stopPropagation()} onclick={() => (gewaehlt = p.id)}>
            <Zeichen name="zahnrad" />
          </button>
          <span class="griff" role="presentation" title="Ziehen, um eine Linie zu knüpfen" onpointerdown={(e) => griffRunter(e, p)}></span>
          {/if}
        </div>
      {/each}

      {#each baum?.verweise ?? [] as v (`${v.baum}:${v.personen.join("+")}`)}
        {@const ps = v.personen.map((i) => ort.get(i)).filter((x): x is Baumknoten => !!x)}
        {#if ps.length}
          {@const x = ps.reduce((a, p) => a + p.x, 0) / ps.length}
          {@const y = Math.max(...ps.map((p) => p.y)) + PERSON_H + 6}
          <button
            type="button"
            class="verweispfeil"
            class:fehlt={v.fehlt}
            style:left="{x - 60}px"
            style:top="{y}px"
            aria-label={v.fehlt ? "Verweis-Pfeil: Der Zielbaum ist gelöscht" : `Linie geht weiter in ${v.titel}`}
            title={v.fehlt ? "Der Zielbaum ist gelöscht" : `Weiter in ${v.titel}`}
            onpointerdown={(e) => e.stopPropagation()}
            onclick={(e) => folgePfeil(v, e)}
            onauxclick={(e) => e.button === 1 && folgePfeil(v, e)}
          >
            <span class="pfeilform">
              <img class="pfeilbild" src={pfeilbild} alt="" draggable="false" />
              {#if v.wappen}<img class="pfeilwappen" src={dateiUrl(v.wappen, 240)} alt="" draggable="false" />{/if}
            </span>
            <span class="pfeilname">{v.titel}</span>
          </button>
        {/if}
      {/each}
    </div>
    {#if baum && baum.personen.length === 0}
      <p class="leer leise">Noch niemand im Baum.{#if z.darfVerwalten} {aendert ? "Über" : "Nach „Bearbeiten“ kommen über"} „Person hinzufügen“ {aendert ? "kommen " : ""}Charaktere oder Platzhalter dazu.{/if}</p>
    {/if}
  </div>

  <footer class="legende leise klein" aria-label="Linienarten">
    <span><svg width="36" height="10"><path d="M0 5 H36" class="l-eltern" /></svg> Eltern und Kinder</span>
    <span><svg width="36" height="10"><path d="M0 5 H36" class="l-adoptiv" /></svg> Adoption</span>
    <span><svg width="36" height="10"><path d="M0 5 H36" class="l-unehelich" /></svg> unehelich</span>
    <span><svg width="36" height="10"><path d="M0 5 H36" class="l-ehe" /><path d="M0 5 H36" class="l-ehe-innen" /></svg> Ehe</span>
    <span><svg width="36" height="10"><path d="M0 5 H36" class="l-geheim" /></svg> nur für die Spielleitung</span>
    <span>Klick öffnet den Artikel · {aendert ? "Ziehen verschiebt die Person · Punkt unter dem Rahmen auf eine andere Person ziehen knüpft eine Linie" : "Ziehen verschiebt den Ausschnitt"}</span>
  </footer>
</div>

{#snippet dialog(titel: string, schliessen: () => void, inhalt: import("svelte").Snippet)}
  <div class="hintergrund" use:dialogfokus={schliessen}>
    <div class="dialog" role="dialog" aria-modal="true" aria-label={titel}>
      <div class="dialogkopf">
        <h2>{titel}</h2>
        <Knopf art="still" aria-label="Schließen" onclick={schliessen}>×</Knopf>
      </div>
      <div class="inhalt" data-zuerst>{@render inhalt()}</div>
    </div>
  </div>
{/snippet}

{#if hinzufuegen}
  {#snippet hinzu()}
    <Artikelwahl
      {bereich}
      beschriftung="Vorhandenen Artikel suchen"
      ohne={baum?.personen.map((p) => p.id) ?? []}
      ohneText="steht schon im Baum, zeigen"
      onohne={(a) => ((hinzufuegen = false), zeigePerson(a.kennung))}
      onwahl={waehleArtikel}
    />
    <form class="spalte" onsubmit={(e) => (e.preventDefault(), neuerCharakter())}>
      <label class="zeile"><span>Oder neu, mit Namen</span><input bind:value={neuerName} aria-label="Name der neuen Person" /></label>
      <div class="reihe">
        <Knopf art="neben" type="submit" disabled={!neuerName.trim() || !charakterkategorie}>Als neuen Charakter anlegen</Knopf>
        <Knopf art="still" onclick={neuerPlatzhalter}>Als Platzhalter</Knopf>
      </div>
      <p class="leise klein">
        Ein neuer Charakter wird gleich ein Artikel{charakterkategorie ? ` unter „${charakterkategorie.name}“` : ""}. Ein Platzhalter (etwa „unbekannte Mutter“) steht nur
        in diesem Baum und lässt sich später in einen Artikel umwandeln.
      </p>
    </form>
  {/snippet}
  {@render dialog("Person hinzufügen", () => (hinzufuegen = false), hinzu)}
{/if}

{#if standardWahl && baum}
  {#snippet standard()}
    <Rahmenwahl beschriftung="Standardrahmen für diesen Baum" wert={baum!.roh.rahmen} onwahl={waehleStandard} />
    <p class="leise klein">Er gilt für alle, die keinen eigenen Rahmen haben.</p>
  {/snippet}
  {@render dialog("Standardrahmen", () => (standardWahl = false), standard)}
{/if}

{#if person && aendert}
  {#snippet einstellungen()}
    {@const p = person!}
    <div class="spalte">
      {#if p.platzhalter}
        <label class="zeile"><span>Name des Platzhalters</span><input value={p.titel} aria-label="Name des Platzhalters" oninput={(e) => (platzname = { p, name: e.currentTarget.value })} onchange={(e) => benenne(p, e.currentTarget.value)} /></label>
        <div class="reihe">
          <Knopf art="neben" onclick={() => wandleUm(p)} disabled={!charakterkategorie}>In einen Artikel umwandeln</Knopf>
        </div>
        <Rahmenwahl beschriftung="Rahmen von {p.titel}" wert={p.eigener_rahmen} mitStandard="Wie der Baum ({rahmenVon(baum?.roh.rahmen).name})" onwahl={(r) => waehlePlatzhalterRahmen(p, r)} />
        <p class="leise klein">Wird der Platzhalter ein Artikel, behält er diesen Rahmen.</p>
      {:else}
        <div class="reihe">
          <!-- Erst die Person festhalten: Mit dem Schließen des Fensters ist p leer. -->
          <Knopf art="neben" onclick={(e: MouseEvent) => oeffneAusFenster(p, e)}>Artikel öffnen</Knopf>
        </div>
        <Rahmenwahl beschriftung="Rahmen von {p.titel}" wert={p.eigener_rahmen} mitStandard="Wie der Baum ({rahmenVon(baum?.roh.rahmen).name})" onwahl={(r) => waehleRahmen(p, r)} />
        <p class="leise klein">Der eigene Rahmen gilt in jedem Stammbaum.</p>
      {/if}
      <div class="reihe">
        {#if baum?.roh.oberhaupt === p.id}
          <Knopf art="still" onclick={() => setzeOberhaupt(null)}>Nicht mehr Familienoberhaupt</Knopf>
        {:else}
          <Knopf art="neben" onclick={() => setzeOberhaupt(p.id)}>Als Familienoberhaupt setzen</Knopf>
        {/if}
      </div>
      <p class="leise klein">Beim Familienoberhaupt öffnet sich der Baum für Spieler immer in der Mitte. Jeder Baum hat höchstens eines.</p>
      <fieldset>
        <legend>Linien</legend>
        {#if linienDerPerson.length === 0}<p class="leise klein">Noch keine.</p>{/if}
        <ul class="linienliste">
          {#each linienDerPerson as l (`${l.von}-${l.art}-${l.nach}-${l.name ?? ""}`)}
            <li>
              <span>{beschreibe(l)}{l.nur_spielleitung ? " · nur Spielleitung" : ""}</span>
              <Knopf art="still" onclick={() => schalteGeheim(l)}>{l.nur_spielleitung ? "Für alle" : "Geheim"}</Knopf>
              <Knopf art="still" onclick={() => loese(l)}>Lösen</Knopf>
            </li>
          {/each}
        </ul>
        <div class="reihe">
          <select bind:value={linieZu} aria-label="Linie knüpfen zu">
            <option value="">Linie knüpfen zu …</option>
            {#each (baum?.personen ?? []).filter((x) => x.id !== p.id) as x (x.id)}<option value={x.id}>{x.titel}</option>{/each}
          </select>
          <Knopf art="neben" disabled={!linieZu} onclick={() => ((linieWaehlen = { von: p.id, nach: linieZu }), (linieZu = ""), (gewaehlt = null))}>Weiter</Knopf>
        </div>
      </fieldset>
      <fieldset>
        <legend>Linie geht weiter in …</legend>
        {#each (baum?.verweise ?? []).filter((v) => v.personen.includes(p.id)) as v (`${v.baum}:${v.personen.join("+")}`)}
          <div class="reihe">
            <span>{v.titel}{v.personen.length > 1 ? ` (mit ${v.personen.filter((x) => x !== p.id).map((x) => ort.get(x)?.titel ?? "").join(", ")})` : ""}</span>
            <Knopf art="still" onclick={() => entfernePfeil(v)}>Pfeil entfernen</Knopf>
          </div>
        {/each}
        <div class="reihe">
          {#if partnerVon(p.id).length}
            <select bind:value={pfeilPartner} aria-label="Pfeil für">
              <option value="">Nur {p.titel}</option>
              {#each partnerVon(p.id) as x (x.id)}<option value={x.id}>Mit {x.titel}</option>{/each}
            </select>
          {/if}
          <select bind:value={pfeilZiel} aria-label="Stammbaum, in dem es weitergeht">
            <option value="">Stammbaum wählen …</option>
            {#each baum?.baeume ?? [] as b (b.kennung)}<option value={b.kennung}>{b.titel}</option>{/each}
          </select>
          <Knopf art="neben" disabled={!pfeilZiel} onclick={() => setzePfeil(p)}>Pfeil setzen</Knopf>
        </div>
        <p class="leise klein">Unter der Person (oder dem Paar) steht dann ein Pfeil, der den anderen Baum öffnet. Beziehungen und Artikel ändern sich nicht.</p>
      </fieldset>
      <div class="reihe">
        <Knopf art="still" onclick={() => nimmRaus(p)}>Aus dem Baum nehmen</Knopf>
      </div>
    </div>
  {/snippet}
  {@render dialog(person.titel, schliessePerson, einstellungen)}
{/if}

{#if kinderFrage}
  {#snippet kinder()}
    {@const f = kinderFrage!}
    <div class="spalte">
      <p>
        {f.kinder.length === 1 ? "Ein Kind" : `${f.kinder.length} Kinder`} des Paares {f.kinder.length === 1 ? "steht" : "stehen"} in diesem Baum: {f.kinder.map((k) => k.titel).join(", ")}.
        Sollen {f.kinder.length === 1 ? "es" : "sie"} hier herausgenommen werden?
      </p>
      <p class="leise klein">Die Beziehungen bleiben. Im Zielbaum stehen die Kinder weiter, sofern sie dort aufgenommen sind.</p>
      <div class="reihe ende">
        <Knopf art="still" onclick={() => void schreibePfeil(f.paar, f.ziel, [])}>Im Baum lassen</Knopf>
        <Knopf art="haupt" onclick={() => void schreibePfeil(f.paar, f.ziel, f.kinder.map((k) => k.id))}>Herausnehmen</Knopf>
      </div>
    </div>
  {/snippet}
  {@render dialog("Kinder im Baum", () => (kinderFrage = null), kinder)}
{/if}

{#if linieWaehlen}
  {#snippet neueLinie()}
    {@const w = linieWaehlen!}
    {@const liste = moeglichkeiten(w.von, w.nach)}
    {@const art = liste.find((m) => m.wert === linienart)?.art}
    <form class="spalte" onsubmit={knuepfe}>
      {#if liste.length === 0}<p class="leise">Es gibt noch keine Beziehungsarten. Sie stehen unter „Kategorien und Felder“.</p>{/if}
      <fieldset>
        <legend>Wie hängen sie zusammen?</legend>
        {#each liste as m (m.wert)}
          <label class="haken"><input type="radio" name="linienart" value={m.wert} bind:group={linienart} /> {m.text}</label>
        {/each}
      </fieldset>
      {#if art?.frei}<label class="zeile"><span>Name der Verbindung</span><input bind:value={linienname} aria-label="Name der Verbindung" placeholder="etwa Schwurbruder" /></label>{/if}
      <label class="haken"><input type="checkbox" bind:checked={geheim} /> Nur für die Spielleitung</label>
      <Freigabewahl {geheim} bind:freigabe beschriftung="Die Linie trotzdem sehen" />
      {#if schonDa}
        <Hinweis art="warnung">
          Diese Linie gibt es schon{schonDa.nur_spielleitung ? ", nur für die Spielleitung" : ""}. Sie bleibt, wie sie ist; ändern oder lösen lässt sie sich über das Zahnrad an der Person.
        </Hinweis>
      {/if}
      <div class="reihe ende">
        <Knopf art="still" onclick={schliesseNeueLinie}>Abbrechen</Knopf>
        <Knopf art="haupt" type="submit" disabled={!linienart || !!schonDa}>Linie knüpfen</Knopf>
      </div>
    </form>
  {/snippet}
  {@render dialog("Neue Linie", schliesseNeueLinie, neueLinie)}
{/if}

{#if gewaehlteLinie && aendert}
  {#snippet linie()}
    {@const l = gewaehlteLinie!}
    <div class="spalte">
      <p>{beschreibe(l)}</p>
      {#if l.nur_spielleitung}
        <p class="leise klein">Nur für die Spielleitung sichtbar.</p>
        <Freigabewahl geheim freigabe={l.freigabe ?? null} beschriftung="Die Linie trotzdem sehen" onaendern={(fg) => gibLinieFrei(l, fg)} />
      {/if}
      <div class="reihe">
        <Knopf art="neben" onclick={() => schalteGeheim(l)}>{l.nur_spielleitung ? "Für alle sichtbar machen" : "Nur für die Spielleitung"}</Knopf>
        <Knopf art="still" onclick={() => loese(l)}>Linie lösen</Knopf>
      </div>
    </div>
  {/snippet}
  {@render dialog("Linie", () => (gewaehlteLinie = null), linie)}
{/if}

{#if verwerfen}
  <Rueckfrage
    titel="Eingaben verwerfen?"
    text="Der eingegebene Name ist noch nicht gespeichert."
    knopf="Verwerfen"
    nein="Weiter bearbeiten"
    gefahr
    onja={() => (verwerfen?.(), (verwerfen = null))}
    onnein={() => (verwerfen = null)}
  />
{/if}

<style>
  .stammbaum {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    height: calc(100svh - 9rem);
    min-height: 28rem;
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
  }
  h2 {
    margin: 0;
    font-family: var(--schrift-titel);
    font-size: var(--text-gross);
  }
  p {
    margin: 0;
  }
  .werkzeuge,
  .zoom,
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: center;
  }
  .reihe.ende {
    justify-content: flex-end;
  }
  .flaeche {
    position: relative;
    flex: 1;
    overflow: hidden;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-0);
    cursor: grab;
    touch-action: none;
    user-select: none;
  }
  .flaeche.schwenkt {
    cursor: grabbing;
  }
  .muster {
    position: absolute;
    top: 0;
    left: 0;
    width: calc(100% + var(--kachel));
    height: calc(100% + var(--kachel));
    opacity: var(--baummuster-staerke);
    background: var(--baummuster) 0 0 / var(--kachel) var(--kachel) repeat;
    will-change: transform;
    pointer-events: none;
  }
  .ebene {
    position: absolute;
    inset: 0 auto auto 0;
    width: 1px;
    height: 1px;
    transform-origin: 0 0;
  }
  .linien {
    position: absolute;
    overflow: visible;
    width: 1px;
    height: 1px;
  }
  .linie .spur {
    fill: none;
    stroke: var(--text-leise);
  }
  .linie.ehe .spur {
    stroke: var(--baum-ehe);
  }
  .linie .innen {
    fill: none;
    stroke: var(--flaeche-1);
  }
  .linie.geheim .spur {
    stroke: var(--warnung);
  }
  .linie .treffer {
    fill: none;
    stroke: transparent;
    stroke-width: 14;
    cursor: pointer;
    pointer-events: stroke;
  }
  .liest .treffer {
    cursor: inherit;
  }
  .linie:hover .spur {
    stroke: var(--akzent);
  }
  .linie text {
    font-size: 13px;
    fill: var(--text);
    stroke: color-mix(in oklab, var(--flaeche-0) 75%, transparent);
    stroke-width: 4px;
    stroke-linejoin: round;
    paint-order: stroke;
  }
  .linien .neu {
    stroke: var(--akzent);
    stroke-width: 2;
    stroke-dasharray: 4 4;
  }
  .person {
    position: absolute;
    display: flex;
    flex-direction: column;
    align-items: center;
    width: 120px;
  }
  .person.imkorb .bildfeld,
  .person.imkorb .name {
    opacity: 0.4;
    filter: grayscale(1);
  }
  .korbhinweis {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    margin-top: 2px;
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .person.zieht {
    z-index: 2;
    opacity: 0.85;
  }
  .person.markiert .bildfeld {
    border-radius: var(--ecke-2);
    outline: var(--fokusbreite) solid var(--akzent);
    outline-offset: 6px;
  }
  .baumsuche {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
  }
  .baumsuche input {
    width: 13rem;
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  /* Ein warmer Schein hebt auch schwarze Rahmen vom Grund ab. */
  .schein {
    position: absolute;
    border-radius: var(--ecke-2);
    background: var(--baum-schein);
    box-shadow: 0 0 18px 10px var(--baum-schein);
    pointer-events: none;
  }
  .karte {
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 0;
    border: 0;
    background: none;
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  .karte:focus-visible {
    outline: 2px solid var(--akzent);
    outline-offset: 4px;
    border-radius: var(--ecke-1);
  }
  .bildfeld {
    position: relative;
    display: block;
    filter: drop-shadow(0 4px 6px color-mix(in srgb, var(--text) 25%, transparent));
  }
  .fenster {
    position: absolute;
    display: grid;
    place-items: center;
    overflow: hidden;
    background: var(--flaeche-2);
  }
  .fenster img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  /* Mit Zoom muss das Bild genau so groß sein wie sein Rahmen. */
  .fenster img.nah {
    position: absolute;
    inset: 0;
  }
  .anfang {
    font-family: var(--schrift-titel);
    font-size: 2.2rem;
    color: var(--text-leise);
  }
  .rahmenbild {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
  .name {
    position: relative;
    text-shadow: var(--baum-halo);
    max-width: calc(170px * var(--baumschrift, 1));
    margin-top: 6px;
    font-family: var(--schrift-titel);
    font-size: calc(15px * var(--baumschrift, 1));
    font-weight: 600;
    line-height: 1.2;
    text-align: center;
  }
  .linien .hilfe {
    stroke: var(--akzent);
    stroke-width: 1.5;
    stroke-dasharray: 6 4;
    opacity: 0.85;
  }
  .verweispfeil {
    position: absolute;
    display: flex;
    flex-direction: column;
    align-items: center;
    width: 120px;
    padding: 0;
    border: none;
    background: none;
    color: inherit;
    cursor: pointer;
  }
  .verweispfeil:focus-visible {
    outline: var(--fokusbreite) solid var(--akzent);
    outline-offset: 2px;
  }
  .pfeilform {
    position: relative;
    width: 54px;
    height: 150px;
  }
  .pfeilbild {
    width: 100%;
    height: 100%;
  }
  .pfeilwappen {
    position: absolute;
    left: 17%;
    top: calc(40.4% - 18px);
    width: 66%;
    height: 36px;
    object-fit: contain;
    border-radius: 50%;
  }
  .pfeilname {
    max-width: 120px;
    margin-top: 2px;
    font-family: var(--schrift-titel);
    font-size: calc(13px * var(--baumschrift, 1));
    text-align: center;
  }
  .verweispfeil.fehlt {
    opacity: 0.45;
    filter: grayscale(1);
  }
  .schriftwahl {
    display: inline-flex;
    gap: var(--abstand-1);
    align-items: center;
  }
  .platzhalter .name {
    font-style: italic;
    color: color-mix(in oklab, var(--text) 80%, var(--text-leise));
  }
  .titelblock {
    display: flex;
    gap: var(--abstand-3);
    align-items: center;
  }
  .grosswappen {
    width: 4.5rem;
    height: 4.5rem;
    object-fit: contain;
    filter: drop-shadow(0 3px 5px color-mix(in srgb, var(--text) 30%, transparent));
  }
  /* Das Wappen des Hauses sitzt wie ein Siegel oben links über dem Rahmen. */
  .hauswappen {
    position: absolute;
    top: -10px;
    left: -14px;
    z-index: 1;
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    color: var(--text);
    font-family: var(--schrift-titel);
    font-weight: 700;
    text-decoration: none;
    filter: drop-shadow(0 2px 3px color-mix(in srgb, var(--text) 40%, transparent));
  }
  .hauswappen img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  .symbole {
    display: flex;
    gap: 4px;
    margin-top: 4px;
  }
  .symbol {
    display: grid;
    place-items: center;
    overflow: hidden;
    width: 22px;
    height: 22px;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-2);
    color: var(--text);
    font-size: 11px;
    font-weight: 700;
    text-decoration: none;
  }
  .symbol img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .krone {
    color: var(--akzent);
  }
  .zahnrad {
    position: absolute;
    top: -6px;
    right: -14px;
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-1);
    color: var(--text);
    opacity: 0;
    cursor: pointer;
  }
  .griff {
    position: absolute;
    top: 154px;
    width: 14px;
    height: 14px;
    border: 2px solid var(--flaeche-1);
    border-radius: var(--ecke-rund);
    background: var(--akzent);
    opacity: 0;
    cursor: crosshair;
  }
  .person:hover .zahnrad,
  .person:hover .griff,
  .person:focus-within .zahnrad,
  .zahnrad:focus-visible {
    opacity: 1;
  }
  .leer {
    position: absolute;
    inset: 40% 0 auto;
    text-align: center;
  }
  .legende {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-4);
    align-items: center;
  }
  .legende span {
    display: inline-flex;
    gap: var(--abstand-1);
    align-items: center;
  }
  .legende path {
    fill: none;
    stroke: var(--text-leise);
    stroke-width: 2.5;
  }
  .legende .l-adoptiv {
    stroke-dasharray: 12 4 2 4;
  }
  .legende .l-unehelich {
    stroke-dasharray: 1 6;
    stroke-linecap: round;
  }
  .legende .l-ehe {
    stroke: var(--baum-ehe);
    stroke-width: 6;
  }
  .legende .l-ehe-innen {
    stroke: var(--flaeche-0);
    stroke-width: 2;
  }
  .legende .l-geheim {
    stroke: var(--warnung);
    stroke-dasharray: 8 5;
  }
  .hintergrund {
    position: fixed;
    inset: var(--testband) 0 0 0;
    z-index: 50;
    display: grid;
    place-items: center;
    padding: var(--abstand-4);
    background: color-mix(in srgb, var(--flaeche-0) 60%, transparent);
  }
  .dialog {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    width: min(42rem, 100%);
    max-height: 100%;
    overflow: auto;
    padding: var(--abstand-5);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  .inhalt {
    display: contents;
  }
  .dialogkopf {
    display: flex;
    gap: var(--abstand-2);
    align-items: center;
    justify-content: space-between;
  }
  .spalte {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  .zeile {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .zeile span {
    font-size: var(--text-klein);
    color: var(--text-leise);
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
  fieldset {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: 0;
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  legend {
    padding: 0 var(--abstand-1);
    font-weight: 600;
  }
  .haken {
    display: inline-flex;
    gap: var(--abstand-2);
    align-items: center;
    cursor: pointer;
  }
  .linienliste {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .linienliste li {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: center;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
