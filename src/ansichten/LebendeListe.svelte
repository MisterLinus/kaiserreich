<script lang="ts">
  // Eine lebende Liste als Tabelle (Titel, Bild und gewählte Felder, nach
  // jeder Spalte sortierbar) oder als Aufzählung. Dient auch für die
  // Mitglieder von Familien und Organisationen.
  import Geheimtruhe from "./Geheimtruhe.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { dateiUrl, type Feldwert, type Listenform, type Listenzeile } from "../lib/kern";
  import { artikelseite } from "../lib/wiki.svelte";

  let {
    bereich,
    ueberschrift = null,
    spalten,
    zeilen,
    form = "tabelle",
    leer = "Keine passenden Einträge.",
    gehe,
  }: {
    bereich: string;
    ueberschrift?: string | null;
    spalten: string[];
    zeilen: Listenzeile[];
    form?: Listenform;
    leer?: string;
    gehe: (seite: string, ereignis: MouseEvent) => void;
  } = $props();

  /** -1 heißt Titel; sonst die Nummer der Spalte. */
  let nach = $state(-1);
  let ab = $state(false);

  const zusatz = (w: Feldwert) => [w.rolle, w.ehemalig ? "ehemalig" : null].filter(Boolean).join(", ");
  const text = (werte: Feldwert[]) => werte.map((w) => (zusatz(w) ? `${w.text} (${zusatz(w)})` : w.text)).join(", ");
  const vergleich = new Intl.Collator("de", { numeric: true, sensitivity: "base" });

  const sortiert = $derived.by(() => {
    const schluessel = (z: Listenzeile) => (nach < 0 ? z.artikel.titel : text(z.zellen[nach] ?? []));
    // Daten ordnen sich nach ihrem Tag in der Welt, über Epochen hinweg (B-30).
    const tag = (z: Listenzeile) => (nach < 0 ? null : (z.zellen[nach]?.[0]?.tag ?? null));
    const liste = [...zeilen].sort((a, b) => {
      const sa = schluessel(a);
      const sb = schluessel(b);
      // Leere Zellen stehen immer unten.
      if (!sa !== !sb) return sa ? -1 : 1;
      const ta = tag(a);
      const tb = tag(b);
      if (ta != null && tb != null && ta !== tb) return ta - tb;
      return vergleich.compare(sa, sb) || vergleich.compare(a.artikel.titel, b.artikel.titel);
    });
    return ab ? liste.reverse() : liste;
  });

  function sortiere(spalte: number) {
    if (nach === spalte) ab = !ab;
    else {
      nach = spalte;
      ab = false;
    }
  }

  const richtung = (spalte: number) => (nach === spalte ? (ab ? "descending" : "ascending") : "none");
</script>

{#snippet verweis(kennung: string, titel: string, fehlt = false)}
  {@const s = artikelseite(bereich, kennung)}
  <a class="verweis" class:fehlt href="#{s}" onclick={(e) => (e.preventDefault(), e.stopPropagation(), gehe(s, e))}>{titel}</a>
{/snippet}

{#snippet kopf(name: string, spalte: number)}
  <th aria-sort={richtung(spalte)}>
    <button type="button" onclick={() => sortiere(spalte)}>
      {name}
      <span class="pfeil" aria-hidden="true">{nach === spalte ? (ab ? "▼" : "▲") : ""}</span>
    </button>
  </th>
{/snippet}

<div class="lebende-liste">
  {#if ueberschrift}<h3>{ueberschrift}</h3>{/if}
  {#if zeilen.length === 0}
    <p class="leise klein">{leer}</p>
  {:else if form === "aufzaehlung"}
    <ul class="aufzaehlung">
      {#each sortiert as z (z.artikel.kennung + text(z.zellen.flat()))}
        <li class:ausser-zeit={!!z.artikel.zeithinweis} title={z.artikel.zeithinweis ?? undefined}>
          {#if z.artikel.bild}<img src={dateiUrl(z.artikel.bild, 240)} alt="" loading="lazy" />{/if}
          {@render verweis(z.artikel.kennung, z.artikel.titel)}
          <Geheimtruhe artikel={z.artikel} />{#if z.artikel.nur_spielleitung && !z.artikel.verschlossen && !z.artikel.freigabe}<span class="geheim" title="Nur Spielleitung"><Zeichen name="schloss" /></span>{/if}
          {#each z.zellen as werte, i (i)}{#if werte.length > 0}<span class="leise klein">{` · ${text(werte)}`}</span>{/if}{/each}
        </li>
      {/each}
    </ul>
  {:else}
    <div class="breit">
      <table>
        <thead>
          <tr>
            {@render kopf("Titel", -1)}
            {#each spalten as name, i (i)}{@render kopf(name, i)}{/each}
          </tr>
        </thead>
        <tbody>
          {#each sortiert as z, n (`${z.artikel.kennung}-${n}`)}
            <tr class:ausser-zeit={!!z.artikel.zeithinweis} title={z.artikel.zeithinweis ?? undefined}>
              <td class="titel">
                <span class="bild" aria-hidden="true">{#if z.artikel.bild}<img src={dateiUrl(z.artikel.bild, 240)} alt="" loading="lazy" />{/if}</span>
                {@render verweis(z.artikel.kennung, z.artikel.titel)}
                <Geheimtruhe artikel={z.artikel} />{#if z.artikel.nur_spielleitung && !z.artikel.verschlossen && !z.artikel.freigabe}<span class="geheim" title="Nur Spielleitung"><Zeichen name="schloss" /></span>{/if}
              </td>
              {#each z.zellen as werte, i (i)}
                <td>
                  {#each werte as w, j (j)}
                    {#if j > 0},{" "}{/if}
                    {#if w.verweis}{@render verweis(w.verweis.kennung, w.verweis.titel)}{:else}<span class:fehlt={w.fehlt}>{w.text}</span>{/if}
                    {#if zusatz(w)}<span class="leise">{` (${zusatz(w)})`}</span>{/if}
                    {#if w.zeit}<span class="leise klein">{` ${w.zeit}`}</span>{/if}
                    {#if w.nur_spielleitung}<span class="geheim" title="Nur Spielleitung"><Zeichen name="schloss" /></span>{/if}
                  {/each}
                </td>
              {/each}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</div>

<style>
  /* Zeitfilter: Artikel, die es im gewählten Weltjahr nicht gibt, stehen blass da. */
  .ausser-zeit {
    opacity: 0.5;
  }
  .lebende-liste {
    margin: var(--abstand-3) 0;
  }
  h3 {
    margin: 0 0 var(--abstand-2);
    font-family: var(--schrift-titel);
  }
  .breit {
    overflow-x: auto;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-klein);
  }
  th,
  td {
    padding: var(--abstand-1) var(--abstand-2);
    border-bottom: var(--rahmen) solid var(--rand);
    text-align: left;
    vertical-align: middle;
  }
  th button {
    padding: 0;
    border: 0;
    background: none;
    color: var(--text);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .pfeil {
    display: inline-block;
    min-width: 1em;
    color: var(--akzent);
  }
  .titel {
    display: flex;
    gap: var(--abstand-2);
    align-items: center;
  }
  .bild {
    flex: none;
    width: 2rem;
    height: 2rem;
    overflow: hidden;
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .aufzaehlung {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .aufzaehlung li {
    display: flex;
    gap: var(--abstand-2);
    align-items: center;
  }
  .aufzaehlung img {
    width: 1.5rem;
    height: 1.5rem;
    border-radius: var(--ecke-1);
  }
  .geheim {
    color: var(--warnung);
  }
  .fehlt {
    color: var(--text-leise);
    text-decoration: line-through;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
