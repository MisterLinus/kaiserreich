<script lang="ts">
  // Ein Eintrag des Regelwerks zum Lesen (0.6.1).
  import Artikelwahl from "../Artikelwahl.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import { fehlertext, type Regeleintrag } from "../../lib/kern";
  import { startzeile } from "../../lib/bogen";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { aktionsart, ausschlusssatz, begrenzt, BEZUG, brauchtsatz, feldzeichen, formelsatz, gruppenname, INTERN, nameVon, rechensaetze, ton, zahl } from "../../lib/regelwerk";
  import { seitenblick } from "../../lib/seitenblick.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Regeltext from "./Regeltext.svelte";

  let { eintrag: e, ongehe }: { eintrag: Regeleintrag; ongehe?: (id: string) => void } = $props();
  const z = holeZustand();
  let fehler = $state<string | null>(null);
  let verbinden = $state(false);
  const tu = (was: Promise<unknown>) => was.then(() => (fehler = null), (f) => (fehler = fehlertext(f)));
  const felder = $derived(Object.entries(e.felder ?? {}).filter(([k, w]) => !INTERN.has(k) && w));
  /** Was auf einer Sammelseite steht, in ihrer Folge (0.6.5). */
  const abschnitte = $derived(e.liste === "sammelseite" ? (e.bezug ?? []).flatMap((id) => buch.finde(id) ?? []) : []);
  /** Sonderregeln stehen gleich hier, nicht nur als Verweis (0.6.5). */
  const sonder = $derived(buch.eintraege.filter((x) => x.liste === "faehigkeit" && x.id !== e.id && x.bezug?.includes(e.id)));
  const welt = $derived(z.bereiche?.find((b) => b.art === "welt" && b.id)?.id);
  const RUNDEN: Record<string, string> = { ab: "Wird abgerundet.", auf: "Wird aufgerundet." };
  /** Was zu diesem Eintrag gehört, etwa die Kampfkünste einer Klasse. */
  const dazu = $derived(
    buch.stand?.listen
      .map((l) => ({ ...l, eintraege: buch.eintraege.filter((x) => x.liste === l.id && x.id !== e.id && x.bezug?.includes(e.id) && x.liste !== "probe" && x.liste !== "faehigkeit") }))
      .filter((l) => l.eintraege.length) ?? [],
  );
  function geheZu(id: string) {
    if (ongehe) ongehe(id);
    else buch.zeige(id);
  }
</script>

{#snippet verweis(id: string)}
  {#if buch.finde(id)}<button type="button" class="verweis" onclick={() => geheZu(id)}>{nameVon(id, buch.finde)}</button>{:else}{nameVon(id, buch.finde)}{/if}
{/snippet}

<div class="marken">
  {#if e.gruppe}<span class="marke">{gruppenname(e.gruppe, buch.finde)}</span>{/if}
  {#each e.aktionsarten ?? [] as a (a)}<span class="marke" data-ton={ton({ aktionsarten: [a] })}>{aktionsart(a)}</span>{/each}
  {#each e.begrenzungen ?? [] as b, i (i)}<span class="marke">{begrenzt(b)}</span>{/each}
  {#each e.kosten ?? [] as k, i (i)}<span class="marke">{zahl(k.menge)} {nameVon(k.vorrat, buch.finde)}</span>{/each}
  {#if e.element}<span class="marke">{nameVon(e.element, buch.finde)}</span>{/if}
  {#if e.nicht_waehlbar}<span class="marke matt">nicht mehr wählbar</span>{/if}
  {#if e.gegenlesen}<span class="marke matt">noch gegenlesen</span>{/if}
</div>

{#if e.liste === "zauber" && z.darfRegeln}
  <div><Schalter beschriftung="Öffentlich: steht im Regelbuch der Spieler" bind:an={() => e.oeffentlich === true, (an) => tu(buch.setzeOeffentlich([e.id], an))} /></div>
  {#if !e.oeffentlich}<p class="leise klein">Ihn sehen nur du und Spieler, die ihn auf dem Bogen haben.</p>{/if}
{/if}
{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
{#if e.artikel || (z.darfRegeln && welt)}
  <div class="wiki">
    {#if e.artikel}<Knopf onclick={() => seitenblick.zeige(e.artikel!)}>Artikel im Wiki lesen</Knopf>{/if}
    {#if z.darfRegeln}
      {#if e.artikel}<Knopf art="still" onclick={() => tu(buch.verbinde({ [e.id]: "" }))}>Verweis lösen</Knopf>
      {:else if !verbinden}<Knopf art="still" onclick={() => (verbinden = true)}>Mit einem Wikiartikel verbinden</Knopf>
      {:else}<Artikelwahl bereich={welt!} beschriftung="Wikiartikel dazu" onwahl={(a) => ((verbinden = false), tu(buch.verbinde({ [e.id]: `${welt}/${a.kennung}` })))} />{/if}
    {/if}
  </div>
{/if}
{#if e.bezug?.length && !abschnitte.length}
  <p><span class="leise">{BEZUG[e.liste]?.titel ?? "Gehört zu"}:</span> {#each e.bezug as id, i (i)}{i ? ", " : ""}{@render verweis(id)}{/each}</p>
{/if}
{#if e.liste === "volk" && startzeile(e, buch.finde)}<p><span class="leise">Startwerte:</span> {startzeile(e, buch.finde)}</p>{/if}
{#if e.text}<Regeltext text={e.text} bunt={e.felder?.Farben} />{/if}
{#if e.erklaerung}<Regeltext text={e.erklaerung} />{/if}
{#each abschnitte as a (a.id)}
  <section>
    <h4>{a.name}{#if a.aktionsarten?.length}<span class="marke" data-ton={ton(a)}>{a.aktionsarten.map(aktionsart).join(", ")}</span>{/if}</h4>
    <Regeltext text={[a.text, a.erklaerung].filter(Boolean).join("\n")} bunt={a.felder?.Farben} />
  </section>
{/each}
{#if felder.length}
  <dl>
    {#each felder as [name, wert] (name)}
      <dt>{name}{#if feldzeichen(e, name)}{" "}<span class="leise">{feldzeichen(e, name)}</span>{/if}</dt>
      <dd class="text">{wert}</dd>
    {/each}
  </dl>
{/if}
{#each sonder as x (x.id)}
  <section class="sonder" aria-label={x.name}>
    <h4>{@render verweis(x.id)}</h4>
    <Regeltext text={[x.text, x.erklaerung].filter(Boolean).join("\n")} bunt={x.felder?.Farben} />
  </section>
{/each}
{#if e.formel?.length}
  <h4>Formel</h4>
  <p>{formelsatz(e.formel, buch.finde)}</p>
{/if}
{#if (e.deckel !== undefined && e.deckel !== null) || RUNDEN[e.runden ?? ""]}
  <p class="leise">{e.deckel !== undefined && e.deckel !== null ? `Höchstens ${zahl(e.deckel)}. ` : ""}{RUNDEN[e.runden ?? ""] ?? ""}</p>
{/if}
{#if e.tabelle?.length}
  <h4>Tabelle{e.tabelle_nach ? ` nach ${nameVon(e.tabelle_nach, buch.finde)}` : ""}</h4>
  <table>
    <thead><tr><th scope="col">Ab</th><th scope="col">Wert</th></tr></thead>
    <tbody>
      {#each e.tabelle as t, i (i)}<tr><td>{zahl(t.ab)}</td><td>{zahl(t.wert)}</td></tr>{/each}
    </tbody>
  </table>
{/if}
{#if e.braucht?.length || e.schliesst_aus?.length}<p>{[brauchtsatz(e, buch.finde), ausschlusssatz(e, buch.finde)].filter(Boolean).join(" ")}</p>{/if}
{#if rechensaetze(e, buch.finde).length}
  <h4>Damit rechnet die App</h4>
  <ul class="wirkungen">
    {#each rechensaetze(e, buch.finde) as satz, i (i)}<li>{satz}</li>{/each}
  </ul>
{/if}
{#if e.andere_namen?.length}<p class="leise klein">Auch: {e.andere_namen.join(", ")}</p>{/if}
{#if e.offen?.length && z.darfRegeln}
  <Hinweis art="warnung" ruhig>Noch ungeklärt: {e.offen.join(" ")}</Hinweis>
{/if}
{#each dazu as l (l.id)}
  <h4>{l.titel}</h4>
  <p class="dazu">{#each l.eintraege as x (x.id)}<button type="button" class="verweis" data-ton={ton(x)} onclick={() => geheZu(x.id)}>{x.name}</button>{/each}</p>
{/each}

<style>
  .marken,
  .dazu {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .marke {
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-2);
    font-size: var(--text-klein);
  }
  .matt {
    color: var(--text-leise);
    border-style: dashed;
  }
  p,
  h4 {
    margin: 0;
  }
  h4 {
    margin-top: var(--abstand-2);
    font-family: var(--schrift-titel);
    font-size: var(--text-normal);
  }
  .text {
    white-space: pre-line;
    max-width: 68ch;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  h4 .marke {
    margin-left: var(--abstand-2);
    font-weight: 400;
  }
  .sonder {
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .sonder h4 {
    margin: 0;
  }
  .wiki {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .verweis[data-ton] {
    padding: 0 var(--abstand-2);
    border-radius: var(--ecke-1);
    color: inherit;
  }
  dl {
    display: grid;
    grid-template-columns: minmax(7rem, max-content) 1fr;
    gap: var(--abstand-1) var(--abstand-4);
    margin: 0;
  }
  dt {
    color: var(--text-leise);
  }
  dd {
    margin: 0;
  }
  .wirkungen {
    margin: 0;
    padding-left: 1.2em;
  }
  table {
    border-collapse: collapse;
    width: max-content;
    font-variant-numeric: tabular-nums;
  }
  th,
  td {
    padding: var(--abstand-1) var(--abstand-4) var(--abstand-1) 0;
    text-align: left;
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .verweis {
    padding: 0;
    border: 0;
    background: none;
    color: var(--akzent-text);
    font: inherit;
    text-align: left;
    text-decoration: underline;
    text-underline-offset: 0.15em;
    cursor: pointer;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
