<script lang="ts">
  // Ein Ordner der Lese-Ecke als eigene Seite (0.5.1): oben seine Unterordner,
  // darunter die Artikel als Kacheln, wie in einer Kategorie. Die Reihenfolge
  // legt man mit der Maus fest oder mit den Pfeilen unter jeder Kachel; auf
  // einen Ordner gezogen, zieht ein Artikel dorthin um.
  import Artikelwahl from "../ansichten/Artikelwahl.svelte";
  import Kachel from "../ansichten/Kachel.svelte";
  import Reihenknoepfe from "../ansichten/Reihenknoepfe.svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Leerbild from "../design/Leerbild.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import Ordnerteilen from "../ansichten/Ordnerteilen.svelte";
  import { istGeteilt } from "../lib/teilen";
  import Ordnerzeichen from "../ansichten/Ordnerzeichen.svelte";
  import { ORDNERFARBEN, ordnerfarbe, ORDNERSYMBOLE, ordnersymbol } from "../lib/bausteine";
  import { dateiUrl, type LeseEcke, type Leseordner } from "../lib/kern";
  import { ladeLeseecke, legeAb, leseecken, lesefolge, merkeAenderung } from "../lib/leseecke.svelte";
  import { beginneZiehen, benenneOrdnerUm, findeOrdner, geordnet, kinder, legeArtikel, legeOrdner, loeseOrdnerAuf, mitNeuemOrdner, moeglicheZiele, nimmArtikel, reiheOrdner, ueberZiel, weg } from "../lib/leseordner";
  import { artikelseite, kategoriename, leseeckenseite } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich, name }: { bereich: string; name: string } = $props();
  const z = holeZustand();

  $effect(() => {
    if (!leseecken[bereich]) ladeLeseecke(bereich).catch(() => {});
  });
  const ecke = $derived(leseecken[bereich]);
  const alle = $derived(ecke?.ordner ?? []);
  const ordner = $derived(findeOrdner(alle, name));
  const pfad = $derived(ordner ? weg(alle, ordner.name).slice(0, -1) : []);
  const unter = $derived(ordner ? kinder(alle, ordner.name) : []);
  const ziele = $derived(ordner ? moeglicheZiele(alle, ordner.name) : []);

  // ---------- Filter ----------
  let kategorie = $state("");
  let schlagwort = $state("");
  let ordnen = $state(false);
  const worte = (k: string) => ecke?.schlagworte?.[k] ?? [];
  const da = $derived(ordner && ecke ? geordnet(ordner, ecke.artikel) : []);
  // Umordnen geht nur in der eigenen Reihenfolge; Name und Änderung ordnen von selbst.
  const eigeneReihe = $derived(ordner?.sortierung !== "name" && ordner?.sortierung !== "geaendert");
  const alsListe = $derived(ordner?.ansicht === "liste");
  const fehlende = $derived((ordner?.artikel ?? []).filter((k) => !ecke?.artikel[k]));
  function zaehle(werte: string[]): [string, number][] {
    const n = new Map<string, number>();
    for (const w of werte) n.set(w, (n.get(w) ?? 0) + 1);
    return [...n].sort((a, b) => a[0].localeCompare(b[0], "de"));
  }
  const kategorien = $derived(zaehle(da.map((a) => a.typ)));
  const schlagworte = $derived(zaehle(da.flatMap((a) => worte(a.kennung))));
  // Verschwindet der letzte Artikel mit dem gewählten Wert, gilt wieder „Alle“.
  const katGilt = $derived(kategorien.some(([k]) => k === kategorie) ? kategorie : "");
  const wortGilt = $derived(schlagworte.some(([w]) => w === schlagwort) ? schlagwort : "");
  const gezeigt = $derived(da.filter((a) => (!katGilt || a.typ === katGilt) && (!wortGilt || worte(a.kennung).includes(wortGilt))));
  const kennungen = $derived(gezeigt.map((a) => a.kennung));
  const wertVon = (e: Event) => (e.currentTarget as HTMLSelectElement).value;

  // Von hier aus blättert man im Artikel weiter (0.5.7).
  const lies = () => ordner && (lesefolge.ordner = { bereich, name: ordner.name });

  // ---------- Aussehen (0.5.7) ----------
  let gestaltet = $state(false);
  let teilt = $state(false);
  const stelle = (was: string, aenderung: Partial<Leseordner>) => {
    const n = ordner?.name;
    return aendere(was, (e) => ({ ...e, ordner: (e.ordner ?? []).map((x) => (x.name === n ? { ...x, ...aenderung } : x)) }));
  };
  const titelbild = $derived(ordner?.titelbild ? ecke?.artikel[ordner.titelbild]?.bild : null);
  const mitBild = $derived(da.filter((a) => a.bild));

  // ---------- Ändern ----------
  const aendere = (was: string, aendern: (e: LeseEcke) => LeseEcke, meldung?: string) => merkeAenderung(z, bereich, was, aendern, meldung);
  let neuerOrdner = $state("");
  function legeAn(e: SubmitEvent) {
    e.preventDefault();
    const n = neuerOrdner.trim();
    if (!n || !ordner) return;
    if (findeOrdner(alle, n)) return z.melde(`Einen Ordner „${n}“ gibt es schon. Jeder Name geht nur einmal.`);
    neuerOrdner = "";
    const darin = ordner.name;
    void aendere(`Ordner „${n}“ angelegt`, (x) => mitNeuemOrdner(x, n, darin));
  }
  /** Der neue Name, solange umbenannt wird. */
  let neuerName = $state<string | null>(null);
  async function benenneUm(e: SubmitEvent) {
    e.preventDefault();
    const n = neuerName?.trim();
    if (!n || !ordner) return;
    const alt = ordner.name;
    const hier = z.flaeche.aktiveSeite;
    if (n === alt) return void (neuerName = null);
    const da = findeOrdner(alle, n);
    if (da && da.name !== alt) return z.melde(`Einen Ordner „${da.name}“ gibt es schon. Jeder Name geht nur einmal.`);
    if (!(await aendere(`Ordner „${alt}“ umbenannt`, (x) => benenneOrdnerUm(x, alt, n)))) return;
    neuerName = null;
    if (z.flaeche.aktiveSeite === hier) z.flaeche.zeige(leseeckenseite(bereich, n));
  }
  async function loeseAuf() {
    if (!ordner) return;
    const { name: n, in: oben } = $state.snapshot(ordner);
    const wohin = oben ? `Was darin lag, liegt jetzt in „${oben}“.` : "Die Artikel selbst bleiben im Wiki.";
    if (await aendere(`Ordner „${n}“ aufgelöst`, (e) => loeseOrdnerAuf(e, n), `Der Ordner „${n}“ ist aufgelöst. ${wohin} Strg+Z holt ihn zurück.`)) z.flaeche.zeige(leseeckenseite(bereich, oben));
  }

  function gehe(ziel: string, e: MouseEvent) {
    e.preventDefault();
    if (e.ctrlKey || e.button === 1) z.flaeche.oeffne(ziel);
    else z.flaeche.zeige(ziel);
  }
</script>

{#snippet verweis(ziel: string, text: string)}
  <a href="#{ziel}" onclick={(e) => gehe(ziel, e)} onauxclick={(e) => e.button === 1 && gehe(ziel, e)}>{text}</a>
{/snippet}

{#if !ecke}
  <p class="leise">Lädt …</p>
{:else if !ordner}
  <Leerbild bild="ordner"><p class="leise">Den Ordner „{name}“ gibt es nicht mehr. {@render verweis(leseeckenseite(bereich), "Zur Lese-Ecke")}</p></Leerbild>
{:else}
  {@const o = ordner}
  <header>
    <p class="pfad">
      {@render verweis(leseeckenseite(bereich), "Lese-Ecke")}
      {#each pfad as p (p.name)}<span aria-hidden="true">›</span>
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <span ondragover={ueberZiel} ondrop={(e) => legeAb(z, bereich, e, p.name)}>{@render verweis(leseeckenseite(bereich, p.name), p.name)}</span>{/each}
    </p>
    {#if neuerName === null}
      <h2>{#if titelbild}<img class="titelbild" src={dateiUrl(titelbild, 160)} alt="" />{/if}<Ordnerzeichen ordner={o} /> {o.name}</h2>
    {:else}
      <form onsubmit={benenneUm}>
        <!-- svelte-ignore a11y_autofocus -->
        <input bind:value={neuerName} aria-label="Neuer Name des Ordners" maxlength="80" autofocus onkeydown={(e) => e.key === "Escape" && (e.stopPropagation(), (neuerName = null))} />
        <Knopf art="haupt" type="submit" disabled={!neuerName.trim()}>Umbenennen</Knopf>
        <Knopf art="still" onclick={() => (neuerName = null)}>Abbrechen</Knopf>
      </form>
    {/if}
    <p class="leise klein">{o.artikel.length === 1 ? "1 Artikel" : `${o.artikel.length} Artikel`}{o.voruebergehend ? " · vorübergehend" : ""}{z.darfVerwalten && istGeteilt(o.teilen) ? " · mit Spielern geteilt" : ""}</p>
    {#if o.beschreibung}<p>{o.beschreibung}</p>{/if}
  </header>

  {#if gestaltet}
    <section class="gestalten" aria-label={`Aussehen von „${o.name}“`}>
      <div class="wahl" role="group" aria-label="Symbol">
        {#each ORDNERSYMBOLE as s (s)}
          <button type="button" aria-pressed={ordnersymbol(o.symbol) === s} aria-label={`Symbol ${s}`} title={s} onclick={() => stelle("Symbol geändert", { symbol: s === "ordner" ? "" : s })}><Ordnerzeichen ordner={{ symbol: s, farbe: o.farbe }} /></button>
        {/each}
      </div>
      <div class="wahl" role="group" aria-label="Farbe">
        <button type="button" aria-pressed={!ordnerfarbe(o.farbe)} onclick={() => stelle("Farbe geändert", { farbe: "" })}>Ohne</button>
        {#each Object.entries(ORDNERFARBEN) as [k, f] (k)}
          <button type="button" aria-pressed={o.farbe === k} aria-label={f.name} title={f.name} onclick={() => stelle("Farbe geändert", { farbe: k })}><span class="fleck" style:background={ordnerfarbe(k)}></span></button>
        {/each}
      </div>
      <input value={o.beschreibung ?? ""} maxlength="300" aria-label="Kurze Beschreibung" placeholder="Kurze Beschreibung" onchange={(e) => stelle("Beschreibung geändert", { beschreibung: e.currentTarget.value })} />
      {#if mitBild.length}
        <Auswahl beschriftung="Titelbild" wert={mitBild.find((a) => a.kennung === o.titelbild)?.kennung ?? ""} onchange={(e) => stelle("Titelbild geändert", { titelbild: wertVon(e) })} moeglichkeiten={[{ wert: "", anzeige: "Keins" }, ...mitBild.map((a) => ({ wert: a.kennung, anzeige: a.titel }))]} />
      {/if}
    </section>
  {/if}

  {#if teilt && z.darfVerwalten}<Ordnerteilen {bereich} ordner={o} artikel={da} onteilen={(t) => stelle("Teilen geändert", { teilen: t })} />{/if}

  {#if unter.length}
    <ul class="unterordner" aria-label="Unterordner">
      {#each unter as u (u.name)}
        {@const ziel = leseeckenseite(bereich, u.name)}
        <li draggable="true" ondragstart={(e) => beginneZiehen(e, { bereich, ordner: u.name })} ondragover={ueberZiel} ondrop={(e) => legeAb(z, bereich, e, u.name)}>
          <a href="#{ziel}" onclick={(e) => gehe(ziel, e)} onauxclick={(e) => e.button === 1 && gehe(ziel, e)}>
            <Ordnerzeichen ordner={u} /> <span class="name">{u.name}</span> <span class="leise klein">{u.artikel.length}</span>
          </a>
          {#if ordnen && unter.length > 1}<Reihenknoepfe liste={unter.map((x) => x.name)} eintrag={u.name} name={`Ordner ${u.name}`} quer onvor={(vor) => aendere("Reihenfolge geändert", (e) => reiheOrdner(e, u.name, vor))} />{/if}
        </li>
      {/each}
    </ul>
  {/if}

  <div class="werkzeuge">
    <div class="hinein"><Artikelwahl {bereich} beschriftung={`Artikel in Ordner „${o.name}“ legen`} platzhalter="Artikel suchen und hineinlegen …" ohne={o.artikel} ohneText="liegt schon darin" onwahl={(a) => aendere(`In Ordner „${o.name}“ gelegt`, (e) => legeArtikel(e, a.kennung, null, o.name))} /></div>
    {#if kategorien.length > 1}
      <Auswahl beschriftung="Kategorie" wert={katGilt} onchange={(e) => (kategorie = wertVon(e))} moeglichkeiten={[{ wert: "", anzeige: "Alle" }, ...kategorien.map(([k, n]) => ({ wert: k, anzeige: `${kategoriename(bereich, k)} (${n})` }))]} />
    {/if}
    {#if schlagworte.length}
      <Auswahl beschriftung="Schlagwort" wert={wortGilt} onchange={(e) => (schlagwort = wertVon(e))} moeglichkeiten={[{ wert: "", anzeige: "Alle" }, ...schlagworte.map(([w, n]) => ({ wert: w, anzeige: `${w} (${n})` }))]} />
    {/if}
    <Auswahl beschriftung="Sortieren" wert={eigeneReihe ? "" : (o.sortierung ?? "")} onchange={(e) => stelle("Sortierung geändert", { sortierung: wertVon(e) })} moeglichkeiten={[{ wert: "", anzeige: "Eigene Reihenfolge" }, { wert: "name", anzeige: "Name" }, { wert: "geaendert", anzeige: "Zuletzt geändert" }]} />
    <Auswahl beschriftung="Ansicht" wert={alsListe ? "liste" : ""} onchange={(e) => stelle("Ansicht geändert", { ansicht: wertVon(e) })} moeglichkeiten={[{ wert: "", anzeige: "Kacheln" }, { wert: "liste", anzeige: "Liste" }]} />
    {#if z.darfVerwalten}<Knopf art={teilt ? "haupt" : "still"} aria-pressed={teilt} title="Bestimmten Spielern oder Gruppen zeigen" onclick={() => (teilt = !teilt)}>Teilen mit …</Knopf>{/if}
    <Knopf art={gestaltet ? "haupt" : "still"} aria-pressed={gestaltet} title="Symbol, Farbe, Beschreibung und Titelbild" onclick={() => (gestaltet = !gestaltet)}>Aussehen</Knopf>
    <Knopf art={ordnen ? "haupt" : "still"} aria-pressed={ordnen} title="Pfeile zum Umordnen und Entfernen zeigen" onclick={() => (ordnen = !ordnen)}>Ordnen</Knopf>
  </div>

  {#if o.artikel.length === 0}
    <Leerbild bild="ordner"><p class="leise klein">Hier liegt noch kein Artikel. Such oben einen und leg ihn hinein.</p></Leerbild>
  {:else}
    {#if ordnen && !eigeneReihe}<p class="leise klein">Die Reihenfolge richtet sich gerade nach {o.sortierung === "name" ? "dem Namen" : "der letzten Änderung"}. Zum Umordnen wähle „Eigene Reihenfolge“.</p>
    {:else if ordnen}<p class="leise klein">Zieh Kacheln an ihren Platz oder auf einen Ordner, auch in der Seitenleiste. Die Pfeile gehen auch mit der Tastatur.</p>{/if}
    <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
    <div class={alsListe ? "zeilen" : "raster"} onclickcapture={lies} onauxclickcapture={lies}>
      {#each gezeigt as a (a.kennung)}
        <div class="platz" role="group" aria-label={a.titel} draggable="true" ondragstart={(e) => beginneZiehen(e, { bereich, artikel: a.kennung, von: o.name })} ondragover={ueberZiel} ondrop={(e) => legeAb(z, bereich, e, o.name, a.kennung)}>
          {#if alsListe}
            <span class="zeile">{@render verweis(artikelseite(bereich, a.kennung), a.titel)} <span class="leise klein">{kategoriename(bereich, a.typ)}</span></span>
          {:else}
            <Kachel {bereich} artikel={a} kategorie={kategoriename(bereich, a.typ)} />
          {/if}
          {#if ordnen}
            <div class="ordnen">
              {#if eigeneReihe}<Reihenknoepfe liste={kennungen} eintrag={a.kennung} name={a.titel} quer onvor={(vor) => aendere("Reihenfolge geändert", (e) => legeArtikel(e, a.kennung, o.name, o.name, vor))} />{/if}
              <Knopf art="still" aria-label={`${a.titel} aus Ordner „${o.name}“ entfernen`} onclick={() => aendere(`Aus Ordner „${o.name}“ entfernt`, (e) => nimmArtikel(e, a.kennung, o.name))}>Entfernen</Knopf>
            </div>
          {/if}
        </div>
      {/each}
    </div>
    {#if fehlende.length}
      <p class="leise klein fehlt">
        {fehlende.length === 1 ? "Ein Artikel" : `${fehlende.length} Artikel`} in diesem Ordner {fehlende.length === 1 ? "ist" : "sind"} gelöscht oder für dich nicht sichtbar.
        <Knopf art="still" onclick={() => aendere("Fehlende Artikel entfernt", (e) => fehlende.reduce((x, k) => nimmArtikel(x, k, o.name), e))}>Aus dem Ordner nehmen</Knopf>
      </p>
    {/if}
  {/if}

  <footer>
    <form onsubmit={legeAn}>
      <input bind:value={neuerOrdner} aria-label="Name des neuen Unterordners" placeholder="Neuer Unterordner" maxlength="80" />
      <Knopf art="neben" type="submit" disabled={!neuerOrdner.trim()}><Zeichen name="plus" /> Anlegen</Knopf>
    </form>
    <Auswahl
      beschriftung="Liegt in"
      wert={o.in ?? ""}
      onchange={(e) => {
        const nach = wertVon(e) || null;
        void aendere(`Ordner „${o.name}“ verschoben`, (x) => legeOrdner(x, o.name, nach));
      }}
      moeglichkeiten={[{ wert: "", anzeige: "Lese-Ecke (oberste Ebene)" }, ...ziele.map((x) => ({ wert: x.ordner.name, anzeige: "\u2003".repeat(x.tiefe) + x.ordner.name }))]}
    />
    <Knopf art="still" onclick={() => aendere("Ordner geändert", (e) => ({ ...e, ordner: (e.ordner ?? []).map((x) => (x.name === o.name ? { ...x, voruebergehend: !x.voruebergehend } : x)) }))}>{o.voruebergehend ? "Dauerhaft behalten" : "Als vorübergehend markieren"}</Knopf>
    <Knopf art="still" onclick={() => (neuerName = o.name)}>Umbenennen</Knopf>
    <Knopf art="still" onclick={loeseAuf}>Ordner auflösen</Knopf>
  </footer>
{/if}

<style>
  header h2 {
    display: flex;
    gap: var(--abstand-2);
    align-items: center;
    margin: 0;
    font-family: var(--schrift-titel);
    font-size: var(--text-haupttitel);
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  p {
    margin: 0;
  }
  .pfad {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  a {
    color: var(--akzent-text);
  }
  .unterordner {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(13rem, 1fr));
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .unterordner li {
    display: flex;
    align-items: center;
    min-width: 0;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
  }
  .unterordner li:hover {
    border-color: var(--akzent);
  }
  .unterordner a {
    display: flex;
    flex: 1;
    gap: var(--abstand-2);
    align-items: center;
    min-width: 0;
    min-height: var(--ziel);
    padding: var(--abstand-1) var(--abstand-3);
    color: var(--text);
    text-decoration: none;
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .werkzeuge,
  footer,
  form {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
    align-items: end;
  }
  .hinein {
    flex: 1 1 16rem;
    max-width: 26rem;
  }
  .raster {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(10.5rem, 1fr));
    gap: var(--abstand-4);
    align-items: start;
  }
  .platz {
    min-width: 0;
  }
  .ordnen {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  footer {
    padding-top: var(--abstand-4);
    border-top: var(--rahmen) solid var(--rand);
  }
  input {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
  .titelbild {
    width: 3rem;
    height: 3rem;
    object-fit: cover;
    border-radius: var(--ecke-1);
  }
  .gestalten {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
  }
  .wahl {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
  }
  .wahl button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: var(--ziel);
    min-height: var(--ziel);
    border: var(--rahmen) solid transparent;
    border-radius: var(--ecke-1);
    background: none;
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  .wahl button:hover {
    background: var(--flaeche-2);
  }
  .wahl button[aria-pressed="true"] {
    border-color: var(--akzent);
    background: var(--flaeche-2);
  }
  .fleck {
    width: 1.1rem;
    height: 1.1rem;
    border-radius: var(--ecke-rund);
  }
  .zeilen {
    display: flex;
    flex-direction: column;
  }
  .zeile {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: baseline;
    justify-content: space-between;
    padding: var(--abstand-2) 0;
    border-bottom: var(--rahmen) solid var(--rand);
  }
</style>
