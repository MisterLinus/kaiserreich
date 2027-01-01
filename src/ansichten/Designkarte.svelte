<script lang="ts">
  // „App-Design“ (0.6.27): das Design der App und der Stil der Bögen an einem
  // Ort, mit Vorschau. Ein Klick probiert nur aus. Gespeichert wird erst mit
  // „Behalten“ oder „Übernehmen“, und beides getrennt: Das Design gehört der
  // Person, der Stil dem Charakter.
  import { onDestroy, onMount } from "svelte";
  import Musterbogen from "./bogen/Musterbogen.svelte";
  import Stilkacheln from "./bogen/Stilkacheln.svelte";
  import Fenster from "./bogen/Fenster.svelte";
  import { designwahl, mitDesign, probiereDesign, type Designwahl } from "../design/aussehen";
  import Auswahl from "../design/Auswahl.svelte";
  import Aussehensbild from "../design/Aussehensbild.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Kachelwahl from "../design/Kachelwahl.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { aussehenfrei, DESIGNS } from "../lib/aussehenfrei.svelte";
  import { SPIELLEITUNG } from "../lib/bogenliste.svelte";
  import { BOGENSTILE, stilVon } from "../lib/bogenstil";
  import { fehlertext, ladeBoegen, liesBogen, speichereAussehen, speichereBogen, type Aussehen, type Karteikarte } from "../lib/kern";
  import { EINSTELLUNGEN } from "../lib/seiten";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);

  // ---------- Die App ----------
  const gilt = $derived(z.aussehen ? designwahl(z.aussehen.aussehen) : "system");
  let probe = $state<Designwahl | null>(null);
  function zeige(wahl: Designwahl | null) {
    probe = wahl === gilt ? null : wahl;
    probiereDesign(probe);
    if (z.aussehen) z.uebernimmAussehen(z.aussehen);
  }
  onDestroy(() => {
    if (probe) zeige(null);
  });
  async function behalte() {
    if (!probe || !z.aussehen || laeuft) return;
    laeuft = true;
    fehler = null;
    try {
      const neu = await speichereAussehen({ ...($state.snapshot(z.aussehen.aussehen) as Aussehen), ...mitDesign(probe) });
      probe = null;
      probiereDesign(null);
      z.uebernimmAussehen(neu);
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
  }
  // Ein Tab bleibt im Hintergrund bestehen. Die Probe endet trotzdem, sobald
  // die Einstellungen nirgends mehr zu sehen sind.
  const zuSehen = $derived(z.ansicht === "arbeit" && !z.gesperrt && z.flaeche.bereiche.some((b) => b.tabs.some((t) => t.nr === b.aktiv && t.seite === EINSTELLUNGEN)));
  $effect(() => {
    if (probe && !zuSehen) zeige(null);
  });
  // Nimmt die Spielleitung es beim Ausprobieren zurück, endet die Probe.
  $effect(() => {
    if (probe && !aussehenfrei.designs.some((d) => d.wert === probe)) zeige(null);
  });
  $effect(() => {
    void z.menue; // Nach jedem Abgleich neu: Da kann etwas frei geworden sein.
    void aussehenfrei.lade();
  });
  let leiste = $state<HTMLElement>();
  // In der obersten Ebene, damit sie beim Rollen immer zu sehen ist.
  $effect(() => {
    if (leiste) leiste.showPopover?.();
  });

  // ---------- Die Bögen ----------
  let boegen = $state.raw<Karteikarte[]>([]);
  const ladeMeine = async () => {
    const ich = z.rolle === "admin" ? SPIELLEITUNG : null;
    boegen = ((await ladeBoegen()) ?? []).filter((k) => !k.problem && k.zustand !== "gefallen" && (ich === null || k.besitzer === ich));
  };
  onMount(() => {
    if (z.darfPenPaper) ladeMeine().catch((e) => (fehler = fehlertext(e)));
  });
  let wer = $state("");
  const bogen = $derived(boegen.find((k) => k.id === wer) ?? boegen[0]);
  let stilprobe = $state<string | null>(null);
  const stil = $derived(stilprobe ?? stilVon(bogen?.stil));
  const stilname = (k: string) => BOGENSTILE.find(([x]) => x === k)?.[1] ?? k;
  const andere = $derived(boegen.filter((k) => stilVon(k.stil) !== stil));
  const nameVon = (k: Karteikarte) => k.name || "Ohne Namen";
  let fragt = $state(false);
  async function uebernimm(welche: Karteikarte[]) {
    fragt = false;
    if (laeuft) return;
    laeuft = true;
    fehler = null;
    const neu = stil;
    let fertig = 0;
    try {
      for (const k of welche) {
        const { bogen: da } = await liesBogen(k.id);
        await speichereBogen(da, { ...da, stil: neu });
        fertig++;
      }
      z.melde(welche.length === 1 ? `„${nameVon(welche[0])}“ trägt jetzt den Stil „${stilname(neu)}“.` : `${fertig} Bögen tragen jetzt den Stil „${stilname(neu)}“.`);
      stilprobe = null;
    } catch (e) {
      fehler = `${fehlertext(e)}${welche.length > 1 ? ` Umgestellt sind ${fertig} von ${welche.length} Bögen.` : ""}`;
    }
    await ladeMeine().catch(() => {});
    laeuft = false;
  }
</script>

<Karte gross titel="Design und Vorschau">
  <div class="teile">
    <div class="wahlen">
      <Kachelwahl beschriftung="Die App" wert={probe ?? gilt} disabled={laeuft || !z.aussehen} moeglichkeiten={aussehenfrei.designs} onwahl={zeige}>
        {#snippet bild(name)}<Aussehensbild art="design" {name} />{/snippet}
      </Kachelwahl>
      <p class="leise">Ein Klick stellt die ganze App zur Probe um. Das Design gehört dir, andere sehen es nicht.</p>
      {#if z.darfPenPaper}
        {#if bogen}
          <Auswahl nebenbei beschriftung="Charakter" disabled={laeuft} bind:wert={() => bogen.id, (w) => ((wer = w), (stilprobe = null))} moeglichkeiten={boegen.map((k) => ({ wert: k.id, anzeige: `${nameVon(k)}${k.art === "baukasten" ? " (im Baukasten)" : ""}` }))} />
        {/if}
        <Stilkacheln beschriftung="Der Bogen" {stil} disabled={laeuft} onwahl={(w) => (stilprobe = w)} />
        <p class="leise">{bogen ? "Der Stil gehört zum Charakter. Jeder, der seinen Bogen öffnen darf, sieht ihn so. Werte ändert er keine." : "Du hast noch keinen eigenen Charakter. Die Vorschau zeigt dir die Stile trotzdem."}</p>
        {#if bogen}
          <div class="reihe">
            <Knopf art="haupt" disabled={laeuft || stil === stilVon(bogen.stil)} onclick={() => uebernimm([bogen])}>Für „{nameVon(bogen)}“ übernehmen</Knopf>
            {#if boegen.length > 1}<Knopf disabled={laeuft || !andere.length} onclick={() => (fragt = true)}>Für alle meine Charaktere …</Knopf>{/if}
          </div>
        {/if}
      {/if}
      {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
    </div>
    <div class="proben" role="group" aria-label="Vorschau">
      <div class="vorschau foliant-farben">
        <div class="seitenleiste leistengemalt"><strong>Lebewesen</strong><span>Völker</span><span class="leise">Welt</span></div>
        <div class="artikel">
          <div class="titelschrift gross">Burg Beispielstein</div>
          <p class="textprobe">Die Burg steht seit dem Jahr 1012 über dem Mustertal. Von ihren Zinnen sieht man bei klarem Wetter bis zum Meer.</p>
          <p class="leise">Ein Erklärtext, klein und zurückhaltend.</p>
          <div><Knopf art="holz">Bearbeiten</Knopf></div>
        </div>
      </div>
      {#if z.darfPenPaper}<Musterbogen {stil} />{/if}
    </div>
  </div>
</Karte>

{#if probe}
  <div class="probe" popover="manual" role="region" aria-label="Design zur Probe" bind:this={leiste}>
    <span role="status">„{DESIGNS.find((d) => d.wert === probe)?.anzeige}“ zur Probe. Gespeichert ist noch nichts.</span>
    <Knopf art="haupt" disabled={laeuft} onclick={behalte}>Behalten</Knopf>
    <Knopf disabled={laeuft} onclick={() => zeige(null)}>Zurück</Knopf>
  </div>
{/if}
{#if fragt}
  <Fenster titel="Für alle meine Charaktere" onschliessen={() => (fragt = false)}>
    <p>{andere.length === 1 ? "Dieser Bogen bekommt" : `Diese ${andere.length} Bögen bekommen`} den Stil „{stilname(stil)}“: {andere.map(nameVon).join(", ")}.</p>
    <p class="leise">Geändert wird nur der Stil, keine Zahl. {z.rolle === "admin" ? "Die Bögen deiner Spieler bleiben, wie sie sind." : ""}</p>
    {#snippet fuss()}<Knopf art="haupt" onclick={() => uebernimm(andere)}>Übernehmen</Knopf><Knopf onclick={() => (fragt = false)}>Abbrechen</Knopf>{/snippet}
  </Fenster>
{/if}

<style>
  .teile {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 22rem), 1fr));
    align-items: start;
    gap: var(--abstand-4);
  }
  .wahlen,
  .proben {
    display: grid;
    gap: var(--abstand-3);
    min-width: 0;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .vorschau {
    display: grid;
    grid-template-columns: 7rem minmax(0, 1fr);
    overflow: hidden;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .seitenleiste {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    background: var(--leistengrund);
  }
  .artikel {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
  }
  .gross {
    color: var(--akzent-text);
    font-size: var(--text-gross);
  }
  .textprobe {
    max-width: var(--textbreite);
    line-height: calc(1.7 * var(--zeilenfaktor));
  }
  p {
    margin: 0;
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .probe {
    position: fixed;
    inset: auto 0 var(--abstand-4);
    box-sizing: border-box;
    width: fit-content;
    max-width: calc(100vw - 2 * var(--abstand-4));
    margin: 0 auto;
    padding: var(--abstand-3) var(--abstand-4);
    border: 2px solid var(--akzent);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
    color: var(--text);
  }
  .probe:popover-open {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
</style>
