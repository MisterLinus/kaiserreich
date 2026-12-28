<script lang="ts">
  // Ein eingefrorener Bogen (0.6.13), nur zum Ansehen. Jede Zahl steht so in
  // der Datei; hier wird nichts gerechnet und nichts nachgeschlagen.
  import Figur from "../ansichten/welt/Figur.svelte";
  import Langtext from "../ansichten/bogen/Langtext.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import { stilklasse } from "../lib/bogenstil";
  import { ARTEN } from "../lib/werkzeugkacheln";
  import { fehlertext, ladeFest, type Festteil } from "../lib/kern";

  let { bogen, fassung, datei }: { bogen: string; fassung: string; datei: string } = $props();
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
  const KAMPF = ["kampfwert", "schutz", "bewegung"];
  const titelVon = (w: { id: string; gruppe: string }) => (regel(w.id)?.liste === "grundwert" || w.gruppe === "Glück" ? "Grundwerte" : KAMPF.includes(w.gruppe) ? "Kampfwerte" : w.gruppe === "vorrat" ? "Vorräte" : "Weitere Werte");
  const werte = $derived(["Grundwerte", "Kampfwerte", "Vorräte", "Weitere Werte"].map((t) => [t, (f?.rechnung.werte ?? []).filter((w) => titelVon(w) === t)] as const).filter(([, l]) => l.length));
  const probengruppen = $derived([...new Set((f?.rechnung.proben ?? []).map((p) => p.gruppe))].map((g) => ({ g, name: regel(g)?.name ?? g, liste: (f?.rechnung.proben ?? []).filter((p) => p.gruppe === g) })));
  /** Eigenschaften, Skills und was er sonst gewählt hat, mit dem Regeltext von damals. */
  const gewaehlt = $derived((b?.wahl ?? []).filter((w) => !["volk", "unterklasse", "klasse"].includes(w.art ?? "")).map((w) => ({ id: w.id, name: regel(w.vorlage)?.name ?? w.name ?? "", text: regel(w.vorlage)?.text ?? w.text ?? "" })).filter((w) => w.name));
  const STAND: Record<string, string> = { bestanden: "vergeben", angemeldet: "angemeldet" };
  const eintraege = (id: string) => (b?.bucheintraege ?? []).filter((e) => e.buch === id);
  const seiten = $derived((b?.seiten ?? []).filter((s) => s.text?.trim()));
</script>

<div class="bogenstil seite {stilklasse(b?.stil)}">
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{:else if !f || !b}<p class="leise">Der Bogen wird geladen …</p>{:else}
    <Hinweis ruhig>Dieser Bogen ist eingefroren. Alle Zahlen und Texte stehen so da wie an diesem Tag, auch wenn sich die Regeln seitdem geändert haben.</Hinweis>
    <header>
      <span class="bild"><Figur wer={bogen || b.id} name={b.name} bild={b.bild ?? ""} /></span>
      <div><h1>{b.name || "Ohne Namen"}</h1>{#if b.titel}<p>{b.titel}</p>{/if}<p>Level {f.rechnung.level}{[wahl("volk"), wahl("unterklasse")].filter(Boolean).map((x) => `, ${x}`).join("")}</p></div>
    </header>
    <div class="werte">
      {#each werte as [titel, liste] (titel)}
        <section aria-label={titel}><h2>{titel}</h2><dl>{#each liste as w (w.id)}<dt>{w.name}</dt><dd>{w.zahl}</dd>{/each}</dl></section>
      {/each}
    </div>
    {#if probengruppen.length}
      <h2>Proben</h2>
      <div class="werte">{#each probengruppen as g (g.g)}<section aria-label={g.name}><h3>{g.name}</h3><dl>{#each g.liste as p (p.id)}<dt>{p.name}{p.vorteil > 0 ? " (Vorteil)" : p.vorteil < 0 ? " (Nachteil)" : ""}</dt><dd>{p.punkte}</dd>{/each}</dl></section>{/each}</div>
    {/if}
    {#if f.kampf.aktionen.length}
      <h2>Kampf und Zauber</h2>
      {#each f.kampf.aktionen as a (a.id)}<details><summary>{a.name}{a.kosten.length ? ` (${a.kosten.map((k) => `${k.menge} ${k.name}`).join(", ")})` : ""}</summary><p class="text">{a.text || "Ohne Beschreibung."}</p></details>{/each}
    {/if}
    {#if gewaehlt.length}
      <h2>Eigenschaften und Skills</h2>
      {#each gewaehlt as w (w.id)}<details><summary>{w.name}</summary><p class="text">{w.text || "Ohne Beschreibung."}</p></details>{/each}
    {/if}
    {#if b.gegenstaende?.length}
      <h2>Inventar</h2>
      <ul>{#each b.gegenstaende as g (g.id)}<li>{regel(g.vorlage)?.name ?? g.name}{Number(g.anzahl ?? 1) > 1 ? ` (${g.anzahl}×)` : ""}{#if g.text}<span class="leise"> {g.text}</span>{/if}</li>{/each}</ul>
    {/if}
    {#each f.werkzeuge ?? [] as { id, werkzeug: w } (id)}{@const name = w.name || ARTEN[w.art ?? ""] || "Werkzeug"}
      <section aria-label={name}>
        <h2>{name}</h2>
        {#if w.art === "buch"}
          <ul>{#each eintraege(id) as e (e.id)}<li>{e.name || "Ohne Titel"}<span class="leise"> {(e.felder ?? []).map((x) => x.wert).filter(Boolean).join(", ")}</span></li>{:else}<li class="leise">Kein Eintrag.</li>{/each}</ul>
        {:else}
          <ul>{#each (w.zeilen ?? []).filter((x) => w.art !== "sternkarte" || x.status === "erfuellt") as x (x.id)}<li>{x.name || "Ohne Namen"}<span class="leise"> {w.art === "siegel" ? (STAND[x.status ?? ""] ?? "offen") : (x.text ?? "")}</span></li>{:else}<li class="leise">Leer.</li>{/each}</ul>
        {/if}
      </section>
    {/each}
    {#each seiten as s (s.id)}<section aria-label={s.titel || "Notiz"}><h2>{s.titel || "Notiz"}</h2><Langtext fest text={s.text ?? ""} beschriftung={s.titel || "Notiz"} onfertig={async () => {}} /></section>{/each}
  {/if}
</div>

<style>
  .seite {
    display: grid;
    gap: var(--abstand-3);
    padding: var(--abstand-4);
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-4);
  }
  .bild {
    width: 10rem;
    height: 13rem;
  }
  h1,
  h2,
  h3,
  p {
    margin: 0;
  }
  .werte {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(14rem, 1fr));
    gap: var(--abstand-4);
  }
  dl {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: var(--abstand-1) var(--abstand-2);
    margin: var(--abstand-1) 0 0;
  }
  dd {
    margin: 0;
    font-variant-numeric: tabular-nums;
    text-align: right;
  }
  .text {
    padding: var(--abstand-1) var(--abstand-3);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
