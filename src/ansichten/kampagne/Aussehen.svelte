<script lang="ts">
  // Das eigene Aussehen einer Kampagne (0.6.8).
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { kontrast } from "../../lib/kampagne";
  import { kampagnen, type Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import { fehlertext, waehleKampagnendatei, type Kampagnenaussehen, type Kampagnendatei } from "../../lib/kern";

  let { blatt }: { blatt: Kampagnenblatt } = $props();
  const k = $derived(blatt.kampagne!);
  const a = $derived(k.aussehen ?? {});
  let fehler = $state<string | null>(null);
  const TEILE: { art: Exclude<Kampagnendatei, "wappen" | "block" | "karte" | "portraet" | "szene" | "landkarte" | "kartenwappen" | "kartenzeichen" | "pin">; name: string; hilfe: string }[] = [
    { art: "bild", name: "Bild", hilfe: "Für die Liste der Kampagnen. Quadratisch passt am besten." },
    { art: "banner", name: "Banner", hilfe: "Oben auf der Seite, dreimal so breit wie hoch. Von höheren Bildern bleibt die Mitte." },
    { art: "rahmen", name: "Rahmen", hilfe: "Ein leerer Rahmen, genau von vorn. Die Ecken bleiben, die Seiten dehnen sich. Reines Weiß innen und außen wird durchsichtig." },
    { art: "zeichen", name: "Symbol in der Leiste", hilfe: "Sehr klein zu sehen, also ein klarer Umriss. Weißer Grund wird durchsichtig." },
    { art: "schrift", name: "Schrift der Überschriften", hilfe: "Eine Datei vom Typ woff2, ttf oder otf, höchstens 1 MB. Achte darauf, dass du sie weitergeben darfst: Sie reist zu jedem Spieler." },
  ];
  $effect(() => {
    for (const t of TEILE) kampagnen.hole(k.id, a[t.art]);
  });
  const setze = (neu: Partial<Kampagnenaussehen>, was: string) => blatt.aendere((x) => ({ ...x, aussehen: { ...x.aussehen, ...neu } }), was);
  async function waehle(art: (typeof TEILE)[number]["art"], name: string) {
    fehler = null;
    try {
      const datei = await waehleKampagnendatei(k.id, art);
      if (datei) await setze({ [art]: datei }, `${name} gewählt`);
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  // Die beiden Gründe der App, auf denen der Farbton lesbar sein muss.
  const TOENE = [
    { feld: "hell", name: "Im hellen Aussehen", sonst: "#8a5a17", gruende: ["#f7efe0", "#f0e5d0"], rat: "Nimm einen dunkleren Ton." },
    { feld: "dunkel", name: "Im dunklen Aussehen", sonst: "#dba757", gruende: ["#16100c", "#271f17"], rat: "Nimm einen helleren Ton." },
  ] as const;
  const schwach = (f: string, gruende: readonly string[]) => Math.min(...gruende.map((g) => kontrast(f, g))) < 4.5;
</script>

{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
<ul>
  {#each TEILE as t (t.art)}
    {@const da = kampagnen.datei(k.id, a[t.art])}
    <li>
      <div class="muster">{#if t.art === "schrift"}<span>{a.schrift ? "Eigene Schrift" : "Schrift der App"}</span>{:else if da}<img src={da} alt="" />{:else}<span class="leise">leer</span>{/if}</div>
      <div class="text"><strong>{t.name}</strong><p class="leise">{t.hilfe}</p>
        <div class="zeile"><Knopf aria-label={`${t.name} auswählen`} onclick={() => waehle(t.art, t.name)}>{a[t.art] ? "Ersetzen" : "Auswählen"}</Knopf>{#if a[t.art]}<Knopf art="still" aria-label={`${t.name} entfernen`} onclick={() => setze({ [t.art]: "" }, `${t.name} entfernt`)}>Entfernen</Knopf>{/if}</div>
      </div>
    </li>
  {/each}
</ul>
<h3>Farbton</h3>
<p class="leise">Er färbt Überschriften und Linien. Fließtext und Hintergrund bleiben die der App.</p>
{#each TOENE as t (t.feld)}
  {@const f = a[t.feld] || t.sonst}
  <div class="zeile"><label>{t.name} <input type="color" value={f} onchange={(e) => void setze({ [t.feld]: e.currentTarget.value }, "Farbton geändert")} /></label>{#if a[t.feld]}<Knopf art="still" onclick={() => setze({ [t.feld]: "" }, "Farbton zurückgesetzt")}>Wie die App</Knopf>{/if}</div>
  {#if schwach(f, t.gruende)}<Hinweis art="warnung" ruhig>Diese Farbe ist auf dem Hintergrund schwer zu lesen. {t.rat}</Hinweis>{/if}
{/each}

<style>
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
    min-height: 6rem;
    text-align: center;
  }
  .muster img {
    max-width: 100%;
    max-height: 7rem;
  }
  h3,
  p {
    margin: 0;
  }
  .zeile,
  label {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  input {
    width: 3.5rem;
    height: var(--ziel);
    padding: 2px;
  }
</style>
