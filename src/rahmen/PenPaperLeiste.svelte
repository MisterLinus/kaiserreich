<script lang="ts">
  // Die Leiste des Arbeitsbereichs „Pen & Paper“ (0.6.1). Sie steht dort, wo
  // sonst die Seitenleiste des Wikis ist. Spieler sehen darin ihre Charaktere
  // und das Regelbuch, alles andere nur die Spielleitung (0.6.4).
  import { untrack } from "svelte";
  import Artikelwahl from "../ansichten/Artikelwahl.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { seitenblick } from "../lib/seitenblick.svelte";
  import { bogenansicht as wie, setzeBogenansicht } from "../lib/bogenansicht.svelte";
  import { bogenordner } from "../lib/bogenordner.svelte";
  import { bogenliste as alle } from "../lib/bogenliste.svelte";
  import { bogenseite, CHARAKTERE, leseBogenseite, SPIELERREGELN, REGELPROBE, REGELVERWALTUNG, REGELWERK } from "../lib/seiten";
  import { gehoertIn, LEISTENLISTEN } from "../lib/regelwerk";
  import { regelbuch as buch } from "../lib/regelbuch.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const hier = $derived(z.flaeche.aktiveSeite);
  const welt = $derived(z.bereiche?.find((b) => b.art === "welt" && b.id)?.id);
  const zahl = (liste: string) => buch.eintraege.filter((e) => gehoertIn(e, liste)).length;
  $effect(() => alle.oeffne(untrack(() => z.darfRegeln)));
  const offen = $derived(leseBogenseite(hier)?.id);
  const lesbar = $derived((alle.karten ?? []).filter((k) => !k.problem));
  const inLeiste = $derived(lesbar.filter((k) => !wie.versteckt.includes(k.id)));
  const verstecke = (id: string) => setzeBogenansicht({ versteckt: [...wie.versteckt, id] });
  function zeigeListe(id: string) {
    buch.suche = "";
    buch.liste = id;
    buch.gewaehlt = null;
    z.flaeche.zeige(REGELWERK);
  }
</script>

<nav class="leistengemalt" aria-label="Pen &amp; Paper">
  <button type="button" onclick={() => z.verlassePenPaper()}><span class="zeichen"><Zeichen name="links" /></span><span class="name">Zurück zum Wiki</span></button>
  <h2>Pen &amp; Paper</h2>
  {#if welt}<div class="suche"><Artikelwahl bereich={welt} beschriftung="Im Wiki nachschlagen" platzhalter="Im Wiki nachschlagen …" onwahl={(a) => seitenblick.zeige(`${welt}/${a.kennung}`)} /></div>{/if}
  <div class="ordner">
    <button type="button" aria-current={hier === CHARAKTERE || (offen && (wie.zu || !inLeiste.some((k) => k.id === offen))) ? "page" : undefined} onclick={() => z.flaeche.zeige(CHARAKTERE)}><span class="zeichen"><Zeichen name="person" /></span><span class="name">Charaktere</span></button>
    {#if lesbar.length}<button type="button" class="klappe" aria-expanded={!wie.zu} aria-label="Charaktere in der Leiste" title={wie.zu ? "Ausklappen" : "Einklappen"} onclick={() => setzeBogenansicht({ zu: !wie.zu })}><span class="pfeil" class:zu={wie.zu}><Zeichen name="rechts" /></span></button>{/if}
  </div>
  {#if !wie.zu && lesbar.length}
    <ul class="charaktere">
      {#each inLeiste as k (k.id)}
        <li>
          <button type="button" class="klein" aria-current={offen === k.id ? "page" : undefined} onclick={() => z.flaeche.zeige(bogenseite(k.id))}><span class="name">{k.name || "Ohne Namen"}</span></button>
          <button type="button" class="weg" aria-label={`${k.name || "Ohne Namen"} in der Leiste ausblenden`} title="Hier ausblenden. Zurück geht es unter „Charaktere“." onclick={() => verstecke(k.id)}>×</button>
        </li>
        {#if offen === k.id}
          {#each bogenordner.ordner[k.id] ?? [] as m (m.id)}
            <li class="unterordner"><button type="button" class="klein" onclick={() => { bogenordner.zeige(k.id, m.id); z.flaeche.zeige(bogenseite(k.id)); }}><span class="zeichen"><Zeichen name="ordner" /></span><span class="name">{m.titel}</span>{#if m.neu}<span class="zusatz">neu</span>{:else if m.zahl}<span class="zusatz">{m.zahl}</span>{/if}</button></li>
          {/each}
        {/if}
      {/each}
      {#if lesbar.length > inLeiste.length}<li><button type="button" class="klein leise" onclick={() => z.flaeche.zeige(CHARAKTERE)}><span class="name">{lesbar.length - inLeiste.length} ausgeblendet</span></button></li>{/if}
    </ul>
  {/if}
  <button type="button" aria-current={hier === REGELWERK && !buch.liste ? "page" : undefined} onclick={() => zeigeListe("")}><span class="zeichen"><Zeichen name="buch" /></span><span class="name">Regelbuch</span></button>
  {#if buch.eintraege.length}
    <ul class="charaktere">
      {#each LEISTENLISTEN as [l, titel] (l)}
        <li><button type="button" class="klein" aria-current={hier === REGELWERK && (buch.liste === l || (l === "klasse" && buch.liste === "unterklasse")) ? "page" : undefined} onclick={() => zeigeListe(l)}><span class="name">{titel}</span><span class="zusatz">{zahl(l)}</span></button></li>
      {/each}
    </ul>
  {/if}
  {#if !z.darfRegeln}
    <button type="button" aria-current={hier === SPIELERREGELN ? "page" : undefined} onclick={() => z.flaeche.zeige(SPIELERREGELN)}><span class="zeichen"><Zeichen name="liste" /></span><span class="name">Meine Regeln</span></button>
  {:else}
  <button type="button" aria-current={hier === REGELPROBE ? "page" : undefined} onclick={() => z.flaeche.zeige(REGELPROBE)}><span class="zeichen"><Zeichen name="wuerfel" /></span><span class="name">Rechenprobe</span></button>
  <button type="button" aria-current={hier === REGELVERWALTUNG ? "page" : undefined} onclick={() => z.flaeche.zeige(REGELVERWALTUNG)}>
    <span class="zeichen"><Zeichen name="stift" /></span><span class="name">Regeln ändern</span>{#if buch.offen}<span class="zusatz" title="Änderungen im Entwurf">{buch.offen}</span>{/if}
  </button>
  {/if}
</nav>

<style>
  nav {
    flex: none;
    width: min(var(--seitenleiste), 45vw);
    padding: var(--abstand-3) var(--abstand-2) var(--abstand-4);
    overflow-y: auto;
    background: var(--leistengrund);
    border-right: 3px double color-mix(in oklab, var(--akzent) 70%, var(--rand));
    font-family: var(--schrift-foliant);
  }
  h2 {
    margin: var(--abstand-4) var(--abstand-2) var(--abstand-1);
    padding-bottom: var(--abstand-1);
    border-bottom: var(--rahmen) solid color-mix(in oklab, var(--akzent) 55%, transparent);
    font: inherit;
    font-weight: 700;
    letter-spacing: 0.05em;
    color: var(--akzent-text);
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  button {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    width: 100%;
    min-height: 2.35rem;
    padding: var(--abstand-1) var(--abstand-3);
    border: 0;
    border-radius: var(--ecke-1);
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: 1.02rem;
    text-align: left;
    cursor: pointer;
    transition: background var(--tempo);
  }
  .ordner,
  .charaktere li {
    display: flex;
    align-items: center;
  }
  .charaktere {
    padding-left: var(--abstand-5);
  }
  .ordner .klappe,
  .charaktere .weg {
    flex: none;
    justify-content: center;
    width: 2rem;
    padding: 0;
  }
  .pfeil {
    display: inline-flex;
    transform: rotate(90deg);
    transition: transform var(--tempo);
  }
  .pfeil.zu {
    transform: none;
  }
  .weg {
    color: var(--text-leise);
    opacity: 0;
  }
  li:hover .weg,
  .weg:focus-visible {
    opacity: 1;
  }
  button.klein {
    min-height: 2.1rem;
    font-size: 0.96rem;
  }
  button:hover {
    background: color-mix(in oklab, var(--akzent) 12%, transparent);
  }
  button[aria-current] {
    background: linear-gradient(90deg, color-mix(in oklab, var(--akzent) 24%, transparent), color-mix(in oklab, var(--akzent) 6%, transparent));
    box-shadow: inset 3px 0 0 var(--akzent);
    font-weight: 600;
  }
  .name {
    flex: 1;
    min-width: 0;
  }
  .zeichen {
    display: inline-flex;
    color: var(--akzent);
  }
  /* So schmal wie ein Handy: oben quer statt links hoch, ohne die Listen. */
  @media (max-width: 40rem) {
    nav {
      display: flex;
      flex-wrap: wrap;
      width: auto;
      padding: var(--abstand-1);
      border-right: 0;
      border-bottom: 3px double color-mix(in oklab, var(--akzent) 70%, var(--rand));
    }
    nav h2,
    nav .charaktere,
    .suche {
    margin-bottom: var(--abstand-2);
  }
  .unterordner {
    padding-left: var(--abstand-4);
  }
  nav .klappe {
      display: none;
    }
    nav button {
      width: auto;
      padding-inline: var(--abstand-2);
    }
  }
  .zusatz {
    font-size: var(--text-klein);
    color: var(--text-leise);
    font-variant-numeric: tabular-nums;
  }
</style>
