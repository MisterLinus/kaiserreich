<script lang="ts">
  // Doppelte Bilder (0.4.3): erst suchen und ansehen, dann auf Knopfdruck
  // gesammelt in den Papierkorb. Endgültig gelöscht wird hier nichts.
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { dateiUrl, fehlertext, holeAusPapierkorb, ladeBilddoppel, raeumeBilddoppel, type Bilddoppel } from "../lib/kern";
  import { zahl } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();
  const SCHRITT = 60;

  let funde = $state<Bilddoppel[] | null>(null);
  let sichtbar = $state(SCHRITT);
  let laeuft = $state<"sucht" | "raeumt" | null>(null);
  let fehler = $state<string | null>(null);

  const summe = $derived((funde ?? []).reduce((s, f) => s + f.groesse, 0));
  const mb = $derived(summe < 1e6 ? "unter 1 MB" : `${zahl(Math.round(summe / 1e6))} MB`);
  const name = (n: number) => (n === 1 ? "1 doppeltes Bild" : `${zahl(n)} doppelte Bilder`);

  async function suche() {
    laeuft = "sucht";
    fehler = null;
    try {
      funde = await ladeBilddoppel(bereich);
      sichtbar = SCHRITT;
    } catch (f) {
      fehler = fehlertext(f);
    } finally {
      laeuft = null;
    }
  }

  async function raeume() {
    if (!funde?.length || laeuft) return;
    const bilder = funde.map((f) => f.bild);
    laeuft = "raeumt";
    fehler = null;
    try {
      const ergebnis = await raeumeBilddoppel(bereich, bilder);
      if (ergebnis) {
        let [eintrag] = ergebnis;
        z.verlauf.merke({
          name: `${name(ergebnis[1])} in den Papierkorb gelegt`,
          zurueck: async () => {
            await holeAusPapierkorb(eintrag);
            funde = null;
          },
          wieder: async () => {
            const neu = await raeumeBilddoppel(bereich, bilder);
            if (neu) [eintrag] = neu;
            funde = null;
          },
        });
        z.melde(`${name(ergebnis[1])} ${ergebnis[1] === 1 ? "liegt" : "liegen"} im Papierkorb. Strg+Z holt alles zurück.`);
      } else {
        z.melde("Diese Bilder werden inzwischen benutzt. Es bleibt alles, wie es ist.");
      }
      funde = null;
    } catch (f) {
      fehler = fehlertext(f);
    } finally {
      laeuft = null;
    }
  }
</script>

<section aria-label="Doppelte Bilder">
  <h3>Doppelte Bilder</h3>
  <p class="leise">Sucht Bilder mit genau gleichem Inhalt, von denen eines nirgends benutzt wird. Das benutzte bleibt immer.</p>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#if funde?.length}
    <p><strong>{name(funde.length)}</strong>, zusammen {mb}. Jede Zeile zeigt das überzählige Bild und das gleiche, das bleibt.</p>
    <ul>
      {#each funde.slice(0, sichtbar) as f (f.bild)}
        <li>
          <img src={dateiUrl(f.vorschau, 240)} alt="" loading="lazy" />
          <span><span>{f.bild}</span><span class="leise">bleibt: {f.bleibt}</span></span>
        </li>
      {/each}
    </ul>
    {#if funde.length > sichtbar}
      <div><Knopf art="still" onclick={() => (sichtbar += SCHRITT)}>Weitere zeigen ({zahl(funde.length - sichtbar)})</Knopf></div>
    {/if}
    <div class="knoepfe">
      <Knopf art="haupt" disabled={!!laeuft} onclick={raeume}>{laeuft === "raeumt" ? "Räumt auf …" : `${name(funde.length)} in den Papierkorb`}</Knopf>
      <Knopf art="still" disabled={!!laeuft} onclick={() => (funde = null)}>Abbrechen</Knopf>
    </div>
  {:else}
    {#if funde}<p>Keine überzähligen Bilder gefunden.</p>{/if}
    <div><Knopf art="neben" disabled={!!laeuft} onclick={suche}>{laeuft ? "Sucht …" : "Doppelte Bilder suchen"}</Knopf></div>
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    padding-top: var(--abstand-4);
    border-top: var(--rahmen) solid var(--rand);
  }
  h3,
  p {
    margin: 0;
  }
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(20rem, 100%), 1fr));
    gap: var(--abstand-2) var(--abstand-4);
    max-height: 28rem;
    overflow: auto;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: var(--abstand-3);
    min-width: 0;
  }
  li > span {
    display: flex;
    flex-direction: column;
    min-width: 0;
    overflow-wrap: anywhere;
    font-size: var(--text-klein);
  }
  img {
    flex: none;
    width: 3.5rem;
    height: 3.5rem;
    object-fit: cover;
    border-radius: var(--ecke-1);
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .leise {
    color: var(--text-leise);
  }
</style>
