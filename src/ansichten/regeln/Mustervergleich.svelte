<script lang="ts">
  // Erfundene Musterfiguren als Tabelle und Kurve (0.6.16), von Level 0 bis
  // zum letzten Level der gewählten Regeln. Baut auf der Rechenprobe auf.
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Karte from "../../design/Karte.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import { fehlertext, rechneMuster, type Figurwahl, type Muster } from "../../lib/kern";
  import { mitSchicht } from "../../lib/kampagne";
  import { kampagnen } from "../../lib/kampagnen.svelte";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { gruppenname } from "../../lib/regelwerk";
  import { achse, HOECHSTENS, musterzahl } from "../../lib/vergleich";

  $effect(() => buch.oeffne());
  $effect(() => kampagnen.oeffne());

  const leer = (): Figurwahl => ({ level: 0, volk: "", unterklasse: "", nebenunterklasse: "", herkunft: "", eigenschaften: [], waffe: "", ruestung: "", schild: "" });
  let figuren = $state<Figurwahl[]>([leer(), leer()]);
  let kampagne = $state("");
  let mitEntwurf = $state(true);
  let level = $state(0);
  let kurve = $state("");
  let nurUnterschiede = $state(false);
  let muster = $state.raw<Muster | null>(null);
  let fehler = $state<string | null>(null);
  let runde = 0;

  const eigene = $derived((kampagnen.stand?.kampagnen ?? []).filter((k) => k.regeln?.length));
  const gewaehlte = $derived(eigene.find((k) => k.id === kampagne));
  const grund = $derived(mitEntwurf ? buch.eintraege : (buch.stand?.eintraege ?? []));
  const regeln = $derived(mitSchicht(grund, gewaehlte?.regeln ?? []));
  const finde = $derived.by(() => {
    const nach = new Map(regeln.map((e) => [e.id, e]));
    return (id: string) => nach.get(id) ?? buch.finde(id);
  });

  // Andere Regeln, andere Einträge: Was es dort nicht gibt, rechnet nicht mit.
  const gilt = (id: string) => (id && regeln.some((e) => e.id === id) ? id : "");
  const gemeint = $derived(figuren.map((f) => ({ ...$state.snapshot(f), volk: gilt(f.volk), unterklasse: gilt(f.unterklasse), nebenunterklasse: gilt(f.nebenunterklasse), waffe: gilt(f.waffe), ruestung: gilt(f.ruestung), schild: gilt(f.schild) })));
  $effect(() => {
    if (!buch.stand?.eintraege.length && !buch.offen) return;
    const [wer, wo, entwurf, meine] = [gemeint, gewaehlte?.id ?? null, mitEntwurf && buch.offen ? buch.entwurf : null, ++runde];
    // Beim Durchklicken rechnet nur die letzte Wahl.
    const bald = setTimeout(
      () =>
        rechneMuster(wer, wo, entwurf).then(
          (m) => meine === runde && ((muster = m), (fehler = null), (level = Math.min(level, m.level))),
          (e) => meine === runde && ((muster = null), (fehler = fehlertext(e))),
        ),
      120,
    );
    return () => clearTimeout(bald);
  });

  const FELDER = [
    ["volk", "volk", "Volk"],
    ["unterklasse", "unterklasse", "Klasse"],
    ["nebenunterklasse", "unterklasse", "Nebenklasse"],
    ["waffe", "waffe", "Waffe"],
    ["ruestung", "ruestung", "Rüstung"],
    ["schild", "schild", "Schild"],
  ] as const;
  const zurWahl = $derived(
    Object.fromEntries(
      ["volk", "unterklasse", "waffe", "ruestung", "schild"].map((l) => [
        l,
        [{ wert: "", anzeige: "–" }, ...regeln.filter((e) => e.liste === l).map((e) => ({ wert: e.id, anzeige: l === "unterklasse" ? `${(e.bezug ?? []).map((id) => finde(id)?.name ?? "").join("")} – ${e.name}` : e.name }))],
      ]),
    ),
  );
  const name = (i: number) => {
    const f = gemeint[i];
    const teile = [f?.volk, f?.unterklasse, f?.nebenunterklasse].filter(Boolean).map((id) => finde(id)?.name ?? "");
    return `${i + 1}: ${teile.join(", ") || "nur Grundwerte"}`;
  };

  const TITEL: Record<string, string> = { punkte: "Punkte zum Verteilen (nicht eingerechnet)", wahl: "Freie Wahl (nicht eingerechnet)" };
  const zeilen = $derived((muster?.zeilen ?? []).filter((x) => !nurUnterschiede || new Set(x.zahlen.map((l, i) => `${l[level]}/${x.vorteil[i][level]}`)).size > 1));
  const teile = $derived.by(() => {
    const aus = new Map<string, typeof zeilen>();
    for (const x of zeilen) {
      const t = TITEL[x.art] ?? (x.art === "probe" ? `Proben, gelingt zu: ${gruppenname(x.gruppe, finde)}` : x.gruppe ? gruppenname(x.gruppe, finde) : "Werte");
      aus.set(t, [...(aus.get(t) ?? []), x]);
    }
    return [...aus];
  });
  const schluessel = (x: { art: string; id: string }) => `${x.art}/${x.id}`;
  const linie = $derived(muster?.zeilen.find((x) => schluessel(x) === kurve) ?? muster?.zeilen[0]);

  // Die Kurve: Level nach rechts, der Wert nach oben.
  const [B, H, L, U] = [640, 260, 52, 28];
  const zahlen = $derived((linie?.zahlen ?? []).flat().filter((n): n is number => n !== null));
  const striche = $derived(zahlen.length ? achse(Math.min(...zahlen), Math.max(...zahlen)) : []);
  const x = (l: number) => L + (l / Math.max(1, muster?.level ?? 1)) * (B - L - 16);
  const y = (n: number) => H - U - ((n - striche[0]) / (striche.at(-1)! - striche[0])) * (H - U - 12);
  const weg = (l: (number | null)[]) => l.map((n, i) => (n === null ? "" : `${i && l[i - 1] !== null ? "L" : "M"}${x(i).toFixed(1)} ${y(n).toFixed(1)}`)).join("");
  const levelstriche = $derived(Array.from({ length: (muster?.level ?? 0) + 1 }, (_, i) => i).filter((l) => l % ((muster?.level ?? 0) > 30 ? 10 : 5) === 0));
</script>

<p class="leise">Erfundene Figuren mit je 2 gekauften Punkten in jedem Grundwert und 3 in jeder Probe, reihum verteiltem Zuwachs und Durchschnittswürfen. Kampfkünste und andere freie Wahlen fehlen: Klassen, deren Stärke dort liegt, wirken schwächer, als sie sind.</p>
{#if buch.fehler || fehler}<Hinweis art="fehler">{buch.fehler ?? fehler}</Hinweis>{/if}
{#if buch.stand && !buch.eintraege.length}
  <Hinweis ruhig>Hier stehen noch keine Regeln.</Hinweis>
{:else if buch.stand}
  <Karte titel="Figuren">
    {#each figuren as f, i (i)}
      <fieldset>
        <legend><span class="probe r{i + 1}" aria-hidden="true"></span>{name(i)}</legend>
        <div class="wahl">
          {#each FELDER as [feld, liste, titel] (feld)}
            <Auswahl beschriftung={titel} nebenbei bind:wert={f[feld]} moeglichkeiten={zurWahl[liste]} />
          {/each}
        </div>
        {#if figuren.length > 1}<Knopf art="still" aria-label={`Figur ${i + 1} entfernen`} onclick={() => (figuren = figuren.filter((_, n) => n !== i))}>Entfernen</Knopf>{/if}
      </fieldset>
    {/each}
    <div class="reihe">
      {#if figuren.length < HOECHSTENS}<Knopf onclick={() => (figuren = [...figuren, { ...$state.snapshot(figuren.at(-1)!) }])}>Weitere Figur</Knopf>{/if}
      {#if eigene.length}<Auswahl beschriftung="Regeln" nebenbei bind:wert={kampagne} moeglichkeiten={[{ wert: "", anzeige: "Grundregeln" }, ...eigene.map((k) => ({ wert: k.id, anzeige: `Kampagne ${k.name}` }))]} />{/if}
      {#if buch.offen}<Schalter beschriftung="Mit deinem Entwurf rechnen" bind:an={mitEntwurf} />{/if}
    </div>
  </Karte>

  {#if muster && linie}
    <Karte titel="Kurve">
      <Auswahl beschriftung="Wert" nebenbei bind:wert={() => schluessel(linie), (w) => (kurve = w)} moeglichkeiten={muster.zeilen.map((z) => ({ wert: schluessel(z), anzeige: z.art === "probe" ? `Probe: ${z.name}` : z.art === "wahl" ? `Freie Wahl: ${z.name}` : z.art === "punkte" ? `Zu verteilen: ${z.name}` : z.name }))} />
      <svg viewBox="0 0 {B} {H}" role="img" aria-label={`${linie.name} je Level. Die Zahlen stehen in der Tabelle darunter.`}>
        {#each striche as n (n)}
          <line class="gitter" x1={L} x2={B - 16} y1={y(n)} y2={y(n)} />
          <text x={L - 8} y={y(n) + 4} text-anchor="end">{linie.art === "probe" ? `${n / 10} %` : n}</text>
        {/each}
        {#each levelstriche as l (l)}<text x={x(l)} y={H - 8} text-anchor="middle">{l}</text>{/each}
        <line class="jetzt" x1={x(level)} x2={x(level)} y1="8" y2={H - U} />
        {#each linie.zahlen as l, i (i)}
          <path class="linie r{i + 1}" d={weg(l)} />
          {#if l[level] !== null && l[level] !== undefined}<circle class="r{i + 1}" cx={x(level)} cy={y(l[level]!)} r="4" />{/if}
        {/each}
      </svg>
      <ul class="legende">
        {#each linie.zahlen as l, i (i)}<li><span class="probe r{i + 1}" aria-hidden="true"></span>{name(i)}: <strong>{musterzahl(linie, l[level], linie.vorteil[i][level])}</strong></li>{/each}
      </ul>
      <label class="level">Level {level}<input type="range" min="0" max={muster.level} bind:value={level} /></label>
    </Karte>
    <Karte titel={`Alle Werte auf Level ${level}`}>
      <Schalter beschriftung="Nur Unterschiede zeigen" bind:an={nurUnterschiede} />
      <div class="rahmen">
        <table>
          <thead><tr><th scope="col">Wert</th>{#each figuren as _, i (i)}<th scope="col"><span class="probe r{i + 1}" aria-hidden="true"></span>{name(i)}</th>{/each}</tr></thead>
          {#each teile as [t, werte] (t)}
            <tbody>
              <tr><th scope="rowgroup" colspan={figuren.length + 1} class="gruppe">{t}</th></tr>
              {#each werte as w (schluessel(w))}
                <tr>
                  <th scope="row"><button type="button" class="verweis" title="Als Kurve zeigen" onclick={() => (kurve = schluessel(w))}>{w.name}</button></th>
                  {#each w.zahlen as l, i (i)}<td>{musterzahl(w, l[level], w.vorteil[i][level])}</td>{/each}
                </tr>
              {/each}
            </tbody>
          {/each}
        </table>
      </div>
      {#if !zeilen.length}<p class="leise">Auf Level {level} ist alles gleich.</p>{/if}
    </Karte>
  {:else if !fehler}
    <p class="leise">Rechnet …</p>
  {/if}
{/if}

<style>
  p {
    margin: 0;
  }
  fieldset {
    margin: 0;
    padding: var(--abstand-2) 0 var(--abstand-3);
    border: 0;
    border-bottom: var(--rahmen) solid var(--rand);
  }
  legend {
    padding: 0;
    font-weight: 600;
  }
  .wahl {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(11rem, 1fr));
    gap: var(--abstand-3);
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-3);
  }
  svg {
    display: block;
    width: 100%;
    max-width: 60rem;
    height: auto;
  }
  text {
    fill: var(--text-leise);
    font-size: 12px;
  }
  .gitter {
    stroke: var(--rand);
  }
  .jetzt {
    stroke: var(--text-leise);
    stroke-dasharray: 2 4;
  }
  .linie {
    fill: none;
    stroke: var(--reihe);
    stroke-width: 2.5;
    stroke-dasharray: var(--strichart);
  }
  circle {
    fill: var(--reihe);
  }
  /* Farbe und Strichart zusammen: Die Linien bleiben auch ohne Farbe zu unterscheiden. */
  .r1 {
    --reihe: var(--reihe-1);
    --strichart: none;
    --randart: solid;
  }
  .r2 {
    --reihe: var(--reihe-2);
    --strichart: 9 5;
    --randart: dashed;
  }
  .r3 {
    --reihe: var(--reihe-3);
    --strichart: 2 5;
    --randart: dotted;
  }
  .r4 {
    --reihe: var(--reihe-4);
    --strichart: 14 4 2 4;
    --randart: double;
  }
  .probe {
    display: inline-block;
    width: 1.75rem;
    margin-right: var(--abstand-2);
    border-top: 4px var(--randart) var(--reihe);
    vertical-align: middle;
  }
  .legende {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1) var(--abstand-5);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .level {
    display: flex;
    flex-direction: column;
    max-width: 60rem;
  }
  .level input {
    min-height: var(--ziel);
    accent-color: var(--akzent);
  }
  .rahmen {
    overflow-x: auto;
  }
  table {
    border-collapse: collapse;
    width: 100%;
    font-variant-numeric: tabular-nums;
  }
  th,
  td {
    padding: var(--abstand-1) var(--abstand-3);
    border-bottom: var(--rahmen) solid var(--rand);
    text-align: left;
    vertical-align: top;
    font-weight: inherit;
  }
  thead th {
    min-width: 9rem;
    font-weight: 600;
  }
  .gruppe {
    padding-top: var(--abstand-4);
    font-family: var(--schrift-titel);
    font-size: var(--text-gross);
  }
  .verweis {
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    text-decoration: underline dotted;
    cursor: pointer;
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
