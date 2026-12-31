<script lang="ts">
  // Resistenzen, Immunitäten und Schwächen, beliebig viele (0.6.6). Was die
  // Regeln geben, steht seit 0.6.21 von selbst da, mit seiner Herkunft.
  import Auswahl from "../../design/Auswahl.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { neueZeile, SCHUTZ } from "../../lib/bogen";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import type { Bogenschutz } from "../../lib/kern";
  import { schutzgruppen, type Schutzzeile } from "../../lib/schutz";
  import Bogenblock from "./Bogenblock.svelte";
  import Schutzwahl from "./Schutzwahl.svelte";

  let { blatt }: { blatt: Bogenblatt } = $props();
  const gruppen = $derived(schutzgruppen(blatt.bogen?.schutz ?? [], blatt.rechnung?.schutz ?? []));
  const woher = (s: Schutzzeile) => [s.text, s.quellen.length ? `durch ${s.quellen.join(" und ")}` : "", s.quellen.length && s.hand ? `auch selbst eingetragen${s.hand.text ? `: ${s.hand.text}` : ""}` : ""].filter(Boolean).join(", ");
  /** Selbst Ausgesuchtes lässt sich hier wieder ändern (0.6.23). */
  const wahlen = (art: string, name: string) => (blatt.rechnung?.schutzwahlen ?? []).filter((w) => w.art === art && w.gewaehlt === name);
  let angesehen = $state<string | null>(null);
  /** Die Zeile, die gerade bearbeitet wird. Ohne `id` ist sie neu. */
  let offen = $state<Bogenschutz | null>(null);
  const beginne = (s?: Bogenschutz) => (offen = s ? { ...s } : { id: "", art: offen?.art ?? "resistenz", name: "", text: "" });
  async function sichere(e: SubmitEvent) {
    e.preventDefault();
    if (!offen?.name?.trim()) return;
    const neu = { ...$state.snapshot(offen), id: offen.id || neueZeile(), name: offen.name.trim(), text: offen.text?.trim() ?? "" };
    const da = !!offen.id;
    if (await blatt.aendere((b) => ({ ...b, schutz: da ? (b.schutz ?? []).map((x) => (x.id === neu.id ? neu : x)) : [...(b.schutz ?? []), neu] }), `„${neu.name}“ ${da ? "geändert" : "eingetragen"}`)) offen = null;
  }
  async function nimm() {
    const weg = offen;
    if (weg && (await blatt.aendere((b) => ({ ...b, schutz: (b.schutz ?? []).filter((x) => x.id !== weg.id) }), `„${weg.name}“ weggenommen`))) offen = null;
  }
</script>

<Bogenblock titel="Schutz und Schwächen">
  {#snippet rechts()}{#if !offen}<Knopf art="still" aria-label="Resistenz, Immunität oder Schwäche eintragen" onclick={() => beginne()}>Eintragen</Knopf>{/if}{/snippet}
  {#each gruppen as g (g.wert)}
    <div class="gruppe">
      <h3>{g.mehrere}</h3>
      <ul>
        {#each g.zeilen as s (s.schluessel)}
          <li><button type="button" class={g.wert} title={woher(s) || "Ändern"} aria-label={`${g.anzeige}: ${s.name}${woher(s) ? `, ${woher(s)}` : ""}. ${s.hand ? "Ändern" : "Herkunft zeigen"}`} aria-expanded={s.quellen.length ? angesehen === s.schluessel : undefined} onclick={() => { if (s.quellen.length) angesehen = angesehen === s.schluessel ? null : s.schluessel; else beginne(s.hand); }}>{s.name}{#if s.text && s.quellen.length}<span class="leise"> ({s.text})</span>{/if}</button></li>
        {/each}
      </ul>
      {#each g.zeilen.filter((s) => s.schluessel === angesehen && s.quellen.length) as s (s.schluessel)}
        <p class="woher">{s.name}: {woher(s)}. {#if s.hand}<Knopf art="still" onclick={() => beginne(s.hand)}>Eigenen Eintrag ändern</Knopf>{/if}</p>
        {#each wahlen(g.wert, s.name) as w (w.aus)}<Schutzwahl {blatt} wahl={w} />{/each}
      {/each}
    </div>
  {:else}
    {#if !offen}<p class="leise">Noch nichts eingetragen.</p>{/if}
  {/each}
  {#if offen}
    <form onsubmit={sichere}>
      <Auswahl nebenbei beschriftung="Was" bind:wert={() => offen!.art ?? "resistenz", (w) => (offen!.art = w)} moeglichkeiten={SCHUTZ} />
      <Textfeld beschriftung="Wogegen" bind:wert={() => offen!.name ?? "", (w) => (offen!.name = w)} maxlength={80} />
      <Textfeld beschriftung="Woher oder wie genau (freiwillig)" bind:wert={() => offen!.text ?? "", (w) => (offen!.text = w)} maxlength={200} />
      <div class="knoepfe">
        <Knopf art="haupt" type="submit" disabled={!offen.name?.trim()}>{offen.id ? "Speichern" : "Eintragen"}</Knopf>
        <Knopf art="still" onclick={() => (offen = null)}>Abbrechen</Knopf>
        {#if offen.id}<Knopf art="still" onclick={nimm}>Wegnehmen</Knopf>{/if}
      </div>
    </form>
  {/if}
</Bogenblock>

<style>
  .gruppe {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--abstand-1) var(--abstand-2);
    padding: var(--abstand-1) 0;
  }
  h3 {
    flex: none;
    margin: 0;
    font: inherit;
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  ul {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li button {
    min-height: 1.75rem;
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: transparent;
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  li button:hover {
    border-color: var(--akzent);
  }
  .immunitaet {
    border-style: double;
    border-width: 3px;
  }
  .schwaeche {
    border-style: dashed;
  }
  .woher {
    flex-basis: 100%;
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  form {
    display: grid;
    gap: var(--abstand-2);
    padding-top: var(--abstand-2);
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  p {
    margin: 0;
  }
</style>
