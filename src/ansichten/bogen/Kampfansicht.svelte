<script lang="ts">
  // Der Kampf (0.6.3): was der Charakter tun kann, nach Aktionsart sortiert,
  // mit Zählern und Häkchen. Runden, Schaden und Wirkung bleiben am Tisch.
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { beendeKampf, PUNKTE, schlafe, setzeVorrat } from "../../lib/faehigkeit";
  import type { Kampf, Kampfaktion } from "../../lib/kern";
  import { AKTIONSARTEN } from "../../lib/regelwerk";
  import { standVon } from "../../lib/begleiter";
  import Knopf from "../../design/Knopf.svelte";
  import Aktionszeile from "./Aktionszeile.svelte";
  import Vorrat from "./Vorrat.svelte";

  let { blatt, kampf, schmal = false, onherkunft }: { blatt: Bogenblatt; kampf: Kampf; /** Auch bei wenig Platz alle vier Aktionsarten nebeneinander (0.6.7). */ schmal?: boolean; onherkunft: (id: string) => void } = $props();
  const FOLGE = ["waffe", "technik", "kampfkunst", "zauber", "buff", "eigen", "gegenstand", "standard"];
  const sortiert = $derived([...kampf.aktionen].sort((a, b) => FOLGE.indexOf(a.art) - FOLGE.indexOf(b.art)));
  const bloecke = $derived([
    ...AKTIONSARTEN.map((a) => ({ id: a.wert, titel: a.anzeige, aktionen: sortiert.filter((x) => x.aktionsarten.includes(a.wert)) })),
    { id: "ohne", titel: "Ohne Aktionsart", aktionen: sortiert.filter((x) => !x.aktionsarten.some((a) => AKTIONSARTEN.some((b) => b.wert === a))) },
  ].filter((b) => b.id !== "ohne" || b.aktionen.length));
  /** Eine Technik trägt denselben Ton wie ihre Waffe, in jeder Spalte (0.6.6). */
  const zugehoerig = $derived([...new Set(sortiert.flatMap((a) => (a.art === "technik" && a.zu ? [a.zu] : [])))]);
  const waffenton = (a: Kampfaktion) => (a.zu && zugehoerig.includes(a.zu) ? (zugehoerig.indexOf(a.zu) % 4) + 1 : undefined);
  // Was ein Begleiter tun kann, steht für sich, denn es kostet seine eigenen Punkte (0.6.7).
  const begleitung = $derived((kampf.begleitung ?? []).filter((x) => x.aktionen.length).map((x) => ({ ...x, staende: [...standVon(blatt.bogen!.begleiter!.find((y) => y.id === x.id)!), ...kampf.staende] })));
  const setze = (id: string, n: number, name: string) => blatt.aendere((b) => setzeVorrat(b, id, n), `${name} geändert`);
</script>

<div class="kampf">
  <section class="staende" aria-label="Stände im Kampf">
    {#each kampf.staende.filter((s) => s.id !== "leben" && s.id !== "mana" && s.hoechstens) as s (s.id)}
      <Vorrat name={s.name} aktuell={s.aktuell} hoechstens={s.hoechstens} onsetze={(n) => setze(s.id, n, s.name)} onherkunft={() => onherkunft(s.id)} />
    {/each}

    {#if kampf.zaehlername}
      <Vorrat name={kampf.zaehlername} aktuell={kampf.zaehler} onsetze={(n) => setze("kampf:zaehler", Math.max(0, n), "Zähler")}>
        <span class="abwehr">{#each kampf.abwehr as a (a.id)}<span>{a.name} <strong>{a.jetzt}</strong>{#if a.jetzt !== a.sonst}<span class="leise"> statt {a.sonst}</span>{/if}</span>{/each}</span>
      </Vorrat>
    {/if}
    <div class="enden">
      <Knopf title="Setzt alles „pro Kampf“ zurück, dazu Schildpunkte und Zähler. „Pro Tag“ bleibt abgehakt." onclick={() => blatt.aendere(beendeKampf, "Kampf beendet")}>Kampf beenden</Knopf>
      <Knopf title="Setzt alles „pro Tag“ zurück und gibt dazu, was Schlaf zurückbringt. Schildpunkte verfallen." onclick={() => blatt.aendere((b) => schlafe(b, kampf.staende), "Geschlafen")}>Geschlafen</Knopf>
    </div>
  </section>
  <div class="bloecke" class:schmal>
    {#each bloecke as block (block.id)}
      <section class="block {block.id}" aria-label={block.titel}>
        <h3>{block.titel}</h3>
        <ul>
          {#each block.aktionen as a (a.id)}
            <Aktionszeile {blatt} {a} staende={kampf.staende} waffenton={waffenton(a)} {onherkunft} />
          {:else}
            <li class="leise">Nichts davon.</li>
          {/each}
        </ul>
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
    margin-left: auto;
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
