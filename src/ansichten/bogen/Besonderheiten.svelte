<script lang="ts">
  // Der Reiter „Besonderheiten“ (0.6.6): eigene Boni und Mali mit einem Grund,
  // etwa ein steifes Bein. Erst die Gruppe wählen, dann den Wert. Seit 0.6.21
  // auch Skills. Sie zählen bei keiner Grenze mit.
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { besonderheiten, nimmBesonderheit, schalteBesonderheit, setzeBesonderheit, wertDer, zeileAus, zielVon, type Besonderheit, type Zeile } from "../../lib/besonderheit";
  import { abweichungssatz, neueZeile, zurWahl } from "../../lib/bogen";
  import { regelnFuer } from "../../lib/kampagne";
  import { kampagnen } from "../../lib/kampagnen.svelte";
  import { gruppenname, nameVon } from "../../lib/regelwerk";
  import Auswahl from "../../design/Auswahl.svelte";
  import Regelkurz from "./Regelkurz.svelte";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Wirkungswahl from "./Wirkungswahl.svelte";

  let { blatt }: { blatt: Bogenblatt } = $props();
  const z = holeZustand();
  const alle = $derived(blatt.bogen ? besonderheiten(blatt.bogen) : []);
  const name = (ziel: string | undefined) => zielVon(ziel, blatt.rechnung, buch.finde);

  $effect(() => kampagnen.oeffne());
  /** Nur was er kennen und wählen darf: Der Rest steht bei Spielern gar nicht in den Regeln. */
  const skills = $derived(zurWahl(regelnFuer(buch.eintraege, blatt.bogen?.art === "baukasten" ? null : kampagnen.regeln(blatt.bogen?.kampagnen)), "skill").slice().sort((x, y) => x.name.localeCompare(y.name, "de")));
  /** Was gerade bearbeitet wird. */
  let offen = $state<{ id: string; neu: boolean; grund: string; zeilen: Zeile[]; skills: string[] } | null>(null);
  const bereit = $derived(!!offen?.grund.trim() && offen.zeilen.length + offen.skills.length > 0 && offen.zeilen.every((x) => wertDer(x) !== null));

  function beginne(b?: Besonderheit) {
    offen = b ? { id: b.id, neu: false, grund: b.grund, zeilen: b.teile.map(zeileAus), skills: b.skills.map((w) => w.vorlage ?? "").filter(Boolean) } : { id: neueZeile(), neu: true, grund: "", zeilen: [], skills: [] };
  }
  async function sichere(e: SubmitEvent) {
    e.preventDefault();
    if (!offen || !bereit) return;
    const s = $state.snapshot(offen);
    if (await blatt.aendere((b) => setzeBesonderheit(b, s.id, s.grund, s.zeilen, z.darfRegeln ? "spielleitung" : "", s.skills, blatt.rechnung?.level ?? 0), `Besonderheit „${s.grund.trim()}“ ${s.neu ? "eingetragen" : "geändert"}`)) offen = null;
  }
</script>

{#each alle as b (b.id)}
  <article class:aus={b.ruht}>
    <div class="was">
      <h3>{b.grund || "Ohne Grund"}{#if b.ruht}<span class="leise"> (ausgeschaltet)</span>{/if}</h3>
      <ul>
        {#each b.teile as a (a.id)}<li>{name(a.ziel)} <strong>{abweichungssatz(a)}</strong>{#if a.ruht && !b.ruht}<span class="leise"> (ruht)</span>{/if}</li>{/each}
        {#each b.skills as w (w.id)}<li>Skill <strong>{nameVon(w.vorlage, buch.finde)}</strong></li>{/each}
      </ul>
    </div>
    <div class="knoepfe">
      <Knopf art="still" aria-label={`„${b.grund}“ ${b.ruht ? "einschalten" : "ausschalten"}`} onclick={() => blatt.aendere((x) => schalteBesonderheit(x, b.id, !b.ruht), `Besonderheit „${b.grund}“ ${b.ruht ? "eingeschaltet" : "ausgeschaltet"}`)}>{b.ruht ? "Einschalten" : "Ausschalten"}</Knopf>
      <Knopf art="still" aria-label={`„${b.grund}“ ändern`} onclick={() => beginne(b)}>Ändern</Knopf>
      <Knopf art="still" aria-label={`„${b.grund}“ wegnehmen`} onclick={async () => { if ((await blatt.aendere((x) => nimmBesonderheit(x, b.id), `Besonderheit „${b.grund}“ weggenommen`)) && offen?.id === b.id) offen = null; }}>Wegnehmen</Knopf>
    </div>
  </article>
{:else}
  {#if !offen}<p class="leise">Was diesen Charakter besonders macht und nicht in den Regeln steht: eine alte Verletzung, ein Segen, ein Fluch. Eine Besonderheit kann mehrere Werte auf einmal ändern und auch Skills geben.</p>{/if}
{/each}

{#if offen}
  <form onsubmit={sichere} aria-label={offen.neu ? "Neue Besonderheit" : "Besonderheit ändern"}>
    <Textfeld beschriftung="Begründung (nötig)" bind:wert={offen.grund} maxlength={200} placeholder="Steifes Bein seit der Kindheit" />
    <Wirkungswahl {blatt} bind:zeilen={offen.zeilen} frage="Welchen Wert soll sie ändern?" />
    <section class="skills" aria-label="Skills dieser Besonderheit">
      {#each offen.skills as s (s)}
        {@const e = buch.finde(s)}
        <details>
          <summary>Skill <strong>{nameVon(s, buch.finde)}</strong> <Knopf art="still" aria-label={`Skill „${nameVon(s, buch.finde)}“ weglassen`} onclick={(x: MouseEvent) => (x.preventDefault(), (offen!.skills = offen!.skills.filter((y) => y !== s)))}>Weg</Knopf></summary>
          {#if e}<Regelkurz eintrag={e} />{/if}
        </details>
      {/each}
      <Auswahl nebenbei beschriftung="Skill dazugeben (freiwillig)" bind:wert={() => "", (s) => { if (s) offen!.skills = [...offen!.skills, s]; }} moeglichkeiten={[{ wert: "", anzeige: "Aussuchen …" }, ...skills.filter((e) => !offen!.skills.includes(e.id)).map((e) => ({ wert: e.id, anzeige: [e.name, gruppenname(e.gruppe, buch.finde)].filter(Boolean).join(" · ") }))]} />
      <p class="leise">Ein Skill wirkt wie ein gewählter, zählt aber bei keiner Grenze mit. Hat dein Charakter ihn schon, wirkt er trotzdem nur einmal.</p>
    </section>
    {#if blatt.bogen?.uebernommen?.length}<p class="leise">Zahlen aus dem alten Bogen folgen einem geänderten Grundwert nicht von selbst. Nimm sie hier einzeln dazu.</p>{/if}
    <div class="knoepfe">
      <Knopf art="haupt" type="submit" disabled={!bereit}>{offen.neu ? "Eintragen" : "Speichern"}</Knopf>
      <Knopf art="still" onclick={() => (offen = null)}>Abbrechen</Knopf>
    </div>
  </form>
{:else}
  <div><Knopf onclick={() => beginne()}>Neue Besonderheit</Knopf></div>
{/if}

<style>
  article {
    display: flex;
    flex-wrap: wrap;
    align-items: start;
    justify-content: space-between;
    gap: var(--abstand-2);
    padding: var(--abstand-2) 0;
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .aus .was {
    opacity: 0.7;
  }
  .was {
    flex: 1 1 14rem;
    min-width: 0;
  }
  h3,
  p {
    margin: 0;
  }
  h3 {
    font-size: var(--text-gross);
    overflow-wrap: anywhere;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .was ul {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1) var(--abstand-4);
  }
  form {
    display: grid;
    gap: var(--abstand-3);
    padding: var(--abstand-3) 0;
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
</style>
