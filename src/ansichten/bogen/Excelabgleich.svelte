<script lang="ts">
  // „Aus Excel aktualisieren“ (0.6.22): Der Bogen in der App gilt, die Tabelle
  // ergänzt. Wo beide etwas anderes sagen, steht beides nebeneinander.
  import { untrack } from "svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { uebertrage } from "../../lib/bogen";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { gewaehlt, kannBeide, setzeAlle, sortiert, vorauswahl, type Auswahl } from "../../lib/excelabgleich";
  import { fehlertext, frischeAusExcelAuf, vergleicheMitExcel, type Abgleich, type Abgleichpunkt, type Abgleichwahl } from "../../lib/kern";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Fenster from "./Fenster.svelte";

  let { blatt, onschliessen }: { blatt: Bogenblatt; onschliessen: () => void } = $props();
  const z = holeZustand();
  const id = $props.id();
  let abgleich = $state.raw<Abgleich | null>(null);
  let wahl = $state.raw<Auswahl>({});
  let arbeitet = $state(false);
  let fehler = $state<string | null>(null);
  const alle = $derived(abgleich?.bereiche.flatMap((b) => b.punkte) ?? []);
  const anzahl = $derived(gewaehlt(wahl, alle));
  const setze = (p: Abgleichpunkt, w: Abgleichwahl) => (wahl = { ...wahl, [p.id]: w });

  async function waehleDatei() {
    arbeitet = true;
    fehler = null;
    try {
      const a = await vergleicheMitExcel(blatt.id);
      if (a) {
        abgleich = a;
        wahl = vorauswahl(a);
      }
    } catch (e) {
      fehler = fehlertext(e);
    }
    arbeitet = false;
  }

  async function uebernimm() {
    const vorher = untrack(() => blatt.bogen);
    if (!abgleich || !vorher) return;
    arbeitet = true;
    fehler = null;
    try {
      const tag = new Date().toLocaleDateString("de-DE", { dateStyle: "medium" });
      const neu = await frischeAusExcelAuf(vorher, { gelesen: abgleich.gelesen, vorteile: abgleich.vorteile, auswahl: wahl, tag });
      if (await blatt.aendere((b) => uebertrage(b, vorher, neu), "Aus Excel aktualisiert")) {
        z.melde(`${anzahl === 1 ? "Ein Punkt" : `${anzahl} Punkte`} übernommen. Der Stand davor liegt als Kopie im Baukasten.`);
        onschliessen();
        return;
      }
      fehler = blatt.fehler;
    } catch (e) {
      fehler = fehlertext(e);
    }
    arbeitet = false;
  }
</script>

{#snippet wahlknopf(p: Abgleichpunkt, w: Abgleichwahl, wort: string, text: string)}
  <label class="seite" class:an={wahl[p.id] === w}>
    <input type="radio" name={`${id}-${p.id}`} checked={wahl[p.id] === w} onchange={() => setze(p, w)} />
    <span><strong>{wort}</strong>{#if text}<span class="text">{text}</span>{/if}</span>
  </label>
{/snippet}

<Fenster ganz={!!abgleich} titel={abgleich ? `Aus Excel aktualisieren: ${blatt.bogen?.name || "ohne Namen"}` : "Aus Excel aktualisieren"} {onschliessen}>
  {#if !abgleich}
    <p>Wähle die alte Excel-Tabelle dieses Charakters. Die App stellt sie neben den Bogen und zeigt dir, was fehlt oder anders ist.</p>
    <p>Der Bogen in der App gilt. Aus der Tabelle kommt nur, was du anhakst. Deine Datei bleibt, wie sie ist.</p>
  {:else}
    <p>Gelesen aus „{abgleich.datei}“, Blatt „{abgleich.blatt}“. Noch ist nichts geändert. {abgleich.gleich} Einträge stehen schon genauso am Bogen und sind hier nicht aufgeführt.</p>
    {#each abgleich.hinweise as h (h)}<Hinweis art="warnung" ruhig>{h}</Hinweis>{/each}
    {#if !alle.length}<Hinweis art="erfolg" ruhig>Am Bogen fehlt nichts aus dieser Tabelle.</Hinweis>{/if}
    {#each abgleich.bereiche as b (b.titel)}
      <details open={b.punkte.length <= 12 || b.punkte.some((p) => p.lage !== "neu")}>
        <summary><h3>{b.titel}</h3><span class="leise">{gewaehlt(wahl, b.punkte)} von {b.punkte.length} gewählt</span></summary>
        <div class="sammel">
          <Knopf art="still" aria-label={`${b.titel}: alles aus Excel`} onclick={() => (wahl = setzeAlle(wahl, b.punkte, "excel"))}>Alles aus Excel</Knopf>
          <Knopf art="still" aria-label={`${b.titel}: nichts übernehmen`} onclick={() => (wahl = setzeAlle(wahl, b.punkte, "bisher"))}>Nichts übernehmen</Knopf>
        </div>
        <ul>
          {#each sortiert(b.punkte) as p (p.id)}
            <li>
              {#if p.lage === "neu"}
                <label class="neu"><input type="checkbox" checked={wahl[p.id] === "excel"} onchange={(e) => setze(p, e.currentTarget.checked ? "excel" : "bisher")} />
                  <span><strong>{p.name}</strong>{#if p.bisher}{" "}<span class="leise">bisher {p.bisher}</span>{/if}{#if p.excel}<span class="text">{p.excel}</span>{/if}</span></label>
              {:else}
                <fieldset>
                  <legend>{p.name}{#if p.lage === "aehnlich"}<span class="leise"> (am Bogen steht etwas Ähnliches)</span>{/if}</legend>
                  <div class="neben" class:drei={kannBeide(p)}>
                    {@render wahlknopf(p, "bisher", "Bisher", p.bisher)}
                    {@render wahlknopf(p, "excel", "Aus Excel", p.excel)}
                    {#if kannBeide(p)}{@render wahlknopf(p, "beide", "Beide behalten", "")}{/if}
                  </div>
                </fieldset>
              {/if}
            </li>
          {/each}
        </ul>
      </details>
    {/each}
  {/if}
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#snippet fuss()}
    {#if abgleich}
      <Knopf art="haupt" disabled={arbeitet || !anzahl} onclick={uebernimm}>{anzahl === 1 ? "Einen Punkt" : `${anzahl} Punkte`} übernehmen</Knopf>
      <Knopf disabled={arbeitet} onclick={waehleDatei}>Andere Datei</Knopf>
    {:else}<Knopf art="haupt" disabled={arbeitet} onclick={waehleDatei}>Excel-Datei wählen</Knopf>{/if}
    <Knopf art="still" disabled={arbeitet} onclick={onschliessen}>Abbrechen</Knopf>
    {#if abgleich}<span class="leise">Vorher legt die App eine Kopie des Bogens in den Baukasten.</span>{/if}
  {/snippet}
</Fenster>

<style>
  p {
    margin: 0 0 var(--abstand-2);
  }
  h3 {
    display: inline;
    margin: 0 var(--abstand-2) 0 0;
  }
  summary {
    cursor: pointer;
    min-height: var(--ziel);
    align-content: center;
  }
  .sammel {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
  }
  ul {
    list-style: none;
    margin: 0 0 var(--abstand-3);
    padding: 0;
  }
  li {
    padding: var(--abstand-1) 0;
    border-top: var(--rahmen) solid var(--bogen-linie, var(--rand));
  }
  fieldset {
    margin: 0;
    padding: 0;
    border: 0;
  }
  legend {
    padding: 0;
    font-weight: bold;
  }
  .neu,
  .seite {
    display: flex;
    gap: var(--abstand-2);
    align-items: flex-start;
    min-height: var(--ziel);
    padding: var(--abstand-1);
    cursor: pointer;
  }
  .neben {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(16rem, 100%), 1fr));
    gap: var(--abstand-1);
  }
  .seite {
    border: var(--rahmen) solid var(--bogen-linie, var(--rand));
    border-radius: var(--ecke-1);
  }
  .seite.an {
    border-color: var(--akzent);
    box-shadow: inset 0 0 0 1px var(--akzent);
  }
  .text {
    display: block;
    font-size: var(--text-klein);
    white-space: pre-line;
    overflow-wrap: anywhere;
  }
</style>
