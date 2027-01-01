<script lang="ts">
  // Der Stand eines Charakters (0.6.13), nur für die Spielleitung: gefallen
  // oder im Ruhestand, und feste Fassungen seines Bogens.
  import { untrack } from "svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { fehlertext, halteCharakterFest, ladeFeste, setzeCharakterstand, type Bogen, type Festkopf } from "../../lib/kern";
  import { festseite, friedhofseite } from "../../lib/seiten";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Fenster from "./Fenster.svelte";

  let { bogen: b, artikel = "", onschliessen }: { bogen: Bogen; artikel?: string; onschliessen: () => void } = $props();
  const z = holeZustand();
  let stand = $state<string>(untrack(() => String(b.zustand ?? "")));
  let todestag = $state("");
  let name = $state("");
  let melden = $state(false);
  let feste = $state.raw<Festkopf[]>([]);
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  const mitKonto = $derived(!!b.besitzer && b.besitzer !== "spielleitung");
  const lade = () => ladeFeste(b.id).then((f) => (feste = f), (e) => (fehler = fehlertext(e)));
  void lade();
  async function tu(was: () => Promise<unknown>) {
    laeuft = true;
    fehler = null;
    try {
      await was();
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
  }
  const setze = () =>
    tu(async () => {
      await setzeCharakterstand(b.id, stand, { todestag: todestag.trim(), artikel, melden });
      z.melde(stand === "gefallen" ? `„${b.name}“ ist gefallen. Der Bogen ist eingefroren${mitKonto ? ", der Stein steht auf dem Friedhof" : ""}.` : stand === "ruhestand" ? `„${b.name}“ ist im Ruhestand und steht so auf der Tafel.` : `„${b.name}“ ist wieder aktiv.`);
      if (stand === "gefallen" && mitKonto) z.flaeche.zeige(friedhofseite(b.besitzer!));
      onschliessen();
    });
  const halteFest = () =>
    tu(async () => {
      feste = await halteCharakterFest(b.id, name.trim());
      name = "";
      z.melde("Der Bogen ist festgehalten, so wie er jetzt ist.");
    });
  const wann = (ms: number) => new Date(ms).toLocaleString("de-DE", { dateStyle: "medium", timeStyle: "short" });
</script>

<Fenster titel={`Stand von ${b.name || "diesem Charakter"}`} {onschliessen}>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <Auswahl beschriftung="Stand" bind:wert={stand} moeglichkeiten={[{ wert: "", anzeige: "Aktiv" }, { wert: "gefallen", anzeige: "Gefallen" }, { wert: "ruhestand", anzeige: "Im Ruhestand" }]} />
  {#if stand === "gefallen" && b.zustand !== "gefallen"}
    <Textfeld beschriftung="Todestag oder nur das Jahr" bind:wert={todestag} maxlength={80} />
    <p class="leise">{artikel ? "Bleibt das Feld leer, gilt das Datum aus dem Wikiartikel, falls dort eines steht." : "Bleibt das Feld leer, steht auf dem Stein kein Datum."}{mitKonto ? "" : " Dieser Charakter gehört keinem Spieler: Er bekommt eine feste Fassung, aber keinen Stein."}</p>
    {#if mitKonto && b.kampagnen?.length}<Schalter beschriftung="Den Mitspielern der Kampagne Bescheid geben" bind:an={melden} />{/if}
  {/if}
  {#if stand && stand !== (b.zustand ?? "")}<p class="leise">Dabei friert die App den Bogen ein: Alle Zahlen und Regeltexte bleiben für immer, wie sie heute sind. Den Charakter selbst kannst du jederzeit zurückholen.</p>{/if}
  <div><Knopf art="haupt" disabled={laeuft || stand === (b.zustand ?? "")} onclick={setze}>Übernehmen</Knopf></div>
  <h3>Feste Fassungen</h3>
  <div class="zeile"><Textfeld beschriftung="Name, etwa „auf Level 5“" bind:wert={name} maxlength={80} /><Knopf disabled={laeuft} onclick={halteFest}>Jetzt festhalten</Knopf></div>
  {#if mitKonto}<p class="leise">Den Namen sieht auch der Spieler, in seinem Lebenslauf.</p>{/if}
  {#each feste as f (f.id)}<button type="button" class="fest" onclick={() => { z.flaeche.zeige(festseite(b.id, f.id)); onschliessen(); }}><strong>{f.name || "Von Hand festgehalten"}</strong><span class="leise">Level {f.level}, {wann(f.am)}</span></button>{:else}<p class="leise">Noch keine.</p>{/each}
</Fenster>

<style>
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2);
  }
  h3,
  p {
    margin: 0;
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .fest {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    padding: var(--abstand-1) 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
</style>
