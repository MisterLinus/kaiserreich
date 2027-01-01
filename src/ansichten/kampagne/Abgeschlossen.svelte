<script lang="ts">
  // Was zu einer beendeten Kampagne gehört (0.6.26), nur für die Spielleitung:
  // wieder öffnen, der Rahmen ihrer eingefrorenen Bögen und ihr Friedhof.
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { kampagnen, type Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import { fehlertext, oeffneKampagneWieder, waehleKampagnendatei, type Kampagnenabschluss } from "../../lib/kern";
  import { holeZustand } from "../../lib/zustand.svelte";

  let { blatt, onabschluss }: { blatt: Kampagnenblatt; onabschluss: () => void } = $props();
  const z = holeZustand();
  const k = $derived(blatt.kampagne!);
  const a = $derived(k.abschluss ?? {});
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  $effect(() => {
    kampagnen.hole(k.id, a.rahmen);
    kampagnen.hole(k.id, a.friedhofsbild);
  });
  const setze = (neu: Partial<Kampagnenabschluss>, was: string) => blatt.aendere((x) => ({ ...x, abschluss: { ...x.abschluss, ...neu } }), was);
  async function waehle(feld: "rahmen" | "friedhofsbild") {
    fehler = null;
    try {
      const datei = await waehleKampagnendatei(k.id, feld === "rahmen" ? "rahmen" : "szene");
      if (datei) await setze({ [feld]: datei }, feld === "rahmen" ? "Rahmen der eingefrorenen Bögen gewählt" : "Bild des Friedhofs gewählt");
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  async function oeffne() {
    laeuft = true;
    fehler = null;
    try {
      await oeffneKampagneWieder(k.id);
      await kampagnen.lade();
      z.melde("Die Kampagne läuft wieder. Die eingefrorenen Bögen bleiben.");
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
  }
</script>

{#snippet bild(feld: "rahmen" | "friedhofsbild", name: string, hilfe: string)}
  <li>
    <div class="muster">{#if kampagnen.datei(k.id, a[feld])}<img src={kampagnen.datei(k.id, a[feld])} alt="" />{:else}<span class="leise">leer</span>{/if}</div>
    <div><strong>{name}</strong><p class="leise">{hilfe}</p>
      <div class="zeile"><Knopf aria-label={`${name} auswählen`} onclick={() => waehle(feld)}>{a[feld] ? "Ersetzen" : "Auswählen"}</Knopf>{#if a[feld]}<Knopf art="still" aria-label={`${name} entfernen`} onclick={() => setze({ [feld]: "" }, `${name} entfernt`)}>Entfernen</Knopf>{/if}</div>
    </div>
  </li>
{/snippet}

<section aria-label="Abschluss">
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <div class="zeile">
    <span>{a.am ? `Abgeschlossen am ${new Date(a.am).toLocaleDateString("de-DE", { dateStyle: "long" })}.` : "Beendet, aber noch ohne Abschluss: Es gibt weder eingefrorene Bögen noch einen Friedhof."}</span>
    {#if !a.am}<Knopf art="haupt" onclick={onabschluss}>Abschluss nachholen …</Knopf>{/if}
    <Knopf disabled={laeuft} onclick={oeffne}>Wieder öffnen</Knopf>
  </div>
  {#if a.am}
    <details>
      <summary>Rahmen und Friedhof</summary>
      <label><input type="checkbox" checked={!!a.friedhof} onchange={(e) => void setze({ friedhof: e.currentTarget.checked }, e.currentTarget.checked ? "Friedhof angelegt" : "Friedhof weggenommen")} /> Diese Kampagne hat einen Friedhof</label>
      <ul>
        {@render bild("rahmen", "Rahmen der eingefrorenen Bögen", "Ein leerer Rahmen, genau von vorn. Ohne eigenen gilt der aus „Aussehen“.")}
        {#if a.friedhof}{@render bild("friedhofsbild", "Bild des Friedhofs", "Im Format 16 zu 9, mit freier Wiese in der unteren Hälfte für die Steine. Ohne eigenes zeigt die App ihren Park.")}{/if}
      </ul>
    </details>
  {/if}
</section>

<style>
  section,
  details {
    display: grid;
    gap: var(--abstand-3);
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  summary,
  label {
    min-height: var(--ziel);
    line-height: var(--ziel);
    cursor: pointer;
  }
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 24rem), 1fr));
    gap: var(--abstand-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    grid-template-columns: 8rem minmax(0, 1fr);
    gap: var(--abstand-3);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--k-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .muster {
    display: grid;
    place-items: center;
  }
  img {
    max-width: 100%;
    max-height: 7rem;
  }
  p {
    margin: 0 0 var(--abstand-2);
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
