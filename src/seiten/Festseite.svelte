<script lang="ts">
  // Ein eingefrorener Bogen (0.6.13), nur zum Ansehen. Jede Zahl steht so in
  // der Datei; hier wird nichts gerechnet und nichts nachgeschlagen. Seit
  // 0.6.26 steht er da wie der lebende Bogen: oben Bild, Name und Rahmen seiner
  // Kampagne, darunter Blöcke im eigenen Stil.
  import Bogenblock from "../ansichten/bogen/Bogenblock.svelte";
  import Druckfenster from "../ansichten/bogen/Druckfenster.svelte";
  import Kopiefenster from "../ansichten/bogen/Kopiefenster.svelte";
  import Langtext from "../ansichten/bogen/Langtext.svelte";
  import Werteblock from "../ansichten/bogen/Werteblock.svelte";
  import Figur from "../ansichten/welt/Figur.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { kampagnen } from "../lib/kampagnen.svelte";
  import { spielerwelt as welt } from "../lib/spielerwelt.svelte";
  import { holeZustand } from "../lib/zustand.svelte";
  import { vorteilswort } from "../lib/bogen";
  import { stilklasse } from "../lib/bogenstil";
  import { ARTEN } from "../lib/werkzeugkacheln";
  import { fehlertext, ladeFest, ladeFeste, type Festkopf, type Festteil } from "../lib/kern";

  let { bogen, fassung, datei }: { bogen: string; fassung: string; datei: string } = $props();
  const z = holeZustand();
  let f = $state.raw<Festteil | null>(null);
  let fehler = $state<string | null>(null);
  $effect(() => {
    ladeFest(bogen, fassung, datei).then((x) => (f = x), (e) => (fehler = fehlertext(e)));
  });
  const b = $derived(f?.bogen);
  const regel = (id: string | undefined) => (id ? f?.regeln.find((r) => r.id === id) : undefined);
  const wahl = (art: string) => {
    const w = b?.wahl?.find((x) => x.art === art);
    return regel(w?.vorlage)?.name ?? w?.name ?? "";
  };
  type Wert = Festteil["rechnung"]["werte"][number];
  const werte = $derived(f?.rechnung.werte ?? []);
  const istGrund = (w: Wert) => regel(w.id)?.liste === "grundwert" || w.gruppe === "Glück";
  const istKampf = (w: Wert) => !istGrund(w) && ["kampfwert", "schutz", "bewegung"].includes(w.gruppe);
  /** Leben, Mana und was die Regeln sonst als Vorrat führen, aber nicht, was Schlaf zurückbringt. */
  const istVorrat = (w: Wert) => w.gruppe === "vorrat" && !w.id.includes(":");
  const bloecke = $derived([["Grundwerte", "plakette", werte.filter(istGrund)], ["Kampfwerte", "schild", werte.filter(istKampf)]] as const);
  const vorraete = $derived(werte.filter(istVorrat));
  const weitere = $derived(werte.filter((w) => !istGrund(w) && !istKampf(w) && !istVorrat(w)));
  /** Je Gruppe nach Punkten, die höchsten vorn. Wo keine Punkte sind und auch kein Vorteil, reicht der Name. */
  const probengruppen = $derived([...new Set((f?.rechnung.proben ?? []).map((p) => p.gruppe))].map((g) => {
    const liste = (f?.rechnung.proben ?? []).filter((p) => p.gruppe === g).sort((x, y) => y.punkte - x.punkte);
    return { g, name: regel(g)?.name ?? g, hoechste: Math.max(1, ...liste.map((p) => p.punkte)), da: liste.filter((p) => p.punkte || p.vorteil), ohne: liste.filter((p) => !p.punkte && !p.vorteil) };
  }));

  // Wann und wofür eingefroren wurde. Ein Besucher am Grab erfährt davon nicht mehr als bisher.
  $effect(() => welt.oeffne());
  $effect(() => kampagnen.oeffne());
  let koepfe = $state.raw<Festkopf[]>([]);
  $effect(() => {
    if (z.darfRegeln && bogen) ladeFeste(bogen).then((x) => (koepfe = x), () => {});
  });
  const kopf = $derived<Festkopf | undefined>(koepfe.find((x) => x.id === fassung) ?? welt.stand?.spieler.filter((s) => s.mein).flatMap((s) => s.feste ?? []).find((x) => x.bogen === bogen && x.id === fassung));
  const zustand = $derived(b?.zustand === "gefallen" ? "Gefallen" : b?.zustand === "ruhestand" ? "Im Ruhestand" : "");
  const anlass = $derived(kopf?.name && kopf.name !== kopf.kampagnenname ? kopf.name : zustand || "Festgehalten");
  // Der Rahmen gehört der Kampagne und gilt, wie er heute ist: erst der des
  // Abschlusses, dann der aus „Aussehen“, ohne beides der neutrale.
  const rahmen = $derived.by(() => {
    const id = kopf?.kampagne;
    if (!id) return null;
    const k = kampagnen.stand?.kampagnen.find((x) => x.id === id);
    const s = kampagnen.stand?.sichten.find((x) => x.id === id);
    const name = k ? k.abschluss?.rahmen || k.aussehen?.rahmen : s?.abschlussrahmen || s?.aussehen.rahmen;
    return name ? { id, name } : null;
  });
  $effect(() => {
    if (rahmen) kampagnen.hole(rahmen.id, rahmen.name);
  });
  const rahmenbild = $derived(rahmen ? kampagnen.datei(rahmen.id, rahmen.name) : null);
  let kopiert = $state(false);
  let druckt = $state(false);
  const WAHLART: Record<string, string> = { eigenschaft: "Eigenschaft", skill: "Skill", herkunft: "Herkunft", geuebt: "Geübte Waffe", kampfkunst: "Kampfkunst", element: "Element" };
  /** Eigenschaften, Skills und was er sonst gewählt hat, mit dem Regeltext von damals. */
  const gewaehlt = $derived((b?.wahl ?? []).filter((w) => !["volk", "unterklasse", "nebenunterklasse", "klasse"].includes(w.art ?? "")).map((w) => ({ id: w.id, art: WAHLART[w.art ?? ""] ?? "", name: regel(w.vorlage)?.name ?? w.name ?? "", text: regel(w.vorlage)?.text ?? w.text ?? "" })).filter((w) => w.name));
  const STAND: Record<string, string> = { bestanden: "vergeben", angemeldet: "angemeldet" };
  const eintraege = (id: string) => (b?.bucheintraege ?? []).filter((e) => e.buch === id);
  const seiten = $derived((b?.seiten ?? []).filter((s) => s.text?.trim()));
</script>

{#snippet falte(name: string, text: string | undefined, rechts: string)}
  {#if text}<details><summary><span>{name}</span><small>{rechts}</small></summary><p class="text">{text}</p></details>
  {:else}<div class="glatt"><span>{name}</span><small>{rechts}</small></div>{/if}
{/snippet}

<div class="bogenstil seite {stilklasse(b?.stil)}">
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{:else if !f || !b}<p class="leise">Der Bogen wird geladen …</p>{:else}
    <header class="tafel" class:eigen={!!rahmenbild} style:border-image-source={rahmenbild ? `url("${rahmenbild}")` : undefined}>
      <span class="bild"><Figur wer={bogen || b.id} name={b.name} bild={b.bild ?? ""} /></span>
      <div class="wer">
        <h1 class:lang={b.name.length > 16}>{b.name || "Ohne Namen"}</h1>
        {#if b.titel}<p class="titel">{b.titel}</p>{/if}
        <p class="unter"><strong>Level {f.rechnung.level}</strong><span>{[wahl("volk"), wahl("unterklasse"), wahl("nebenunterklasse")].filter(Boolean).join(", ")}</span></p>
        <div class="wann">
          <span class="siegel" aria-hidden="true"></span>
          <p><strong>{anlass}</strong><span>{#if kopf}Eingefroren am {new Date(kopf.am).toLocaleDateString("de-DE", { dateStyle: "long" })}{kopf.kampagnenname ? `, Ende der Kampagne „${kopf.kampagnenname}“` : ""}{:else}Eingefroren: Alles steht da wie an jenem Tag.{/if}</span></p>
          {#if kopf}<Knopf onclick={() => (kopiert = true)}>Kopie erstellen</Knopf><Knopf onclick={() => (druckt = true)}>Als PDF speichern …</Knopf>{/if}
        </div>
      </div>
      {#if vorraete.length}<dl class="vorraete">{#each vorraete as w (w.id)}<div><dt>{w.name}</dt><dd>{w.zahl}</dd></div>{/each}</dl>{/if}
    </header>
    {#if druckt}<Druckfenster stand={{ bogen: b, rechnung: f.rechnung, kampf: f.kampf, finde: regel }} bild={b.bild ? welt.bild(bogen || b.id, b.bild) : null} zeile={kopf ? `${anlass}, eingefroren am ${new Date(kopf.am).toLocaleDateString("de-DE", { dateStyle: "long" })}` : ""} onschliessen={() => (druckt = false)} />{/if}
    {#if kopiert}<Kopiefenster {bogen} {fassung} name={b.name} onschliessen={() => (kopiert = false)} />{/if}
    <div class="zwei">
      <div class="links">
        {#each bloecke as [titel, form, liste] (titel)}{#if liste.length}<Bogenblock {titel}><Werteblock {form} werte={[...liste]} bogen={b} farbe={(id) => regel(id)?.felder?.Farbe} /></Bogenblock>{/if}{/each}
      </div>
      {#if probengruppen.length}
        <Bogenblock titel="Proben">
          <div class="proben">
            {#each probengruppen as g (g.g)}
              <section aria-label={g.name}>
                <h3>{g.name}</h3>
                <ol>{#each g.da as p (p.id)}<li class:top={p.punkte === g.hoechste}><b>{p.punkte}</b><span>{p.name}{#if p.vorteil} <i title={vorteilswort(p.vorteil)}>{(p.vorteil > 0 ? "▲" : "▼").repeat(Math.abs(p.vorteil))}<span class="unsichtbar"> {vorteilswort(p.vorteil)}</span></i>{/if}</span></li>{/each}</ol>
                {#if g.ohne.length}<p class="ohne"><em>Ohne Punkte:</em> {g.ohne.map((p) => p.name).join(", ")}</p>{/if}
              </section>
            {/each}
          </div>
          <p class="leise legende">Die höchste Zahl jeder Gruppe ist hervorgehoben. ▲ heißt Vorteil, ▼ Nachteil.</p>
        </Bogenblock>
      {/if}
    </div>
    {#if weitere.length}<Bogenblock titel="Weitere Werte"><ul class="weitere">{#each weitere as w (w.id)}<li><strong>{w.zahl}</strong><span>{w.name}</span></li>{/each}</ul></Bogenblock>{/if}
    <div class="drei">
      {#if f.kampf.aktionen.length}<Bogenblock titel="Kampf und Zauber">{#each f.kampf.aktionen as a (a.id)}{@render falte(a.name, a.text, a.kosten.map((k) => `${k.menge} ${k.name}`).join(", "))}{/each}</Bogenblock>{/if}
      {#if gewaehlt.length}<Bogenblock titel="Eigenschaften und Skills">{#each gewaehlt as w (w.id)}{@render falte(w.name, w.text, w.art)}{/each}</Bogenblock>{/if}
      {#if b.gegenstaende?.length}<Bogenblock titel="Inventar">{#each b.gegenstaende as g (g.id)}{@render falte(regel(g.vorlage)?.name || g.name || "Ohne Namen", g.text || regel(g.vorlage)?.text, [Number(g.anzahl ?? 1) > 1 ? `${g.anzahl}×` : "", g.angelegt ? "angelegt" : ""].filter(Boolean).join(", "))}{/each}</Bogenblock>{/if}
    </div>
    {#each f.werkzeuge ?? [] as { id, werkzeug: w } (id)}{@const name = w.name || ARTEN[w.art ?? ""] || "Werkzeug"}
      <Bogenblock titel={name}>
        {#if w.art === "buch"}
          <ul>{#each eintraege(id) as e (e.id)}<li>{e.name || "Ohne Titel"}<span class="leise"> {(e.felder ?? []).map((x) => x.wert).filter(Boolean).join(", ")}</span></li>{:else}<li class="leise">Kein Eintrag.</li>{/each}</ul>
        {:else}
          <ul>{#each (w.zeilen ?? []).filter((x) => w.art !== "sternkarte" || x.status === "erfuellt") as x (x.id)}<li>{x.name || "Ohne Namen"}<span class="leise"> {w.art === "siegel" ? (STAND[x.status ?? ""] ?? "offen") : (x.text ?? "")}</span></li>{:else}<li class="leise">Leer.</li>{/each}</ul>
        {/if}
      </Bogenblock>
    {/each}
    {#each seiten as s (s.id)}<Bogenblock titel={s.titel || "Notiz"}><Langtext fest text={s.text ?? ""} beschriftung={s.titel || "Notiz"} onfertig={async () => {}} /></Bogenblock>{/each}
  {/if}
</div>

<style>
  .seite {
    container: fest / inline-size;
    display: grid;
    align-content: start;
    gap: var(--abstand-3);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--bogen-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-grundbild) center top / 900px auto var(--bogen-grund);
  }
  h1,
  h3,
  p {
    margin: 0;
  }
  ul,
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  /* Der Rahmen liegt über dem Feld, damit seine Ecken ins Innere ragen dürfen. */
  .tafel {
    position: relative;
    display: grid;
    grid-template-columns: 17em minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--abstand-5);
    padding: 3.2rem;
    background: var(--bogen-feld);
  }
  .tafel::after {
    content: "";
    position: absolute;
    inset: 0;
    border: 6rem solid transparent;
    border-image: var(--fest-rahmen) 104 / 6rem stretch;
    pointer-events: none;
  }
  /* Der Rahmen einer Kampagne, eingeteilt wie auf ihrer Seite. */
  .tafel.eigen {
    padding: var(--abstand-4);
    border: 44px solid transparent;
    border-image-slice: 25%;
    border-image-repeat: stretch;
    background: var(--bogen-feld) padding-box;
  }
  .tafel.eigen::after {
    content: none;
  }
  .bild {
    aspect-ratio: 300 / 392;
    border: 2px solid var(--bogen-messing-hell);
    box-shadow: var(--schatten-2);
  }
  .bild :global(.figur) {
    border-radius: 0;
  }
  .wer {
    min-width: 0;
  }
  h1 {
    font-family: var(--bogen-schrift-titel);
    font-size: 5em;
    font-weight: 400;
    line-height: 1;
    overflow-wrap: anywhere;
  }
  h1.lang {
    font-size: 3.4em;
  }
  .titel {
    color: var(--akzent-text);
    font-family: var(--schrift-foliant);
    font-size: 1.3em;
    font-style: italic;
  }
  .unter {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0 var(--abstand-4);
    margin-top: var(--abstand-3);
    font-size: 1.4em;
  }
  .unter strong {
    color: var(--akzent-text);
    font-family: var(--bogen-schrift-titel);
    font-size: 1.35em;
    font-weight: 400;
  }
  .wann {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-3);
    margin-top: var(--abstand-5);
    padding-top: var(--abstand-4);
    border-top: 1px solid var(--bogen-linie);
  }
  .wann p {
    flex: 1;
    min-width: 12em;
  }
  .wann p strong {
    display: block;
    font-size: 1.2em;
  }
  .wann p span {
    color: var(--text-leise);
  }
  .siegel {
    width: 4.4em;
    aspect-ratio: 74 / 77;
    background: var(--fest-siegel) center / contain no-repeat;
  }
  .vorraete {
    display: grid;
    gap: var(--abstand-3);
    margin: 0;
    text-align: center;
  }
  .vorraete div {
    display: flex;
    flex-direction: column-reverse;
    min-width: 7.5em;
    padding: var(--abstand-3);
    border: 1px solid var(--bogen-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .vorraete dd {
    margin: 0;
    color: var(--akzent-text);
    font-family: var(--bogen-schrift-titel);
    font-size: 3em;
    line-height: 1;
  }
  .zwei {
    display: grid;
    grid-template-columns: 24em minmax(0, 1fr);
    gap: var(--abstand-3);
  }
  .links {
    display: grid;
    grid-template-rows: auto 1fr;
    gap: var(--abstand-3);
    min-width: 0;
  }
  .proben {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 14em), 1fr));
    gap: var(--abstand-3) var(--abstand-5);
  }
  h3 {
    margin-bottom: var(--abstand-2);
    color: var(--akzent-text);
    font-family: var(--bogen-schrift-titel);
    font-size: 1.15em;
    font-weight: 400;
  }
  .proben li {
    display: grid;
    grid-template-columns: 2.1em minmax(0, 1fr);
    align-items: center;
    gap: var(--abstand-2);
    min-height: 2em;
  }
  .proben b {
    padding: 1px 0;
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
    font-variant-numeric: lining-nums tabular-nums;
    text-align: center;
  }
  .proben i {
    color: var(--akzent-text);
    font-size: 0.75em;
    font-style: normal;
  }
  .top {
    font-weight: 700;
  }
  .proben .top b {
    background: var(--bogen-messing-hell);
    color: var(--fest-hervor);
  }
  .ohne {
    margin-top: var(--abstand-2);
    padding-top: var(--abstand-2);
    border-top: 1px solid var(--rand);
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .legende {
    margin-top: var(--abstand-3);
  }
  .weitere {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 15em), 1fr));
    gap: var(--abstand-1) var(--abstand-4);
  }
  .weitere li {
    display: flex;
    align-items: baseline;
    gap: var(--abstand-2);
  }
  .weitere strong {
    min-width: 1.8em;
    color: var(--akzent-text);
    font-size: 1.1em;
    font-variant-numeric: lining-nums tabular-nums;
    text-align: right;
  }
  .drei {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 20em), 1fr));
    gap: var(--abstand-3);
  }
  details,
  .glatt {
    border-top: 1px solid var(--rand);
  }
  details:first-child,
  .glatt:first-child {
    border-top: 0;
  }
  summary,
  .glatt {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--abstand-3);
    padding: var(--abstand-2) 0;
  }
  summary {
    cursor: pointer;
  }
  summary span::before {
    content: "▸ ";
    color: var(--akzent-text);
  }
  details[open] summary span::before {
    content: "▾ ";
  }
  small {
    color: var(--text-leise);
    font-size: var(--text-klein);
    text-align: right;
  }
  .text {
    padding: 0 var(--abstand-3) var(--abstand-2);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  @container fest (max-width: 64rem) {
    .zwei {
      grid-template-columns: minmax(0, 1fr);
    }
    .tafel {
      grid-template-columns: 11em minmax(0, 1fr);
      gap: var(--abstand-4);
    }
    .vorraete {
      grid-column: 1 / -1;
      grid-auto-flow: column;
    }
    h1 {
      font-size: 3em;
    }
  }
</style>
