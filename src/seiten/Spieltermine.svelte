<script lang="ts">
  // Spieltermine (0.6.22): wann und mit wem am Tisch gespielt wird. Die
  // Spielleitung trägt sie ein, ein Spieler sieht nur die, zu denen er gehört.
  // Der Kalender der Spielwelt ist etwas anderes und steht im Wiki.
  import Schreibfeld from "../ansichten/bogen/Schreibfeld.svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { neueZeile } from "../lib/bogen";
  import { kampagnen } from "../lib/kampagnen.svelte";
  import { fehlertext, ladeAkten, speichereAkten, type Spielerwelt, type Spieltermin } from "../lib/kern";
  import { kampagnenseite } from "../lib/seiten";
  import { spielerwelt as welt } from "../lib/spielerwelt.svelte";
  import { deutscheUhr, istHeute, teile, wann } from "../lib/spieltermine";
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

  const alle = $derived(z.darfRegeln ? (da?.termine ?? []) : (welt.stand?.termine ?? []));
  const geteilt = $derived(teile(alle));
  const konten = $derived((welt.stand?.spieler ?? []).filter((s) => !s.ohne_konto).map((s) => ({ id: s.konto, name: s.name })));
  const meine = $derived([...(kampagnen.stand?.kampagnen ?? []), ...(kampagnen.stand?.sichten ?? [])]);
  const name = (id: string) => konten.find((k) => k.id === id)?.name || "ein früheres Konto";
  const kampagne = (t: Spieltermin) => meine.find((k) => k.id === t.kampagne);

  async function aendere(tu: (t: Spieltermin[]) => Spieltermin[], was: string) {
    if (!da || laeuft) return false;
    laeuft = true;
    fehler = null;
    let ok = false;
    try {
      da = await speichereAkten(da, { ...da, termine: tu(da.termine ?? []) });
      z.melde(was);
      ok = true;
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
    return ok;
  }
  const mit = (id: string, neu: Partial<Spieltermin>, was = "Spieltermin geändert.") => aendere((l) => l.map((t) => (t.id === id ? { ...t, ...neu } : t)), was);
  async function lege() {
    const id = neueZeile();
    if (await aendere((l) => [...l, { id, datum: deutscheUhr().slice(0, 10), zeit: "19:00", fuer: [] }], "Spieltermin angelegt. Noch sieht ihn nur du, bis Spieler dazugehören.")) offen = id;
  }
  /** Wer in dieser Kampagne einen Platz hat. */
  const spielerVon = (id: string) => {
    const k = kampagnen.stand?.kampagnen.find((x) => x.id === id);
    const ids = (k?.plaetze ?? []).map((p) => (p.bogen && welt.kontoVon(p.bogen)) || p.konto || "").filter((x) => konten.some((y) => y.id === x));
    return [...new Set(ids)].map((x) => ({ id: x }));
  };
  const verbinde = (t: Spieltermin, id: string) => mit(t.id, { kampagne: id, ...(id && !t.fuer?.length && { fuer: spielerVon(id) }) }, id ? "Kampagne verbunden." : "Verbindung gelöst.");
  const schalte = (t: Spieltermin, id: string) => mit(t.id, { fuer: t.fuer?.some((f) => f.id === id) ? t.fuer.filter((f) => f.id !== id) : [...(t.fuer ?? []), { id }] }, "Spieler geändert.");
</script>

{#snippet termin(t: Spieltermin)}
  {@const k = kampagne(t)}
  <li class:heute={istHeute(t)}>
    <div class="zeile">
      <div class="breit">
        <strong>{wann(t)}</strong>{#if istHeute(t)}<span class="marke">Heute</span>{/if}
        {#if t.text}<p>{t.text}</p>{/if}
        <p class="leise">{t.fuer?.length ? `Mit ${t.fuer.map((f) => name(f.id)).join(", ")}` : "Noch ohne Spieler, nur du siehst ihn"}</p>
      </div>
      {#if k}<Knopf onclick={() => z.flaeche.zeige(kampagnenseite(k.id))}>Zu „{k.name || "Ohne Namen"}“</Knopf>{/if}
      {#if z.darfRegeln}<Knopf art="still" aria-expanded={offen === t.id} onclick={() => (offen = offen === t.id ? null : t.id)}>{offen === t.id ? "Fertig" : "Ändern"}</Knopf>{/if}
    </div>
    {#if z.darfRegeln && offen === t.id}
      <div class="form">
        <div class="zeile">
          <label>Tag <input type="date" value={t.datum ?? ""} onchange={(e) => void mit(t.id, { datum: e.currentTarget.value })} /></label>
          <label>Beginn, deutsche Zeit <input type="time" value={t.zeit ?? ""} onchange={(e) => void mit(t.id, { zeit: e.currentTarget.value.slice(0, 5) })} /></label>
          <Auswahl nebenbei beschriftung="Kampagne" moeglichkeiten={[{ wert: "", anzeige: "Keine" }, ...(kampagnen.stand?.kampagnen ?? []).map((x) => ({ wert: x.id, anzeige: x.name || "Ohne Namen" }))]} bind:wert={() => t.kampagne ?? "", (id) => void verbinde(t, id)} />
        </div>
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
  <header><h1>Spieltermine</h1>{#if z.darfRegeln}<Knopf art="haupt" disabled={!da || laeuft} onclick={lege}>Neuer Spieltermin</Knopf>{/if}</header>
  <p class="leise">Wann ihr euch zum Spielen trefft, in deutscher Zeit. Der Kalender der Spielwelt steht im Wiki.</p>
  {#if fehler ?? welt.fehler}<Hinweis art="fehler">{fehler ?? welt.fehler}</Hinweis>{/if}
  {#if geteilt.kommend.length}<ul aria-label="Kommende Spieltermine">{#each geteilt.kommend as t (t.id)}{@render termin(t)}{/each}</ul>
  {:else if z.darfRegeln ? da : welt.stand}<p>Es steht kein Spieltermin an.</p>{/if}
  {#if geteilt.vorbei.length}
    <details><summary>{geteilt.vorbei.length === 1 ? "Ein vergangener Termin" : `${geteilt.vorbei.length} vergangene Termine`}</summary><ul aria-label="Vergangene Spieltermine">{#each geteilt.vorbei as t (t.id)}{@render termin(t)}{/each}</ul></details>
  {/if}
</div>

<style>
  .seite,
  .form,
  ul {
    display: grid;
    gap: var(--abstand-3);
  }
  .seite {
    padding: var(--abstand-4);
  }
  header,
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-4);
  }
  header {
    justify-content: space-between;
  }
  h1,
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
  .form {
    margin-top: var(--abstand-3);
    padding-top: var(--abstand-3);
    border-top: var(--rahmen) solid var(--rand);
  }
  fieldset {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-4);
    margin: 0;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  fieldset label {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-1);
    min-height: var(--ziel);
  }
  input[type="date"],
  input[type="time"] {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
    color: var(--text);
    font: inherit;
  }
  .form .zeile {
    align-items: end;
  }
  .form .zeile label {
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
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
