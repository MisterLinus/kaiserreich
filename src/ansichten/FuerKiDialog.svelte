<script lang="ts">
  // „Für KI zusammenstellen“ (0.5.8): eine einzige Datei für eine KI, die das
  // Wiki nicht kennt. Darin stehen die gewählten Artikel ganz und aus allen
  // anderen die Stellen, die sie erwähnen. Nur für die Spielleitung.
  import { onDestroy, untrack } from "svelte";
  import { dialogfokus } from "../design/dialogfokus";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { fehlertext, ladeKizusammenstellung, sichereKizusammenstellung, type Kizusammenstellung } from "../lib/kern";
  import Artikelwahl from "./Artikelwahl.svelte";

  let { bereich, kennung, titel, onschliessen }: { bereich: string; kennung: string; titel: string; onschliessen: () => void } = $props();

  const zahl = (n: number) => n.toLocaleString("de-DE");
  let weitere = $state<{ kennung: string; titel: string }[]>([]);
  let auftrag = $state("");
  let stand = $state<Kizusammenstellung | null>(null);
  let fehler = $state<string | null>(null);
  let rechnet = $state(true);
  let speichert = $state(false);
  let gespeichert = $state<string | null>(null);
  const kern = $derived([kennung, ...weitere.map((w) => w.kennung)]);

  // Nach jeder Änderung neu zählen, aber nicht bei jedem Buchstaben.
  let nummer = 0;
  $effect(() => {
    const [k, t, meine] = [kern, auftrag, ++nummer];
    rechnet = true;
    gespeichert = null;
    const warten = setTimeout(
      () =>
        ladeKizusammenstellung(bereich, k, t).then(
          (s) => {
            if (meine === nummer) [stand, fehler, rechnet] = [s, null, false];
          },
          (e) => {
            if (meine === nummer) [stand, fehler, rechnet] = [null, fehlertext(e), false];
          },
        ),
      untrack(() => stand) ? 500 : 0,
    );
    return () => clearTimeout(warten);
  });
  onDestroy(() => (nummer = -1));

  async function speichere() {
    speichert = true;
    fehler = null;
    try {
      gespeichert = await sichereKizusammenstellung(bereich, kern, auftrag);
    } catch (e) {
      fehler = fehlertext(e);
    }
    speichert = false;
  }
</script>

<div class="hintergrund" use:dialogfokus={() => !speichert && onschliessen()}>
  <div class="fenster" role="dialog" aria-modal="true" aria-labelledby="fuerki-titel">
    <h2 id="fuerki-titel">Für KI zusammenstellen</h2>
    <p>
      Du bekommst eine einzige Datei: diese Artikel ganz, und aus allen anderen die Stellen, die sie erwähnen. Die gibst du einer KI mit. Von
      hier wird nichts verschickt.
    </p>
    <ul class="kern" aria-label="Diese Artikel stehen ganz darin">
      <li>{titel}</li>
      {#each weitere as w (w.kennung)}
        <li>
          {w.titel}
          <Knopf art="still" aria-label={`${w.titel} entfernen`} onclick={() => (weitere = weitere.filter((x) => x.kennung !== w.kennung))}>Entfernen</Knopf>
        </li>
      {/each}
    </ul>
    <Artikelwahl {bereich} beschriftung="Weiteren Artikel ganz mitnehmen" platzhalter="Weiteren Artikel hinzufügen …" ohne={kern} onwahl={(a) => (weitere = [...weitere, { kennung: a.kennung, titel: a.titel }])} />
    <label>
      Auftrag an die KI (freiwillig)
      <textarea rows="4" bind:value={auftrag}></textarea>
    </label>

    <div class="stand" aria-live="polite">
      {#if rechnet}
        <p class="leise">Sucht die Stellen zusammen …</p>
      {:else if stand}
        <p>
          <strong>{zahl(stand.zeichen)} von höchstens {zahl(stand.grenze)} Zeichen.</strong>
          {stand.kern.length === 1 ? "Ein Artikel ganz" : `${zahl(stand.kern.length)} Artikel ganz`}, {stand.fundstellen ? `dazu Stellen aus ${stand.fundstellen === 1 ? "einem weiteren" : `${zahl(stand.fundstellen)} weiteren`}` : "kein anderer erwähnt sie"}.
        </p>
        {#if stand.ausgelassen.length}
          <details>
            <summary>{stand.ausgelassen.length === 1 ? "Ein Artikel passt" : `${zahl(stand.ausgelassen.length)} Artikel passen`} nicht mehr hinein, nur mit Namen am Ende</summary>
            <p class="leise">{stand.ausgelassen.join("; ")}</p>
          </details>
        {/if}
        {#if stand.geheim}
          <Hinweis art="warnung"><strong>Die Datei enthält Geheimes</strong>, unverschlüsselt und mit [GEHEIM] markiert. Gib sie keinem Spieler.</Hinweis>
        {/if}
      {/if}
      {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
      {#if gespeichert}<Hinweis art="erfolg">Gespeichert: {gespeichert}</Hinweis>{/if}
    </div>
    <div class="reihe">
      <Knopf art="haupt" disabled={rechnet || !stand || speichert} onclick={speichere}>{speichert ? "Speichert …" : "Speichern unter …"}</Knopf>
      <Knopf art="still" disabled={speichert} onclick={onschliessen}>Schließen</Knopf>
    </div>
  </div>
</div>

<style>
  .hintergrund {
    position: fixed;
    inset: var(--testband) 0 0 0;
    z-index: 60;
    display: grid;
    place-items: center;
    padding: var(--abstand-4);
    background: color-mix(in srgb, var(--flaeche-0) 60%, transparent);
  }
  .fenster {
    width: min(40rem, 100%);
    max-height: 100%;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    padding: var(--abstand-5);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  h2,
  p {
    margin: 0;
  }
  .kern {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .kern li {
    display: flex;
    align-items: center;
    gap: var(--abstand-1);
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
  }
  label {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  textarea {
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    resize: vertical;
  }
  .stand,
  .reihe {
    display: flex;
    gap: var(--abstand-2);
  }
  .stand {
    flex-direction: column;
    min-height: 3rem;
  }
</style>
