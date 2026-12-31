<script lang="ts">
  // Charakterraten (0.6.24): täglich drei Charaktere, je ein Versuch.
  import { onMount, untrack } from "svelte";
  import Ratekarte from "../ansichten/spiele/Ratekarte.svelte";
  import Spielkopf from "../ansichten/spiele/Spielkopf.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import bild from "../design/wiki/spiele/raten.webp";
  import { antworteRaten, ladeRaten, type Rateseite } from "../lib/kern";
  import { tagInWorten, Tagesspiel } from "../lib/spiele.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();
  const t = untrack(() => new Tagesspiel<Rateseite>(bereich, () => ladeRaten(bereich)));
  $effect(() => {
    void z.schutz;
    untrack(() => t.lade());
  });
  onMount(() => t.wache());
  const punkte = $derived((t.seite?.stufen ?? []).reduce((n, s) => n + s.punkte, 0));
  const da = $derived((t.seite?.stufen ?? []).some((s) => s.lage !== "fehlt"));
</script>

<div class="seite">
  <Spielkopf {bereich} {bild} titel="Charakterraten" liste="raten">
    {#if t.seite}<p>{tagInWorten(t.seite.tag)}</p>{/if}
    <p>Wer ist das? Drei Bilder, je ein Versuch, in beliebiger Reihenfolge.</p>
  </Spielkopf>
  {#if t.fehler}<Hinweis art="fehler">{t.fehler}</Hinweis>{/if}
  {#if t.seite && !da}
    <Hinweis>Für heute ist noch kein Spiel da. Es kommt mit dem nächsten Abgleich.</Hinweis>
  {:else if t.seite}
    <p class="mitte">{punkte} von 6 Punkten</p>
    <div class="karten">
      {#each t.seite.stufen as s (`${t.seite.tag}-${s.stufe}`)}
        <Ratekarte {bereich} tag={t.seite.tag} {s} andere={t.andere?.[s.stufe] ?? (t.andere ? [] : null)} ohneServer={t.ohneServer} onantwort={(k) => t.zug(() => antworteRaten(bereich, t.seite!.tag, s.stufe, k))} />
      {/each}
    </div>
    <p class="leise klein mitte">Neue Bilder gibt es um Mitternacht deutscher Zeit.</p>
  {/if}
</div>

<style>
  .seite {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-5);
  }
  .mitte {
    margin: 0;
    text-align: center;
  }
  .karten {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 18rem), 1fr));
    align-items: start;
    gap: var(--abstand-5);
  }
</style>
