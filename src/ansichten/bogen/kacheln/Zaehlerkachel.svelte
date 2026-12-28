<script lang="ts">
  // Alles, was man mitzählt (0.6.7): Anker, eigene Kraftquellen, Tage.
  import Knopf from "../../../design/Knopf.svelte";
  import Textfeld from "../../../design/Textfeld.svelte";
  import { neueZeile } from "../../../lib/bogen";
  import type { Bogenblatt } from "../../../lib/bogenblatt.svelte";
  import type { Bogenseite, Kachelzeile } from "../../../lib/kern";
  import { aendereSeite } from "../../../lib/mappen";
  import { hoechstwertNachFormel } from "../../../lib/formeln";
  import { liesZahl, wertVonBruch, zahl } from "../../../lib/regelwerk";
  import Vorrat from "../Vorrat.svelte";

  let { blatt, seite }: { blatt: Bogenblatt; seite: Bogenseite } = $props();
  const alle = $derived(seite.zeilen ?? []);
  let offen = $state<{ id: string; name: string; hoechstens: string } | null>(null);
  const setze = (wie: (z: Kachelzeile[]) => Kachelzeile[], was: string) => blatt.aendere((b) => aendereSeite(b, seite.id, { zeilen: wie(b.seiten?.find((s) => s.id === seite.id)?.zeilen ?? []) }), was);
  const ganz = (b: Kachelzeile["aktuell"]) => (b === undefined || b === null ? null : Math.round(wertVonBruch(b)));
  const gut = $derived(!!offen?.name.trim() && (!offen.hoechstens.trim() || liesZahl(offen.hoechstens) !== null));
  async function sichere(e: SubmitEvent) {
    e.preventDefault();
    if (!offen || !gut) return;
    const { id, name, hoechstens } = offen;
    const h = hoechstens.trim() ? liesZahl(hoechstens) : null;
    const neu = (x?: Kachelzeile): Kachelzeile => ({ ...x, id: id || neueZeile(), name: name.trim(), hoechstens: h, aktuell: x?.aktuell ?? h ?? 0 });
    if (await setze((l) => (id ? l.map((x) => (x.id === id ? neu(x) : x)) : [...l, neu()]), `Zähler „${name.trim()}“ ${id ? "geändert" : "eingetragen"}`)) offen = null;
  }
</script>

<div class="alle">
  {#each alle as x (x.id)}
    <div class="eins">
      <Vorrat name={x.name || "Zähler"} aktuell={ganz(x.aktuell) ?? 0} hoechstens={hoechstwertNachFormel(blatt.rechnung, seite.id, x.id) ?? ganz(x.hoechstens)} onsetze={(n) => setze((l) => l.map((y) => (y.id === x.id ? { ...y, aktuell: n } : y)), `${x.name} geändert`)} />
      <Knopf art="still" aria-label={`Zähler „${x.name}“ ändern`} onclick={() => (offen = { id: x.id, name: x.name ?? "", hoechstens: x.hoechstens === undefined || x.hoechstens === null ? "" : zahl(x.hoechstens) })}>Ändern</Knopf>
    </div>
  {:else}{#if !offen}<p class="leise">Noch kein Zähler.</p>{/if}{/each}
</div>
{#if offen}
  <form onsubmit={sichere}>
    <Textfeld beschriftung="Was zählst du?" bind:wert={offen.name} maxlength={60} />
    <Textfeld beschriftung="Höchstens (freiwillig)" bind:wert={offen.hoechstens} inputmode="numeric" />
    {#if offen.id && hoechstwertNachFormel(blatt.rechnung, seite.id, offen.id) !== null}<p class="leise">Der Höchstwert kommt gerade aus einer eigenen Formel ({hoechstwertNachFormel(blatt.rechnung, seite.id, offen.id)}). Du findest sie unter „Besonderheiten“.</p>{:else if offen.id}<p class="leise">Soll der Höchstwert mit dem Level steigen? Leg unter „Besonderheiten“ eine eigene Formel dafür an.</p>{/if}
    <div class="knoepfe">
      <Knopf art="haupt" type="submit" disabled={!gut}>{offen.id ? "Speichern" : "Eintragen"}</Knopf>
      <Knopf art="still" onclick={() => (offen = null)}>Abbrechen</Knopf>
      {#if offen.id}<Knopf art="still" onclick={async () => { const { id, name } = offen!; if (await setze((l) => l.filter((x) => x.id !== id), `Zähler „${name}“ weggenommen`)) offen = null; }}>Wegnehmen</Knopf>{/if}
    </div>
  </form>
{:else}<div><Knopf onclick={() => (offen = { id: "", name: "", hoechstens: "" })}>Zähler eintragen</Knopf></div>{/if}

<style>
  .alle,
  form {
    display: grid;
    gap: var(--abstand-2);
    margin-bottom: var(--abstand-2);
  }
  .eins,
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  p {
    margin: 0;
  }
</style>
