<script lang="ts" module>
  /** Der zuletzt gezeigte Ausschnitt je Baum: „Zurück“ landet wieder dort. */
  const ausschnitte = new Map<string, { links: number; pxJeJahr: number }>();
</script>

<script lang="ts">
  // Ein Historikbaum (Schritt 6): Länder, Dynastien und Organisationen als
  // Balken auf einem waagerechten Zeitstrahl. Mausrad zoomt vom Jahrtausend
  // bis zum Jahr, Ziehen auf freier Fläche verschiebt. Die Spielleitung zieht
  // Balken und ihre Enden; sie rasten an Jahren, Ereignissen und anderen
  // Balken ein. Danach fragt die App, ob der Artikel die Zeit mitbekommt.
  import Artikelwahl from "../ansichten/Artikelwahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Freigabewahl from "../design/Freigabewahl.svelte";
  import { alsFreigabe, ausFreigabe } from "../lib/freigaben.svelte";
  import chronikbild from "../design/wiki/historik/chronik.jpg";
  import ereignisbild from "../design/wiki/historik/ereignis.png";
  import kriegbild from "../design/wiki/historik/krieg.png";
  import pergamentDunkel from "../design/wiki/historik/pergament-dunkel.jpg";
  import pergamentHell from "../design/wiki/historik/pergament-hell.jpg";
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
  import { MONATSFARBEN } from "../lib/kalenderansicht";
  import {
    GROESST,
    KLEINST,
    RASTER_PX,
    ZEILE_H,
    balkenfarbe,
    jahresschritt,
    neueZeilenId,
    nimmHistorikSchrittZurueck,
    rasteTagEin,
    rueckeZeile,
    verschiebe,
    type Rastziel,
  } from "../lib/historik";
  import { artikelseite, artikeltitel } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich, kennung }: { bereich: string; kennung: string } = $props();
  const z = holeZustand();
  const spielleitung = $derived(z.darfVerwalten);

  let baum = $state<Historikansicht | null>(null);
  let fehler = $state<string | null>(null);
  let kalender = $state<Bezug[]>([]);

  async function lade() {
    try {
      baum = await ladeHistorikbaum(bereich, kennung);
      artikeltitel[`artikel:${bereich}:${kennung}`] = baum.titel;
      fehler = null;
    } catch (f) {
      fehler = fehlertext(f);
    }
  }

  $effect(() => {
    void lade().then(() =>
      requestAnimationFrame(() => {
        const alt = ausschnitte.get(`${bereich}:${kennung}`);
        if (alt) ({ links, pxJeJahr } = alt);
        else einpassen();
      }),
    );
    ladeWikiuebersicht(bereich)
      .then((u) => (kalender = u.kalender.filter((k) => spielleitung || !k.nur_spielleitung)))
      .catch(() => {});
  });

  // ---------- Hell oder dunkel ----------

  let dunkel = $state(false);
  $effect(() => {
    const wurzel = document.documentElement;
    const medien = typeof matchMedia === "function" ? matchMedia("(prefers-color-scheme: dark)") : null;
    const pruefe = () => {
      const d = wurzel.dataset.design;
      dunkel = d === "dunkel" || (d !== "hell" && !!medien?.matches);
    };
    pruefe();
    medien?.addEventListener?.("change", pruefe);
    const beobachter = typeof MutationObserver === "function" ? new MutationObserver(pruefe) : null;
    beobachter?.observe(wurzel, { attributes: true, attributeFilter: ["data-design"] });
    return () => {
      medien?.removeEventListener?.("change", pruefe);
      beobachter?.disconnect();
    };
  });

  // ---------- Zeitachse: verschieben und zoomen ----------

  /** Breite der Namensspalte links. */
  const SPALTE = 230;
  let flaeche = $state<HTMLDivElement | null>(null);
  let breite = $state(900);
  /** Der Tag am linken Rand der Zeitachse. */
  let links = $state(0);
  let pxJeJahr = $state(4);
  const jahreslaenge = $derived(Math.max(1, baum?.jahreslaenge ?? 365));
  const pxJeTag = $derived(pxJeJahr / jahreslaenge);
  const xVon = (tag: number) => (tag - links) * pxJeTag;
  const tagBei = (x: number) => links + x / pxJeTag;

  // Die Breite der Fläche, neu gemessen, wenn sich das Fenster ändert.
  $effect(() => {
    const f = flaeche;
    if (!f) return;
    const miss = () => (breite = f.clientWidth || 900);
    miss();
    window.addEventListener("resize", miss);
    return () => window.removeEventListener("resize", miss);
  });

  $effect(() => {
    if (baum) ausschnitte.set(`${bereich}:${kennung}`, { links, pxJeJahr });
  });

  function einpassen() {
    if (!baum) return;
    const w = Math.max(200, (flaeche?.clientWidth ?? 900) - SPALTE);
    const tage = Math.max(jahreslaenge, baum.bis - baum.von);
    pxJeJahr = Math.min(GROESST, Math.max(KLEINST, (w / tage) * jahreslaenge));
    links = baum.von;
  }

  function zoome(faktor: number, umX?: number) {
    const x = umX ?? (breite - SPALTE) / 2;
    const tag = tagBei(x);
    pxJeJahr = Math.min(GROESST, Math.max(KLEINST, pxJeJahr * faktor));
    links = tag - x / (pxJeJahr / jahreslaenge);
  }

  function rad(e: WheelEvent) {
    e.preventDefault();
    const r = flaeche?.getBoundingClientRect();
    const x = r ? e.clientX - r.left - SPALTE : undefined;
    if (e.shiftKey || Math.abs(e.deltaX) > Math.abs(e.deltaY)) {
      links += (e.shiftKey ? e.deltaY : e.deltaX) / pxJeTag;
      return;
    }
    zoome(e.deltaY < 0 ? 1.2 : 1 / 1.2, x);
  }

  function taste(e: KeyboardEvent) {
    if (e.target instanceof HTMLInputElement || e.target instanceof HTMLSelectElement) return;
    const schritt = 80 / pxJeTag;
    if (e.key === "ArrowLeft") links -= schritt;
    else if (e.key === "ArrowRight") links += schritt;
    else if (e.key === "+" || e.key === "=") zoome(1.25);
    else if (e.key === "-") zoome(0.8);
    else if (e.key === "0") einpassen();
    else return;
    e.preventDefault();
  }

  // ---------- Scrollleiste (Schritt 9) ----------
  // Sie zeigt, wo die Ansicht im ganzen Zeitraum des Baums steht. Der Schieber
  // lässt sich ziehen, ein Klick in die Leiste springt an diese Stelle.

  const sichtbar = $derived(Math.max(1, (breite - SPALTE) / pxJeTag));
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
    const bis = tagBei(breite - SPALTE + 40);
    const passend = baum.jahre.filter((j) => j.tag >= von && j.tag <= bis);
    const mitSchritt = passend.filter((j) => j.jahr % schrittJahre === 0);
    // Zu lange Spannen: Der Kern schickt dann nur jedes zehnte oder hundertste Jahr.
    return (mitSchritt.length ? mitSchritt : passend).slice(0, 400);
  });

  // ---------- Schalter ----------

  let blassAus = $state(false);
  const zeilen = $derived((baum?.zeilen ?? []).filter((z) => !blassAus || !z.nur_spielleitung));

  // ---------- Speichern mit Rückgängig ----------

  async function jetzigerBaum(): Promise<Historikbaum> {
    await lade();
    return $state.snapshot(baum!.roh) as Historikbaum;
  }

  async function aendere(name: string, aendern: (b: Historikbaum) => Historikbaum) {
    if (!baum) return;
    const vorher = $state.snapshot(baum.roh) as Historikbaum;
    const nachher = aendern(structuredClone(vorher));
    try {
      await speichereHistorikbaum(bereich, kennung, nachher);
      await lade();
      z.verlauf.merke({
        name,
        zurueck: async () => speichereHistorikbaum(bereich, kennung, nimmHistorikSchrittZurueck(await jetzigerBaum(), nachher, vorher)).then(lade),
        wieder: async () => speichereHistorikbaum(bereich, kennung, nimmHistorikSchrittZurueck(await jetzigerBaum(), vorher, nachher)).then(lade),
      });
    } catch (f) {
      z.melde(`Der Historikbaum ließ sich nicht ändern: ${fehlertext(f)}`);
      await lade();
    }
  }

  const aendereZeile = (id: string, aendern: (z: Historikzeile) => Historikzeile) => (b: Historikbaum) => ({
    ...b,
    zeilen: (b.zeilen ?? []).map((z) => (z.id === id ? aendern(z) : z)),
  });

  // ---------- Balken ziehen ----------

  type Ziehen = {
    id: string;
    teil: "ganz" | "anfang" | "ende";
    startX: number;
    von: number | null;
    bis: number | null;
    bewegt: boolean;
  };
  let ziehen = $state<Ziehen | null>(null);
  /** Vorschau während des Ziehens. */
  let vorschau = $state<{ id: string; von: number | null; bis: number | null } | null>(null);
  let hilfe = $state<number | null>(null);
  let schwenk: { x: number; links: number } | null = null;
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
    if (!spielleitung || e.button !== 0 || z.von === null) return;
    e.stopPropagation();
    fange(e);
    ziehen = { id: z.id, teil, startX: e.clientX, von: z.von, bis: z.bis, bewegt: false };
  }

  function bewege(e: PointerEvent) {
    if (schwenk) {
      links = schwenk.links - (e.clientX - schwenk.x) / pxJeTag;
      return;
    }
    if (!ziehen || !baum) return;
    const dx = e.clientX - ziehen.startX;
    if (!ziehen.bewegt && Math.abs(dx) < 3) return;
    ziehen.bewegt = true;
    const delta = Math.round(dx / pxJeTag);
    let neu = verschiebe({ von: ziehen.von, bis: ziehen.bis }, ziehen.teil, delta);
    hilfe = null;
    if (!e.altKey && !baum.roh.einrasten_aus) {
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
    vorschau = { id: ziehen.id, ...neu };
  }

  async function loslassen() {
    if (schwenk) {
      schwenk = null;
      schwenkt = false;
      return;
    }
    const z = ziehen;
    const v = vorschau;
    ziehen = null;
    vorschau = null;
    hilfe = null;
    if (!z?.bewegt || !v || !baum) return;
    if (v.von === z.von && v.bis === z.bis) return;
    const zeile = baum.zeilen.find((x) => x.id === z.id);
    await aendere("Balken verschoben", aendereZeile(z.id, (x) => ({ ...x, von: v.von, bis: v.bis })));
    // Hat die Zeile einen Artikel, dessen Zeit nun abweicht: nachfragen.
    if (zeile?.artikel && !zeile.fehlt && (v.von !== zeile.artikel_von || v.bis !== zeile.artikel_bis)) {
      artikelFrage = { kennung: zeile.artikel.kennung, titel: zeile.artikel.titel, von: v.von, bis: v.bis };
    }
  }

  function flaecheRunter(e: PointerEvent) {
    if (e.button !== 0) return;
    schwenk = { x: e.clientX, links };
    schwenkt = true;
    fange(e);
  }

  // ---------- Artikel mitändern ----------

  let artikelFrage = $state<{ kennung: string; titel: string; von: number | null; bis: number | null } | null>(null);

  async function artikelMitaendern() {
    const f = artikelFrage;
    artikelFrage = null;
    if (!f) return;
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

  // ---------- Zeilen ----------

  let hinzufuegen = $state(false);
  let neuerName = $state("");
  let gewaehlt = $state<string | null>(null);
  const zeile = $derived(gewaehlt ? (baum?.zeilen.find((x) => x.id === gewaehlt) ?? null) : null);
  const rohzeile = $derived(gewaehlt ? (baum?.roh.zeilen?.find((x) => x.id === gewaehlt) ?? null) : null);
  let zeitVon = $state("");
  let zeitBis = $state("");
  let zeitFehler = $state<string | null>(null);

  $effect(() => {
    void gewaehlt;
    zeitFehler = null;
    const t = zeile?.zeit_text ?? "";
    // Vorbelegt mit dem, was der Balken jetzt zeigt.
    const m = /^(.*) bis (.*)$/.exec(t);
    zeitVon = m ? m[1] : t.startsWith("seit ") ? t.slice(5) : "";
    zeitBis = m ? m[2] : t.startsWith("bis ") ? t.slice(4) : "";
  });

  async function nimmArtikelAuf(a: Kurz) {
    hinzufuegen = false;
    try {
      const neu = await neueHistorikzeile(bereich, a.kennung);
      await aendere(`„${a.titel}“ aufgenommen`, (b) => ({ ...b, zeilen: [...(b.zeilen ?? []), neu] }));
      if (neu.von == null && neu.bis == null) z.melde(`„${a.titel}“ hat noch keine Zeit. Über das Zahnrad an der Zeile lässt sie sich eintragen.`);
    } catch (f) {
      z.melde(fehlertext(f));
    }
  }

  async function neueZeileMitNamen() {
    const name = neuerName.trim();
    if (!name) return;
    hinzufuegen = false;
    neuerName = "";
    await aendere(`„${name}“ aufgenommen`, (b) => ({ ...b, zeilen: [...(b.zeilen ?? []), { id: neueZeilenId(), name }] }));
  }

  async function setzeZeit(id: string) {
    if (!baum) return;
    try {
      const von = zeitVon.trim() ? await historikTage(bereich, baum.roh.kalender ?? baum.kalender?.kennung ?? null, zeitVon) : null;
      const bis = zeitBis.trim() ? await historikTage(bereich, baum.roh.kalender ?? baum.kalender?.kennung ?? null, zeitBis) : null;
      zeitFehler = null;
      await aendere("Zeit eines Balkens geändert", aendereZeile(id, (x) => ({ ...x, von: von?.[0] ?? null, bis: bis?.[1] ?? null })));
    } catch (f) {
      zeitFehler = fehlertext(f);
    }
  }

  function zeitVomArtikel(z: Historikbalken) {
    void aendere("Zeit vom Artikel übernommen", aendereZeile(z.id, (x) => ({ ...x, von: z.artikel_von, bis: z.artikel_bis })));
  }

  function entferneZeile(id: string) {
    gewaehlt = null;
    void aendere("Zeile entfernt", (b) => ({
      ...b,
      zeilen: (b.zeilen ?? []).filter((x) => x.id !== id).map((x) => (x.unter === id ? { ...x, unter: null } : x)),
    }));
  }

  function nimmEintragAuf(id: string, a: Kurz) {
    void aendere(`„${a.titel}“ zugeordnet`, aendereZeile(id, (x) => ({ ...x, eintraege: [...(x.eintraege ?? []).filter((k) => k !== a.kennung), a.kennung] })));
  }

  function loeseEintrag(id: string, k: string) {
    void aendere("Zuordnung gelöst", aendereZeile(id, (x) => ({ ...x, eintraege: (x.eintraege ?? []).filter((e) => e !== k) })));
  }

  /** Mögliche Oberzeilen: alle außer der Zeile selbst und denen, die schon unter ihr hängen. */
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
  const anfangsbuchstabe = (t: string) => t.trim().charAt(0).toUpperCase() || "?";
</script>

<svelte:window onpointermove={bewege} onpointerup={loslassen} onpointercancel={loslassen} />

<div class="historik">
  <header class="kopf">
    <div>
      <p class="leise klein">Historikbaum</p>
      <h1 class="titelschrift">{baum?.titel ?? "…"}</h1>
    </div>
    <div class="werkzeuge">
      {#if kalender.length > 1 && spielleitung}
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
      {#if spielleitung}
        <Knopf
          art="still"
          aria-pressed={!baum?.roh.lebensdaten_aus}
          onclick={() => void aendere(baum?.roh.lebensdaten_aus ? "Geburten und Tode eingeblendet" : "Geburten und Tode ausgeblendet", (b) => ({ ...b, lebensdaten_aus: !b.lebensdaten_aus }))}
        >
          {baum?.roh.lebensdaten_aus ? "Geburten und Tode zeigen" : "Geburten und Tode ausblenden"}
        </Knopf>
        <Knopf
          art="still"
          aria-pressed={!baum?.roh.einrasten_aus}
          title="Beim Ziehen an Jahren, Ereignissen und anderen Balken einrasten. Alt gedrückt halten schaltet es kurz aus."
          onclick={() => void aendere(baum?.roh.einrasten_aus ? "Einrasten eingeschaltet" : "Einrasten ausgeschaltet", (b) => ({ ...b, einrasten_aus: !b.einrasten_aus }))}
        >
          {baum?.roh.einrasten_aus ? "Einrasten einschalten" : "Einrasten ausschalten"}
        </Knopf>
        <label class="haken leise klein"><input type="checkbox" bind:checked={blassAus} /> Geheimes ausblenden</label>
        <Knopf art="neben" onclick={() => (hinzufuegen = true)}>Zeile hinzufügen</Knopf>
      {/if}
      <div class="zoom">
        <Knopf art="still" aria-label="Verkleinern" onclick={() => zoome(0.8)}>−</Knopf>
        <Knopf art="still" aria-label="Vergrößern" onclick={() => zoome(1.25)}>+</Knopf>
        <Knopf art="still" onclick={einpassen}>Alles zeigen</Knopf>
      </div>
    </div>
  </header>

  {#if fehler}
    <Hinweis art="fehler">{fehler}</Hinweis>
  {:else if baum && baum.zeilen.length === 0}
    <div class="leer">
      <img src={chronikbild} alt="" />
      <p>Dieser Historikbaum ist noch leer.</p>
      {#if spielleitung}
        <p class="leise klein">Mit „Zeile hinzufügen“ nimmst du ein Land, eine Dynastie oder eine Organisation auf. Ein Balken übernimmt die Zeit aus seinem Artikel.</p>
        <Knopf art="haupt" onclick={() => (hinzufuegen = true)}>Erste Zeile hinzufügen</Knopf>
      {/if}
    </div>
  {:else if baum}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
    <div
      class="flaeche"
      id="historik-{kennung}"
      class:schwenkt
      bind:this={flaeche}
      style:background-image="url({dunkel ? pergamentDunkel : pergamentHell})"
      style:--spalte="{SPALTE}px"
      style:--zeile="{ZEILE_H}px"
      tabindex="0"
      role="region"
      aria-label="Zeitstrahl. Mausrad zoomt, Ziehen verschiebt, Pfeiltasten blättern."
      onwheel={rad}
      onkeydown={taste}
    >
      <div class="achse" onpointerdown={flaecheRunter} role="presentation">
        {#each striche as j (j.tag)}
          <span class="strich" style:left="{SPALTE + xVon(j.tag)}px">{j.text}</span>
        {/each}
      </div>
      <div class="zeilen" onpointerdown={flaecheRunter} role="presentation">
        {#each striche as j (j.tag)}
          <span class="gitter" style:left="{SPALTE + xVon(j.tag)}px"></span>
        {/each}
        {#if baum.gegenwart != null}
          <span class="gegenwart" style:left="{SPALTE + xVon(baum.gegenwart)}px" title="Gegenwart"></span>
        {/if}
        {#if hilfe != null}
          <span class="hilfslinie" style:left="{SPALTE + xVon(hilfe)}px"></span>
        {/if}
        {#each zeilen as z, i (z.id)}
          {@const v = vorschau?.id === z.id ? vorschau : { von: z.von, bis: z.bis }}
          {@const ende = balkenEnde(z, v)}
          {@const farbe = balkenfarbe(z.farbe, i)}
          <div class="zeile" class:geheim={z.nur_spielleitung} class:fehlt={z.fehlt}>
            <div class="name" style:padding-left="{8 + z.ebene * 16}px">
              {#if z.artikel}
                <button type="button" class="titel" data-seite={artikelseite(bereich, z.artikel.kennung)} onclick={(e) => oeffne(z.artikel!.kennung, e)} onauxclick={(e) => e.button === 1 && oeffne(z.artikel!.kennung, e)}>{z.titel}</button>
              {:else}
                <span class="titel">{z.titel}</span>
              {/if}
              {#if spielleitung}
                <button type="button" class="zahnrad" aria-label="Einstellungen für {z.titel}" onpointerdown={(e) => e.stopPropagation()} onclick={() => (gewaehlt = z.id)}>⚙</button>
              {/if}
            </div>
            {#if v.von !== null && ende !== null}
              {@const x1 = xVon(v.von)}
              {@const x2 = xVon(ende)}
              <div
                class="balken"
                class:offen={v.bis === null}
                class:ziehbar={spielleitung}
                style:left="{SPALTE + x1}px"
                style:width="{Math.max(4, x2 - x1)}px"
                style:--farbe={farbe}
                title="{z.titel}: {z.zeit_text}"
                role="presentation"
                onpointerdown={(e) => balkenRunter(e, z, "ganz")}
              >
                {#if spielleitung}
                  <span class="griff links" role="presentation" onpointerdown={(e) => balkenRunter(e, z, "anfang")}></span>
                  {#if v.bis !== null}<span class="griff rechts" role="presentation" onpointerdown={(e) => balkenRunter(e, z, "ende")}></span>{/if}
                {/if}
              </div>
              <span class="siegel" style:left="{SPALTE + x1}px" style:--farbe={farbe}><span class="toenung" style:mask-image="url({siegelbild})"></span><img src={siegelbild} alt="" draggable="false" /></span>
              {#if v.bis !== null}
                <span class="siegel" style:left="{SPALTE + x2}px" style:--farbe={farbe}><span class="toenung" style:mask-image="url({siegelbild})"></span><img src={siegelbild} alt="" draggable="false" /></span>
              {/if}
            {:else}
              <span class="ohnezeit leise klein" style:left="{SPALTE + 12}px">noch ohne Zeit</span>
            {/if}
            {#each z.marken as m (`${m.kennung}:${m.art}`)}
              {#if m.bis != null}
                <span class="dauer" style:left="{SPALTE + xVon(m.tag)}px" style:width="{Math.max(2, xVon(m.bis) - xVon(m.tag))}px"></span>
              {/if}
              <button
                type="button"
                class="marke {m.art}"
                style:left="{SPALTE + xVon(m.tag)}px"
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
                      src={dateiUrl(m.bild, 96)}
                      alt=""
                      draggable="false"
                      style:object-position={m.bildmitte ? `${m.bildmitte.x}% ${m.bildmitte.y}%` : "50% 30%"}
                    />
                  {:else}
                    <span class="initiale">{anfangsbuchstabe(m.titel)}</span>
                  {/if}
                {:else}
                  <img src={markenbild(m)} alt="" draggable="false" />
                {/if}
              </button>
            {/each}
          </div>
        {/each}
      </div>
    </div>
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <div
      class="leiste"
      bind:this={leiste}
      style:margin-left="{SPALTE}px"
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
    <p class="leise klein">
      Mausrad zoomt, Umschalt und Mausrad oder Ziehen auf freier Fläche verschiebt.{spielleitung ? " Balken und ihre Enden lassen sich ziehen; Alt gedrückt halten verhindert das Einrasten." : ""}
    </p>
  {/if}
</div>

{#snippet dialog(titel: string, schliessen: () => void, inhalt: import("svelte").Snippet)}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="hintergrund" onkeydown={(e) => e.key === "Escape" && schliessen()}>
    <div class="dialog" role="dialog" aria-modal="true" aria-label={titel}>
      <div class="dialogkopf">
        <h2>{titel}</h2>
        <Knopf art="still" aria-label="Schließen" onclick={schliessen}>×</Knopf>
      </div>
      {@render inhalt()}
    </div>
  </div>
{/snippet}

{#if hinzufuegen}
  {#snippet hinzu()}
    <Artikelwahl
      {bereich}
      beschriftung="Land, Dynastie oder Organisation suchen"
      ohne={(baum?.zeilen ?? []).flatMap((x) => (x.artikel ? [x.artikel.kennung] : []))}
      ohneText="steht schon im Baum"
      onwahl={nimmArtikelAuf}
    />
    <form class="spalte" onsubmit={(e) => (e.preventDefault(), neueZeileMitNamen())}>
      <label class="zeile"><span>Oder eine Zeile nur mit Namen</span><input bind:value={neuerName} aria-label="Name der neuen Zeile" /></label>
      <div class="reihe">
        <Knopf art="neben" type="submit" disabled={!neuerName.trim()}>Zeile anlegen</Knopf>
      </div>
    </form>
  {/snippet}
  {@render dialog("Zeile hinzufügen", () => (hinzufuegen = false), hinzu)}
{/if}

{#if zeile && rohzeile}
  {#snippet einstellungen()}
    {@const z = zeile!}
    {@const r = rohzeile!}
    <div class="spalte">
      {#if z.artikel}
        <div class="reihe">
          <Knopf art="neben" data-seite={artikelseite(bereich, z.artikel!.kennung)} onclick={(e: MouseEvent) => ((gewaehlt = null), oeffne(z.artikel!.kennung, e))}>Artikel öffnen</Knopf>
          {#if z.artikel_von !== null && (z.artikel_von !== z.von || z.artikel_bis !== z.bis)}
            <Knopf art="still" onclick={() => zeitVomArtikel(z)}>Zeit vom Artikel übernehmen</Knopf>
          {/if}
        </div>
      {:else}
        <label class="zeile"><span>Name</span><input value={r.name ?? ""} aria-label="Name der Zeile" onchange={(e) => { const n = e.currentTarget.value; void aendere("Zeile umbenannt", aendereZeile(z.id, (x) => ({ ...x, name: n }))); }} /></label>
      {/if}
      <fieldset>
        <legend>Zeit</legend>
        <div class="reihe">
          <label class="zeile"><span>Von</span><input bind:value={zeitVon} aria-label="Beginn" placeholder="etwa 788" /></label>
          <label class="zeile"><span>Bis (leer: läuft noch)</span><input bind:value={zeitBis} aria-label="Ende" placeholder="etwa 3. Demes 1211" /></label>
          <Knopf art="neben" onclick={() => setzeZeit(z.id)}>Übernehmen</Knopf>
        </div>
        {#if zeitFehler}<Hinweis art="fehler">{zeitFehler}</Hinweis>{/if}
        <p class="leise klein">Das ändert nur den Balken. Den Artikel ändert die App nur, wenn du beim Ziehen „Ja“ sagst.</p>
      </fieldset>
      <div class="reihe">
        <label class="zeile">
          <span>Hängt unter</span>
          <select value={r.unter ?? ""} aria-label="Hängt unter" onchange={(e) => { const u = e.currentTarget.value || null; void aendere("Zeile eingeordnet", aendereZeile(z.id, (x) => ({ ...x, unter: u }))); }}>
            <option value="">Keiner anderen Zeile</option>
            {#each moeglicheOberzeilen(z.id) as o (o.id)}<option value={o.id}>{o.titel}</option>{/each}
          </select>
        </label>
        <label class="zeile">
          <span>Farbe</span>
          <select value={r.farbe ?? ""} aria-label="Farbe des Balkens" onchange={(e) => { const f = e.currentTarget.value || null; void aendere("Farbe geändert", aendereZeile(z.id, (x) => ({ ...x, farbe: f }))); }}>
            <option value="">Von selbst</option>
            {#each MONATSFARBEN as f (f.wert)}<option value={f.wert}>{f.name}</option>{/each}
          </select>
        </label>
        <div class="zeile">
          <span>Verschieben</span>
          <div class="reihe">
            <Knopf art="still" aria-label="Nach oben" onclick={() => void aendere("Zeile verschoben", (b) => ({ ...b, zeilen: rueckeZeile(b.zeilen ?? [], z.id, -1) }))}>↑</Knopf>
            <Knopf art="still" aria-label="Nach unten" onclick={() => void aendere("Zeile verschoben", (b) => ({ ...b, zeilen: rueckeZeile(b.zeilen ?? [], z.id, 1) }))}>↓</Knopf>
          </div>
        </div>
      </div>
      <label class="haken">
        <input
          type="checkbox"
          checked={!!r.sicht && r.sicht !== "alle"}
          onchange={(e) => { const geheim = e.currentTarget.checked; void aendere(geheim ? "Zeile geheim" : "Zeile für alle", aendereZeile(z.id, (x) => ({ ...x, sicht: geheim ? "spielleiter" : null }))); }}
        />
        Nur für die Spielleitung
      </label>
      <Freigabewahl
        geheim={!!r.sicht && r.sicht !== "alle"}
        freigabe={alsFreigabe(r.sicht)}
        beschriftung="Die Zeile trotzdem sehen"
        onaendern={(fg) => void aendere("Freigabe der Zeile geändert", aendereZeile(z.id, (x) => ({ ...x, sicht: ausFreigabe(fg) })))}
      />
      <fieldset>
        <legend>Ereignisse auf diesem Balken</legend>
        {#if (r.eintraege ?? []).length === 0}<p class="leise klein">Noch keine. Kriege, Ereignisse und Personen ordnest du hier von Hand zu.</p>{/if}
        <ul class="liste">
          {#each r.eintraege ?? [] as k (k)}
            {@const m = z.marken.find((x) => x.kennung === k)}
            <li>
              <span>{m?.titel ?? artikeltitel[`artikel:${bereich}:${k}`] ?? k}{m ? ` · ${m.text}` : " · ohne Zeit oder ausgeblendet"}</span>
              <Knopf art="still" onclick={() => loeseEintrag(z.id, k)}>Lösen</Knopf>
            </li>
          {/each}
        </ul>
        <Artikelwahl {bereich} beschriftung="Ereignis, Krieg oder Person zuordnen" ohne={r.eintraege ?? []} ohneText="schon zugeordnet" onwahl={(a) => nimmEintragAuf(z.id, a)} />
      </fieldset>
      <div class="reihe">
        <Knopf art="still" onclick={() => entferneZeile(z.id)}>Aus dem Historikbaum nehmen</Knopf>
      </div>
    </div>
  {/snippet}
  {@render dialog(zeile.titel, () => (gewaehlt = null), einstellungen)}
{/if}

{#if artikelFrage}
  {#snippet frage()}
    {@const f = artikelFrage!}
    <div class="spalte">
      <p>Soll der Artikel „{f.titel}“ die neue Zeit des Balkens auch bekommen?</p>
      <p class="leise klein">Er behält dabei seine Genauigkeit: Stand dort nur ein Jahr, steht danach wieder nur ein Jahr. Strg+Z nimmt es zurück.</p>
      <div class="reihe ende">
        <Knopf art="still" onclick={() => (artikelFrage = null)}>Nein, nur der Balken</Knopf>
        <Knopf art="haupt" onclick={artikelMitaendern}>Ja, Artikel ändern</Knopf>
      </div>
    </div>
  {/snippet}
  {@render dialog("Artikel mitändern?", () => (artikelFrage = null), frage)}
{/if}

<style>
  .historik {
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
    font-size: var(--text-gross);
  }
  h2 {
    margin: 0;
    font-family: var(--schrift-titel);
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
  .feld {
    display: inline-flex;
    gap: var(--abstand-1);
    align-items: center;
  }
  .leer {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    align-items: center;
    padding: var(--abstand-5);
    text-align: center;
  }
  .leer img {
    width: min(40rem, 100%);
    border-radius: var(--ecke-2);
    box-shadow: var(--schatten-2);
  }
  .flaeche {
    position: relative;
    flex: 1;
    overflow: hidden auto;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background-repeat: repeat;
    background-size: 512px;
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
    height: 2rem;
    border-bottom: var(--rahmen) solid var(--rand);
    background: color-mix(in srgb, var(--flaeche-1) 80%, transparent);
    cursor: grab;
  }
  .strich {
    position: absolute;
    top: 0.35rem;
    padding-left: 4px;
    border-left: var(--rahmen) solid var(--akzent);
    font-size: var(--text-klein);
    white-space: nowrap;
  }
  .zeilen {
    position: relative;
    min-height: 100%;
    cursor: grab;
  }
  .gitter {
    position: absolute;
    top: 0;
    bottom: 0;
    border-left: var(--rahmen) solid color-mix(in srgb, var(--rand) 50%, transparent);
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
  .zeile {
    position: relative;
    height: var(--zeile);
    border-bottom: var(--rahmen) solid color-mix(in srgb, var(--rand) 40%, transparent);
  }
  .zeile.geheim .balken {
    background-image: repeating-linear-gradient(135deg, transparent 0 8px, color-mix(in srgb, var(--warnung) 30%, transparent) 8px 10px);
  }
  .name {
    position: sticky;
    left: 0;
    z-index: 3;
    display: flex;
    gap: var(--abstand-1);
    align-items: center;
    width: var(--spalte);
    height: 100%;
    padding-right: var(--abstand-2);
    border-right: var(--rahmen) solid var(--rand);
    background: color-mix(in srgb, var(--flaeche-1) 88%, transparent);
  }
  .titel {
    overflow: hidden;
    flex: 1;
    padding: 0;
    border: none;
    background: none;
    color: inherit;
    font-family: var(--schrift-titel);
    font-weight: 600;
    text-align: left;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  button.titel {
    cursor: pointer;
  }
  button.titel:hover {
    text-decoration: underline;
  }
  .zeile.fehlt .titel {
    color: var(--text-leise);
    font-style: italic;
  }
  .zahnrad {
    padding: 0 var(--abstand-1);
    border: none;
    background: none;
    color: var(--text-leise);
    cursor: pointer;
  }
  .balken {
    position: absolute;
    top: calc(var(--zeile) / 2 - 9px);
    height: 18px;
    border: 1.5px solid var(--akzent);
    border-radius: 3px;
    background-color: var(--farbe);
    box-shadow: var(--schatten-1);
  }
  .balken.ziehbar {
    cursor: ew-resize;
  }
  .balken.offen {
    border-right: none;
    border-radius: 3px 0 0 3px;
    mask-image: linear-gradient(90deg, black calc(100% - 40px), transparent);
  }
  .griff {
    position: absolute;
    top: -4px;
    bottom: -4px;
    width: 8px;
    cursor: col-resize;
  }
  .griff.links {
    left: -4px;
  }
  .griff.rechts {
    right: -4px;
  }
  .siegel {
    position: absolute;
    top: calc(var(--zeile) / 2 - 13px);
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
  .ohnezeit {
    position: absolute;
    top: calc(var(--zeile) / 2 - 0.6em);
  }
  .dauer {
    position: absolute;
    top: calc(var(--zeile) / 2 + 11px);
    height: 3px;
    border-radius: 2px;
    background: var(--warnung);
    opacity: 0.7;
    pointer-events: none;
  }
  .marke {
    position: absolute;
    top: calc(var(--zeile) / 2 - 14px);
    z-index: 2;
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    margin-left: -14px;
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
  .hintergrund {
    position: fixed;
    inset: 0;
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
    width: min(44rem, 100%);
    max-height: 100%;
    overflow: auto;
    padding: var(--abstand-5);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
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
  .dialog .zeile {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    height: auto;
    border: none;
  }
  .dialog .zeile > span {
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
  .liste {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .liste li {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: center;
    justify-content: space-between;
  }
</style>
