<script lang="ts">
  // Der Bogen für das Papier (0.6.26): helle A4-Fassung ohne Hintergründe. Er
  // steht nur im Dokument, solange die PDF entsteht, und am Bildschirm nie.
  // Hier wird nichts gerechnet: Alle Zahlen kommen fertig herein.
  import { vorteilswort } from "../../lib/bogen";
  import { geldteile } from "../../lib/beute.svelte";
  import { elementwort, ZUSTAND } from "../../lib/faehigkeit";
  import { beutelVon, freiesGeld } from "../../lib/geld";
  import type { Druckstand } from "../../lib/druck";
  import type { Kampfaktion } from "../../lib/kern";
  import { aktionsart, begrenzt, nameVon, type Nachschlagen } from "../../lib/regelwerk";

  let { stand, bild, zeile, texte }: { stand: Druckstand; bild: string | null; /** Unter dem Namen, etwa wann eingefroren wurde. */ zeile: string; /** Notizen und Vorgeschichte, wenn gewünscht, schon als fertiges HTML. */ texte: { titel: string; html: string }[] } = $props();
  const b = $derived(stand.bogen);
  const r = $derived(stand.rechnung);
  const finde: Nachschlagen = (id) => stand.finde(id);
  type Wert = Druckstand["rechnung"]["werte"][number];
  const wahl = (art: string) => {
    const w = b.wahl?.find((x) => x.art === art && !x.entfallen);
    return w ? (finde(w.vorlage ?? "")?.name ?? w.name ?? "") : "";
  };
  const istGrund = (w: Wert) => finde(w.id)?.liste === "grundwert" || w.gruppe === "Glück";
  const istVorrat = (w: Wert) => w.gruppe === "vorrat" && !w.id.includes(":");
  const grund = $derived(r.werte.filter(istGrund));
  const kampf = $derived(r.werte.filter((w) => !istGrund(w) && ["kampfwert", "schutz", "bewegung"].includes(w.gruppe)));
  const vorrat = $derived(r.werte.filter(istVorrat));
  const weitere = $derived(r.werte.filter((w) => !istGrund(w) && !kampf.includes(w) && !istVorrat(w)));
  const einheit = (w: Wert) => finde(w.id)?.felder?.Einheit ?? "";
  const gruppen = $derived([...new Set(r.proben.map((p) => p.gruppe))].map((g) => ({ g, name: finde(g)?.name ?? g, liste: r.proben.filter((p) => p.gruppe === g).sort((x, y) => y.punkte - x.punkte) })));
  const WAHLART: Record<string, string> = { eigenschaft: "Eigenschaft", skill: "Skill", herkunft: "Herkunft", geuebt: "Geübte Waffe", kampfkunst: "Kampfkunst", element: "Element" };
  const gewaehlt = $derived([
    ...(b.wahl ?? []).filter((w) => WAHLART[w.art ?? ""]).map((w) => ({ id: w.id, name: finde(w.vorlage ?? "")?.name ?? w.name ?? "", art: WAHLART[w.art!] + (w.entfallen ? ", gilt nicht mehr" : ""), text: finde(w.vorlage ?? "")?.text ?? w.text ?? "" })),
    ...(r.gebracht ?? []).map(([id, von]) => ({ id: `von:${id}`, name: nameVon(id, finde), art: `Eigenschaft durch ${von}`, text: finde(id)?.text ?? "" })),
  ].filter((w) => w.name));
  const angaben = (a: Kampfaktion) => [a.aktionsarten.map(aktionsart).join(", "), a.angriff !== null && `Angriff ${a.angriff}`, a.felder.Schaden && `Schaden ${a.felder.Schaden}`, a.felder[ZUSTAND] && `Zustand ${a.felder[ZUSTAND]}`, a.felder.Reichweite, a.felder.Dauer && `Dauer ${a.felder.Dauer}`, elementwort(a, finde), ...a.grenzen.map((g) => begrenzt(g)), a.kosten.map((k) => `${k.menge} ${k.name}`).join(" und ")].filter(Boolean).join(" · ");
  const geld = $derived([...geldteile(beutelVon(b), finde), ...freiesGeld(b).map((g) => `${g.zahl.toLocaleString("de-DE")} ${g.name}`)]);
  /** Eigene Kacheln: Zähler, Listen, Pfade, Effekte und Formen. Was noch nicht übergeben ist, bleibt weg. */
  const kacheln = $derived((b.seiten ?? []).filter((s) => ["effekte", "form", "pfad", "zaehler", "liste"].includes(s.art ?? "") && !s.geheim && !s.verdeckt));
  const begleiter = $derived(b.begleiter ?? []);
</script>

{#snippet aktion(a: Kampfaktion)}
  <div class="eintrag"><p><strong>{a.name}</strong> <small>{angaben(a)}</small></p>{#if a.text}<p class="text">{a.text}</p>{/if}</div>
{/snippet}

<div class="druckbogen" aria-hidden="true">
  <header>
    {#if bild}<img src={bild} alt="" />{/if}
    <div>
      <h1>{b.name || "Ohne Namen"}</h1>
      {#if b.titel}<p><em>{b.titel}</em></p>{/if}
      <p><strong>Level {r.level}</strong> {[wahl("volk"), wahl("unterklasse") || wahl("klasse"), wahl("nebenunterklasse")].filter(Boolean).join(", ")}</p>
      {#if zeile}<p><small>{zeile}</small></p>{/if}
    </div>
    <dl>{#each vorrat as w (w.id)}{@const s = r.werte.find((x) => x.id === `schlaf:${w.id}`)}<div><dt>{w.name}</dt><dd><span class="feld"></span> / {w.zahl}</dd>{#if s?.zahl}<small>bei Schlaf +{s.zahl}</small>{/if}</div>{/each}</dl>
  </header>

  {#each [["Grundwerte", grund], ["Kampfwerte", kampf], ["Weitere Werte", weitere]] as const as [titel, liste] (titel)}
    {#if liste.length}
      <section class="ganz"><h2>{titel}</h2><ul class="werte">{#each liste as w (w.id)}<li><span>{w.name}</span><strong>{w.zahl}{einheit(w) ? ` ${einheit(w)}` : ""}</strong></li>{/each}</ul></section>
    {/if}
  {/each}
  {#if r.merkmale.length}<p class="ganz"><strong>Merkmale:</strong> {r.merkmale.map((m) => m.name).join(", ")}</p>{/if}

  {#if gruppen.length}
    <section><h2>Proben</h2>
      <div class="proben">{#each gruppen as g (g.g)}<div class="ganz"><h3>{g.name}</h3><ul>{#each g.liste as p (p.id)}<li><strong>{p.punkte}</strong><span>{p.name}{p.vorteil ? ` (${vorteilswort(p.vorteil)})` : ""}</span><small>{p.werte.map(([, w]) => w).join(" / ")}</small></li>{/each}</ul></div>{/each}</div>
    </section>
  {/if}
  {#if stand.kampf.aktionen.length}<section><h2>Kampf und Zauber</h2>{#each stand.kampf.aktionen as a, i (i)}{@render aktion(a)}{/each}</section>{/if}
  {#if gewaehlt.length}<section><h2>Eigenschaften und Skills</h2>{#each gewaehlt as w (w.id)}<div class="eintrag"><p><strong>{w.name}</strong> <small>{w.art}</small></p>{#if w.text}<p class="text">{w.text}</p>{/if}</div>{/each}</section>{/if}
  {#if b.gegenstaende?.length || geld.length}
    <section><h2>Inventar</h2>
      {#if geld.length}<p><strong>Geld:</strong> {geld.join(", ")}</p>{/if}
      {#each b.gegenstaende ?? [] as g (g.id)}{@const text = g.text || finde(g.vorlage ?? "")?.text}<div class="eintrag"><p><strong>{g.name || finde(g.vorlage ?? "")?.name || "Ohne Namen"}</strong> <small>{[Number(g.anzahl ?? 1) !== 1 ? `${g.anzahl}×` : "", g.angelegt ? "angelegt" : (g.ordner ?? "")].filter(Boolean).join(", ")}</small></p>{#if text}<p class="text">{text}</p>{/if}</div>{/each}
    </section>
  {/if}
  {#each begleiter as x (x.id)}
    <section><h2>Begleiter: {x.name || finde(x.vorlage ?? "")?.name || "Ohne Namen"}</h2>
      {#if x.text}<p class="text">{x.text}</p>{/if}
      {#if Object.keys(x.werte ?? {}).length}<ul class="werte">{#each Object.entries(x.werte ?? {}) as [n, w] (n)}<li><span>{nameVon(n, finde)}</span><strong>{w}</strong></li>{/each}</ul>{/if}
      {#each stand.kampf.begleitung?.find((y) => y.id === x.id)?.aktionen ?? [] as a, i (i)}{@render aktion(a)}{/each}
    </section>
  {/each}
  {#each kacheln as s (s.id)}
    <section><h2>{s.titel || "Ohne Titel"}</h2>
      {#if s.text}<p class="text">{s.text}</p>{/if}
      {#each (s.stufen ?? []).filter((x) => !x.verdeckt) as x (x.id)}<div class="eintrag"><p><strong>{x.titel || "Ohne Titel"}</strong> <small>{x.geschafft ? "gilt" : ""}</small></p>{#if x.text}<p class="text">{x.text}</p>{/if}</div>{/each}
      {#each s.zeilen ?? [] as x (x.id)}<div class="eintrag"><p><strong>{x.name}</strong> {[x.aktuell !== null && x.aktuell !== undefined ? `${x.aktuell}${x.hoechstens ? ` / ${x.hoechstens}` : ""}` : "", ...Object.values(x.felder ?? {})].filter(Boolean).join(", ")}</p></div>{/each}
    </section>
  {/each}
  {#each texte as t, i (i)}<section><h2>{t.titel}</h2><div class="text html">{@html t.html}</div></section>{/each}
</div>

<style>
  /* Am Bildschirm gibt es dieses Blatt nicht, im Druck nur dieses. */
  .druckbogen {
    display: none;
  }
  @page {
    size: A4;
    margin: 14mm 13mm 16mm;
    @bottom-right {
      content: "Seite " counter(page) " von " counter(pages);
      font-size: 8pt;
    }
  }
  @media print {
    :global(html),
    :global(body) {
      height: auto !important;
      min-height: 0 !important;
      overflow: visible !important;
      background: none !important;
      font-size: 10pt !important;
    }
    :global(body > *:not(.druckbogen)),
    :global(body::before),
    :global(body::after) {
      display: none !important;
    }
    .druckbogen {
      display: block;
      color: var(--druck-tinte);
      font-family: var(--schrift-foliant);
      font-size: 9.5pt;
      line-height: 1.35;
    }
  }
  header {
    display: flex;
    align-items: center;
    gap: 6mm;
    padding-bottom: 3mm;
    border-bottom: 1.5pt solid var(--druck-tinte);
  }
  header > div {
    flex: 1;
  }
  header img {
    width: 28mm;
    height: 36mm;
    object-fit: cover;
    object-position: 50% 20%;
  }
  h1,
  h2,
  h3,
  p,
  ul,
  dl,
  dd {
    margin: 0;
    padding: 0;
    color: inherit;
  }
  h1 {
    font-size: 24pt;
    line-height: 1.1;
  }
  h2 {
    margin-top: 5mm;
    border-bottom: 0.5pt solid var(--druck-linie);
    font-size: 13pt;
    break-after: avoid;
  }
  h3 {
    margin-top: 2mm;
    font-size: 10.5pt;
    break-after: avoid;
  }
  small {
    color: var(--druck-leise);
    font-size: 8.5pt;
  }
  dl {
    display: grid;
    gap: 1.5mm;
    text-align: right;
  }
  dl div {
    display: grid;
  }
  dd {
    font-size: 13pt;
    font-weight: 700;
  }
  /* Platz, um den jetzigen Stand mit Bleistift einzutragen. */
  .feld {
    display: inline-block;
    width: 14mm;
    height: 5mm;
    border-bottom: 0.5pt solid var(--druck-tinte);
  }
  ul {
    list-style: none;
  }
  .ganz,
  .eintrag,
  li {
    break-inside: avoid;
  }
  .werte {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    column-gap: 6mm;
  }
  li {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 2mm;
    padding: 0.6mm 0;
    border-bottom: 0.25pt dotted var(--druck-linie);
  }
  .proben {
    columns: 3;
    column-gap: 6mm;
  }
  /* Der Abstand steht unten: Oben fällt er in der ersten Spalte weg, in der nächsten nicht. */
  .proben h3 {
    margin-top: 0;
  }
  .proben .ganz {
    padding-bottom: 2mm;
  }
  .proben li strong {
    min-width: 5mm;
    text-align: right;
  }
  .proben li span {
    flex: 1;
  }
  .eintrag {
    padding: 1.2mm 0;
    border-bottom: 0.25pt dotted var(--druck-linie);
  }
  .text {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    orphans: 3;
    widows: 3;
  }
  .html {
    white-space: normal;
  }
  .html :global(a) {
    color: inherit;
    text-decoration: none;
  }
  .html :global(img) {
    max-width: 100%;
  }
</style>
