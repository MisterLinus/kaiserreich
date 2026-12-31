<script lang="ts">
  // Der Kampagnenordner (0.6.9). Die Spielleitung legt hinein und gibt frei,
  // Spieler sehen nur Freigegebenes. Bilder und Text zeigt die App, PDF
  // öffnet das Programm des PCs.
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import { neueZeile } from "../../lib/bogen";
  import { bogenliste } from "../../lib/bogenliste.svelte";
  import { aendere, nimm, zeilen } from "../../lib/kampagne";
  import type { Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import { fehlertext, oeffneAblage, sichereAblage, waehleAblage, zeigeAblage, type Ablagedatei, type Dateiordner, type Kampagne, type Nennung } from "../../lib/kern";
  import { darin, EBENEN, aendereOrdner, legeOrdnerAn, loeseOrdnerAuf, pfad, samt, schalteDatei, sichtbarFuer, verschiebeDatei, verschiebeOrdner, vomOrdner, weg, ziele, type Fuer } from "../../lib/dateiordner";
  import { groesse } from "../../lib/sitzungen";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Fenster from "../bogen/Fenster.svelte";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";
  import Blattzeichner from "./Blattzeichner.svelte";

  let { id, dateien, ordner = [], blatt = null, neu = [], ongesehen }: { /** Kennungen, die der Spieler noch nicht geöffnet hat (0.6.23). */ neu?: string[]; ongesehen?: (datei: string) => void; id: string; dateien: Ablagedatei[]; ordner?: Dateiordner[]; blatt?: Kampagnenblatt | null } = $props();
  const z = holeZustand();
  // Suche und Filter (0.6.16) ändern nur, was die Liste zeigt, nie eine Freigabe.
  let suche = $state("");
  let filter = $state<"" | "verborgen" | "frei">("");
  const gezeigt = $derived.by(() => {
    const wort = suche.trim().toLocaleLowerCase("de");
    if (!blatt) return dateien;
    return dateien.filter((d) => (!filter || (sichtbarFuer(ordner, d) !== null) === (filter === "frei")) && (!wort || `${d.name ?? ""} ${pfad(ordner, d.im)}`.toLocaleLowerCase("de").includes(wort)));
  });
  const gesucht = $derived(!!blatt && (!!filter || !!suche.trim()));
  // Zugeklappte Ordner. Beim Suchen ist alles offen.
  let zu = $state<Record<string, boolean>>({});
  const drin = (im: string) => gezeigt.filter((d) => (weg(ordner, d.im)[0]?.id ?? "") === im);
  /** Wie viele Dateien in ihm und seinen Unterordnern liegen. */
  const zahlIn = (o: Dateiordner) => { const ids = new Set(samt(ordner, o.id).map((x) => x.id)); return gezeigt.filter((d) => ids.has(d.im ?? "")).length; };
  let fehler = $state<string | null>(null);
  let abgelehnt = $state.raw<string[]>([]);
  let laeuft = $state(false);
  let offen = $state.raw<{ d: Ablagedatei; art: string; inhalt: string } | null>(null);
  let aendert = $state<string | null>(null);
  /** Die Charaktere der Kampagne: Eine Freigabe kann nur für einige von ihnen gelten (0.6.12). */
  const figuren = $derived((blatt?.kampagne?.plaetze ?? []).flatMap((p) => (p.bogen ? [{ id: p.bogen, name: bogenliste.karten?.find((x) => x.id === p.bogen)?.name || "Ohne Namen" }] : [])));
  /** Plätze (0.6.14): Die Freigabe gilt dem, der gerade dort sitzt, auch wenn noch niemand da ist. */
  const sitze = $derived((blatt?.kampagne?.plaetze ?? []).map((p, i) => ({ id: p.id, name: `wer auf „${blatt?.kampagne?.fraktionen?.find((f) => f.id === p.fraktion)?.name || p.name || `Platz ${i + 1}`}“ sitzt` })));
  const namen = (fuer: Nennung[]) => fuer.map((n) => [...figuren, ...sitze].find((f) => f.id === n.id)?.name ?? "jemanden, der nicht mehr dabei ist").join(", ");
  const wer = (f: Fuer) => (f === null ? "niemand außer dir" : f.length ? `nur ${namen(f)}` : "alle, die dabei sind");
  // Blättern und Vergrößern (0.6.12): Bilder eines Ordners liegen hintereinander.
  let zoom = $state(1);
  const istBild = (d: Ablagedatei) => !!d.datei && !/\.(pdf|txt|md)$/i.test(d.datei);
  const bilderNeben = (d: Ablagedatei) => dateien.filter((x) => (x.im ?? "") === (d.im ?? "") && istBild(x));
  const nachbar = (weiter: number) => {
    if (!offen) return null;
    const reihe = bilderNeben(offen.d);
    const i = reihe.findIndex((x) => x.id === offen!.d.id);
    return i < 0 ? null : (reihe[i + weiter] ?? null);
  };
  const blaettere = (weiter: number) => {
    const d = nachbar(weiter);
    if (d) void zeige(d);
  };
  function bildtaste(e: KeyboardEvent) {
    // In einem Feld auf dem Blatt gehören die Tasten dem Text.
    if (offen?.art !== "bild" || (e.target as HTMLElement | null)?.closest?.("textarea, input, select")) return;
    const tu: Record<string, () => void> = { ArrowLeft: () => blaettere(-1), ArrowRight: () => blaettere(1), "+": () => (zoom = Math.min(6, zoom * 1.25)), "-": () => (zoom = Math.max(1, zoom / 1.25)), "0": () => (zoom = 1) };
    if (tu[e.key]) {
      e.preventDefault();
      tu[e.key]();
    }
  }
  async function tu(was: () => Promise<unknown>) {
    laeuft = true;
    fehler = null;
    try {
      await was();
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
  }
  const lege = (im = "") =>
    tu(async () => {
      const neu = await waehleAblage(id);
      abgelehnt = neu.abgelehnt;
      if (!neu.dateien.length) return;
      const ok = await blatt!.aendere((x) => ({ ...x, ablage: [...zeilen(x, "ablage"), ...neu.dateien.map((d) => ({ id: neueZeile(), ...d, im }))] }), "Dateien abgelegt");
      if (ok && im) z.melde(`Liegt in „${pfad(ordner, im)}“. Das sieht jetzt: ${wer(vomOrdner(ordner, im))}.`);
    });
  const zeige = (d: Ablagedatei) =>
    tu(async () => {
      ongesehen?.(d.id);
      if (d.datei!.endsWith(".pdf")) return oeffneAblage(id, d.datei!);
      offen = { d, ...(await zeigeAblage(id, d.datei!)) };
      zoom = 1;
    });
  const sichere = (d: Ablagedatei) => tu(async () => (ongesehen?.(d.id), (await sichereAblage(id, d.datei!, d.name ?? "Datei"))) && z.melde("Die Kopie ist gespeichert."));
  // ---------- Ordner (0.6.23) ----------
  const sieht = (k: Kampagne | null | undefined, was: string) => {
    const d = k?.ablage?.find((x) => x.id === was);
    return d ? wer(sichtbarFuer(k?.dateiordner ?? [], d)) : wer(vomOrdner(k?.dateiordner ?? [], was));
  };
  /** Verschiebt und sagt, wer es jetzt sieht. */
  async function verschiebe(was: { art: "datei" | "ordner"; id: string; name: string }, im: string) {
    const da = was.art === "datei" ? dateien.find((d) => d.id === was.id)?.im : ordner.find((o) => o.id === was.id)?.im;
    if ((da ?? "") === im || im === was.id) return;
    if (was.art === "ordner" && im && !ziele(ordner, was.id).some((x) => x.id === im)) return z.melde(`Dorthin passt „${was.name}“ nicht. Ordner liegen höchstens ${EBENEN} Ebenen tief und nie in sich selbst.`, null, "fehler");
    const vorher = sieht(blatt!.kampagne, was.id);
    const zieh = (k: Kampagne) => (was.art === "datei" ? verschiebeDatei(k, was.id, im) : verschiebeOrdner(k, was.id, im));
    if (!(await blatt!.aendere(zieh, was.art === "datei" ? "Datei verschoben" : "Ordner verschoben"))) return;
    const jetzt = sieht(blatt!.kampagne, was.id);
    z.melde(`„${was.name}“ liegt jetzt ${im ? `in „${pfad(ordner, im)}“` : "ganz oben"}. ${jetzt === vorher ? "Wer es sieht, bleibt gleich" : "Das sieht jetzt"}: ${jetzt}.`);
  }
  async function neuerOrdner(im = "") {
    let neu = "";
    if (await blatt!.aendere((k) => { const x = legeOrdnerAn(k, "Neuer Ordner", im); neu = x.id; return x.k; }, "Ordner angelegt")) [aendert, zu] = [neu, { ...zu, [im]: false }];
  }
  const setzeOrdner = (o: Dateiordner, neu: Partial<Dateiordner>, was: string) => blatt!.aendere((k) => aendereOrdner(k, o.id, neu), was);
  async function gibOrdnerFrei(o: Dateiordner, an: boolean) {
    if (await setzeOrdner(o, { frei: an }, an ? "Ordner freigegeben" : "Ordner zurückgezogen")) z.melde(`„${o.name}“ mit allem darin sieht jetzt: ${sieht(blatt!.kampagne, o.id)}.${an ? " Auch was du später hineinlegst." : " Einzeln Freigegebenes bleibt frei."}`);
  }
  const loese = (o: Dateiordner) => blatt!.aendere((k) => loeseOrdnerAuf(k, o.id), "Ordner aufgelöst").then((ok) => ok && z.melde(`Den Ordner „${o.name}“ gibt es nicht mehr. Seine Dateien liegen jetzt ${o.im ? `in „${pfad(ordner, o.im)}“` : "ganz oben"}. Strg+Z holt ihn zurück.`));
  const wohin = (fuer?: string) => [{ wert: "", anzeige: "Ganz oben" }, ...ziele(ordner, fuer).map((x) => ({ wert: x.id, anzeige: `${"\u2003".repeat(x.tiefe)}${x.name}` }))];

  // Ziehen mit Maus und Finger. Mit der Tastatur geht es über „Liegt in“.
  type Zug = { art: "datei" | "ordner"; id: string; name: string; x: number; y: number; los: boolean; ziel: string | null };
  let zug = $state.raw<Zug | null>(null);
  let gezogen = false;
  const zielUnter = (e: PointerEvent) => document.elementFromPoint(e.clientX, e.clientY)?.closest<HTMLElement>("[data-ordnerziel]")?.dataset.ordnerziel ?? null;
  function greif(e: PointerEvent, art: Zug["art"], was: string, name: string) {
    if (e.button) return;
    gezogen = false;
    (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
    zug = { art, id: was, name, x: e.clientX, y: e.clientY, los: false, ziel: null };
  }
  function ziehe(e: PointerEvent) {
    if (!zug) return;
    if (!zug.los && Math.hypot(e.clientX - zug.x, e.clientY - zug.y) < 6) return;
    gezogen = true;
    zug = { ...zug, los: true, x: e.clientX, y: e.clientY, ziel: zielUnter(e) };
  }
  function lass() {
    const war = zug;
    zug = null;
    if (war?.los && war.ziel !== null) void verschiebe(war, war.ziel);
  }
  const setze = (d: Ablagedatei, neu: Partial<Ablagedatei>, was: string) => blatt!.aendere((x) => aendere(x, "ablage", d.id, neu), was);
</script>

<svelte:window onkeydown={bildtaste} />

{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
{#each abgelehnt as a (a)}<Hinweis art="warnung">{a}</Hinweis>{/each}
{#if blatt}
  <div class="zeile"><Knopf art="haupt" disabled={laeuft} onclick={() => lege()}>Dateien hineinlegen</Knopf><Knopf disabled={laeuft} onclick={() => neuerOrdner()}>Ordner anlegen</Knopf><span class="leise">Bilder, PDF und Text, je höchstens 10 MB. Sichtbar werden sie erst, wenn du sie freigibst.</span></div>
  {#if dateien.length > 1}
    <div class="zeile finden">
      <label><span>Suchen</span><input type="search" bind:value={suche} placeholder="Name oder Ordner …" autocomplete="off" spellcheck="false" /></label>
      <Auswahl beschriftung="Zeigen" bind:wert={() => filter, (w) => (filter = w as typeof filter)} moeglichkeiten={[{ wert: "", anzeige: "alle" }, { wert: "verborgen", anzeige: "verborgen" }, { wert: "frei", anzeige: "freigegeben" }]} />
      <span class="leise" role="status">{gezeigt.length} von {dateien.length}</span>
    </div>
  {/if}
{/if}
{#snippet griff(art: "datei" | "ordner", was: string, name: string)}
  <button type="button" class="griff" aria-label={`Verschieben: ${name}`} title="Ziehen, oder klicken und unter „Liegt in“ wählen" onpointerdown={(e) => greif(e, art, was, name)} onpointermove={ziehe} onpointerup={lass} onpointercancel={() => (zug = null)} onclick={() => !gezogen && (aendert = was)}>⠿</button>
{/snippet}

{#snippet fuerwahl(was: string, fuer: Nennung[] | undefined, setzeFuer: (fuer: Nennung[], leer: boolean) => void)}
  {#if figuren.length || sitze.length}
    <fieldset class="fuer">
      <legend>Freigabe gilt für</legend>
      <label><input type="radio" name={`fuer-${was}`} checked={!fuer?.length} onchange={() => setzeFuer([], false)} /> alle, die dabei sind</label>
      {#each [...sitze, ...figuren] as f (f.id)}
        <label><input type="checkbox" checked={!!fuer?.some((n) => n.id === f.id)} onchange={(e) => {
          const neu = e.currentTarget.checked ? [...(fuer ?? []), { id: f.id }] : (fuer ?? []).filter((n) => n.id !== f.id);
          // Ohne Haken hieße die Liste „alle“: Dann lieber gar nicht mehr freigeben.
          setzeFuer(neu.length ? neu : [{ id: f.id }], !neu.length);
        }} /> nur {f.name}</label>
      {/each}
    </fieldset>
  {/if}
{/snippet}

{#snippet liste(im: string, tiefe: number)}
  {#each darin(ordner, im).filter((o) => !gesucht || zahlIn(o)) as o (o.id)}
    {@const auf = gesucht || !zu[o.id]}
    {@const erbt = vomOrdner(ordner, o.im)}
    <section class="ordner" class:ziel={zug?.los && zug.ziel === o.id} data-ordnerziel={o.id} aria-label={`Ordner ${o.name || "Ohne Namen"}`}>
      <div class="zeile kopf">
        {#if blatt}
          {@render griff("ordner", o.id, o.name || "Ohne Namen")}
          {#if erbt === null}<Schalter beschriftung="Freigegeben" aria-label={`Freigegeben: Ordner ${o.name || "Ohne Namen"}`} bind:an={() => !!o.frei, (an) => void gibOrdnerFrei(o, an)} />{/if}
        {/if}
        <button type="button" class="klappe" aria-expanded={auf} onclick={() => (zu = { ...zu, [o.id]: auf })}><span aria-hidden="true">{auf ? "▾" : "▸"}</span> <strong>{o.name || "Ohne Namen"}</strong> <span class="leise">{zahlIn(o)} {zahlIn(o) === 1 ? "Datei" : "Dateien"}</span></button>
        {#if blatt}
          {#if erbt || o.frei}<span class="leise">sehen: {wer(vomOrdner(ordner, o.id))}{erbt ? " (über den Ordner darüber)" : ""}</span>{/if}
          <Knopf art="still" aria-expanded={aendert === o.id} aria-label={`${aendert === o.id ? "Fertig" : "Ändern"}: Ordner ${o.name || "Ohne Namen"}`} onclick={() => (aendert = aendert === o.id ? null : o.id)}>{aendert === o.id ? "Fertig" : "Ändern"}</Knopf>
        {/if}
      </div>
      {#if blatt && aendert === o.id}
        <div class="mehr">
          <Schreibfeld einzeilig beschriftung="Name des Ordners" text={o.name ?? ""} onfertig={(t) => (t.trim() ? setzeOrdner(o, { name: t.trim() }, "Ordner umbenannt") : Promise.resolve(false))} />
          <Auswahl beschriftung="Liegt in" bind:wert={() => o.im ?? "", (w) => void verschiebe({ art: "ordner", id: o.id, name: o.name || "Ohne Namen" }, w)} moeglichkeiten={wohin(o.id)} />
          {#if o.frei}{@render fuerwahl(o.id, o.fuer, (fuer, leer) => void setzeOrdner(o, leer ? { fuer, frei: false } : { fuer }, leer ? "Ordner zurückgezogen" : "Freigabe geändert"))}{/if}
          <div class="zeile">
            <Knopf disabled={laeuft} onclick={() => lege(o.id)}>Dateien in diesen Ordner legen</Knopf>
            {#if tiefe + 1 < EBENEN}<Knopf disabled={laeuft} onclick={() => neuerOrdner(o.id)}>Unterordner anlegen</Knopf>{/if}
            <Knopf art="still" onclick={() => void loese(o)}>Ordner löschen, Dateien behalten</Knopf>
          </div>
        </div>
      {/if}
      {#if auf}
        <div class="innen">{@render liste(o.id, tiefe + 1)}</div>
      {/if}
    </section>
  {/each}
  {@const hier = drin(im)}
  {#if hier.length}
    <ul>{#each hier as d (d.id)}{@render datei(d)}{/each}</ul>
  {:else if im && !darin(ordner, im).length}<p class="leise">Noch leer.</p>{/if}
{/snippet}

{#snippet datei(d: Ablagedatei)}
  {@const vomO = vomOrdner(ordner, d.im)}
  {@const jetzt = sichtbarFuer(ordner, d)}
        <li>
          {#if blatt}
            {@render griff("datei", d.id, d.name || "Datei")}
            <Schalter beschriftung="Freigegeben" aria-label={`Freigegeben: ${d.name || "Datei"}`} bind:an={() => jetzt !== null, (an) => void setze(d, schalteDatei(ordner, d, an), an ? "Datei freigegeben" : vomO ? "Datei zurückgehalten" : "Datei zurückgezogen")} />
          {/if}
          <span class="name"><strong>{d.name || "Datei"}</strong>{#if neu.includes(d.id)} <span class="neu">neu</span>{/if} <span class="leise">{groesse(d.groesse)}{d.beschreibbar ? ", zum Beschreiben" : ""}</span></span>
          <Knopf disabled={laeuft} aria-label={`Ansehen: ${d.name}`} onclick={() => zeige(d)}>{d.datei?.endsWith(".pdf") ? "Öffnen" : "Ansehen"}</Knopf>
          <Knopf art="still" disabled={laeuft} aria-label={`Kopie speichern: ${d.name}`} onclick={() => sichere(d)}>Kopie speichern</Knopf>
          {#if blatt}
            {#if d.zurueck && vomO}<span class="leise">zurückgehalten, trotz freiem Ordner</span>{:else if jetzt?.length}<span class="leise">sehen: {wer(jetzt)}</span>{:else if jetzt && vomO}<span class="leise">über den Ordner frei</span>{/if}
            <Knopf art="still" aria-expanded={aendert === d.id} onclick={() => (aendert = aendert === d.id ? null : d.id)}>{aendert === d.id ? "Fertig" : "Ändern"}</Knopf>
          {/if}
          {#if blatt && aendert === d.id}
            <div class="mehr">
              <Schreibfeld einzeilig beschriftung="Name" text={d.name ?? ""} onfertig={(t) => setze(d, { name: t.trim() }, "Datei umbenannt")} />
              <Auswahl beschriftung="Liegt in" bind:wert={() => d.im ?? "", (w) => void verschiebe({ art: "datei", id: d.id, name: d.name || "Datei" }, w)} moeglichkeiten={wohin()} />
              {#if istBild(d)}<Schalter beschriftung="Spieler dürfen darauf zeichnen und schreiben" bind:an={() => !!d.beschreibbar, (an) => void setze(d, { beschreibbar: an }, an ? "Blatt zum Beschreiben freigegeben" : "Blatt nur noch zum Ansehen")} />{/if}
              {#if d.frei || !vomO}{@render fuerwahl(d.id, d.fuer, (fuer, leer) => void setze(d, leer ? { fuer, frei: false } : { fuer }, leer ? "Datei zurückgezogen" : "Freigabe geändert"))}{:else}<p class="leise">Wer sie sieht, bestimmt der Ordner. Mit dem Schalter hältst du sie zurück.</p>{/if}
              <Knopf art="still" onclick={() => void blatt!.aendere((x) => nimm(x, "ablage", d.id), "Datei entfernt").then((ok) => ok && z.melde(`„${d.name}“ ist entfernt. Strg+Z holt sie zurück.`))}>Entfernen</Knopf>
            </div>
          {/if}
        </li>
{/snippet}

<div class="alles" class:ziel={zug?.los && zug.ziel === ""} data-ordnerziel="">
  {#if gezeigt.length || (ordner.length && !gesucht)}{@render liste("", 0)}{:else}<p class="leise">{dateien.length ? "Dazu gibt es hier keine Datei." : "Noch keine Dateien."}</p>{/if}
  {#if zug?.los}<p class="leise ablegen">Hier ablegen heißt: ganz oben, in keinem Ordner.</p>{/if}
</div>
{#if zug?.los}<div class="amZeiger" style:left={`${zug.x + 14}px`} style:top={`${zug.y + 10}px`}>{zug.name}</div>{/if}

{#if offen}
  <Fenster titel={offen.d.name || "Datei"} breit onschliessen={() => (offen = null)}>
    {#if offen.art === "bild"}
      <div class="zeile">
        <Knopf disabled={laeuft || !nachbar(-1)} onclick={() => blaettere(-1)}>Vorheriges</Knopf>
        <Knopf disabled={laeuft || !nachbar(1)} onclick={() => blaettere(1)}>Nächstes</Knopf>
        <Knopf art="still" disabled={zoom <= 1} onclick={() => (zoom = Math.max(1, zoom / 1.25))}>Kleiner</Knopf>
        <Knopf art="still" disabled={zoom >= 6} onclick={() => (zoom = Math.min(6, zoom * 1.25))}>Größer</Knopf>
        <Knopf art="still" disabled={zoom === 1} onclick={() => (zoom = 1)}>Einpassen</Knopf>
        <span class="leise">{Math.round(zoom * 100)} %, Bild {bilderNeben(offen.d).findIndex((x) => x.id === offen!.d.id) + 1} von {bilderNeben(offen.d).length}. Pfeiltasten blättern, Plus und Minus vergrößern.</span>
      </div>
      {#if offen.d.beschreibbar}{#key offen.d.id}<Blattzeichner kampagne={id} datei={offen.d.id} src={offen.inhalt} alt={offen.d.name ?? ""} {zoom} />{/key}
      {:else}<div class="lupe"><img src={offen.inhalt} alt={offen.d.name ?? ""} style:width={`${zoom * 100}%`} style:max-width="none" /></div>{/if}
    {:else}<pre>{offen.inhalt}</pre>{/if}
    {#snippet fuss()}<Knopf onclick={() => offen && sichere(offen.d)}>Kopie speichern</Knopf><Knopf art="still" onclick={() => (offen = null)}>Schließen</Knopf>{/snippet}
  </Fenster>
{/if}

<style>
  .zeile,
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  p {
    margin: 0;
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: var(--abstand-2) 0 0;
    padding: 0;
    list-style: none;
  }
  li {
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--k-linie, var(--rand));
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .alles,
  .innen {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .alles {
    margin-top: var(--abstand-3);
  }
  .innen {
    margin: var(--abstand-2) 0 0 var(--abstand-4);
  }
  .ordner {
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--k-linie, var(--rand));
    border-radius: var(--ecke-1);
  }
  .ziel {
    outline: 2px dashed var(--akzent);
    outline-offset: 2px;
  }
  .ablegen {
    padding: var(--abstand-3);
    border: var(--rahmen) dashed var(--rand);
    border-radius: var(--ecke-1);
  }
  .klappe {
    flex: 1;
    min-width: 10rem;
    min-height: var(--ziel);
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .griff {
    min-width: var(--ziel);
    min-height: var(--ziel);
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    cursor: grab;
    touch-action: none;
  }
  .neu {
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid currentColor;
    border-radius: var(--ecke-1);
    font-size: 0.85em;
  }
  .amZeiger {
    position: fixed;
    z-index: 100;
    padding: var(--abstand-1) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    pointer-events: none;
  }
  .finden {
    align-items: end;
    margin-top: var(--abstand-2);
  }
  .finden label {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .finden input {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: inherit;
    font: inherit;
  }
  .name {
    flex: 1;
    min-width: 12rem;
    overflow-wrap: anywhere;
  }
  .mehr {
    display: grid;
    flex-basis: 100%;
    grid-template-columns: repeat(auto-fit, minmax(12rem, 1fr));
    align-items: end;
    gap: var(--abstand-3);
  }
  img {
    max-width: 100%;
  }
  pre {
    margin: 0;
    font: inherit;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .lupe {
    overflow: auto;
    max-height: 75vh;
  }
  .lupe img {
    display: block;
  }
  .fuer {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1) var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    padding: var(--abstand-2) var(--abstand-3);
    margin: 0;
  }
</style>
