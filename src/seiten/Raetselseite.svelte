<script lang="ts">
  // Kaiserle (0.4.6): jeden Tag ein Charakter und ein Ort zum Raten.
  // Die Lösung kommt erst aus dem Kern, wenn das Rätsel beendet ist.
  import Hinweis from "../design/Hinweis.svelte";
  import kopf from "../design/wiki/raetsel/kopf.webp";
  import Spielkopf from "../ansichten/spiele/Spielkopf.svelte";
  import Raetselbrett from "../ansichten/Raetselbrett.svelte";
  import { fehlertext, gleicheRaetselAb, ladeRaetsel, rate, type Mitspielende, type Raetselart, type Raetselseite } from "../lib/kern";
  import { beiNeuerWelt } from "../lib/spiele.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();
  let seite = $state<Raetselseite | null>(null);
  let fehler = $state<string | null>(null);

  /** Wer heute fertig ist; `null`, solange der Server nicht geantwortet hat. */
  let andere = $state<Mitspielende | null>(null);
  let ohneServer = $state(false);
  let lauf = 0;
  let tippt = false;
  let nochmal = false;

  /** Im Hintergrund: eigenes Ergebnis schicken und die der anderen holen. */
  async function gleicheAb() {
    const n = ++lauf;
    try {
      const a = await gleicheRaetselAb(bereich);
      if (n !== lauf || !a) return;
      seite = a.seite;
      andere = a.andere;
      ohneServer = a.andere === null;
    } catch {
      if (n === lauf) ohneServer = true;
    }
  }

  async function lade() {
    lauf++;
    try {
      seite = await ladeRaetsel(bereich);
      fehler = null;
      if (seite?.raetsel) gleicheAb();
    } catch (f) {
      fehler = fehlertext(f);
    }
  }

  // Nach einem Abgleich kann es neue Rätsel geben, nach Mitternacht sowieso.
  $effect(() => {
    void z.schutz;
    void bereich;
    lade();
  });
  const berlin = new Intl.DateTimeFormat("sv-SE", { timeZone: "Europe/Berlin" });
  $effect(() => {
    const uhr = setInterval(() => {
      if (seite && berlin.format(new Date()) !== seite.tag) lade();
    }, 30_000);
    return () => clearInterval(uhr);
  });
  // Kommt ein neuer Stand der Welt, während ein Tipp läuft, wird danach geladen.
  $effect(() =>
    beiNeuerWelt(() => {
      if (tippt) nochmal = true;
      else void lade();
    }),
  );

  async function tippe(art: Raetselart, kennung: string): Promise<string | null> {
    if (!seite) return null;
    tippt = true;
    lauf++;
    try {
      seite = await rate(bereich, seite.tag, art, kennung);
      gleicheAb();
      return null;
    } catch (f) {
      const text = fehlertext(f);
      await lade();
      return text;
    } finally {
      tippt = false;
      if (nochmal) {
        nochmal = false;
        void lade();
      }
    }
  }

  const tagform = new Intl.DateTimeFormat("de-DE", { weekday: "long", day: "numeric", month: "long", timeZone: "UTC" });
</script>

<div class="raetsel">
  <Spielkopf {bereich} bild={kopf} titel="Kaiserle" liste="kaiserle">
    {#if seite}<p>{tagform.format(new Date(`${seite.tag}T00:00:00Z`))}</p>{/if}
    <p>Errate jeden Tag einen Charakter und einen Ort. Du hast je fünf Versuche.</p>
  </Spielkopf>

  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}

  {#if seite?.raetsel}
    <div class="bretter">
      {#each seite.raetsel as r (r.art)}
        <Raetselbrett {bereich} tag={seite.tag} {r} andere={andere?.[r.art] ?? null} {ohneServer} ontipp={(k) => tippe(r.art, k)} />
      {/each}
    </div>
    <p class="leise klein">Neue Rätsel gibt es um Mitternacht deutscher Zeit. Hinweise und Vergleiche nennen nur, was alle sehen dürfen.</p>
  {:else if seite}
    <Hinweis>Hier sind noch keine Rätsel angekommen. Sie kommen mit dem nächsten Abgleich.</Hinweis>
  {/if}
</div>

<style>
  .raetsel {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-5);
    container-type: inline-size;
  }
  .bretter {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 24rem), 1fr));
    align-items: start;
    gap: var(--abstand-5);
  }
  .klein {
    margin: 0;
    text-align: center;
  }
</style>
