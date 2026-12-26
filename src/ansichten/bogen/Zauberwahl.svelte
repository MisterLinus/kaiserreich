<script lang="ts">
  // Zauber aus der gemeinsamen Sammlung nehmen (0.6.7): suchen, nach Aktionsart
  // und Element eingrenzen, mehrere nacheinander.
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { neueZeile } from "../../lib/bogen";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { elementwort, nurVerweis, setzeFaehigkeit } from "../../lib/faehigkeit";
  import type { Regeleintrag } from "../../lib/kern";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { aktionsart, AKTIONSARTEN, begrenzt, nameVon, passt, ton, zahl } from "../../lib/regelwerk";
  import Fenster from "./Fenster.svelte";
  let { blatt, onschliessen }: { blatt: Bogenblatt; onschliessen: () => void } = $props();
  let suche = $state("");
  let art = $state("");
  let element = $state("");
  const alle = $derived(buch.eintraege.filter((e) => e.liste === "zauber"));
  const elemente = $derived(buch.eintraege.filter((e) => e.liste === "element" && alle.some((x) => x.element === e.id)));
  // Ein Unterelement zählt zu dem Element, unter dem es steht.
  const vom = (e: Regeleintrag) => !element || e.element === element || !!buch.finde(e.element ?? "")?.bezug?.includes(element);
  const treffer = $derived(alle.filter((e) => (!art || e.aktionsarten?.includes(art)) && vom(e) && (!suche.trim() || passt(e, suche.trim()))).sort((a, b) => a.name.localeCompare(b.name, "de")));
  const hat = (e: Regeleintrag) => (blatt.bogen?.faehigkeiten ?? []).some((f) => f.vorlage === e.id);
  const satz = (e: Regeleintrag) => [e.aktionsarten?.map(aktionsart).join(", "), elementwort(e, buch.finde), e.kosten?.map((k) => `${zahl(k.menge)} ${nameVon(k.vorrat, buch.finde)}`).join(" und "), e.begrenzungen?.filter((b) => b.je !== "beliebig").map(begrenzt).join(", ")].filter(Boolean).join(" · ");
  const nimm = (e: Regeleintrag) => blatt.aendere((b) => setzeFaehigkeit(b, nurVerweis({ id: neueZeile() }, e.id)), `Zauber „${e.name}“ genommen`);
</script>

<Fenster breit titel="Zauber aus der Sammlung" {onschliessen}>
  <div class="filter">
    <div class="suche" data-zuerst><Textfeld beschriftung="Suchen" type="search" bind:wert={suche} placeholder="Name oder Wort im Effekt" /></div>
    <Auswahl nebenbei beschriftung="Aktionsart" bind:wert={art} moeglichkeiten={[{ wert: "", anzeige: "Alle" }, ...AKTIONSARTEN]} />
    <Auswahl nebenbei beschriftung="Element" bind:wert={element} moeglichkeiten={[{ wert: "", anzeige: "Alle" }, ...elemente.map((e) => ({ wert: e.id, anzeige: e.name }))]} />
  </div>
  <p class="leise" role="status">{treffer.length === 1 ? "1 Zauber" : `${treffer.length} Zauber`}</p>
  <ul>
    {#each treffer as e (e.id)}
      <li data-ton={ton(e)}>
        <div><strong>{e.name}</strong><span class="satz">{satz(e)}</span>{#if e.text}<span class="text">{e.text}</span>{/if}</div>
        {#if hat(e)}<span class="leise">schon dabei</span>{:else}<Knopf aria-label={`${e.name} nehmen`} onclick={() => nimm(e)}>Nehmen</Knopf>{/if}
      </li>
    {:else}
      <li class="leise">Dazu gibt es keinen Zauber.</li>
    {/each}
  </ul>
  {#if blatt.fehler}<Hinweis art="fehler">{blatt.fehler}</Hinweis>{/if}
  {#snippet fuss()}<Knopf onclick={onschliessen}>Fertig</Knopf>{/snippet}
</Fenster>

<style>
  .filter {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .suche {
    flex: 1 1 14rem;
  }
  p,
  ul {
    margin: 0;
  }
  ul {
    display: grid;
    gap: var(--abstand-1);
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-3);
    padding: var(--abstand-1) var(--abstand-3);
  }
  .satz,
  .text {
    display: block;
    font-size: var(--text-klein);
  }
  .text {
    display: -webkit-box;
    overflow: hidden;
    color: var(--text-leise);
    white-space: pre-line;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }
</style>
