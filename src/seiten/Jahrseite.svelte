<script lang="ts">
  // Jahr schätzen (0.6.25): fünf Ereignisse nacheinander, je ein Versuch.
  // Jahr und Artikel schickt der Kern erst nach der Antwort.
  import { onMount, tick, untrack } from "svelte";
  import Andere from "../ansichten/spiele/Andere.svelte";
  import Artikelverweis from "../ansichten/spiele/Artikelverweis.svelte";
  import Spielkopf from "../ansichten/spiele/Spielkopf.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { ladeJahr, schaetzeJahr, type Jahrseite } from "../lib/kern";
  import { SPIELBILD, tagInWorten, Tagesspiel } from "../lib/spiele.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();
  const t = untrack(() => new Tagesspiel<Jahrseite>(bereich, () => ladeJahr(bereich)));
  $effect(() => {
    void z.schutz;
    untrack(() => t.lade());
  });
  onMount(() => t.wache());

  const s = $derived(t.seite?.spiel);
  let eingabe = $state("");
  let davor = $state<boolean | null>(null);
  let meldung = $state<string | null>(null);
  let feld = $state<HTMLInputElement>();
  const letzte = $derived(s?.beantwortet.at(-1));
  const ansage = $derived(letzte?.jahr ? `Richtig war ${letzte.jahr}. Du bekommst ${letzte.punkte} Punkte.` : "");

  async function schaetze(e: SubmitEvent) {
    e.preventDefault();
    if (!t.seite || t.laeuft || !s?.frage) return;
    const jahr = /^\d{1,5}$/.test(eingabe.trim()) ? Number(eingabe.trim()) : 0;
    if (!jahr) meldung = "Gib zuerst ein Jahr ein, nur mit Ziffern. Ein Jahr 0 gibt es nicht.";
    else if (davor === null) meldung = "Wähle noch, ob das Jahr vor oder nach der Gründung liegt.";
    else {
      const { tag } = t.seite;
      meldung = await t.zug(() => schaetzeJahr(bereich, tag, s.beantwortet.length, jahr, davor));
      if (meldung) return;
      eingabe = "";
      davor = null;
      await tick();
    }
    feld?.focus();
  }
</script>

<div class="seite">
  <Spielkopf {bereich} bild={SPIELBILD.jahr} titel="Jahr schätzen" liste="jahr">
    {#if t.seite}<p>{tagInWorten(t.seite.tag)}</p>{/if}
    <p>Fünf Ereignisse. Wann war das?</p>
  </Spielkopf>
  {#if t.fehler}<Hinweis art="fehler">{t.fehler}</Hinweis>{/if}

  {#if s?.lage === "fehlt"}
    <Hinweis>Für heute ist noch kein Spiel da. Es kommt, sobald die Spielleitung Rätsel eingelesen hat.</Hinweis>
  {:else if s}
    <section>
      <p class="unsichtbar" aria-live="polite">{ansage}</p>
      {#if s.frage}
        <h2>Ereignis {s.beantwortet.length + 1} von {s.von}</h2>
        <p class="ereignis">{s.frage}</p>
        <form onsubmit={schaetze} novalidate>
          <label>Jahr <input bind:this={feld} bind:value={eingabe} type="text" inputmode="numeric" maxlength="5" autocomplete="off" /></label>
          <fieldset>
            <legend class="unsichtbar">Zeitrechnung</legend>
            <label><input type="radio" name="zeit" checked={davor === true} onchange={() => (davor = true)} /> v.d.g.K.</label>
            <label><input type="radio" name="zeit" checked={davor === false} onchange={() => (davor = false)} /> n.d.g.K.</label>
          </fieldset>
          <Knopf art="haupt" type="submit">Schätzen</Knopf>
        </form>
        {#if meldung}<Hinweis art="warnung">{meldung}</Hinweis>{/if}
      {:else}
        <p class="ausgang">{s.punkte} von {s.von * 100} Punkten. Morgen gibt es neue Ereignisse.</p>
      {/if}
      {#if s.beantwortet.length}
        <h3>{s.frage ? "Bisher" : "Deine Schätzungen"}</h3>
        <ol>
          {#each s.beantwortet as k, i (i)}
            <li>
              <p>{k.text ?? "Dieses Ereignis ist nicht mehr für alle da. Deine Punkte bleiben."}</p>
              <p class="zahlen">
                <span>Geschätzt: {k.geschaetzt}</span>
                {#if k.jahr}<span>Richtig: <strong>{k.jahr}</strong></span>{/if}
                <span class:gut={k.punkte === 100}>{k.punkte} {k.punkte === 1 ? "Punkt" : "Punkte"}</span>
                {#if k.artikel}<Artikelverweis {bereich} kennung={k.artikel.kennung} titel={k.artikel.titel} />{/if}
              </p>
            </li>
          {/each}
        </ol>
      {/if}
      {#if s.lage === "fertig"}
        <Andere andere={t.andere?.jahr ?? (t.andere ? [] : null)} ohneServer={t.ohneServer} wort={(x) => `${x.punkte} Punkte`} />
      {/if}
    </section>
    <p class="leise klein mitte">Das genaue Jahr bringt 100 Punkte. Je Jahr daneben gehen 4 Punkte ab, bei Ereignissen vor 1100 nur 1 und vor der Gründung ein halber. Eine eigene Schätzung lässt sich nicht ändern.</p>
  {/if}
</div>

<style>
  .seite {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-5);
    container-type: inline-size;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
    padding: var(--abstand-5);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-1);
  }
  section > :global(*) {
    box-sizing: border-box;
    width: min(100%, 44rem);
    margin-inline: auto;
  }
  h2,
  h3,
  p {
    margin-block: 0;
  }
  h2,
  .mitte,
  .ausgang,
  .ereignis {
    text-align: center;
  }
  h3 {
    font-size: var(--text-normal);
  }
  .ausgang,
  .ereignis {
    font-size: var(--text-gross);
  }
  form,
  fieldset {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: center;
    gap: var(--abstand-4);
  }
  fieldset {
    margin: 0;
    padding: 0;
    border: 0;
  }
  label {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: 2.5rem;
  }
  input[type="text"] {
    width: 6rem;
    font-size: var(--text-gross);
  }
  ol {
    margin-block: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    padding: var(--abstand-3) 0;
    border-bottom: var(--rahmen) solid var(--rand);
    overflow-wrap: anywhere;
  }
  .zahlen {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1) var(--abstand-4);
    color: var(--text-leise);
    font-variant-numeric: tabular-nums;
  }
  .gut {
    color: var(--erfolg);
    font-weight: 700;
  }
  @container (max-width: 34rem) {
    section {
      padding: var(--abstand-3);
    }
  }
</style>
