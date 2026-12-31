<script lang="ts">
  // Ein Bild beim Charakterraten: leicht mit vier Antworten, mittel und
  // schwer zum Eintippen, schwer nur ein Viertel des Bildes (0.6.24).
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { ladeRatebild, ladeSpielnamen, type Spielergebnis, type Rateansicht } from "../../lib/kern";
  import { alsAdresse } from "../../lib/spiele.svelte";
  import Andere from "./Andere.svelte";
  import Artikelverweis from "./Artikelverweis.svelte";
  import Namensfeld from "./Namensfeld.svelte";

  let { bereich, tag, s, andere, ohneServer, onantwort }: {
    bereich: string;
    tag: string;
    s: Rateansicht;
    andere: Spielergebnis[] | null;
    ohneServer: boolean;
    onantwort: (kennung: string) => Promise<string | null>;
  } = $props();
  const uid = $props.id();
  const TITEL = { leicht: "Leicht", mittel: "Mittel", schwer: "Schwer" } as const;
  const TEXT = { leicht: "Vier Namen, einer stimmt.", mittel: "Tippe den Namen ein.", schwer: "Du siehst nur ein Viertel des Bildes." } as const;
  const fertig = $derived(s.lage === "fertig");
  let meldung = $state<string | null>(null);

  /** Undefiniert: lädt noch. `null`: fehlt auf diesem Gerät. */
  let adresse = $state<string | null | undefined>(undefined);
  $effect(() => {
    if (s.lage === "fehlt") return;
    // Nach der Antwort kommt bei „Schwer“ das ganze Bild.
    void fertig;
    let gilt = true;
    let meine: string | null = null;
    alsAdresse(ladeRatebild(bereich, tag, s.stufe)).then(
      (a) => {
        if (gilt) adresse = meine = a;
        else if (a) URL.revokeObjectURL(a);
      },
      () => gilt && (adresse = null),
    );
    return () => {
      gilt = false;
      if (meine) URL.revokeObjectURL(meine);
    };
  });
  const gewaehlt = $derived(s.antworten.find((a) => a.kennung === s.antwort)?.titel);
</script>

<section aria-labelledby={uid}>
  <h2 id={uid}>{TITEL[s.stufe]} <span class="leise klein">{s.hoechstens} {s.hoechstens === 1 ? "Punkt" : "Punkte"}</span></h2>
  {#if s.lage === "fehlt"}
    <p class="leise">Diese Stufe gibt es heute nicht.</p>
  {:else}
    <div class="bild">
      {#if adresse}<img src={adresse} alt={fertig ? (s.loesung?.titel ?? "") : "Das Bild zum Raten"} draggable="false" />{:else if adresse === undefined}<p class="leise">Lädt …</p>{:else}<p class="leise">Das Bild fehlt noch auf diesem Gerät.</p>{/if}
    </div>
    {#if fertig}
      <div aria-live="polite">
        <p class="ausgang" class:gut={s.geloest}>{s.geloest ? `✓ Richtig, ${s.punkte} ${s.punkte === 1 ? "Punkt" : "Punkte"}!` : "✗ Leider falsch."}</p>
        {#if s.loesung}<p class="mitte">Das ist <Artikelverweis {bereich} kennung={s.loesung.kennung} titel={s.loesung.titel} />.</p>{/if}
        {#if !s.geloest && gewaehlt}<p class="leise klein mitte">Deine Antwort war {gewaehlt}.</p>{/if}
      </div>
      <Andere {andere} {ohneServer} wort={(m) => (m.geloest ? "✓ gelöst" : "✗ nicht gelöst")} />
    {:else if adresse}
      <p class="leise klein mitte">{TEXT[s.stufe]} Du hast einen Versuch.</p>
      {#if s.stufe === "leicht"}
        <div class="antworten" role="group" aria-label="Antworten">
          {#each s.antworten as a (a.kennung)}<Knopf onclick={async () => (meldung = await onantwort(a.kennung))}>{a.titel}</Knopf>{/each}
        </div>
      {:else}
        <Namensfeld beschriftung={`Charakter raten, ${TITEL[s.stufe]}`} platzhalter="Name eines Charakters" suche={(text) => ladeSpielnamen(bereich, text)} onraten={onantwort} />
      {/if}
      {#if meldung}<Hinweis art="warnung">{meldung}</Hinweis>{/if}
    {:else if adresse === null}
      <Hinweis>Dein Versuch bleibt dir. Das Bild kommt mit dem nächsten Abgleich.</Hinweis>
    {/if}
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    padding: var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-1);
  }
  h2,
  p {
    margin: 0;
  }
  h2,
  .mitte,
  .ausgang {
    text-align: center;
  }
  .bild {
    display: grid;
    place-items: center;
    height: 20rem;
    overflow: hidden;
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
  }
  img {
    width: 100%;
    height: 100%;
    min-height: 0;
    object-fit: contain;
  }
  .ausgang {
    font-weight: 700;
  }
  .gut {
    color: var(--erfolg);
  }
  .antworten {
    display: grid;
    gap: var(--abstand-2);
  }
  .antworten > :global(button) {
    padding-block: var(--abstand-1);
    white-space: normal;
  }
</style>
