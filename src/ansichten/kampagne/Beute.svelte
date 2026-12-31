<script lang="ts">
  // Verteilte Beute einer Kampagne oder einer Quest (0.6.23) und der Weg zum
  // Fenster. Nur für die Spielleitung.
  import { untrack } from "svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { anteilsatz, beutefenster } from "../../lib/beute.svelte";
  import { bogenliste } from "../../lib/bogenliste.svelte";
  import type { Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import { fehlertext, nimmBeuteZurueck, pruefeBeute, verteileBeute, type Beuteverteilung, type Quest } from "../../lib/kern";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Beutefenster from "./Beutefenster.svelte";

  let { blatt, quest = null }: { blatt: Kampagnenblatt; quest?: Quest | null } = $props();
  const z = holeZustand();
  const k = $derived(blatt.kampagne!);
  const alle = $derived((k.beute ?? []).filter((v) => !quest || v.quest === quest.id).sort((a, b) => (b.am ?? 0) - (a.am ?? 0)));
  const name = (id: string) => bogenliste.karten?.find((x) => x.id === id)?.name || "Ein früherer Charakter";
  const questname = (id: string | undefined) => (quest ? "" : (k.quests?.find((q) => q.id === id)?.titel ?? ""));
  let offen = $state(false);
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  const kid = untrack(() => blatt.id);

  async function tu(was: () => Promise<unknown>) {
    [laeuft, fehler] = [true, null];
    try {
      await was();
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
  }
  const nimm = (v: Beuteverteilung) => tu(async () => {
    if (!(await beutefenster.frageVorher(await pruefeBeute(kid, v.id)))) return;
    await nimmBeuteZurueck(kid, v.id);
    z.verlauf?.merke({ name: "Beute zurückgenommen", zurueck: () => verteileBeute(kid, v), wieder: () => nimmBeuteZurueck(kid, v.id) });
    z.melde("Die Beute ist zurückgenommen. Strg+Z verteilt sie wieder.");
  });
</script>

<div class="beute">
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#if alle.length}
    <ul>
      {#each alle as v (v.id)}
        <li class:weg={v.zurueck}>
          <span class="leise">{v.am ? new Date(v.am).toLocaleDateString("de-DE", { dateStyle: "medium" }) : ""}{questname(v.quest) ? ` · ${questname(v.quest)}` : ""}{v.von ? ` · ${v.von}` : ""}{v.zurueck ? " · zurückgenommen" : ""}</span>
          {#each v.anteile ?? [] as a (a.bogen)}<span><strong>{name(a.bogen)}</strong>: {anteilsatz(a, buch.finde)}</span>{/each}
          {#if v.offen}<span>{v.zurueck ? "Noch nicht überall zurückgenommen." : "Noch nicht bei allen angekommen."} Die App holt das nach.</span><div><Knopf disabled={laeuft} onclick={() => tu(() => (v.zurueck ? nimmBeuteZurueck(kid, v.id) : verteileBeute(kid, v)))}>Jetzt nachholen</Knopf></div>
          {:else if !v.zurueck}<div><Knopf art="still" disabled={laeuft} aria-label={`Verteilung zurücknehmen: ${(v.anteile ?? []).map((a) => name(a.bogen)).join(", ")}`} onclick={() => nimm(v)}>Zurücknehmen</Knopf></div>{/if}
        </li>
      {/each}
    </ul>
  {/if}
  <div><Knopf onclick={() => (offen = true)}>Beute verteilen …</Knopf></div>
</div>
{#if offen}<Beutefenster {blatt} {quest} onschliessen={() => (offen = false)} />{/if}

<style>
  .beute {
    display: grid;
    gap: var(--abstand-2);
  }
  ul {
    display: grid;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    gap: var(--abstand-1);
    padding: var(--abstand-2) 0;
    border-top: var(--rahmen) solid var(--rand);
  }
  .weg strong,
  .weg span:not(.leise) {
    color: var(--text-leise);
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
