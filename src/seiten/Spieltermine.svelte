<script lang="ts">
  // Spieltermine (0.6.22): wann und mit wem am Tisch gespielt wird. Die
  // Spielleitung trägt sie ein, ein Spieler sieht nur die, zu denen er gehört.
  // Der Kalender der Spielwelt ist etwas anderes und steht im Wiki.
  import Monatsuebersicht from "../ansichten/Monatsuebersicht.svelte";
  import Serienabend from "../ansichten/Serienabend.svelte";
  import Schreibfeld from "../ansichten/bogen/Schreibfeld.svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { neueZeile } from "../lib/bogen";
  import { kampagnen } from "../lib/kampagnen.svelte";
  import { fehlertext, ladeAkten, speichereAkten, type Spielerwelt, type Spielserie, type Spieltermin } from "../lib/kern";
  import { kampagnenseite } from "../lib/seiten";
  import { spielerwelt as welt } from "../lib/spielerwelt.svelte";
  import { abendeZwischen, abHier, alsSerie, endetVor, heute, istHeute, nurDieser, plusMonate, regeltag, rhythmus, tageIm, tagname, teile, wann } from "../lib/spieltermine";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  $effect(() => welt.oeffne());
  $effect(() => kampagnen.oeffne());
  let da = $state.raw<Spielerwelt | null>(null);
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  let offen = $state<string | null>(null);
  let fragt = $state<string | null>(null);
  if (z.darfRegeln) ladeAkten().then((w) => (da = w), (e) => (fehler = fehlertext(e)));

  // Die Spielleitung rechnet die Abende ihrer Serien selbst aus, beim Blättern
  // für jeden Monat. Zu einem Spieler kommen sie fertig (0.6.27).
  let monat = $state(heute().slice(0, 7));
  let tag = $state(heute());
  const serien = $derived(z.darfRegeln ? (da?.serien ?? []) : []);
  const abende = (von: string, bis: string) => serien.flatMap((s) => abendeZwischen(s, von, bis));
  const einzelne = $derived<Spieltermin[]>(z.darfRegeln ? (da?.termine ?? []) : [...(welt.stand?.termine ?? []), ...(welt.stand?.ausgefallen ?? []).map((t) => ({ ...t, aus: true }))]);
  const alle = $derived([...einzelne, ...abende(`${plusMonate(heute().slice(0, 7), -3)}-01`, `${plusMonate(heute().slice(0, 7), 24)}-28`)]);
  const geteilt = $derived(teile(alle));
  const imMonat = $derived([...einzelne.filter((t) => t.datum?.startsWith(monat)), ...abende(`${monat}-01`, `${monat}-${tageIm(monat)}`)].sort((a, b) => (a.zeit || "99").localeCompare(b.zeit || "99")));
  const amTag = $derived(imMonat.filter((t) => t.datum === tag));
  const serieVon = (t: Spieltermin) => serien.find((s) => s.id === t.serie);
  const titel = (t: Spieltermin) => kampagne(t)?.name || t.text || "Spieltermin";
  function zeigeTag(t: string) {
    tag = t;
    monat = t.slice(0, 7);
  }
  function zeigeMonat(m: string) {
    monat = m;
    tag = heute().startsWith(m) ? heute() : `${m}-01`;
  }
  const konten = $derived((welt.stand?.spieler ?? []).filter((s) => !s.ohne_konto).map((s) => ({ id: s.konto, name: s.name })));
  const meine = $derived([...(kampagnen.stand?.kampagnen ?? []), ...(kampagnen.stand?.sichten ?? [])]);
  const name = (id: string) => konten.find((k) => k.id === id)?.name || "ein früheres Konto";
  const kampagne = (t: Spieltermin) => meine.find((k) => k.id === t.kampagne);

  const aendere = (tu: (t: Spieltermin[]) => Spieltermin[], was: string) => sichere((w) => ({ termine: tu(w.termine ?? []) }), was);
  /** Ersetzt eine Serie durch keine, eine oder zwei. */
  const serieAls = (s: Spielserie, neu: Spielserie[], was: string) => sichere((w) => ({ serien: (w.serien ?? []).flatMap((x) => (x.id === s.id ? neu : [x])) }), was).then((ok) => ok && (offen = null));
  async function sichere(tu: (w: Spielerwelt) => Partial<Spielerwelt>, was: string) {
    if (!da || laeuft) return false;
    laeuft = true;
    fehler = null;
    let ok = false;
    try {
      da = await speichereAkten(da, { ...da, ...tu(da) });
      z.melde(was);
      ok = true;
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
    return ok;
  }
  const mit = (id: string, neu: Partial<Spieltermin>, was = "Spieltermin geändert.") => aendere((l) => l.map((t) => (t.id === id ? { ...t, ...neu } : t)), was);
  async function verlege(t: Spieltermin, datum: string, wo: string) {
    if (!(await mit(t.id, { datum }))) return;
    if (datum) zeigeTag(datum);
    // Ohne Tag steht er nur noch in der Liste.
    else if (wo === "tag") offen = `liste ${t.id}`;
  }
  const wiederhole = async (t: Spieltermin, takt: number, wo: string) => {
    const s = alsSerie(t, takt, neueZeile());
    if (await sichere((w) => ({ termine: (w.termine ?? []).filter((x) => x.id !== t.id), serien: [...(w.serien ?? []), s] }), `Wiederholt sich jetzt ${rhythmus(s)}.`)) offen = `${wo} ${s.id}:${t.datum}`;
  };
  async function lege(datum: string) {
    const id = neueZeile();
    if (await aendere((l) => [...l, { id, datum, zeit: "19:00", fuer: [] }], "Spieltermin angelegt. Noch sieht ihn nur du, bis Spieler dazugehören.")) {
      zeigeTag(datum);
      offen = `tag ${id}`;
    }
  }
  /** Wer in dieser Kampagne einen Platz hat. */
  const spielerVon = (id: string) => {
    const k = kampagnen.stand?.kampagnen.find((x) => x.id === id);
    const ids = (k?.plaetze ?? []).map((p) => (p.bogen && welt.kontoVon(p.bogen)) || p.konto || "").filter((x) => konten.some((y) => y.id === x));
    return [...new Set(ids)].map((x) => ({ id: x }));
  };
  const auswahl = $derived((kampagnen.stand?.kampagnen ?? []).map((x) => ({ wert: x.id, anzeige: x.name || "Ohne Namen" })));
  const verbinde = (t: Spieltermin, id: string) => mit(t.id, { kampagne: id, ...(id && !t.fuer?.length && { fuer: spielerVon(id) }) }, id ? "Kampagne verbunden." : "Verbindung gelöst.");
  const schalte = (t: Spieltermin, id: string) => mit(t.id, { fuer: t.fuer?.some((f) => f.id === id) ? t.fuer.filter((f) => f.id !== id) : [...(t.fuer ?? []), { id }] }, "Spieler geändert.");
</script>

{#snippet termin(t: Spieltermin, wo: string)}
  {@const k = kampagne(t)}
  {@const hier = `${wo} ${t.id}`}
  {@const s = serieVon(t)}
  <li class:heute={istHeute(t)} class:aus={t.aus}>
    <div class="zeile">
      <div class="breit">
        {#if t.aus}<strong><s>{wann(t)}</s></strong><span class="marke still">Fällt aus</span>{:else}<strong>{wann(t)}</strong>{/if}{#if istHeute(t)}<span class="marke">Heute</span>{/if}
        {#if t.text}<p>{t.text}</p>{/if}
        {#if s}<p class="leise">Wiederholt sich {rhythmus(s)}{s.bis ? `, längstens bis ${tagname(s.bis)}` : ""}</p>{:else if t.serie}<p class="leise">Wiederholt sich</p>{/if}
        <p class="leise">{t.fuer?.length ? `Mit ${t.fuer.map((f) => name(f.id)).join(", ")}` : "Noch ohne Spieler, nur du siehst ihn"}</p>
      </div>
      {#if k}<Knopf onclick={() => z.flaeche.zeige(kampagnenseite(k.id))}>Zu „{k.name || "Ohne Namen"}“</Knopf>{/if}
      {#if z.darfRegeln}<Knopf art="still" aria-expanded={offen === hier} onclick={() => (offen = offen === hier ? null : hier)}>{offen === hier ? "Fertig" : "Ändern"}</Knopf>{/if}
    </div>
    {#if s && offen === hier}
      <Serienabend {t} serie={s} {konten} {laeuft} kampagnen={auswahl}
        nur={(neu, was) => { void serieAls(s, [nurDieser(s, t, neu)], was).then(() => neu.datum && zeigeTag(neu.datum)); }}
        abHier={(neu) => { void serieAls(s, abHier(s, t, neu, neueZeile()), "Geändert ab diesem Abend. Alles davor bleibt.").then(() => neu.datum && zeigeTag(neu.datum)); }}
        endet={(mitDiesem) => void serieAls(s, mitDiesem ? [{ ...s, bis: regeltag(t), abende: (s.abende ?? []).filter((a) => a.id <= regeltag(t)) }] : endetVor(s, t), mitDiesem ? "Das ist jetzt der letzte Abend der Serie." : "Die Serie ist beendet. Alles davor bleibt.")} />
    {:else if z.darfRegeln && !t.serie && offen === hier}
      <div class="form">
        <div class="zeile">
          <label>Tag <input type="date" value={t.datum ?? ""} onchange={(e) => void verlege(t, e.currentTarget.value, wo)} /></label>
          <label>Beginn, deutsche Zeit <input type="time" value={t.zeit ?? ""} onchange={(e) => void mit(t.id, { zeit: e.currentTarget.value.slice(0, 5) })} /></label>
          <Auswahl nebenbei beschriftung="Kampagne" moeglichkeiten={[{ wert: "", anzeige: "Keine" }, ...auswahl]} bind:wert={() => t.kampagne ?? "", (id) => void verbinde(t, id)} />
        </div>
        {#if t.datum && t.datum >= heute()}
          <Auswahl nebenbei beschriftung="Wiederholen" moeglichkeiten={[{ wert: "", anzeige: "Nicht" }, { wert: "1", anzeige: "Jede Woche" }, { wert: "2", anzeige: "Alle zwei Wochen" }]} bind:wert={() => "", (v) => v && void wiederhole(t, Number(v), wo)} />
        {/if}
        <Schreibfeld einzeilig beschriftung="Text, freiwillig" text={t.text ?? ""} onfertig={(x: string) => mit(t.id, { text: x.trim() })} />
        <fieldset>
          <legend>Wer dabei ist. Nur diese Spieler und du sehen den Termin.</legend>
          {#each konten as s (s.id)}<label><input type="checkbox" checked={!!t.fuer?.some((f) => f.id === s.id)} disabled={laeuft} onchange={() => void schalte(t, s.id)} /> {s.name}</label>{:else}<p class="leise">Es gibt noch keine Spielerkonten.</p>{/each}
        </fieldset>
        <div class="zeile">
          {#if fragt === t.id}<span>Diesen Termin löschen? Das lässt sich nicht zurücknehmen.</span><Knopf art="gefahr" disabled={laeuft} onclick={() => { fragt = null; void aendere((l) => l.filter((x) => x.id !== t.id), "Spieltermin gelöscht."); }}>Löschen</Knopf><Knopf onclick={() => (fragt = null)}>Behalten</Knopf>
          {:else}<Knopf art="still" onclick={() => (fragt = t.id)}>Termin löschen …</Knopf>{/if}
        </div>
      </div>
    {/if}
  </li>
{/snippet}

<div class="seite">
  <header><h1>Spieltermine</h1>{#if z.darfRegeln}<Knopf art="haupt" disabled={!da || laeuft} onclick={() => lege(heute())}>Neuer Spieltermin</Knopf>{/if}</header>
  <p class="leise">Wann ihr euch zum Spielen trefft, in deutscher Zeit. Der Kalender der Spielwelt steht im Wiki.</p>
  {#if fehler ?? welt.fehler}<Hinweis art="fehler">{fehler ?? welt.fehler}</Hinweis>{/if}
  <Monatsuebersicht {monat} {tag} termine={imMonat} {titel} onmonat={zeigeMonat} ontag={zeigeTag} />
  <section class="tag" aria-label="Der gewählte Tag">
    <h2>{tagname(tag)}</h2>
    {#if amTag.length}<ul>{#each amTag as t (t.id)}{@render termin(t, "tag")}{/each}</ul>{:else}<p class="leise">An diesem Tag steht kein Spieltermin.</p>{/if}
    {#if z.darfRegeln}<Knopf disabled={!da || laeuft} onclick={() => lege(tag)}>{amTag.length ? "Weiterer Spieltermin an diesem Tag" : "Spieltermin an diesem Tag"}</Knopf>{/if}
  </section>
  <h2>Was ansteht</h2>
  {#if geteilt.kommend.length}<ul aria-label="Kommende Spieltermine">{#each geteilt.kommend as t (t.id)}{@render termin(t, "liste")}{/each}</ul>
  {:else if z.darfRegeln ? da : welt.stand}<p>Es steht kein Spieltermin an.</p>{/if}
  {#if geteilt.vorbei.length}
    <details><summary>{geteilt.vorbei.length === 1 ? "Ein vergangener Termin" : `${geteilt.vorbei.length} vergangene Termine`}</summary><ul aria-label="Vergangene Spieltermine">{#each geteilt.vorbei as t (t.id)}{@render termin(t, "liste")}{/each}</ul></details>
  {/if}
</div>

<style>
  .seite,
  .tag,
  .seite :global(.form),
  ul {
    display: grid;
    gap: var(--abstand-3);
  }
  .seite {
    padding: var(--abstand-4);
  }
  header,
  .seite :global(.zeile) {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-4);
  }
  header {
    justify-content: space-between;
  }
  h1,
  h2,
  .seite :global(.form p),
  p,
  ul {
    margin: 0;
  }
  ul {
    padding: 0;
    list-style: none;
  }
  li {
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-left-width: 5px;
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
  }
  h2 {
    font-size: var(--text-gross);
  }
  .tag {
    justify-items: start;
  }
  .tag ul {
    width: 100%;
  }
  li.aus {
    border-style: dashed;
  }
  .marke.still {
    color: var(--text-leise);
  }
  li.heute {
    border-left-color: var(--akzent);
  }
  .breit {
    flex: 1;
    min-width: 14rem;
    overflow-wrap: anywhere;
  }
  .marke {
    margin-left: var(--abstand-2);
    color: var(--akzent);
    font-weight: 700;
  }
  .seite :global(.form) {
    margin-top: var(--abstand-3);
    padding-top: var(--abstand-3);
    border-top: var(--rahmen) solid var(--rand);
  }
  .seite :global(fieldset) {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-4);
    margin: 0;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .seite :global(fieldset label) {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-1);
    min-height: var(--ziel);
  }
  .seite :global(.form input:is([type="date"], [type="time"], [type="text"])) {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
    color: var(--text);
    font: inherit;
  }
  .seite :global(.form .zeile) {
    align-items: end;
  }
  .seite :global(.form .zeile label),
  .seite :global(.form .lang) {
    display: grid;
    gap: var(--abstand-1);
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  summary {
    min-height: var(--ziel);
    line-height: var(--ziel);
    cursor: pointer;
  }
  .seite :global(.leise) {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
