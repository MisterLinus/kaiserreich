<script lang="ts">
  // Das Tagebuch eines Charakters (0.6.28): ein Regal mit Bänden, darin Bücher
  // zum Blättern. Der Text fließt in Spalten, jede Spalte ist eine Seite. So
  // fehlt kein Wort und keines steht doppelt, egal wie lang ein Eintrag ist.
  import { onDestroy, tick, untrack } from "svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { kampagnen } from "../../lib/kampagnen.svelte";
  import { entscheideTagebuch, fehlertext, hoere, ladeTagebuch, liesTagebuchdatum, type Bucheintrag, type Tagebuchfassung, type Tagebuchstand, type Werkzeug } from "../../lib/kern";
  import { absaetze, baende, bandname, bandnummer, bandVon, datumstext, EINTRAG, imBand, JE_INHALT, liesWahl, merkeWahl, ordne, stuecke, suche, type Seite, type Treffer } from "../../lib/tagebuch";
  import { feldwert } from "../../lib/werkzeug";
  import Fenster from "../bogen/Fenster.svelte";
  import Einband from "./Einband.svelte";
  import Tagebuchband from "./Tagebuchband.svelte";
  import Tagebucheintrag from "./Tagebucheintrag.svelte";

  let { kampagne, werkzeug: w, beginnt = false }: { kampagne: string; werkzeug: Werkzeug; beginnt?: boolean } = $props();
  let stand = $state.raw<Tagebuchstand | null>(null);
  let fehler = $state<string | null>(null);
  let bogen = $state("");
  const wer = $derived(`${kampagne}.${w.id}.${stand?.leitung ? "spielleitung" : (stand?.bogen ?? "")}`);
  let wahl = $state(liesWahl(""));
  $effect(() => void (wahl = liesWahl(wer)));
  const setzeWahl = (neu: Partial<typeof wahl>) => merkeWahl(wer, (wahl = { ...wahl, ...neu }));

  let runde = 0;
  async function lade() {
    const ich = ++runde;
    try {
      const s = await ladeTagebuch(kampagne, w.id, bogen);
      if (ich === runde) [stand, fehler] = [s, null];
    } catch (f) {
      if (ich === runde) fehler = fehlertext(f);
    }
  }
  $effect(() => {
    void [kampagne, w.id, bogen];
    untrack(() => void lade());
  });
  // Was ein Mitschreiber ändert, kommt mit dem Abgleich und steht gleich da.
  let weg = false;
  let ab: (() => void) | undefined;
  void Promise.resolve(hoere("boegen", () => void lade())).then((x) => (weg ? x?.() : (ab = x)), () => {});
  onDestroy(() => {
    weg = true;
    ab?.();
  });

  $effect(() => {
    for (const b of w.bilder ?? []) kampagnen.hole(kampagne, b.bild);
  });
  const einbaende = $derived((w.bilder ?? []).filter((b) => b.art !== "papier").map((b, i) => ({ id: b.id, name: b.gruppe || `Einband ${i + 1}`, bild: kampagnen.datei(kampagne, b.bild) })));
  const papier = $derived(kampagnen.datei(kampagne, w.bilder?.find((b) => b.art === "papier")?.bild));
  const einbandVon = (b: Bucheintrag) => einbaende.find((x) => x.id === feldwert(b, "Einband"))?.bild ?? null;

  // ---------- Das aufgeschlagene Buch ----------
  let band = $state<string | null>(null);
  /** Die linke Seite, bei schmalem Platz die einzige. */
  let ort = $state(0);
  let wort = $state("");
  let platz = $state(0);
  let fensterhoehe = $state(800);
  const einzel = $derived(platz < 700);
  const schritt = $derived(einzel ? 1 : 2);
  const breite = $derived(Math.floor(einzel ? Math.min(Math.max(platz - 28, 260), 440) : Math.min((platz - 28) / 2, 480)));
  const hoehe = $derived(Math.floor(einzel ? Math.max(480, breite * 1.45) : Math.min(breite * 1.32, Math.max(470, fensterhoehe - 260))));
  const INNEN = 76;
  const ABSTAND = 40;
  const innen = $derived(breite - INNEN);
  const eintraege = $derived(stand && band ? imBand(stand, band) : []);

  // Wie viele Seiten ein Eintrag braucht, misst die App einmal und merkt es
  // sich, bis sich Text, Schrift oder Größe ändern.
  let probe = $state<HTMLElement>();
  let gemessen = $state.raw(new Map<string, number>());
  const schluessel = (e: Bucheintrag) => `${innen}|${hoehe}|${wahl.druckschrift}|${e.name}|${unterzeile(e)}|${feldwert(e, "Text")}`;
  const unterzeile = (e: Bucheintrag) => [datumstext(e), feldwert(e, "Von") ? "von der Spielleitung" : ""].filter(Boolean).join(", ");
  function probefluss(e: Bucheintrag, gesucht = "") {
    const f = document.createElement("div");
    f.className = "fluss";
    const zeile = (art: string, klasse: string, text: string) => {
      const x = document.createElement(art);
      x.className = klasse;
      for (const s of stuecke(text, gesucht)) {
        const t = s.an ? document.createElement("mark") : document.createTextNode("");
        t.textContent = s.text;
        x.append(t);
      }
      f.append(x);
    };
    zeile("h4", "", e.name ?? "");
    zeile("p", "tag", unterzeile(e));
    for (const a of absaetze(feldwert(e, "Text"))) zeile("p", "", a);
    return f;
  }
  let schriftDa = $state(false);
  void Promise.resolve(document.fonts?.load('21px "Tagebuch Hand"')).catch(() => {}).then(() => (schriftDa = true));
  $effect(() => {
    if (!probe || !schriftDa || innen <= 0) return;
    const offen = eintraege.filter((e) => !untrack(() => gemessen).has(schluessel(e)));
    if (!offen.length) return;
    const alle = offen.map((e) => probefluss(e));
    probe.replaceChildren(...alle);
    const neu = new Map(untrack(() => gemessen));
    offen.forEach((e, i) => neu.set(schluessel(e), Math.max(1, Math.round((alle[i].scrollWidth + ABSTAND) / (innen + ABSTAND)))));
    probe.replaceChildren();
    gemessen = neu;
  });
  const fertig = $derived(schriftDa && eintraege.every((e) => gemessen.has(schluessel(e))));
  const buch = $derived(ordne(eintraege.map((e) => e.id), (id) => gemessen.get(schluessel(eintraege.find((e) => e.id === id)!)) ?? 1, !einzel));
  const seiten = $derived(buch.seiten);
  const ab_ = (id: string) => buch.lage.find((l) => l.id === id)?.ab ?? 0;
  const nachId = $derived(new Map(eintraege.map((e) => [e.id, e])));

  /** Woran das Buch nach einem Umbau wieder aufgeschlagen wird. */
  let anker: { id: string; nr: number } | null = null;
  let ziel = $state.raw<{ id: string; wort: string } | "ende" | "anfang" | null>(null);
  $effect(() => {
    const l = buch.lage;
    void ziel;
    if (!band || !fertig || !probe) return;
    untrack(() => {
      let i = ort;
      if (ziel === "anfang") i = 0;
      else if (ziel === "ende") i = l.length ? l.at(-1)!.ab + l.at(-1)!.seiten - 1 : 0;
      else if (ziel) {
        const e = nachId.get(ziel.id);
        i = e ? ab_(ziel.id) + (ziel.wort ? trefferseite(e, ziel.wort) : 0) : 0;
      } else if (anker && nachId.has(anker.id)) i = ab_(anker.id) + Math.min(anker.nr, l.find((x) => x.id === anker!.id)!.seiten - 1);
      ziel = null;
      stelle(i);
    });
  });
  function trefferseite(e: Bucheintrag, gesucht: string): number {
    const f = probefluss(e, gesucht);
    probe!.replaceChildren(f);
    const m = f.querySelector("mark");
    const n = m ? Math.floor((m.getBoundingClientRect().left - f.getBoundingClientRect().left + 2) / (innen + ABSTAND)) : 0;
    probe!.replaceChildren();
    return Math.max(0, n);
  }
  function stelle(i: number) {
    i = Math.max(0, Math.min(seiten.length - 1, i));
    ort = einzel ? i : i - (i % 2);
    const s = seiten[i]?.id ? seiten[i] : (seiten[ort]?.id ? seiten[ort] : seiten[ort + 1]);
    anker = s?.id ? { id: s.id, nr: s.nr } : null;
  }

  /** Das Blatt, das sich gerade wendet. */
  let blatt = $state.raw<{ vor: boolean; alt: number; neu: number } | null>(null);
  let uhr: ReturnType<typeof setTimeout> | undefined;
  onDestroy(() => clearTimeout(uhr));
  const ruhig = () => document.documentElement.dataset.bewegung === "aus" || !!globalThis.matchMedia?.("(prefers-reduced-motion: reduce)").matches;
  function gehe(i: number) {
    if (blatt) return;
    const alt = ort;
    stelle(i);
    if (ort === alt || ruhig()) return;
    blatt = { vor: ort > alt, alt, neu: ort };
    uhr = setTimeout(() => (blatt = null), 720);
  }
  const vor = () => ort + schritt < seiten.length && gehe(ort + schritt);
  const zurueck = () => ort > 0 && gehe(ort - schritt);

  function oeffne(id: string, eintrag = "", gesucht = "") {
    clearTimeout(uhr);
    [band, wort, blatt, anker, ort] = [id, gesucht, null, null, 0];
    ziel = eintrag ? { id: eintrag, wort: gesucht } : wahl.oeffnen === "erste" ? "anfang" : "ende";
    void tick().then(() => buchfeld?.focus({ preventScroll: true }));
  }
  let buchfeld = $state<HTMLElement>();
  function taste(e: KeyboardEvent) {
    if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) return;
    if (e.key === "ArrowRight") vor();
    else if (e.key === "ArrowLeft") zurueck();
    else return;
    e.preventDefault();
  }
  let griff: number | null = null;
  function los(e: PointerEvent) {
    if (griff === null || !buchfeld) return;
    const d = e.clientX - griff;
    griff = null;
    if (Math.abs(d) > 50) return d < 0 ? vor() : zurueck();
    if ((e.target as Element).closest("button")) return;
    const r = buchfeld.getBoundingClientRect();
    const x = (e.clientX - r.left) / r.width;
    if (x > 0.85) vor();
    else if (x < 0.15) zurueck();
  }

  // ---------- Schreiben ----------
  let schreibt = $state.raw<{ eintrag: Bucheintrag; basis: Bucheintrag | null; entwurf: boolean } | null>(null);
  /** Ein angefangener Text geht vor: Es gibt je Tagebuch nur einen. */
  function schreibe(e: Bucheintrag | null) {
    if (!stand) return;
    if (stand.entwurf) {
      try {
        const d = JSON.parse(stand.entwurf);
        schreibt = { eintrag: d.eintrag, basis: d.basis ?? null, entwurf: true };
        return;
      } catch {
        // Ein unlesbarer Entwurf hält niemanden auf.
      }
    }
    const letzter = baende(stand).at(-1)!.id;
    schreibt = { eintrag: e ?? { id: "", buch: "", register: EINTRAG, name: "", felder: [{ id: "Band", wert: band ?? letzter }] }, basis: e, entwurf: false };
  }
  const darfAendern = (e: Bucheintrag) => !!stand && (!stand.leitung || !!feldwert(e, "Von"));
  async function geschrieben(id: string | null) {
    schreibt = null;
    await lade();
    const e = stand?.eintraege.find((x) => x.id === id);
    if (stand && e) oeffne(bandVon(stand, e), e.id);
  }
  async function spaeter() {
    schreibt = null;
    await lade();
  }
  let begonnen = false;
  $effect(() => {
    if (!beginnt || begonnen || !stand?.bogen) return;
    begonnen = true;
    untrack(() => schreibe(null));
  });
  let gestaltet = $state.raw<{ band: Bucheintrag | null; nummer: string } | null>(null);

  // ---------- Suche ----------
  let sucht = $state(false);
  let suchwort = $state("");
  let suchtag = $state("");
  let tage = $state.raw<[number, number] | null>(null);
  let tagfehler = $state<string | null>(null);
  let tagrunde = 0;
  $effect(() => {
    const t = suchtag.trim();
    const ich = ++tagrunde;
    [tage, tagfehler] = [null, null];
    if (!t) return;
    const spaeter = setTimeout(() => {
      liesTagebuchdatum(t, "").then((x) => ich === tagrunde && (tage = x), (f) => ich === tagrunde && (tagfehler = fehlertext(f)));
    }, 250);
    return () => clearTimeout(spaeter);
  });
  const treffer = $derived<Treffer[]>(stand && !(suchtag.trim() && !tage) ? suche(stand, suchwort, tage) : []);
  const gefragt = $derived(!!suchwort.trim() || !!tage);

  // ---------- Zwei Fassungen ----------
  let zwei = $state.raw<Tagebuchfassung | null>(null);
  let laeuft = $state(false);
  const zu = (a: Tagebuchfassung) => [...(stand?.eintraege ?? []), ...(stand?.baende ?? [])].find((e) => e.id === a.eintrag);
  const entscheidbar = $derived((stand?.andere ?? []).filter((a) => { const e = zu(a); return e && darfAendern(e); }));
  const WAS: Record<string, string> = { "": "Überschrift", Datum: "Tag", Bis: "Letzter Tag" };
  const was = (f: string) => WAS[f] ?? f;
  const zeige = (feld: string, wert: string) => {
    if (feld === "Band" && stand) return bandname(stand, wert);
    if (feld === "Einband") return einbaende.find((x) => x.id === wert)?.name ?? "Schlicht";
    if (feld === "Sitzung") return stand?.sitzungen.find((s) => s.id === wert)?.titel || wert || "Keine";
    return wert || "Leer";
  };
  async function entscheide(nehmen: boolean) {
    if (!zwei || !stand) return;
    laeuft = true;
    try {
      await entscheideTagebuch(kampagne, w.id, stand.bogen, zwei.id, nehmen);
      zwei = null;
      await lade();
    } catch (f) {
      fehler = fehlertext(f);
      zwei = null;
    }
    laeuft = false;
  }
</script>

<svelte:window bind:innerHeight={fensterhoehe} />

{#snippet markiert(text: string)}{#each stuecke(text, wort) as s, i (i)}{#if s.an}<mark>{s.text}</mark>{:else}{s.text}{/if}{/each}{/snippet}

{#snippet seite(i: number, lage: string)}
  {@const s: Seite | undefined = seiten[i]}
  <div class="seite {lage}" style:background-image={papier ? `url("${papier}")` : undefined}>
    {#if s?.art === "titel" && stand && band}
      {@const alle = baende(stand)}
      {@const nr = alle.findIndex((b) => b.id === band)}
      <div class="ausschnitt titelblatt"><b>{alle[nr]?.name || bandnummer(nr)}</b>{#if alle[nr]?.name}<span>{bandnummer(nr)}</span>{/if}<span>{w.name || "Tagebuch"}</span><span>{stand.name}</span></div>
    {:else if s?.art === "inhalt"}
      <div class="ausschnitt inhalt">
        <h4>Inhalt</h4>
        {#each buch.lage.slice(s.nr * JE_INHALT, (s.nr + 1) * JE_INHALT) as l (l.id)}
          {@const e = nachId.get(l.id)}
          <button type="button" onclick={() => gehe(l.ab)}><span class="kurz">{e?.name}<small>{e ? datumstext(e) : ""}</small></span><span>{l.ab + 1}</span></button>
        {:else}<p>Noch steht hier nichts.</p>{/each}
      </div>
    {:else if s?.art === "text"}
      {@const e = nachId.get(s.id!)}
      {#if e}
        <div class="ausschnitt">
          <div class="fluss" style:transform={`translateX(${-s.nr * (innen + ABSTAND)}px)`}>
            <h4>{@render markiert(e.name ?? "")}</h4>
            <p class="tag">{@render markiert(unterzeile(e))}</p>
            {#each absaetze(feldwert(e, "Text")) as a, n (n)}<p>{@render markiert(a)}</p>{/each}
          </div>
        </div>
        <span class="nr">{i + 1}</span>
        {#if (s.nr === 0 || seiten[i + 1]?.id !== s.id) && darfAendern(e)}<button type="button" class="aendern" aria-label={`„${e.name}“ ändern`} onclick={() => schreibe(e)}>Ändern</button>{/if}
      {/if}
    {/if}
  </div>
{/snippet}

<section class="tagebuch" aria-label={w.name || "Tagebuch"} bind:clientWidth={platz} style:--w={`${breite}px`} style:--h={`${hoehe}px`} class:druck={wahl.druckschrift}>
  <header>
    <div>
      <h3>{w.name || "Tagebuch"}</h3>
      {#if w.text}<p class="leise">{w.text}</p>{/if}
      {#if stand?.bogen}<p class="leise">{stand.leitung ? `Von ${stand.name || "einem Charakter ohne Namen"}. Einträge des Spielers kann nur der Spieler ändern.` : "Die Spielleitung liest mit."}</p>{/if}
    </div>
    {#if stand?.bogen}
      <div class="knoepfe">
        {#if stand.figuren.length > 1}<Auswahl nebenbei beschriftung="Tagebuch von" bind:wert={() => stand!.bogen, (v) => ([bogen, band] = [v, null])} moeglichkeiten={stand.figuren.map((f) => ({ wert: f.bogen, anzeige: f.name || "Ohne Namen" }))} />{/if}
        {#if band}<Knopf onclick={() => (band = null)}>Alle Bände</Knopf>{/if}
        <Knopf onclick={() => (sucht = true)}>Suchen</Knopf>
        <Knopf art="haupt" onclick={() => schreibe(null)}>{stand.entwurf ? "Weiterschreiben" : "Neuer Eintrag"}</Knopf>
      </div>
    {/if}
  </header>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#if stand && !stand.bogen}
    <p class="leise">{stand.leitung ? "Hier schreibt der Spieler, dessen Charakter in dieser Kampagne einen Platz hat. Noch hat ihn keiner." : "Dein Charakter hat in dieser Kampagne keinen Platz. Ohne Platz gibt es kein Tagebuch."}</p>
  {:else if stand}
    {#if stand.entwurf}<Hinweis ruhig>Du hast einen angefangenen Text. „Weiterschreiben“ öffnet ihn.</Hinweis>{/if}
    {#if stand.voll >= 80}<Hinweis art="warnung">An diesem Charakter ist zu {stand.voll} % alles voll, was sich abgleichen lässt. Ganz voll nimmt das Tagebuch keinen neuen Text mehr an. {stand.leitung ? "Nimm am besten rechtzeitig etwas vom Bogen weg, das niemand mehr braucht." : "Sag deiner Spielleitung Bescheid, solange noch Platz ist."} Was schon dasteht, bleibt.</Hinweis>{/if}
    {#each entscheidbar as a (a.id)}
      <Hinweis art="warnung"><span class="fassungszeile"><span>Von „{zu(a)?.name || "Ohne Titel"}“ gibt es zwei Fassungen ({was(a.feld)}). Zwei PCs haben ihn geändert, ohne voneinander zu wissen. Die spätere gilt.</span><Knopf onclick={() => (zwei = a)}>Beide ansehen</Knopf></span></Hinweis>
    {/each}

    {#if !band}
      <ul class="regal">
        {#each baende(stand) as b, i (b.id)}
          {@const n = imBand(stand, b.id).length}
          <li>
            <button type="button" class="band" aria-label={`${bandname(stand, b.id)} öffnen`} onclick={() => oeffne(b.id)}><Einband bild={einbandVon(b)} titel={b.name} nummer={bandnummer(i)} /></button>
            <span class="leise">{n} {n === 1 ? "Eintrag" : "Einträge"}</span>
            {#if !stand.leitung}<Knopf art="still" aria-label={`Titel und Einband von ${bandnummer(i)}`} onclick={() => (gestaltet = { band: b, nummer: bandnummer(i) })}>Titel und Einband</Knopf>{/if}
          </li>
        {/each}
        {#if !stand.leitung}
          <li><button type="button" class="band neu" onclick={() => (gestaltet = { band: null, nummer: bandnummer(baende(stand!).length) })}><span aria-hidden="true">+</span>Neuer Band</button></li>
        {/if}
      </ul>
      <Auswahl beschriftung="Bücher öffnen auf" bind:wert={() => wahl.oeffnen, (v) => setzeWahl({ oeffnen: v })} moeglichkeiten={[{ wert: "neueste", anzeige: "Neueste Seite" }, { wert: "erste", anzeige: "Erste Seite" }]} />
    {:else}
      <div class="leiste" class:eng={einzel}>
        <Knopf disabled={ort <= 0} onclick={zurueck}>Zurückblättern</Knopf>
        <output>{einzel ? `Seite ${ort + 1}` : `Seite ${ort + 1} und ${ort + 2}`} von {seiten.length}</output>
        <Knopf disabled={ort + schritt >= seiten.length} onclick={vor}>Umblättern</Knopf>
      </div>
      <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
      <div class="buch" class:einzel role="group" aria-label={`${bandname(stand, band)}, mit den Pfeiltasten blättern`} tabindex="0" bind:this={buchfeld} onkeydown={taste} onpointerdown={(e) => (griff = e.clientX)} onpointerup={los} onpointercancel={() => (griff = null)}>
        {#if !fertig}<p class="warte">Das Buch wird aufgeschlagen …</p>
        {:else if einzel}
          {@render seite(blatt && !blatt.vor ? blatt.alt : ort, "r")}
          {#if blatt}<div class="blatt vorwaerts" class:rueck={!blatt.vor} aria-hidden="true" inert>{@render seite(blatt.vor ? blatt.alt : blatt.neu, "r vorn")}<div class="seite l hinten"></div></div>{/if}
        {:else}
          {@render seite(blatt?.vor ? blatt.alt : ort, "l")}
          {@render seite(blatt && !blatt.vor ? blatt.alt + 1 : ort + 1, "r")}
          {#if blatt?.vor}<div class="blatt vorwaerts" aria-hidden="true" inert>{@render seite(blatt.alt + 1, "r vorn")}{@render seite(blatt.neu, "l hinten")}</div>
          {:else if blatt}<div class="blatt rueckwaerts" aria-hidden="true" inert>{@render seite(blatt.alt, "l vorn")}{@render seite(blatt.neu + 1, "r hinten")}</div>{/if}
        {/if}
      </div>
      <div class="leiste">
        <Knopf art="still" onclick={() => gehe(1)}>Inhalt</Knopf>
        {#if !stand.leitung}<Knopf art="still" onclick={() => { const alle = baende(stand!); const i = alle.findIndex((b) => b.id === band); gestaltet = { band: alle[i], nummer: bandnummer(i) }; }}>Titel und Einband</Knopf>{/if}
        <Schalter beschriftung="Druckschrift" bind:an={() => wahl.druckschrift, (v) => setzeWahl({ druckschrift: v })} />
      </div>
    {/if}
  {/if}
  <div class="probe" bind:this={probe} aria-hidden="true"></div>
</section>

{#if schreibt && stand}
  <Tagebucheintrag {kampagne} werkzeug={w.id} {stand} {...schreibt} onfertig={geschrieben} onschliessen={spaeter} />
{/if}
{#if gestaltet && stand}
  <Tagebuchband {kampagne} werkzeug={w.id} bogen={stand.bogen} {...gestaltet} {einbaende} leer={!!gestaltet.band && !imBand(stand, gestaltet.band.id).length} onfertig={() => { const b = gestaltet?.band?.id; gestaltet = null; void lade().then(() => { if (band && b === band && !baende(stand!).some((x) => x.id === b)) band = null; }); }} onschliessen={() => (gestaltet = null)} />
{/if}
{#if sucht && stand}
  <Fenster mittel titel="In allen Bänden suchen" onschliessen={() => (sucht = false)}>
    <div class="suchfeld">
      <Textfeld beschriftung="Wort, Name oder Satz" type="search" bind:wert={suchwort} />
      <Textfeld beschriftung="Tag in der Spielwelt" placeholder="5. Xanuar 1237" bind:wert={suchtag} />
    </div>
    {#if tagfehler}<Hinweis art="warnung" ruhig>{tagfehler}</Hinweis>{/if}
    <div aria-live="polite">{#if gefragt && !tagfehler}<p class="leise">{treffer.length === 1 ? "1 Eintrag" : `${treffer.length} Einträge`} gefunden</p>{/if}</div>
    <ul class="treffer">
      {#each treffer.slice(0, 100) as t (t.eintrag.id)}
        <li><button type="button" onclick={() => { sucht = false; oeffne(bandVon(stand!, t.eintrag), t.eintrag.id, suchwort.trim()); }}>
          <small>{[bandname(stand, bandVon(stand, t.eintrag)), datumstext(t.eintrag)].filter(Boolean).join(", ")}</small>
          <strong>{t.eintrag.name}</strong>
          <span>{#each stuecke(t.auszug, suchwort) as s, i (i)}{#if s.an}<mark>{s.text}</mark>{:else}{s.text}{/if}{/each}</span>
        </button></li>
      {/each}
    </ul>
    {#if treffer.length > 100}<p class="leise">{treffer.length - 100} weitere. Such etwas genauer.</p>{/if}
    {#snippet fuss()}<Knopf onclick={() => (sucht = false)}>Schließen</Knopf>{/snippet}
  </Fenster>
{/if}
{#if zwei}
  {@const e = zu(zwei)}
  <Fenster breit titel={`Zwei Fassungen: ${e?.name || "Ohne Titel"}`} onschliessen={() => (zwei = null)}>
    <p>{was(zwei.feld)}</p>
    <div class="fassungen">
      <article><strong>Gilt jetzt</strong><div class="fassung">{e ? zeige(zwei.feld, zwei.feld ? feldwert(e, zwei.feld) : (e.name ?? "")) : ""}</div><Knopf disabled={laeuft} onclick={() => entscheide(false)}>Diese behalten</Knopf></article>
      <article><strong>{zwei.leitung ? "Von der Spielleitung" : "Vom Spieler"}, {new Date(zwei.am).toLocaleString("de-DE", { dateStyle: "medium", timeStyle: "short" })}</strong><div class="fassung">{zeige(zwei.feld, zwei.wert)}</div><Knopf disabled={laeuft} onclick={() => entscheide(true)}>Diese nehmen</Knopf></article>
    </div>
    {#snippet fuss()}<Knopf art="still" onclick={() => (zwei = null)}>Später entscheiden</Knopf>{/snippet}
  </Fenster>
{/if}

<style>
  .tagebuch {
    --hand: "Tagebuch Hand", var(--schrift-foliant);
    --gross: 21px;
    position: relative;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    min-width: 0;
  }
  .druck {
    --hand: Georgia, serif;
    --gross: 16px;
  }
  h3,
  h4,
  p,
  ul {
    margin: 0;
  }
  header,
  .knoepfe,
  .leiste {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  header {
    justify-content: space-between;
  }
  .leiste {
    justify-content: center;
  }
  output {
    min-width: 11rem;
    text-align: center;
  }
  .eng output {
    flex-basis: 100%;
    order: -1;
  }
  .fassungszeile {
    display: inline-flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .regal {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--abstand-5);
    padding: var(--abstand-4) 0;
    list-style: none;
  }
  .regal li {
    display: grid;
    gap: var(--abstand-2);
    justify-items: center;
    align-content: start;
    width: min(13rem, 42vw);
  }
  .band {
    width: 100%;
    padding: 0;
    border: 0;
    border-radius: var(--ecke-1);
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
    transition: transform 0.25s;
  }
  .band:hover {
    transform: translateY(-6px) rotate(-1deg);
  }
  .neu {
    display: grid;
    place-content: center;
    justify-items: center;
    aspect-ratio: 2 / 3;
    border: 2px dashed var(--rand);
  }
  .neu span {
    font-size: 3rem;
    line-height: 1;
  }
  .buch {
    position: relative;
    width: calc(var(--w) * 2);
    height: var(--h);
    margin: 10px auto;
    perspective: 2400px;
    touch-action: pan-y;
    user-select: none;
  }
  .buch.einzel {
    width: var(--w);
  }
  .buch::before {
    content: "";
    position: absolute;
    inset: -10px -14px;
    border-radius: 10px;
    background: var(--tagebuch-leder);
    box-shadow: var(--schatten-2);
  }
  .warte {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    color: var(--tagebuch-praegung);
  }
  .seite {
    position: absolute;
    top: 0;
    width: var(--w);
    height: var(--h);
    overflow: hidden;
    background: var(--tagebuch-papier) center / 100% 100%;
    color: var(--tagebuch-tinte);
  }
  .l {
    left: 0;
    border-radius: 6px 0 0 6px;
  }
  .r {
    right: 0;
    border-radius: 0 6px 6px 0;
  }
  .seite::after {
    content: "";
    position: absolute;
    inset: 0;
    background: linear-gradient(90deg, var(--tagebuch-falz), transparent 13%);
    pointer-events: none;
  }
  .l::after {
    background: linear-gradient(270deg, var(--tagebuch-falz), transparent 13%);
  }
  .blatt {
    position: absolute;
    z-index: 3;
    top: 0;
    width: var(--w);
    height: var(--h);
    transform-style: preserve-3d;
  }
  .blatt .seite {
    left: 0;
    right: auto;
    backface-visibility: hidden;
  }
  .hinten {
    transform: rotateY(180deg);
  }
  .vorwaerts {
    right: 0;
    transform-origin: left;
    animation: wende 0.75s cubic-bezier(0.45, 0.05, 0.35, 1) forwards;
  }
  .rueckwaerts {
    left: 0;
    transform-origin: right;
    animation: wende-zurueck 0.75s cubic-bezier(0.45, 0.05, 0.35, 1) forwards;
  }
  .rueck {
    animation-direction: reverse;
  }
  @keyframes wende {
    to {
      transform: rotateY(-180deg);
    }
  }
  @keyframes wende-zurueck {
    to {
      transform: rotateY(180deg);
    }
  }
  .ausschnitt {
    position: absolute;
    left: 38px;
    top: 36px;
    width: calc(var(--w) - 76px);
    height: calc(var(--h) - 90px);
    overflow: hidden;
    font-family: var(--hand);
    font-size: var(--gross);
  }
  .probe {
    position: absolute;
    left: 0;
    top: 0;
    width: calc(var(--w) - 76px);
    height: calc(var(--h) - 90px);
    overflow: hidden;
    visibility: hidden;
    pointer-events: none;
  }
  /* Die Probe baut ihre Zeilen selbst, deshalb gelten die Regeln hier überall im Tagebuch. */
  .tagebuch :global(.fluss) {
    width: 100%;
    height: 100%;
    column-width: calc(var(--w) - 76px);
    column-gap: 40px;
    column-fill: auto;
    font-family: var(--hand);
    font-size: var(--gross);
    line-height: 27px;
    overflow-wrap: break-word;
  }
  .tagebuch :global(.fluss h4) {
    margin: 0 0 4px;
    font-family: inherit;
    font-size: 1.5em;
    font-weight: 400;
    line-height: 30px;
  }
  .tagebuch :global(.fluss p) {
    margin: 0;
    font-size: inherit;
    text-indent: 1.2em;
    orphans: 1;
    widows: 1;
  }
  .tagebuch :global(.fluss p.tag) {
    min-height: 27px;
    margin: 0 0 12px;
    color: var(--tagebuch-datum);
    text-indent: 0;
  }
  .tagebuch :global(mark) {
    background: var(--tagebuch-fund);
    color: inherit;
  }
  .nr {
    position: absolute;
    bottom: 16px;
    left: 0;
    right: 0;
    font-family: var(--hand);
    font-size: 18px;
    text-align: center;
  }
  .titelblatt {
    display: grid;
    place-content: center;
    justify-items: center;
    gap: 14px;
    text-align: center;
  }
  .titelblatt b {
    max-width: 100%;
    font-family: "Tagebuch Lettern", var(--schrift-foliant);
    font-size: 30px;
    font-weight: 600;
    line-height: 1.15;
    overflow-wrap: anywhere;
  }
  .inhalt h4 {
    margin: 0 0 12px;
    font: 400 1.5em / 1.1 var(--hand);
  }
  .inhalt button {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    width: 100%;
    padding: 5px 0;
    border: 0;
    border-bottom: 1px solid var(--tagebuch-linie);
    background: none;
    color: inherit;
    font: inherit;
    line-height: 1.15;
    text-align: left;
    cursor: pointer;
  }
  .kurz {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .inhalt small {
    display: block;
    overflow: hidden;
    color: var(--tagebuch-datum);
    font-size: 0.8em;
    text-overflow: ellipsis;
  }
  .aendern {
    position: absolute;
    z-index: 2;
    right: 30px;
    bottom: 8px;
    min-height: 36px;
    padding: 2px 12px;
    border: 1px solid var(--tagebuch-linie);
    border-radius: 6px;
    background: var(--tagebuch-papier);
    color: inherit;
    font: inherit;
    font-size: 14px;
    cursor: pointer;
  }
  .suchfeld,
  .fassungen {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(15rem, 100%), 1fr));
    gap: var(--abstand-3);
  }
  .fassungen article {
    display: grid;
    gap: var(--abstand-2);
    align-content: start;
  }
  .fassung {
    max-height: 22rem;
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    overflow: auto;
    overflow-wrap: anywhere;
    white-space: pre-wrap;
  }
  .treffer {
    display: grid;
    gap: var(--abstand-2);
    padding: 0;
    list-style: none;
  }
  .treffer button {
    display: grid;
    gap: var(--abstand-1);
    width: 100%;
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    overflow-wrap: anywhere;
    cursor: pointer;
  }
  .treffer mark {
    background: var(--tagebuch-fund);
    color: inherit;
  }
  .treffer small {
    color: var(--text-leise);
  }
</style>
