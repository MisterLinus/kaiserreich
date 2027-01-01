<script lang="ts">
  // PDFs am Charakter (0.6.26). Der Besitzer lädt sie hoch und teilt sie, wenn
  // er mag, mit den Mitspielern. Die Spielleitung liest mit und darf löschen.
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { fehlertext, waehlePdfs, type Anhang } from "../../lib/kern";
  import { SPIELLEITUNG } from "../../lib/mappen";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Pdffenster from "./Pdffenster.svelte";

  let { blatt }: { blatt: Bogenblatt } = $props();
  const z = holeZustand();
  const HOECHSTENS = 5;
  const id = $derived(blatt.id);
  const b = $derived(blatt.bogen!);
  const pdfs = $derived(b.anhaenge ?? []);
  /** Am Bogen eines Spielers bestimmt er, was dazukommt und wer es liest. */
  const meiner = $derived(!z.darfRegeln || !b.besitzer || b.besitzer === SPIELLEITUNG);
  let fehler = $state<string | null>(null);
  let abgelehnt = $state.raw<string[]>([]);
  let laeuft = $state(false);
  let offen = $state.raw<Anhang | null>(null);
  const mb = (n = 0) => (n < 100_000 ? `${Math.max(1, Math.round(n / 1000))} KB` : `${(n / 1_000_000).toLocaleString("de-DE", { maximumFractionDigits: 1 })} MB`);

  async function lege() {
    laeuft = true;
    [fehler, abgelehnt] = [null, []];
    try {
      const neu = await waehlePdfs(id);
      abgelehnt = neu.abgelehnt;
      if (neu.dateien.length) await blatt.aendere((x) => ({ ...x, anhaenge: [...(x.anhaenge ?? []), ...neu.dateien] }), neu.dateien.length === 1 ? "PDF hinzugefügt" : "PDFs hinzugefügt");
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
  }
  const teile = (a: Anhang, geteilt: boolean) => blatt.aendere((x) => ({ ...x, anhaenge: (x.anhaenge ?? []).map((y) => (y.id === a.id ? { ...y, geteilt } : y)) }), geteilt ? "PDF geteilt" : "PDF nicht mehr geteilt");
  const loesche = (a: Anhang) => blatt.aendere((x) => ({ ...x, anhaenge: (x.anhaenge ?? []).filter((y) => y.id !== a.id) }), "PDF gelöscht");
</script>

{#if meiner || pdfs.length}
  <section aria-labelledby="anhaenge-{id}">
    <div class="kopf">
      <h3 id="anhaenge-{id}">PDFs</h3>
      {#if meiner}<Knopf disabled={laeuft || pdfs.length >= HOECHSTENS} onclick={lege}>PDF hinzufügen …</Knopf>{/if}
    </div>
    <p class="leise">{meiner ? `Höchstens ${HOECHSTENS} Dateien mit je 10 MB. Lesen können sie du und die Spielleitung, geteilte auch die Mitspieler deiner laufenden Kampagne.` : "Vom Spieler hochgeladen. Löschst du eine, ist sie auch bei ihm weg."}</p>
    {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
    {#each abgelehnt as a (a)}<Hinweis art="warnung">{a}</Hinweis>{/each}
    <ul>
      {#each pdfs as a (a.id)}
        <li>
          <span class="name">{a.name || "Ohne Namen"} <span class="leise">{mb(a.groesse)}{!meiner && a.geteilt ? ", für Mitspieler geteilt" : ""}</span></span>
          {#if meiner}<label><input type="checkbox" checked={!!a.geteilt} onchange={(e) => void teile(a, e.currentTarget.checked)} /> Mitspieler dürfen lesen</label>{/if}
          <Knopf aria-label={`${a.name} lesen`} onclick={() => (offen = a)}>Lesen</Knopf>
          <Knopf art="still" aria-label={`${a.name} löschen`} onclick={() => loesche(a)}>Löschen</Knopf>
        </li>
      {/each}
    </ul>
  </section>
{/if}

{#if offen}<Pdffenster bogen={id} datei={offen.datei ?? ""} name={offen.name || "PDF"} onschliessen={() => (offen = null)} />{/if}

<style>
  section {
    display: grid;
    gap: var(--abstand-2);
    margin-top: var(--abstand-5);
  }
  .kopf,
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  h3,
  p,
  ul {
    margin: 0;
  }
  ul {
    display: grid;
    gap: var(--abstand-2);
    padding: 0;
    list-style: none;
  }
  .name {
    flex: 1;
    min-width: 12rem;
    overflow-wrap: anywhere;
  }
</style>
