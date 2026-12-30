<script lang="ts">
  // Die Landkarte bei der Spielleitung (0.6.20): Besitzer wechseln, Orte und
  // Figuren setzen, auf- und zudecken. Grenzen kommen nur aus einer Lieferung.
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import { neueZeile } from "../../lib/bogen";
  import { bogenliste } from "../../lib/bogenliste.svelte";
  import { kampagnen, type Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import { direkteZiele, fehlertext, kartensicht, waehleKampagnendatei, type Kampagnendatei, type Kartenbesitzer, type Kartenort, type Kartenpin, type Kartenprovinz, type Landkarte as Karte, type Landkartensicht, type Reiseziel } from "../../lib/kern";
  import { alles, karteVon, lege, mitKarte, neueKarte, nimm, ohneBesitzer, ohneOrt, ORTSARTEN, setze, wechsle } from "../../lib/landkarte";
  import { seitenblick } from "../../lib/seitenblick.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Artikelwahl from "../Artikelwahl.svelte";
  import Langtext from "../bogen/Langtext.svelte";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";
  import Kartenansicht from "./Kartenansicht.svelte";
  import Landkarte, { type Gewaehlt } from "./Landkarte.svelte";
  import Reisepflege from "./Reisepflege.svelte";
  import Reiseplaner from "./Reiseplaner.svelte";

  let { blatt }: { blatt: Kampagnenblatt } = $props();
  const k = $derived(blatt.kampagne!);
  const x = $derived(karteVon(k));
  const z = holeZustand();
  const welt = $derived(z.bereiche?.find((b) => b.art === "welt" && b.id)?.id);
  let gewaehlt = $state<Gewaehlt | null>(null);
  let fehler = $state<string | null>(null);
  /** Was der nächste Klick auf die Karte setzt. Ohne `id` entsteht es neu. */
  let setzt = $state<{ teil: "ort" | "pin"; id?: string } | null>(null);

  const mit = (tu: (x: Karte) => Karte, was: string) => blatt.aendere((k) => mitKarte(k, tu), was);
  const provinz = $derived(gewaehlt?.teil === "provinz" ? x?.provinzen?.find((p) => p.id === gewaehlt!.id) : undefined);
  const ort = $derived(gewaehlt?.teil === "ort" ? x?.orte?.find((o) => o.id === gewaehlt!.id) : undefined);
  const pin = $derived(gewaehlt?.teil === "pin" ? x?.pins?.find((p) => p.id === gewaehlt!.id) : undefined);
  const aendereProvinz = (neu: Partial<Kartenprovinz>, was: string) => mit((x) => setze(x, "provinzen", provinz!.id, neu), was);
  const aendereOrt = (id: string, neu: Partial<Kartenort>, was: string) => mit((x) => setze(x, "orte", id, neu), was);
  const aenderePin = (id: string, neu: Partial<Kartenpin>, was: string) => mit((x) => setze(x, "pins", id, neu), was);
  const aendereBesitzer = (id: string, neu: Partial<Kartenbesitzer>, was: string) => mit((x) => setze(x, "kartenbesitzer", id, neu), was);

  async function hole(art: Kampagnendatei, tu: (bild: string) => unknown) {
    fehler = null;
    try {
      const bild = await waehleKampagnendatei(k.id, art);
      if (!bild) return;
      await tu(bild);
      kampagnen.hole(k.id, bild);
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  const ersteKarte = () => hole("landkarte", (bild) => blatt.aendere((k) => (karteVon(k) ? mitKarte(k, (x) => ({ ...x, bild })) : { ...k, karten: [neueKarte(bild)] }), "Karte angelegt"));

  function versetze(teil: "ort" | "pin", id: string, px: number, py: number) {
    void (teil === "ort" ? aendereOrt(id, { x: px, y: py }, "Ort verschoben") : aenderePin(id, { x: px, y: py }, "Figur verschoben"));
  }
  async function stelle(px: number, py: number) {
    const s = setzt;
    setzt = null;
    if (!s) return;
    if (s.id) return versetze(s.teil, s.id, px, py);
    const id = neueZeile();
    const ok = await (s.teil === "ort" ? mit((x) => lege(x, "orte", { id, name: "Neuer Ort", art: "stadt", x: px, y: py }), "Ort angelegt") : mit((x) => lege(x, "pins", { id, name: "Neue Figur", x: px, y: py }), "Figur angelegt"));
    if (ok) gewaehlt = { teil: s.teil, id };
  }
  async function loesche(teil: "orte" | "pins", id: string, name: string) {
    if (!(await mit((x) => (teil === "orte" ? ohneOrt(x, id) : nimm(x, teil, id)), `„${name}“ gelöscht`))) return;
    gewaehlt = null;
    z.melde(`„${name}“ ist gelöscht. Strg+Z holt es zurück.`);
  }

  const besitzername = (id: string | undefined) => (id ? x?.kartenbesitzer?.find((b) => b.id === id)?.name || "ein gelöschter Besitzer" : "niemand");
  const besitzerwahl = $derived([{ wert: "", anzeige: "Niemand" }, ...(x?.kartenbesitzer ?? []).map((b) => ({ wert: b.id, anzeige: b.name || "Ohne Namen" }))]);
  const fraktionen = $derived([{ wert: "", anzeige: "Keine" }, ...(k.fraktionen ?? []).map((f) => ({ wert: f.id, anzeige: f.name || "Ohne Namen" }))]);
  const wechsel = $derived([...(x?.wechsel ?? [])].reverse());
  const provinzname = (id: string | undefined) => x?.provinzen?.find((p) => p.id === id)?.name || "eine gelöschte Provinz";

  // ---------- Reisen (0.6.21) ----------
  let reist = $state(false);
  let form = $state(1.5);
  let geklickt = $state<string[]>([]);
  // Ein gelöschter Ort ist keine Station mehr.
  const stationen = $derived(geklickt.filter((id) => x?.orte?.some((o) => o.id === id)));
  /** Beim Planen ist ein Klick auf einen Ort die nächste Station. */
  function waehle(g: Gewaehlt | null) {
    if (!reist) return void (gewaehlt = g);
    if (g?.teil === "ort" && stationen.at(-1) !== g.id) geklickt = [...stationen, g.id];
  }
  let ziele = $state.raw<Reiseziel[]>([]);
  $effect(() => {
    if (!x || !ort) return void (ziele = []);
    let gilt = true;
    direkteZiele(x, ort.id).then((l) => gilt && (ziele = l), (e) => gilt && (fehler = fehlertext(e)));
    return () => (gilt = false);
  });

  // ---------- Wie Spieler es sehen ----------
  // Gebaut vom Kern, mit derselben Funktion wie das, was zu den Spielern geht.
  const plaetze = $derived((k.plaetze ?? []).flatMap((p) => (p.bogen ? [{ wert: p.bogen, anzeige: bogenliste.karten?.find((b) => b.id === p.bogen)?.name || p.name || "Ohne Namen" }] : [])));
  let alsSpieler = $state(false);
  let wer = $state("");
  const bogen = $derived(plaetze.some((p) => p.wert === wer) ? wer : (plaetze[0]?.wert ?? ""));
  let ihre = $state.raw<Landkartensicht | null | undefined>(undefined);
  $effect(() => {
    if (!alsSpieler) return void (ihre = undefined);
    void k;
    let gilt = true;
    kartensicht(k.id, bogen).then((s) => gilt && (ihre = s), (e) => gilt && (fehler = fehlertext(e)));
    return () => (gilt = false);
  });
</script>

{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
{#if !x}
  <p>Diese Kampagne hat noch keine Karte. Wähle ein Bild und setze Orte und Figuren darauf. Provinzen mit ihren Grenzen kommen über „Neue Lieferung“ dazu.</p>
  <div><Knopf art="haupt" onclick={ersteKarte}>Kartenbild auswählen</Knopf></div>
{:else}
  <div class="zeile">
    <Schalter beschriftung="Spieler mit einem Platz sehen die Karte" bind:an={() => !!x.offen, (an) => void mit((x) => ({ ...x, offen: an }), an ? "Karte aufgedeckt" : "Karte verdeckt")} />
    <Schalter beschriftung="Wie Spieler es sehen" bind:an={() => alsSpieler, (an) => ([alsSpieler, gewaehlt, setzt, reist] = [an, null, null, false])} />
    {#if alsSpieler && plaetze.length > 1}<Auswahl nebenbei beschriftung="Mit den Augen von" moeglichkeiten={plaetze} bind:wert={() => bogen, (b) => (wer = b)} />{/if}
  </div>
  {#if alsSpieler}
    {#if ihre}<Kartenansicht kampagne={k.id} karte={ihre} />
    {:else if ihre === null}<p>Die Karte ist noch verdeckt. Spieler sehen nichts davon, auch nicht, dass es sie gibt.</p>{/if}
    {#if !plaetze.length}<p class="leise">Noch sitzt niemand auf einem Platz. Hier fehlt deshalb jeder Verweis ins Wiki.</p>{/if}
  {:else}
    <div class="zeile">
      <Knopf onclick={() => ([setzt, reist] = [{ teil: "ort" }, false])}>+ Ort</Knopf>
      <Knopf onclick={() => ([setzt, reist] = [{ teil: "pin" }, false])}>+ Figur</Knopf>
      <Knopf aria-pressed={reist} onclick={() => ([reist, gewaehlt, setzt] = [!reist, null, null])}>{reist ? "Planen beenden" : "Reise planen"}</Knopf>
      <Knopf disabled={!z.verlauf.naechsterZurueck || z.verlauf.arbeitet} title={z.verlauf.naechsterZurueck?.name} onclick={() => z.zurueck()}>Rückgängig</Knopf>
      {#if setzt}<span role="status">Klicke auf die Stelle, oder schiebe sie mit den Pfeiltasten in die Mitte und drücke Enter.</span><Knopf art="still" onclick={() => (setzt = null)}>Abbrechen</Knopf>
      {:else if reist}<span class="leise">Jeder Ort, den du anklickst, ist die nächste Station.</span>
      {:else}<span class="leise">Gestrichelt oder blass ist, was Spieler nicht sehen. Orte und Figuren lassen sich ziehen.</span>{/if}
    </div>
    <div class="neben" class:offen={!!gewaehlt || reist}>
      <Landkarte kampagne={k.id} karte={alles(x)} bind:gewaehlt={() => gewaehlt, waehle} bind:form setzt={setzt?.teil ?? ""} onstelle={stelle} onversetze={reist ? undefined : versetze} />
      {#if reist}
        <Reiseplaner {blatt} karte={x} welt={welt ?? ""} {form} bind:stationen={() => stationen, (s) => (geklickt = s)} />
      {:else if provinz}
        {#key provinz.id}
          <section class="kaertchen" aria-label={`Provinz ${provinz.name ?? ""}`}>
            <Schreibfeld einzeilig beschriftung="Provinz" text={provinz.name ?? ""} onfertig={(t) => aendereProvinz({ name: t.trim() }, "Provinz umbenannt")} />
            <Auswahl nebenbei beschriftung="Besitzer" moeglichkeiten={besitzerwahl} bind:wert={() => provinz.besitzer ?? "", (b) => void blatt.aendere((k) => wechsle(k, provinz.id, b), `${provinz.name}: Besitzer gewechselt`)} />
            <Schalter beschriftung="Für Spieler sichtbar" bind:an={() => !!provinz.offen, (an) => void aendereProvinz({ offen: an }, an ? "Provinz aufgedeckt" : "Provinz verdeckt")} />
            <Schalter beschriftung="Liegt in einem eigenen Kästchen: Hier misst die App keine Luftlinie" bind:an={() => !!provinz.kaestchen, (an) => void aendereProvinz({ kaestchen: an }, "Kästchen geändert")} />
            <Schreibfeld einzeilig beschriftung="Landschaft, nur für dich" text={provinz.landschaft ?? ""} onfertig={(t) => aendereProvinz({ landschaft: t.trim() }, "Landschaft geändert")} />
            <Schreibfeld einzeilig beschriftung="Bedeutung, nur für dich" text={provinz.bedeutung ?? ""} onfertig={(t) => aendereProvinz({ bedeutung: t.trim() }, "Bedeutung geändert")} />
            <Langtext text={provinz.notiz ?? ""} beschriftung="Notiz, nur für dich" onfertig={(t) => aendereProvinz({ notiz: t }, "Notiz geändert")} />
            {#if wechsel.some((w) => w.provinz === provinz.id)}
              <h4>Wer sie hielt</h4>
              <ul>{#each wechsel.filter((w) => w.provinz === provinz.id) as w (w.id)}<li>{w.tag || "Ohne Tag"}: von {besitzername(w.von)} an {besitzername(w.nach)}</li>{/each}</ul>
            {/if}
          </section>
        {/key}
      {:else if ort}
        {#key ort.id}
          <section class="kaertchen" aria-label={`Ort ${ort.name ?? ""}`}>
            <Schreibfeld einzeilig beschriftung="Ort" text={ort.name ?? ""} onfertig={(t) => aendereOrt(ort.id, { name: t.trim() }, "Ort umbenannt")} />
            <Auswahl nebenbei beschriftung="Art" moeglichkeiten={ORTSARTEN} bind:wert={() => ort.art || "sonstiges", (a) => void aendereOrt(ort.id, { art: a }, "Art geändert")} />
            <Schreibfeld einzeilig beschriftung="Einwohner, leer für unbekannt" text={ort.einwohner ? String(ort.einwohner) : ""} onfertig={(t) => aendereOrt(ort.id, { einwohner: Math.min(1e12, Number(t.replace(/\D/g, "")) || 0) }, "Einwohnerzahl geändert")} />
            <Schalter beschriftung="Für Spieler sichtbar" bind:an={() => !!ort.offen, (an) => void aendereOrt(ort.id, { offen: an }, an ? "Ort aufgedeckt" : "Ort verdeckt")} />
            <Schreibfeld beschriftung="Stichpunkte, je Zeile einer" text={ort.stichpunkte ?? ""} onfertig={(t) => aendereOrt(ort.id, { stichpunkte: t.trim() }, "Stichpunkte geändert")} />
            <div class="zeile">
              {#if ort.artikel}<Knopf onclick={() => seitenblick.zeige(ort.artikel!)}>Artikel lesen</Knopf><Knopf art="still" onclick={() => aendereOrt(ort.id, { artikel: "" }, "Verweis gelöst")}>Verweis lösen</Knopf>
              {:else if welt}<Artikelwahl bereich={welt} beschriftung={`Wikiartikel zu ${ort.name || "diesem Ort"}`} platzhalter="Wikiartikel dazu …" onwahl={(a) => void aendereOrt(ort.id, { artikel: `${welt}/${a.kennung}` }, "Artikel verbunden")} />{/if}
            </div>
            {#if ziele.length}
              <h4>Direkt erreichbar, nur für dich</h4>
              <ul>{#each ziele as g (g.weg)}<li><strong>{g.name}</strong>: {g.km.toLocaleString("de-DE")} km, {g.wegart}{#if g.tage.length}<span class="leise"> · {g.tage.map(([n, t]) => `${n} ${t === 1 ? "1 Tag" : `${t} Tage`}`).join(" · ")}</span>{/if}</li>{/each}</ul>
            {/if}
            <Langtext text={ort.notiz ?? ""} beschriftung="Notiz, nur für dich" onfertig={(t) => aendereOrt(ort.id, { notiz: t }, "Notiz geändert")} />
            <div class="zeile"><Knopf onclick={() => (setzt = { teil: "ort", id: ort.id })}>Versetzen</Knopf><Knopf art="still" onclick={() => loesche("orte", ort.id, ort.name || "Ort")}>Löschen</Knopf></div>
          </section>
        {/key}
      {:else if pin}
        {#key pin.id}
          <section class="kaertchen" aria-label={`Figur ${pin.name ?? ""}`}>
            <Schreibfeld einzeilig beschriftung="Figur" text={pin.name ?? ""} onfertig={(t) => aenderePin(pin.id, { name: t.trim() }, "Figur umbenannt")} />
            <Schalter beschriftung="Für Spieler sichtbar" bind:an={() => !!pin.offen, (an) => void aenderePin(pin.id, { offen: an }, an ? "Figur aufgedeckt" : "Figur verdeckt")} />
            <div class="zeile"><Knopf onclick={() => hole("pin", (bild) => aenderePin(pin.id, { bild }, "Bild gewählt"))}>{pin.bild ? "Anderes Bild" : "Bild auswählen"}</Knopf>{#if pin.bild}<Knopf art="still" onclick={() => aenderePin(pin.id, { bild: "" }, "Bild entfernt")}>Bild entfernen</Knopf>{/if}</div>
            <Langtext text={pin.notiz ?? ""} beschriftung="Notiz, nur für dich" onfertig={(t) => aenderePin(pin.id, { notiz: t }, "Notiz geändert")} />
            <div class="zeile"><Knopf onclick={() => (setzt = { teil: "pin", id: pin.id })}>Versetzen</Knopf><Knopf art="still" onclick={() => loesche("pins", pin.id, pin.name || "Figur")}>Löschen</Knopf></div>
          </section>
        {/key}
      {/if}
    </div>
    <details>
      <summary>Besitzer ({x.kartenbesitzer?.length ?? 0})</summary>
      <ul class="liste">
        {#each x.kartenbesitzer ?? [] as b (b.id)}
          <li class="kaertchen">
            <div class="zeile">
              {#if kampagnen.datei(k.id, b.wappen)}<img src={kampagnen.datei(k.id, b.wappen)} alt={`Wappen: ${b.name}`} />{/if}
              <div class="breit"><Schreibfeld einzeilig beschriftung="Name" text={b.name ?? ""} onfertig={(t) => aendereBesitzer(b.id, { name: t.trim() }, "Besitzer umbenannt")} /></div>
              <label>Farbe <input type="color" value={b.farbe || "#888888"} onchange={(e) => void aendereBesitzer(b.id, { farbe: e.currentTarget.value }, "Farbe geändert")} /></label>
              <Auswahl nebenbei beschriftung="Fraktion, nur für dich" moeglichkeiten={fraktionen} bind:wert={() => b.fraktion ?? "", (f) => void aendereBesitzer(b.id, { fraktion: f }, "Fraktion geändert")} />
            </div>
            <Schalter beschriftung="Den Spielern unbekannt: Sie sehen ein Fragezeichen" bind:an={() => !!b.unbekannt, (an) => void aendereBesitzer(b.id, { unbekannt: an }, an ? "Besitzer verborgen" : "Besitzer bekannt gemacht")} />
            <div class="zeile">
              <Knopf onclick={() => hole("kartenwappen", (wappen) => aendereBesitzer(b.id, { wappen }, "Wappen gewählt"))}>{b.wappen ? "Anderes Wappen" : "Wappen auswählen"}</Knopf>
              {#if b.unbekannt}<Knopf onclick={() => hole("kartenwappen", (wappen_spieler) => aendereBesitzer(b.id, { wappen_spieler }, "Wappen für die Spieler gewählt"))}>{b.wappen_spieler ? "Anderes Wappen für die Spieler" : "Wappen für die Spieler"}</Knopf>{/if}
              <Knopf art="still" onclick={() => mit((x) => ohneBesitzer(x, b.id), `„${b.name}“ gelöscht`)}>Löschen</Knopf>
            </div>
          </li>
        {:else}<li class="leise">Noch keine Besitzer.</li>{/each}
      </ul>
      <div><Knopf onclick={() => mit((x) => lege(x, "kartenbesitzer", { id: neueZeile(), name: "Neuer Besitzer", farbe: "#888888" }), "Besitzer angelegt")}>+ Besitzer</Knopf></div>
    </details>
    <Reisepflege karte={x} {mit} />
    <details>
      <summary>Besitzerwechsel ({wechsel.length}), nur für dich</summary>
      <ul>{#each wechsel as w (w.id)}<li>{w.tag || "Ohne Tag"}: {provinzname(w.provinz)} von {besitzername(w.von)} an {besitzername(w.nach)}</li>{:else}<li class="leise">Noch keiner. Jeder Wechsel wird mit dem Tag der Handlung aus dem Machtapparat notiert.</li>{/each}</ul>
    </details>
    <details>
      <summary>Bild, Name und Zeichen</summary>
      <Schreibfeld einzeilig beschriftung="Name der Karte" text={x.name ?? ""} onfertig={(t) => mit((x) => ({ ...x, name: t.trim() }), "Karte umbenannt")} />
      <div class="zeile"><Knopf onclick={ersteKarte}>{x.bild ? "Anderes Kartenbild" : "Kartenbild auswählen"}</Knopf>
        <Knopf art="still" onclick={() => blatt.aendere((k) => ({ ...k, karten: [] }), "Karte entfernt").then((ok) => ok && z.melde("Die Karte ist entfernt. Strg+Z holt sie zurück."))}>Karte entfernen</Knopf></div>
      <p class="leise">Provinzen und Orte bleiben an ihrer Stelle im Bild. Ein anderes Bild sollte denselben Ausschnitt zeigen.</p>
      <div class="zeile">
        {#each ORTSARTEN as a (a.wert)}
          {@const da = x.ortszeichen?.find((o) => o.id === a.wert)?.bild}
          <span class="zeichen">{#if kampagnen.datei(k.id, da)}<img src={kampagnen.datei(k.id, da)} alt="" />{/if}<Knopf onclick={() => hole("kartenzeichen", (bild) => mit((x) => ({ ...x, ortszeichen: [...(x.ortszeichen ?? []).filter((o) => o.id !== a.wert), { id: a.wert, bild }] }), "Zeichen gewählt"))}>{a.anzeige}: {da ? "anderes Zeichen" : "Zeichen wählen"}</Knopf></span>
        {/each}
      </div>
    </details>
  {/if}
{/if}

<style>
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .breit {
    flex: 1 1 12rem;
  }
  .neben {
    display: grid;
    gap: var(--abstand-3);
  }
  .neben > :global(*) {
    min-width: 0;
  }
  @media (min-width: 1000px) {
    .neben.offen {
      grid-template-columns: minmax(0, 1fr) 22rem;
    }
    .neben .kaertchen {
      max-height: min(74vh, 60rem);
      overflow: auto;
    }
  }
  .kaertchen {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--k-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .liste {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: 0;
    list-style: none;
  }
  ul,
  p,
  h4 {
    margin: 0;
  }
  details {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  summary {
    min-height: var(--ziel);
    line-height: var(--ziel);
    cursor: pointer;
  }
  img {
    width: 3rem;
    height: 3rem;
    object-fit: contain;
  }
  .zeichen {
    display: flex;
    align-items: center;
    gap: var(--abstand-1);
  }
</style>
