<script lang="ts">
  // Zeitstrahl (0.6.24): Karten der Reihe nach legen, bis zum ersten Fehler.
  // Das Jahr der offenen Karte kennt nur der Kern.
  import { tick, untrack } from "svelte";
  import Artikelverweis from "../ansichten/spiele/Artikelverweis.svelte";
  import Spielbild from "../ansichten/spiele/Spielbild.svelte";
  import Spielkopf from "../ansichten/spiele/Spielkopf.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import bild from "../design/wiki/spiele/zeitstrahl.webp";
  import { beginneZeitstrahl, fehlertext, gleicheSpieleAb, ladeZeitstrahl, legeZeitkarte, type Zeitansicht, type Zeitkarte } from "../lib/kern";
  import { beiNeuerWelt } from "../lib/spiele.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();
  let s = $state.raw<Zeitansicht | null>(null);
  let fehler = $state<string | null>(null);
  let laeuft = false;
  let nochmal = false;
  let ansage = $state("");
  /** Die zuletzt richtig gelegte Karte. */
  let neu = $state("");
  let neuerRekord = $state(false);
  let strahl: HTMLElement | undefined = $state();

  const ART = { geburt: "Geburt", tod: "Tod", ereignis: "Ereignis" } as const;
  const id = (k: Zeitkarte) => `${k.kennung}-${k.art}`;

  async function tu(was: () => Promise<Zeitansicht>): Promise<boolean> {
    if (laeuft) return false;
    laeuft = true;
    try {
      s = await was();
      fehler = null;
      return true;
    } catch (f) {
      fehler = fehlertext(f);
      return false;
    } finally {
      laeuft = false;
      if (nochmal) {
        nochmal = false;
        void lade();
      }
    }
  }
  const lade = () => tu(() => ladeZeitstrahl(bereich));
  $effect(() => {
    void z.schutz;
    // Der Rekord kann auf einem anderen PC gefallen sein.
    untrack(() => {
      void lade().then(() => gleicheSpieleAb(bereich).then((a) => a && lade(), () => {}));
    });
  });
  // Kommt ein neuer Stand der Welt, während ein Zug läuft, wird danach geladen.
  $effect(() =>
    beiNeuerWelt(() => {
      if (laeuft) nochmal = true;
      else void lade();
    }),
  );

  async function beginne() {
    neu = "";
    neuerRekord = false;
    if (await tu(() => beginneZeitstrahl(bereich))) ansage = `Neue Runde. Lege ${s?.aktuell?.titel ?? ""}.`;
  }
  async function lege(stelle: number) {
    const vorher = s;
    const karte = vorher?.aktuell;
    if (!vorher || !karte) return;
    if (!(await tu(() => legeZeitkarte(bereich, stelle, vorher.punkte))) || !s) return;
    if (s.falsch !== null) {
      neu = "";
      ansage = `Falsch. ${karte.titel}: ${s.aktuell?.jahr ?? ""}.`;
    } else {
      neu = id(karte);
      ansage = `Richtig. ${karte.titel}: ${s.gelegt.find((k) => id(k) === neu)?.jahr ?? ""}.`;
      await tick();
      strahl?.querySelector<HTMLElement>("[data-neu]")?.scrollIntoView?.({ block: "nearest" });
    }
    if (s.fertig) {
      neuerRekord = s.punkte > vorher.rekord;
      gleicheSpieleAb(bereich).catch(() => {});
    }
  }
  const stelleInWorten = (i: number) => {
    const l = s!.gelegt;
    return !l.length ? "Hierhin legen" : i === 0 ? `Vor ${l[0].jahr} legen` : i === l.length ? `Nach ${l[i - 1].jahr} legen` : `Zwischen ${l[i - 1].jahr} und ${l[i].jahr} legen`;
  };
</script>

{#snippet karte(k: Zeitkarte, klasse: string)}
  <div class="karte {klasse}" data-neu={klasse === "neu" ? "" : undefined}>
    <Spielbild {bereich} kennung={k.kennung} />
    <span class="art">{ART[k.art]}</span>
    <strong>{#if s?.fertig}<Artikelverweis {bereich} kennung={k.kennung} titel={k.titel} />{:else}{k.titel}{/if}</strong>
    {#if k.jahr}<span class="jahr">{k.jahr}</span>{/if}
    {#if klasse === "richtig"}<span class="art">gehört hierhin</span>{/if}
  </div>
{/snippet}

<div class="seite">
  <Spielkopf {bereich} {bild} titel="Zeitstrahl" liste="zeitstrahl">
    <p>Was war früher? Lege jede Karte an ihre Stelle, bis zum ersten Fehler.</p>
  </Spielkopf>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <p class="unsichtbar" aria-live="polite">{ansage}</p>

  {#if s && !s.moeglich && !s.laeuft}
    <Hinweis>Für den Zeitstrahl gibt es noch zu wenige Karten. Sie kommen mit dem nächsten Abgleich.</Hinweis>
  {:else if s}
    <section>
      <div class="oben">
        <p>Richtig gelegt: <strong>{s.punkte}</strong></p>
        <p>Dein Rekord: <strong>{s.rekord}</strong></p>
        {#if !s.laeuft}<Knopf art="haupt" onclick={beginne}>{s.fertig ? "Neue Runde" : "Runde beginnen"}</Knopf>{/if}
      </div>
      {#if s.fertig}
        <p class="ausgang">
          {s.vollstaendig ? "Vollständig gelöst! Alle Karten liegen richtig." : `Das war falsch. Du hattest ${s.punkte} ${s.punkte === 1 ? "Karte" : "Karten"} richtig.`}
          {#if neuerRekord}<strong>Neuer Rekord!</strong>{/if}
        </p>
      {/if}
      {#if s.laeuft && s.aktuell}
        <div class="aktuell">
          {@render karte(s.aktuell, "")}
          <p>Wohin gehört diese Karte? Klicke im Zeitstrahl auf ein Plus. Im selben Jahr sind beide Seiten richtig.</p>
        </div>
      {/if}
      {#if s.gelegt.length || s.fertig}
        <ol class="strahl" bind:this={strahl} aria-label="Zeitstrahl, von früh nach spät">
          {#each { length: s.gelegt.length + 1 }, i (i)}
            {#if s.laeuft}
              <li class="stelle"><button type="button" aria-label={stelleInWorten(i)} title={stelleInWorten(i)} onclick={() => lege(i)}><span aria-hidden="true">+</span></button></li>
            {:else}
              {#if s.falsch === i}<li class="marke">✗ Deine Stelle</li>{/if}
              {#if s.richtig === i && s.aktuell}<li>{@render karte(s.aktuell, "richtig")}</li>{/if}
            {/if}
            {#if s.gelegt[i]}<li>{@render karte(s.gelegt[i], id(s.gelegt[i]) === neu ? "neu" : "")}</li>{/if}
          {/each}
        </ol>
      {/if}
    </section>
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
  p {
    margin: 0;
  }
  .oben {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-5);
  }
  .oben > :global(button) {
    margin-left: auto;
  }
  .ausgang {
    font-size: var(--text-gross);
    text-align: center;
  }
  /* Bleibt beim Blättern durch viele Karten sichtbar. */
  .aktuell {
    position: sticky;
    top: 0;
    z-index: 2;
    display: grid;
    grid-template-columns: 9rem 1fr;
    align-items: center;
    gap: var(--abstand-4);
    padding: var(--abstand-3);
    border: 2px solid var(--akzent);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  .strahl {
    display: flex;
    flex-wrap: wrap;
    align-items: stretch;
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .karte {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    box-sizing: border-box;
    width: 9rem;
    height: 100%;
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
    text-align: center;
    overflow-wrap: anywhere;
    hyphens: auto;
  }
  .art {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .jahr {
    margin-top: auto;
    font-weight: 700;
  }
  .neu,
  .richtig {
    border-color: var(--erfolg);
    box-shadow: 0 0 0 1px var(--erfolg);
  }
  .stelle {
    display: flex;
  }
  .stelle button {
    width: var(--ziel);
    min-height: 6rem;
    border: 2px dashed var(--akzent);
    border-radius: var(--ecke-1);
    background: none;
    color: var(--akzent-text);
    font: inherit;
    font-size: var(--text-gross);
    cursor: pointer;
  }
  .stelle button:hover,
  .stelle button:focus-visible {
    border-style: solid;
    background: var(--flaeche-3);
  }
  .marke {
    display: grid;
    place-items: center;
    width: 5rem;
    padding: var(--abstand-2);
    border: 2px solid var(--gefahr);
    border-radius: var(--ecke-1);
    color: var(--gefahr);
    font-weight: 600;
    text-align: center;
  }
  @container (max-width: 34rem) {
    section {
      padding: var(--abstand-3);
    }
    .aktuell {
      grid-template-columns: 6rem 1fr;
      gap: var(--abstand-2);
      font-size: var(--text-klein);
    }
    .karte {
      width: 6.6rem;
    }
    .aktuell .karte {
      width: auto;
    }
  }
</style>
