<script lang="ts">
  // Eine Tabelle mit eigenen Spalten (0.6.7), etwa Sprachen oder Rezepte.
  import Knopf from "../../../design/Knopf.svelte";
  import Textfeld from "../../../design/Textfeld.svelte";
  import { neueZeile } from "../../../lib/bogen";
  import type { Bogenblatt } from "../../../lib/bogenblatt.svelte";
  import type { Bogenseite, Kachelzeile } from "../../../lib/kern";
  import { aendereSeite, reihe } from "../../../lib/mappen";
  import Reihenknoepfe from "../../Reihenknoepfe.svelte";

  let { blatt, seite }: { blatt: Bogenblatt; seite: Bogenseite } = $props();
  const spalten = $derived(seite.spalten?.length ? seite.spalten : ["Name"]);
  const zeilen = $derived(seite.zeilen ?? []);
  let offen = $state<{ id: string; felder: Record<string, string> } | null>(null);
  /** Je Spalte ihr alter und ihr neuer Name. Eine neue hat keinen alten. */
  let umbau = $state<{ alt: string; neu: string }[] | null>(null);
  const setze = (wie: (z: Kachelzeile[]) => Kachelzeile[], was: string) => blatt.aendere((b) => aendereSeite(b, seite.id, { zeilen: wie(b.seiten?.find((s) => s.id === seite.id)?.zeilen ?? []) }), was);
  async function sichere(e: SubmitEvent) {
    e.preventDefault();
    if (!offen) return;
    const { id, felder } = $state.snapshot(offen);
    if (await setze((l) => (id ? l.map((x) => (x.id === id ? { ...x, felder: { ...x.felder, ...felder } } : x)) : [...l, { id: neueZeile(), felder }]), id ? "Zeile geändert" : "Zeile eingetragen")) offen = null;
  }
  const namen = $derived((umbau ?? []).map((u) => u.neu.trim()));
  const gut = $derived(namen.length > 0 && namen.every(Boolean) && new Set(namen).size === namen.length);
  async function bauUm() {
    const u = $state.snapshot(umbau)!;
    const um = (f: Record<string, string> = {}) => ({ ...Object.fromEntries(Object.entries(f).filter(([k]) => !spalten.includes(k))), ...Object.fromEntries(u.map((x) => [x.neu.trim(), (x.alt && f[x.alt]) || ""])) });
    if (await blatt.aendere((b) => aendereSeite(b, seite.id, { spalten: u.map((x) => x.neu.trim()), zeilen: (b.seiten?.find((s) => s.id === seite.id)?.zeilen ?? []).map((z) => ({ ...z, felder: um(z.felder) })) }), "Spalten geändert")) umbau = null;
  }
</script>

{#if zeilen.length}
  <div class="rollt">
    <table>
      <thead><tr>{#each spalten as s (s)}<th scope="col">{s}</th>{/each}<th><span class="unsichtbar">Zeile ändern</span></th></tr></thead>
      <tbody>
        {#each zeilen as x (x.id)}
          <tr>
            {#each spalten as s (s)}<td>{x.felder?.[s] ?? ""}</td>{/each}
            <td class="tun"><Knopf art="still" aria-label={`Zeile „${x.felder?.[spalten[0]] ?? ""}“ ändern`} onclick={() => (offen = { id: x.id, felder: Object.fromEntries(spalten.map((s) => [s, x.felder?.[s] ?? ""])) })}>Ändern</Knopf>{#if zeilen.length > 1}<Reihenknoepfe liste={zeilen.map((y) => y.id)} eintrag={x.id} name={x.felder?.[spalten[0]] ?? "Zeile"} onvor={(vor) => setze((l) => reihe(l, x.id, vor), "Reihenfolge geändert")} />{/if}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
{:else if !offen}<p class="leise">Noch leer.</p>{/if}
{#if offen}
  <form onsubmit={sichere}>
    {#each spalten as s (s)}<Textfeld beschriftung={s} bind:wert={() => offen!.felder[s] ?? "", (w) => (offen!.felder[s] = w)} maxlength={500} />{/each}
    <div class="knoepfe">
      <Knopf art="haupt" type="submit" disabled={!Object.values(offen.felder).some((w) => w.trim())}>{offen.id ? "Speichern" : "Eintragen"}</Knopf>
      <Knopf art="still" onclick={() => (offen = null)}>Abbrechen</Knopf>
      {#if offen.id}<Knopf art="still" onclick={async () => { const id = offen!.id; if (await setze((l) => l.filter((x) => x.id !== id), "Zeile weggenommen")) offen = null; }}>Wegnehmen</Knopf>{/if}
    </div>
  </form>
{:else if umbau}
  <div class="umbau">
    {#each umbau as u, i (i)}
      <div class="knoepfe"><Textfeld beschriftung={`${i + 1}. Spalte`} bind:wert={u.neu} maxlength={40} />{#if umbau.length > 1}<Knopf art="still" aria-label={`Spalte „${u.neu}“ wegnehmen`} onclick={() => (umbau = umbau!.filter((x) => x !== u))}>Weg</Knopf>{/if}</div>
    {/each}
    {#if umbau.length < 6}<div><Knopf onclick={() => umbau!.push({ alt: "", neu: "" })}>Spalte dazu</Knopf></div>{/if}
    {#if zeilen.length && spalten.some((s) => !umbau!.some((u) => u.alt === s))}<p class="leise">Mit einer Spalte geht auch weg, was darin steht. Strg+Z holt es zurück.</p>{/if}
    <div class="knoepfe"><Knopf art="haupt" disabled={!gut} onclick={bauUm}>Speichern</Knopf><Knopf art="still" onclick={() => (umbau = null)}>Abbrechen</Knopf></div>
  </div>
{:else}
  <div class="knoepfe"><Knopf onclick={() => (offen = { id: "", felder: {} })}>Zeile eintragen</Knopf><Knopf art="still" onclick={() => (umbau = spalten.map((s) => ({ alt: s, neu: s })))}>Spalten ändern</Knopf></div>
{/if}

<style>
  .rollt {
    overflow-x: auto;
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th,
  td {
    padding: var(--abstand-1);
    border-bottom: var(--rahmen) solid var(--rand);
    text-align: left;
    vertical-align: top;
    overflow-wrap: anywhere;
  }
  .tun {
    width: 1%;
    white-space: nowrap;
  }
  form,
  .umbau {
    display: grid;
    gap: var(--abstand-2);
    padding: var(--abstand-2) 0;
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2);
  }
  p {
    margin: 0;
  }
</style>
