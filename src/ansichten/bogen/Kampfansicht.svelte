<script lang="ts">
  // Der Kampf (0.6.3): was der Charakter tun kann, nach Aktionsart sortiert,
  // mit Zählern und Häkchen. Runden, Schaden und Wirkung bleiben am Tisch.
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { beendeKampf, laufende, merkeEffekt, naechsteRunde, nimmEffekt, PUNKTE, rundeVon, schlafe, setzeEffekt, setzeVorrat, vorigeRunde } from "../../lib/faehigkeit";
  import Textfeld from "../../design/Textfeld.svelte";
  import type { Kampf, Kampfaktion } from "../../lib/kern";
  import { ANSICHTEN, gruppiere, offenerReiter } from "../../lib/aktionen";
  import { bogenansicht as wie, setzeBogenansicht } from "../../lib/bogenansicht.svelte";
  import { AKTIONSARTEN } from "../../lib/regelwerk";
  import { standVon } from "../../lib/begleiter";
  import Knopf from "../../design/Knopf.svelte";
  import Aktionszeile from "./Aktionszeile.svelte";
  import Tageswurf from "./Tageswurf.svelte";
  import Umfuellen from "./Umfuellen.svelte";
  import Vorrat from "./Vorrat.svelte";

  let { blatt, kampf, schmal = false, onherkunft }: { blatt: Bogenblatt; kampf: Kampf; /** Auch bei wenig Platz alle vier Aktionsarten nebeneinander (0.6.7). */ schmal?: boolean; onherkunft: (id: string) => void } = $props();
  const FOLGE = ["waffe", "technik", "waffenlos", "kampfkunst", "zauber", "buff", "eigen", "gegenstand", "standard"];
  const sortiert = $derived([...kampf.aktionen].sort((a, b) => FOLGE.indexOf(a.art) - FOLGE.indexOf(b.art)));
  const bloecke = $derived([
    ...AKTIONSARTEN.map((a) => ({ id: a.wert, titel: a.anzeige, aktionen: sortiert.filter((x) => x.aktionsarten.includes(a.wert)) })),
    { id: "ohne", titel: "Ohne Aktionsart", aktionen: sortiert.filter((x) => !x.aktionsarten.some((a) => AKTIONSARTEN.some((b) => b.wert === a))) },
  ].filter((b) => b.id !== "ohne" || b.aktionen.length));
  // Aktionen sortieren (0.6.22). Welcher Reiter offen ist, merkt sich jede Aktionsart für sich.
  const waehleReiter = (block: string, gruppe: string) => setzeBogenansicht({ aktionsreiter: { ...wie.aktionsreiter, [block]: gruppe } });
  function reitertaste(e: KeyboardEvent, block: string, gruppen: { wert: string }[], jetzt: string) {
    const i = gruppen.findIndex((g) => g.wert === jetzt);
    const zu = { ArrowRight: (i + 1) % gruppen.length, ArrowLeft: (i + gruppen.length - 1) % gruppen.length, Home: 0, End: gruppen.length - 1 }[e.key];
    if (zu === undefined) return;
    e.preventDefault();
    waehleReiter(block, gruppen[zu].wert);
    (e.currentTarget as HTMLElement).querySelectorAll<HTMLElement>('[role="tab"]')[zu]?.focus();
  }
  /** Eine Technik trägt denselben Ton wie ihre Waffe, in jeder Spalte (0.6.6). */
  const zugehoerig = $derived([...new Set(sortiert.flatMap((a) => (a.art === "technik" && a.zu ? [a.zu] : [])))]);
  const waffenton = (a: Kampfaktion) => (a.zu && zugehoerig.includes(a.zu) ? (zugehoerig.indexOf(a.zu) % 4) + 1 : undefined);
  // Was ein Begleiter tun kann, steht für sich, denn es kostet seine eigenen Punkte (0.6.7).
  const begleitung = $derived((kampf.begleitung ?? []).filter((x) => x.aktionen.length).map((x) => ({ ...x, staende: [...standVon(blatt.bogen!.begleiter!.find((y) => y.id === x.id)!), ...kampf.staende] })));
  const setze = (id: string, n: number, name: string) => blatt.aendere((b) => setzeVorrat(b, id, n), `${name} geändert`);
  /** Schildpunkte, die es zu Beginn eines Kampfes gibt (0.6.21). Dazu kommen sie erst mit dem Knopf. */
  const anfangsschild = $derived((kampf.beginn ?? []).filter((x) => x.was === "schild" && x.zahl > 0));
  const schildsumme = $derived(anfangsschild.reduce((s, x) => s + x.zahl, 0));
  const bonusschaden = $derived((kampf.hinweise ?? []).filter((x) => x.was === "bonusschaden" && x.zahl));
  // Runden und laufende Effekte (0.6.11). Die App zählt mit, an den Werten ändert sie nichts.
  const runde = $derived(rundeVon(blatt.bogen!));
  const effekte = $derived(laufende(blatt.bogen!));
  let neu = $state<{ name: string; runden: string } | null>(null);
  const neuGut = $derived(!!neu?.name.trim() && Number.isInteger(Number(neu.runden)) && Number(neu.runden) > 0);
  async function trageEin(e: SubmitEvent) {
    e.preventDefault();
    if (!neu || !neuGut) return;
    const { name, runden } = neu;
    if (await blatt.aendere((b) => merkeEffekt(b, name, Number(runden)), `Effekt „${name.trim()}“ gemerkt`)) neu = null;
  }
</script>

<div class="kampf">
  <section class="staende" aria-label="Stände im Kampf">
    {#each kampf.staende.filter((s) => s.id !== "leben" && s.id !== "mana" && s.hoechstens) as s (s.id)}
      <Vorrat name={s.name} aktuell={s.aktuell} hoechstens={s.hoechstens} onsetze={(n) => setze(s.id, n, s.name)} onherkunft={() => onherkunft(s.id)}>
        {@const quelle = s.fuellt_aus ? kampf.staende.find((x) => x.id === s.fuellt_aus) : undefined}
        {#if quelle}<Umfuellen {blatt} {quelle} ziel={s} />{/if}
      </Vorrat>
    {/each}
    {#if schildsumme}
      <div class="runde" role="group" aria-label="Schild zu Kampfbeginn">
        <span>Zu Kampfbeginn {schildsumme} Schildpunkte ({anfangsschild.map((x) => x.quelle).join(", ")}). Jetzt: {kampf.schild}.</span>
        <Knopf title="Zählt sie zu den Schildpunkten dazu. „Kampf beenden“ setzt die Schildpunkte zurück." onclick={() => setze("kampf:schild", kampf.schild + schildsumme, "Schildpunkte")}>Schild dazugeben</Knopf>
      </div>
    {/if}
    {#each bonusschaden as x (x.quelle)}<p class="abwehr">Bonusschaden +{x.zahl} ({x.quelle}). Die App rechnet ihn nirgends ein.</p>{/each}

    {#if kampf.zaehlername}
      <Vorrat name={kampf.zaehlername} aktuell={kampf.zaehler} onsetze={(n) => setze("kampf:zaehler", Math.max(0, n), "Zähler")}>
        <span class="abwehr">{#each kampf.abwehr as a (a.id)}<span>{a.name} <strong>{a.jetzt}</strong>{#if a.jetzt !== a.sonst}<span class="leise"> statt {a.sonst}</span>{/if}</span>{/each}</span>
      </Vorrat>
    {/if}
    <div class="runde" role="group" aria-label="Runde">
      <span class="rundenzahl" aria-live="polite">{runde ? `Runde ${runde}` : "Runden zählen"}</span>
      <Knopf title="Was „pro Runde“ gilt, ist wieder frei, und jeder laufende Effekt hat eine Runde weniger." onclick={() => blatt.aendere(naechsteRunde, runde ? `Runde ${runde + 1}` : "Runde 1")}>{runde ? "Nächste Runde" : "Runde 1 beginnen"}</Knopf>
      {#if runde > 1}<Knopf art="still" title="Falls du dich verzählt hast. Haken kommen dabei nicht wieder." onclick={() => blatt.aendere(vorigeRunde, `Zurück auf Runde ${runde - 1}`)}>Eine zurück</Knopf>{/if}
    </div>
    <div class="enden">
      <Knopf title="Setzt alles „pro Kampf“ zurück, dazu Schildpunkte, Zähler, Runde und laufende Effekte, und verwandelt zurück. „Pro Tag“ bleibt abgehakt." onclick={() => blatt.aendere((b) => beendeKampf(b, kampf.staende.find((s) => s.id === "leben")?.aktuell), "Kampf beendet")}>Kampf beenden</Knopf>
      <Knopf title="Setzt alles „pro Tag“ zurück und gibt dazu, was Schlaf zurückbringt. Schildpunkte verfallen." onclick={() => blatt.aendere((b) => schlafe(b, kampf.staende), "Geschlafen")}>Geschlafen</Knopf>
    </div>
    <Tageswurf {blatt} nurOffen />
  </section>
  {#if effekte.length || neu || runde}
    <section class="effekte" aria-label="Laufende Effekte">
      <h3>Laufende Effekte</h3>
      <ul>
        {#each effekte as x (x.id)}
          <li class:vorbei={!x.rest}>
            <strong>{x.name}</strong>
            {#if x.rest}
              <span>noch {x.rest} {x.rest === 1 ? "Runde" : "Runden"}</span>
              <button type="button" class="klein" aria-label={`${x.name}: eine Runde weniger`} onclick={() => blatt.aendere((b) => setzeEffekt(b, x.id, x.rest - 1), `„${x.name}“ kürzer`)}>−</button>
              <button type="button" class="klein" aria-label={`${x.name}: eine Runde mehr`} onclick={() => blatt.aendere((b) => setzeEffekt(b, x.id, x.rest + 1), `„${x.name}“ länger`)}>+</button>
            {:else}
              <span role="status">ist abgelaufen</span>
            {/if}
            <Knopf art="still" aria-label={`${x.name} wegnehmen`} onclick={() => blatt.aendere((b) => nimmEffekt(b, x.id), `Effekt „${x.name}“ weggenommen`)}>{x.rest ? "Beenden" : "Weg"}</Knopf>
          </li>
        {:else}
          {#if !neu}<li class="leise">Gerade läuft nichts. Was eine Dauer in Runden hat, kannst du hier mitzählen lassen.</li>{/if}
        {/each}
      </ul>
      {#if neu}
        <form onsubmit={trageEin}>
          <Textfeld beschriftung="Was läuft?" bind:wert={neu.name} maxlength={80} />
          <Textfeld beschriftung="Runden" bind:wert={neu.runden} inputmode="numeric" />
          <Knopf art="haupt" type="submit" disabled={!neuGut}>Merken</Knopf>
          <Knopf art="still" onclick={() => (neu = null)}>Abbrechen</Knopf>
        </form>
      {:else}
        <Knopf art="still" onclick={() => (neu = { name: "", runden: "" })}>Effekt eintragen</Knopf>
      {/if}
    </section>
  {/if}
  <div class="sortierung" role="group" aria-label="Aktionen sortieren">
    <span class="leise">Aktionen:</span>
    {#each ANSICHTEN as x (x.wert)}<Knopf aria-pressed={wie.aktionen === x.wert} onclick={() => setzeBogenansicht({ aktionen: x.wert })}>{x.anzeige}</Knopf>{/each}
  </div>
  {#snippet zeilen(aktionen: Kampfaktion[])}
    {#each aktionen as a (a.id)}<Aktionszeile {blatt} {a} staende={kampf.staende} waffenton={waffenton(a)} {onherkunft} />{/each}
  {/snippet}
  <div class="bloecke" class:schmal>
    {#each bloecke as block (block.id)}
      <section class="block {block.id}" aria-label={block.titel}>
        <h3>{block.titel}</h3>
        {#if !block.aktionen.length}
          <ul><li class="leise">Nichts davon.</li></ul>
        {:else if wie.aktionen === "alles"}
          <ul>{@render zeilen(block.aktionen)}</ul>
        {:else if wie.aktionen === "reiter"}
          {@const gruppen = gruppiere(block.aktionen)}
          {@const offen = offenerReiter(gruppen, wie.aktionsreiter[block.id])!}
          <div class="gruppen" role="tablist" tabindex="-1" aria-label={`${block.titel} sortiert`} onkeydown={(e) => reitertaste(e, block.id, gruppen, offen.wert)}>
            {#each gruppen as g (g.wert)}<button type="button" role="tab" aria-selected={g === offen} tabindex={g === offen ? 0 : -1} onclick={() => waehleReiter(block.id, g.wert)}>{g.anzeige} {g.aktionen.length}</button>{/each}
          </div>
          <div class="inhalt" role="tabpanel" aria-label={`${block.titel}: ${offen.anzeige}`}><ul>{@render zeilen(offen.aktionen)}</ul></div>
        {:else}
          <div class="inhalt rollt">
            {#each gruppiere(block.aktionen) as g (g.wert)}<h4>{g.anzeige}</h4><ul>{@render zeilen(g.aktionen)}</ul>{/each}
          </div>
        {/if}
      </section>
    {/each}
    {#each begleitung as x (x.id)}
      <section class="block begleiter" aria-label={`Begleiter ${x.name}`}>
        <h3>{x.name}</h3>
        {#each x.staende.filter((s) => s.id.startsWith(PUNKTE)) as s (s.id)}<Vorrat name={s.name} aktuell={s.aktuell} hoechstens={s.hoechstens} onsetze={(n) => setze(s.id, Math.max(0, n), `${s.name} von ${x.name}`)} />{/each}
        <ul>{#each x.aktionen as a (a.id)}<Aktionszeile {blatt} {a} staende={x.staende} mitart {onherkunft} />{/each}</ul>
      </section>
    {/each}
  </div>
</div>

<style>
  .kampf {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    height: 100%;
    min-height: 0;
  }
  .staende {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-4);
  }
  .abwehr {
    display: flex;
    gap: var(--abstand-3);
  }
  .enden {
    display: flex;
    gap: var(--abstand-2);
  }
  .runde {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    margin-left: auto;
  }
  .rundenzahl {
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }
  .effekte {
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--bogen-linie, var(--rand));
    border-radius: var(--ecke-1);
  }
  .effekte h3 {
    margin: 0 0 var(--abstand-1);
    font-size: 1em;
  }
  .effekte ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .effekte li,
  .effekte form {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1) var(--abstand-2);
    padding: 2px 0;
  }
  .effekte form {
    align-items: end;
  }
  .vorbei {
    color: var(--gefahr);
  }
  .klein {
    width: var(--ziel);
    height: var(--ziel);
    border: var(--rahmen) solid var(--bogen-linie, var(--rand));
    border-radius: 50%;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .bloecke {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 14em), 1fr));
    gap: var(--abstand-2);
    flex: 1;
    min-height: 0;
  }
  .schmal {
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 10em), 1fr));
  }
  .block {
    display: flex;
    flex-direction: column;
    min-height: 0;
    border: var(--rahmen) solid var(--rand);
    border-top: 3px solid var(--bogen-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .sortierung {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1) var(--abstand-2);
  }
  .gruppen {
    display: flex;
    flex-wrap: wrap;
    border-bottom: var(--rahmen) solid var(--bogen-linie, var(--rand));
  }
  .gruppen button {
    flex: 1;
    min-height: var(--ziel);
    padding: 0 var(--abstand-1);
    border: 0;
    border-bottom: 3px solid transparent;
    background: none;
    color: inherit;
    font: inherit;
    font-size: var(--text-klein);
    white-space: nowrap;
    cursor: pointer;
  }
  .gruppen button[aria-selected="true"] {
    border-bottom-color: var(--bogen-messing, var(--akzent));
    font-weight: 700;
  }
  .inhalt {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
  }
  .rollt {
    overflow-y: auto;
  }
  .rollt ul {
    flex: none;
    overflow: visible;
  }
  h4 {
    margin: 0;
    padding: var(--abstand-3) var(--abstand-2) 0;
    font-size: var(--text-klein);
  }
  h4:first-child {
    padding-top: var(--abstand-1);
  }
  .haupt {
    border-top-color: var(--aktion-haupt);
  }
  .neben {
    border-top-color: var(--aktion-neben);
  }
  .schnell {
    border-top-color: var(--aktion-schnell);
  }
  .reaktiv {
    border-top-color: var(--aktion-reaktiv);
  }
  h3 {
    margin: 0;
    padding: var(--abstand-1) var(--abstand-2);
    font-size: 1em;
  }
  .haupt h3,
  .neben h3,
  .schnell h3,
  .reaktiv h3 {
    color: var(--aktion-schrift);
  }
  .haupt h3 {
    background: var(--aktion-haupt);
  }
  .neben h3 {
    background: var(--aktion-neben);
  }
  .schnell h3 {
    background: var(--aktion-schnell);
  }
  .reaktiv h3 {
    background: var(--aktion-reaktiv);
  }
  ul {
    position: relative;
    flex: 1;
    min-height: 0;
    margin: 0;
    padding: 0 var(--abstand-2) var(--abstand-1);
    overflow-y: auto;
    list-style: none;
  }
  .begleiter {
    padding-bottom: var(--abstand-1);
  }
  .begleiter > :global(.vorrat) {
    padding-left: var(--abstand-2);
  }
  .leise {
    padding: var(--abstand-1) 0;
  }
</style>
