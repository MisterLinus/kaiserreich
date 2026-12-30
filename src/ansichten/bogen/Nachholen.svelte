<script lang="ts">
  // Was beim Aufsteigen offen blieb (0.6.21): die Gruppe für die Punkte eines
  // Levels, ein Wurf, oder Punkte aus der Zeit vor dem Einlesen.
  import Auswahl from "../../design/Auswahl.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { freieWahlen, nimmFrei, setzeWurf, waehleFrei } from "../../lib/bogen";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { nameVon } from "../../lib/regelwerk";
  import Wurffeld from "./Wurffeld.svelte";

  let { blatt, onverteilen }: { blatt: Bogenblatt; onverteilen: () => void } = $props();
  const r = $derived(blatt.rechnung);
  const offen = $derived(r?.nachholbar ?? []);
  const gruppen = $derived(buch.eintraege.filter((e) => e.liste === "probengruppe").map((e) => ({ wert: e.id, anzeige: e.name })));
  /** Zugeteilt, aber noch auf keiner Probe. Sonst sagt es ein eingelesener Bogen nirgends. */
  const frei = $derived(blatt.bogen?.uebernommen?.length ? (r?.budgets ?? []).filter((x) => x.id !== "kaufpunkte" && x.hat > x.ausgegeben) : []);
  const zugeteilt = $derived(blatt.bogen ? freieWahlen(blatt.bogen, "offen:") : []);
  const punkte = (n: number) => (n === 1 ? "1 Punkt" : `${n} Punkte`);
  const name = (id: string) => nameVon(id, buch.finde);
  function waehle(was: string, level: number, gruppe: string) {
    if (gruppe) void blatt.aendere((b) => waehleFrei(b, `${was}:${gruppe}`, was === "offen" ? 0 : level), `Punkte für ${name(gruppe)}`);
  }
</script>

{#if offen.length || frei.length || zugeteilt.length}
  <details class="nachholen" open={offen.some((n) => n.was !== "offen")}>
    <summary>{offen.length ? "Nachholen" : "Punkte für Proben"}</summary>
    <ul>
      {#each offen as n (`${n.level}:${n.was}`)}
        <li>
          {#if n.wurf}
            <span>Level {n.level}: Wurf für {n.wurf.name} fehlt ({n.wurf.quelle}).</span>
            <Wurffeld anzahl={n.wurf.anzahl} seiten={n.wurf.seiten} wert={null} onwurf={(x) => x !== null && blatt.aendere((b) => setzeWurf(b, n.wurf!.wofuer, x, n.level), `Wurf für ${n.wurf!.name}, Level ${n.level}`)} />
          {:else if n.was === "offen"}
            <span>{punkte(n.punkte)} aus der Zeit vor dem Einlesen {n.punkte === 1 ? "hat" : "haben"} noch keine Gruppe. Je Auswahl geht ein Teil davon in eine Gruppe.</span>
            <Auswahl nebenbei beschriftung="Gruppe" bind:wert={() => "", (g) => waehle("offen", 0, g)} moeglichkeiten={[{ wert: "", anzeige: "Aussuchen …" }, ...gruppen]} />
          {:else}
            <span>Level {n.level}: Gruppe für {punkte(n.punkte)} fehlt.</span>
            <Auswahl nebenbei beschriftung={`Gruppe für Level ${n.level}`} bind:wert={() => "", (g) => waehle("punkte", n.level, g)} moeglichkeiten={[{ wert: "", anzeige: "Aussuchen …" }, ...gruppen]} />
          {/if}
        </li>
      {/each}
      {#each zugeteilt as f, i (i)}
        <li><span class="leise">Zugeteilt: {name(f.welches)}</span> <Knopf art="still" aria-label={`Zuteilung an ${name(f.welches)} zurücknehmen`} onclick={() => blatt.aendere((b) => nimmFrei(b, f.was, f.level), `Zuteilung an ${name(f.welches)} zurückgenommen`)}>Zurücknehmen</Knopf></li>
      {/each}
      {#if frei.length}<li><span>Noch zu verteilen: {frei.map((x) => `${punkte(x.hat - x.ausgegeben)} für ${x.name}`).join(", ")}.</span> <Knopf onclick={onverteilen}>Punkte verteilen</Knopf></li>{/if}
    </ul>
  </details>
{/if}

<style>
  .nachholen {
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  summary {
    min-height: var(--ziel);
    align-content: center;
    font-weight: 700;
    cursor: pointer;
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2) var(--abstand-3);
  }
</style>
