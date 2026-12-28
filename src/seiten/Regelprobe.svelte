<script lang="ts">
  // Die Rechenprobe (0.6.1): eine erfundene Figur, damit man sieht, was die
  // Regeln ausrechnen und aus welchen Teilen jede Zahl besteht.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Schalter from "../design/Schalter.svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import { fehlertext, rechneProbefigur, type Figurwahl, type Rechenteil, type Rechnung } from "../lib/kern";
  import { regelbuch as buch } from "../lib/regelbuch.svelte";
  import { gruppenname } from "../lib/regelwerk";

  $effect(() => buch.oeffne());
  let wahl = $state<Figurwahl>({ level: 1, volk: "", unterklasse: "", nebenunterklasse: "", herkunft: "", eigenschaften: [], waffe: "", ruestung: "", schild: "" });
  let mitEntwurf = $state(true);
  let rechnung = $state.raw<Rechnung | null>(null);
  let fehler = $state<string | null>(null);
  let runde = 0;

  $effect(() => {
    if (!buch.stand?.eintraege.length && !buch.offen) return;
    const w = $state.snapshot(wahl);
    const entwurf = mitEntwurf && buch.offen ? buch.entwurf : null;
    const meine = ++runde;
    rechneProbefigur(w, entwurf).then(
      (r) => meine === runde && ((rechnung = r), (fehler = null)),
      (e) => meine === runde && (fehler = fehlertext(e)),
    );
  });

  const FELDER = [
    ["volk", "volk", "Volk"],
    ["unterklasse", "unterklasse", "Unterklasse"],
    ["nebenunterklasse", "unterklasse", "Nebenklasse"],
    ["herkunft", "herkunft", "Herkunft"],
    ["waffe", "waffe", "Geübte Waffe"],
    ["ruestung", "ruestung", "Rüstung"],
    ["schild", "schild", "Schild"],
  ] as const;
  const zurWahl = (liste: string) => [
    { wert: "", anzeige: "–" },
    ...buch.eintraege.filter((e) => e.liste === liste).map((e) => ({ wert: e.id, anzeige: liste === "unterklasse" ? `${(e.bezug ?? []).map((id) => buch.finde(id)?.name ?? "").join("")} – ${e.name}` : e.name })),
  ];
  const nachGruppe = <T extends { gruppe: string }>(liste: T[]) => {
    const aus = new Map<string, T[]>();
    for (const x of liste) aus.set(x.gruppe, [...(aus.get(x.gruppe) ?? []), x]);
    return [...aus];
  };
  const teil = (t: Rechenteil) => [t.quelle, t.text, t.zahl].filter(Boolean).join(" ");
  const vorteil = (n: number) => (n > 1 ? "doppelter Vorteil" : n === 1 ? "Vorteil" : n < -1 ? "doppelter Nachteil" : n < 0 ? "Nachteil" : "");
  const eigenschaften = $derived(buch.eintraege.filter((e) => e.liste === "eigenschaft"));
</script>

<h2>Rechenprobe</h2>
<p class="leise">Eine erfundene Figur mit je 2 gekauften Punkten in jedem Grundwert, 3 Punkten in jeder Probe und Durchschnittswürfen. Gespeichert wird nichts.</p>
{#if buch.fehler || fehler}<Hinweis art="fehler">{buch.fehler ?? fehler}</Hinweis>{/if}
{#if buch.stand && !buch.eintraege.length}
  <Hinweis ruhig>Hier stehen noch keine Regeln.</Hinweis>
{:else if buch.stand}
  <Karte titel="Figur">
    <div class="wahl">
      <label>Level <input type="number" min="0" max="99" value={wahl.level} oninput={(e) => (wahl.level = Math.min(99, Math.max(0, Math.trunc(Number(e.currentTarget.value) || 0))))} /></label>
      {#each FELDER as [feld, liste, titel] (feld)}
        <Auswahl beschriftung={titel} bind:wert={wahl[feld]} moeglichkeiten={zurWahl(liste)} />
      {/each}
      <Auswahl
        beschriftung="Eigenschaft hinzufügen"
        bind:wert={() => "", (id) => id && !wahl.eigenschaften.includes(id) && (wahl.eigenschaften = [...wahl.eigenschaften, id])}
        moeglichkeiten={zurWahl("eigenschaft")}
      />
    </div>
    {#if wahl.eigenschaften.length}
      <div class="marken">
        {#each eigenschaften.filter((e) => wahl.eigenschaften.includes(e.id)) as e (e.id)}
          <button type="button" title="Entfernen" onclick={() => (wahl.eigenschaften = wahl.eigenschaften.filter((x) => x !== e.id))}>{e.name} ×</button>
        {/each}
      </div>
    {/if}
    {#if buch.offen}<Schalter beschriftung="Mit deinem Entwurf rechnen" bind:an={mitEntwurf} />{/if}
  </Karte>
  {#if rechnung}
    {#each nachGruppe(rechnung.werte) as [gruppe, werte] (gruppe)}
      <Karte titel={gruppe ? gruppenname(gruppe, buch.finde) : "Werte"}>
        <ul>
          {#each werte as w (w.id)}
            <li>
              <span class="name">{w.name}</span><strong>{w.zahl}</strong>
              <span class="leise">
                {w.teile.map(teil).join(", ")}{w.genau !== String(w.zahl) ? `, genau ${w.genau}` : ""}{w.gedeckelt !== null ? `, höchstens ${w.gedeckelt}` : ""}{w.vorteil ? `, ${vorteil(w.vorteil)}` : ""}
              </span>
            </li>
          {/each}
        </ul>
      </Karte>
    {/each}
    {#each nachGruppe(rechnung.proben) as [gruppe, proben] (gruppe)}
      <Karte titel={`Proben: ${gruppenname(gruppe, buch.finde)}`}>
        <ul>
          {#each proben as p (p.id)}
            <li>
              <span class="name">{p.name}</span><strong>{p.punkte}</strong>
              <span class="leise">{p.werte.map(([n, w]) => `${n} ${w}`).join(" / ")}, gelingt zu {String(p.chance / 10).replace(".", ",")} %{p.vorteil ? `, ${vorteil(p.vorteil)}` : ""}{p.teile.length ? ` (${p.teile.map(teil).join(", ")})` : ""}</span>
            </li>
          {/each}
        </ul>
      </Karte>
    {/each}
    <Karte titel="Punkte, Merkmale und freie Wahl">
      <ul>
        {#each rechnung.budgets as b (b.id)}<li><span class="name">{b.name}</span><strong>{b.hat}</strong><span class="leise">zu verteilen</span></li>{/each}
        {#each rechnung.wahlen as b (b.id)}<li><span class="name">Freie Wahl: {b.name}</span><strong>{b.hat}</strong><span></span></li>{/each}
        {#each rechnung.merkmale as m (m.name)}<li><span class="name">{m.name}</span><span></span><span class="leise">{m.quellen.join(", ")}</span></li>{/each}
      </ul>
    </Karte>
  {/if}
{/if}

<style>
  h2 {
    margin: 0;
    font-family: var(--schrift-titel);
    font-size: var(--text-haupttitel);
  }
  p {
    margin: 0;
  }
  .wahl {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(13rem, 1fr));
    gap: var(--abstand-3);
  }
  label {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  input,
  .marken button {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
  }
  .marken {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .marken button {
    cursor: pointer;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    grid-template-columns: minmax(9rem, 14rem) 3rem 1fr;
    gap: var(--abstand-3);
    padding: var(--abstand-1) 0;
    border-bottom: var(--rahmen) solid var(--rand);
  }
  strong {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
