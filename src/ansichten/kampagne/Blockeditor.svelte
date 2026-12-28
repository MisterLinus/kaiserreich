<script lang="ts">
  // Die Seite für die Spieler, aus Blöcken zusammengestellt (0.6.8).
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { aendere, BLOCKARTEN, blockname, lege, neuerBlock, nimm, zeilen } from "../../lib/kampagne";
  import { kampagnen, type Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import { fehlertext, ladeArtikelansicht, waehleKampagnendatei, type Kampagnenblock } from "../../lib/kern";
  import { reihe } from "../../lib/mappen";
  import { seitenblick, zerlegeZiel } from "../../lib/seitenblick.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Artikelwahl from "../Artikelwahl.svelte";
  import Langtext from "../bogen/Langtext.svelte";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";
  import Reihenknoepfe from "../Reihenknoepfe.svelte";

  let { blatt }: { blatt: Kampagnenblatt } = $props();
  const z = holeZustand();
  const k = $derived(blatt.kampagne!);
  const bloecke = $derived(zeilen(k, "bloecke"));
  const welt = $derived(z.bereiche?.find((x) => x.art === "welt" && x.id)?.id);
  let fehler = $state<string | null>(null);
  $effect(() => {
    for (const b of bloecke) kampagnen.hole(k.id, b.bild);
  });
  const setze = (b: Kampagnenblock, neu: Partial<Kampagnenblock>, was: string) => blatt.aendere((x) => aendere(x, "bloecke", b.id, neu), was);
  async function waehleBild(b: Kampagnenblock) {
    fehler = null;
    try {
      const name = await waehleKampagnendatei(k.id, "block");
      if (name) await setze(b, { bild: name }, "Bild gewählt");
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  // Ein geheimer Artikel bleibt es auch hier. Das soll vorher dastehen.
  let ziele = $state.raw<Record<string, { titel: string; geheim: boolean } | null>>({});
  $effect(() => {
    for (const ziel of bloecke.flatMap((b) => (b.art === "artikel" && b.ziel && !(b.ziel in ziele) ? [b.ziel] : []))) {
      const [w, a] = zerlegeZiel(ziel);
      ladeArtikelansicht(w, a).then((x) => (ziele = { ...ziele, [ziel]: { titel: x.titel, geheim: !!x.nur_spielleitung } }), () => (ziele = { ...ziele, [ziel]: null }));
    }
  });
</script>

{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
<ol>
  {#each bloecke as b (b.id)}
    <li>
      <div class="kopf">
        <strong>{blockname(b.art)}</strong>
        <Reihenknoepfe liste={bloecke.map((x) => x.id)} eintrag={b.id} name={`Block ${blockname(b.art)}`} onvor={(v) => blatt.aendere((x) => ({ ...x, bloecke: reihe(zeilen(x, "bloecke"), b.id, v ?? null) }), "Block verschoben")} />
        <Knopf art="still" onclick={() => void blatt.aendere((x) => nimm(x, "bloecke", b.id), `Block „${blockname(b.art)}“ entfernt`).then((ok) => ok && z.melde("Der Block ist entfernt. Strg+Z holt ihn zurück."))}>Entfernen</Knopf>
      </div>
      <Schreibfeld einzeilig beschriftung="Überschrift, freiwillig" text={b.titel ?? ""} onfertig={(t) => setze(b, { titel: t.trim() }, "Überschrift geändert")} />
      {#if b.art === "text"}
        <Langtext text={b.text ?? ""} beschriftung="Text für die Spieler" onfertig={(t) => setze(b, { text: t }, "Text geändert")} />
      {:else if b.art === "bild"}
        {#if kampagnen.datei(k.id, b.bild)}<img src={kampagnen.datei(k.id, b.bild)} alt={b.titel ?? ""} />{/if}
        <div><Knopf onclick={() => waehleBild(b)}>{b.bild ? "Anderes Bild" : "Bild auswählen"}</Knopf></div>
      {:else if b.art === "artikel"}
        {#if b.ziel}
          <div class="zeile"><Knopf onclick={() => seitenblick.zeige(b.ziel!)}>{ziele[b.ziel]?.titel ?? "Artikel ansehen"}</Knopf><Knopf art="still" onclick={() => setze(b, { ziel: "" }, "Artikel gelöst")}>Anderen wählen</Knopf></div>
          {#if ziele[b.ziel] === null}<Hinweis art="warnung" ruhig>Diesen Artikel gibt es im Wiki nicht mehr.</Hinweis>
          {:else if ziele[b.ziel]?.geheim}<Hinweis ruhig>Dieser Artikel ist geheim und bleibt es. Den Block sehen nur Spieler, die ihn im Wiki lesen dürfen.</Hinweis>{/if}
        {:else if welt}
          <Artikelwahl bereich={welt} beschriftung="Artikel suchen" onwahl={(a) => void setze(b, { ziel: `${welt}/${a.kennung}`, ...(b.titel ? {} : { titel: a.titel }) }, `„${a.titel}“ angepinnt`)} />
        {/if}
      {:else}
        <p class="leise">{BLOCKARTEN.find((x) => x.art === b.art)?.hilfe}{b.art === "fraktionen" && !k.mit_fraktionen ? " Fraktionen sind in dieser Kampagne noch ausgeblendet." : ""}</p>
      {/if}
    </li>
  {:else}<li class="leise">Noch leer. Die Spieler sehen dann nur Name, Beschreibung und Mitspieler.</li>{/each}
</ol>
<div class="zeile" role="group" aria-label="Block hinzufügen">
  <span class="leise">Hinzufügen:</span>
  {#each BLOCKARTEN as a (a.art)}<Knopf title={a.hilfe} onclick={() => blatt.aendere((x) => lege(x, "bloecke", neuerBlock(a.art)), `Block „${a.name}“ hinzugefügt`)}>{a.name}</Knopf>{/each}
</div>

<style>
  ol {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--k-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .kopf,
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  .kopf strong {
    flex: 1;
  }
  img {
    max-width: min(100%, 30rem);
    border-radius: var(--ecke-1);
  }
  p {
    margin: 0;
  }
</style>
