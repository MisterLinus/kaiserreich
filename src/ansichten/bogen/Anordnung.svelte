<script lang="ts">
  // Die eigene Anordnung eines Bogens (0.6.7): Spalten links und rechts, in der
  // Mitte die Reiter und darunter weitere Bausteine. Beim Anpassen bekommt
  // jeder Baustein eine Leiste zum Ziehen, Verschieben und Ausblenden.
  import type { Snippet } from "svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { eigeneAnordnung, FESTE, KOPF, nimmKachel, ORTE, plaetze, setzePlatz, setzeVorraete, setzeZurueck, SICHTEN, seiteVon, stelle, VORGABEN, vorraete, wendeVorgabeAn, type Ort, type Platz } from "../../lib/bogenbausteine";
  import { KACHELSEITEN, reihe } from "../../lib/mappen";
  import { kampagnen } from "../../lib/kampagnen.svelte";
  import { istWerkzeug, werkzeugeVon } from "../../lib/werkzeugkacheln";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Reihenknoepfe from "../Reihenknoepfe.svelte";
  import Kachelwahl from "./kacheln/Kachelwahl.svelte";
  import Platzwahl from "./Platzwahl.svelte";

  type Props = { blatt: Bogenblatt; richtet: boolean; staende: { id: string; name: string }[]; neues: boolean; reiter: string; inhalt: Snippet<[string]>; onfertig: () => void };
  let { blatt, richtet, staende, neues, reiter = $bindable(), inhalt, onfertig }: Props = $props();
  const z = holeZustand();
  const b = $derived(blatt.bogen!);
  const alle = $derived(plaetze(b, z.darfRegeln));
  const werkzeuge = $derived(werkzeugeVon(b, kampagnen.stand));
  // Ein Werkzeug, das es gerade nicht gibt, steht nur beim Anpassen da.
  const an = (ort: Ort) => alle.filter((p) => p.ort === ort && !p.aus && (richtet || !istWerkzeug(p.id) || werkzeuge.some((w) => w.id === p.id)));
  const titel = (id: string) => FESTE.find((f) => f.id === id)?.titel ?? SICHTEN.find((s) => s.id === id)?.titel ?? (istWerkzeug(id) ? (werkzeuge.find((w) => w.id === id)?.werkzeug.name || "Werkzeug, gerade nicht zu sehen") : seiteVon(b, id)?.titel || "Ohne Titel");
  const kurz = (id: string) => ({ zauber: "Zauber", eigenschaften: "Eigenschaften und Skills" })[id] ?? titel(id);
  const offen = $derived(an("reiter").find((p) => p.id === reiter)?.id ?? an("reiter")[0]?.id ?? "");
  const versteckt = $derived(alle.filter((p) => p.aus));
  /** Nur eine Kachel lässt sich wegnehmen, alles andere höchstens ausblenden. */
  const istKachel = (id: string) => !FESTE.some((f) => f.id === id);
  const hatInhalt = (id: string) => KACHELSEITEN.includes(seiteVon(b, id)?.art ?? "");
  const orte = (id: string) => (id === "vorrat" ? [KOPF, ...ORTE.filter((o) => o.wert !== "reiter")] : [...ORTE]);

  let gezogen = $state<string | null>(null);
  let ueber = $state<string | null>(null);
  let sucht = $state(false);
  let plaetzeOffen = $state(false);
  let sicher = $state<string | null>(null);
  const zu = (id: string, ort: Ort, vor: string | null = null) => blatt.aendere((x) => stelle(x, id, ort, vor), `„${titel(id)}“ verschoben`);
  const darf = (ort: Ort) => !!gezogen && orte(gezogen).some((o) => o.wert === ort);
  function lege(e: DragEvent, ort: Ort, vor: string | null) {
    e.preventDefault();
    e.stopPropagation();
    if (gezogen && gezogen !== vor && darf(ort)) void zu(gezogen, ort, vor);
    gezogen = ueber = null;
  }
  function drueber(e: DragEvent, ort: Ort, wo: string) {
    if (!darf(ort)) return;
    e.preventDefault();
    e.stopPropagation();
    ueber = wo;
  }
  function weg(id: string) {
    if (hatInhalt(id) && sicher !== id) return void (sicher = id);
    sicher = null;
    const t = titel(id);
    void blatt.aendere((x) => nimmKachel(x, id), `Kachel „${t}“ ${hatInhalt(id) ? "gelöscht" : "weggenommen"}`).then((ok) => ok && z.melde(`„${t}“ ist weg. Strg+Z holt es zurück.`));
  }
  const zaehler = $derived(vorraete(b, staende.map((s) => s.id)));
  const vorratsname = (id: string) => staende.find((s) => s.id === id)?.name ?? id;
  function reitertaste(e: KeyboardEvent) {
    const n = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (!n) return;
    e.preventDefault();
    const l = an("reiter");
    reiter = l[(l.findIndex((x) => x.id === offen) + n + l.length) % l.length].id;
    (e.currentTarget as HTMLElement).querySelector<HTMLElement>(`[data-reiter="${CSS.escape(reiter)}"]`)?.focus();
  }
</script>

{#snippet rahmen(p: Platz, liste: string[], nurleiste = false)}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="rahmen" class:ziel={ueber === p.id && gezogen !== p.id} class:gezogen={gezogen === p.id} ondragover={(e) => drueber(e, p.ort, p.id)} ondrop={(e) => lege(e, p.ort, p.id)}>
    <div class="leiste" draggable="true" ondragstart={(e) => { gezogen = p.id; e.dataTransfer?.setData("text/plain", titel(p.id)); }} ondragend={() => (gezogen = ueber = null)}>
      <span class="griff" aria-hidden="true">⠿</span>
      <strong>{titel(p.id)}</strong>
      {#if liste.length > 1}<Reihenknoepfe {liste} eintrag={p.id} name={titel(p.id)} onvor={(vor) => zu(p.id, p.ort, vor)} />{/if}
      <Auswahl nebenbei beschriftung="Platz" aria-label={`Platz für ${titel(p.id)}`} bind:wert={() => p.ort as string, (o) => void zu(p.id, o as Ort)} moeglichkeiten={orte(p.id).map((o) => ({ wert: o.wert as string, anzeige: o.anzeige }))} />
      <Knopf art="still" aria-label={`${titel(p.id)} ausblenden`} onclick={() => blatt.aendere((x) => setzePlatz(x, p.id, { aus: true }), `„${titel(p.id)}“ ausgeblendet`)}>Ausblenden</Knopf>
      {#if istKachel(p.id)}<Knopf art="still" aria-label={`Kachel ${titel(p.id)} ${hatInhalt(p.id) ? "löschen" : "wegnehmen"}`} onclick={() => weg(p.id)}>{hatInhalt(p.id) ? "Löschen" : "Wegnehmen"}</Knopf>{/if}
    </div>
    {#if sicher === p.id}<p class="frage" role="alert">Damit ist auch gelöscht, was darin steht. <Knopf onclick={() => weg(p.id)}>Trotzdem löschen</Knopf> <Knopf art="still" onclick={() => (sicher = null)}>Doch nicht</Knopf></p>{/if}
    {#if p.id === "vorrat"}
      <div class="zaehler">
        {#each zaehler as s (s.id)}
          <span class="einzeln" class:aus={s.aus}>{vorratsname(s.id)}<Reihenknoepfe quer liste={zaehler.map((x) => x.id)} eintrag={s.id} name={vorratsname(s.id)} onvor={(vor) => blatt.aendere((x) => setzeVorraete(x, reihe(zaehler, s.id, vor)), "Vorräte umgestellt")} /><Knopf art="still" aria-label={`${vorratsname(s.id)} ${s.aus ? "zeigen" : "ausblenden"}`} onclick={() => blatt.aendere((x) => setzeVorraete(x, zaehler.map((y) => (y.id === s.id ? { ...y, aus: !y.aus } : y))), `${vorratsname(s.id)} ${s.aus ? "eingeblendet" : "ausgeblendet"}`)}>{s.aus ? "Zeigen" : "Ausblenden"}</Knopf></span>
        {/each}
        {#if p.ort !== "kopf"}<Knopf onclick={() => blatt.aendere((x) => setzePlatz(x, "vorrat", { hochkant: !p.hochkant }), "Vorräte umgestellt")}>{p.hochkant ? "Nebeneinander stellen" : "Untereinander stellen"}</Knopf>{/if}
      </div>
    {/if}
    {#if !nurleiste}<div inert>{@render inhalt(p.id)}</div>{/if}
  </div>
{/snippet}

{#snippet spalte(ort: Ort, name: string, klasse: string)}
  {@const hier = an(ort)}
  {#if richtet}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="{klasse} bereich" class:ziel={ueber === ort} role="group" aria-label={name} ondragover={(e) => drueber(e, ort, ort)} ondrop={(e) => lege(e, ort, null)}>
      <p class="leise ortsname">{name}</p>
      {#each hier as p (p.id)}{@render rahmen(p, hier.map((x) => x.id), ort === "reiter" || ort === "kopf")}{:else}<p class="leise leer">Noch nichts. Zieh einen Baustein hierher.</p>{/each}
    </div>
  {:else if hier.length}
    <div class={klasse}>{#each hier as p (p.id)}<div class="fach">{@render inhalt(p.id)}</div>{/each}</div>
  {/if}
{/snippet}

{#if richtet}
  <div class="anpassen" role="group" aria-label="Bogen anpassen">
    <p><strong>Du passt diesen Bogen an.</strong> Zieh einen Baustein an seiner Leiste oder nimm die Knöpfe darin. Kein Wert ändert sich dabei.</p>
    <div class="knoepfe">
      <Knopf onclick={() => (sucht = true)}>Kachel hinzufügen</Knopf>
      <Auswahl nebenbei beschriftung="Fertige Anordnung" bind:wert={() => "", (v) => v && void blatt.aendere((x) => wendeVorgabeAn(x, v), `Anordnung „${VORGABEN.find((y) => y.id === v)?.titel}“`)} moeglichkeiten={[{ wert: "", anzeige: "Aussuchen …" }, ...VORGABEN.map((v) => ({ wert: v.id, anzeige: `${v.titel}: ${v.satz}` }))]} />
      <Knopf aria-haspopup="dialog" onclick={() => (plaetzeOffen = true)}>Speicherplätze</Knopf>
      <Knopf disabled={!eigeneAnordnung(b)} onclick={() => blatt.aendere(setzeZurueck, "Anordnung zurückgesetzt")}>Zurücksetzen</Knopf>
      <Knopf art="haupt" onclick={onfertig}>Fertig</Knopf>
    </div>
    {#if versteckt.length}<p class="versteckt">Ausgeblendet: {#each versteckt as p (p.id)}<Knopf aria-label={`${titel(p.id)} wieder zeigen`} onclick={() => blatt.aendere((x) => setzePlatz(x, p.id, { aus: false }), `„${titel(p.id)}“ eingeblendet`)}>{titel(p.id)} zeigen</Knopf> {/each}</p>{/if}
  </div>
  {@render spalte("kopf", "Ganz oben", "oben")}
{/if}
<div class="anordnung" class:links={richtet || an("links").length} class:rechts={richtet || an("rechts").length} class:richtet>
  {@render spalte("links", "Links", "spalte")}
  <div class="mitte">
    {#if richtet}{@render spalte("reiter", "In den Reitern", "spalte")}
    {:else if offen}
      <!-- svelte-ignore a11y_interactive_supports_focus -->
      <div class="reiter" role="tablist" aria-label="Teile des Bogens" onkeydown={reitertaste}>
        {#each an("reiter") as x (x.id)}<button type="button" role="tab" data-reiter={x.id} aria-selected={offen === x.id} tabindex={offen === x.id ? 0 : -1} onclick={() => (reiter = x.id)}>{kurz(x.id)}{#if x.id === "ordner" && neues}<span class="neupunkt" title="Etwas Neues"><span class="unsichtbar">, etwas Neues</span></span>{/if}</button>{/each}
      </div>
      {#key offen}<div class="fach">{@render inhalt(offen)}</div>{/key}
    {/if}
    {@render spalte("mitte", "Unter den Reitern", richtet ? "spalte" : "gitter")}
  </div>
  {@render spalte("rechts", "Rechts", "spalte")}
</div>
{#if sucht}<Kachelwahl {blatt} richtet onschliessen={() => (sucht = false)} />{/if}
{#if plaetzeOffen}<Platzwahl {blatt} onschliessen={() => (plaetzeOffen = false)} />{/if}

<style>
  .anordnung {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    align-items: start;
    gap: var(--abstand-2);
  }
  .spalte,
  .mitte {
    display: grid;
    gap: var(--abstand-2);
    align-content: start;
    min-width: 0;
  }
  .gitter {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 22em), 1fr));
    align-items: start;
    gap: var(--abstand-2);
  }
  .fach {
    min-width: 0;
  }
  @container blatt (min-width: 52rem) {
    .links {
      grid-template-columns: 24em minmax(0, 1fr);
    }
    .rechts {
      grid-template-columns: minmax(0, 1fr) minmax(0, 24em);
    }
  }
  @container blatt (min-width: 70rem) {
    .links.rechts {
      grid-template-columns: 24em minmax(0, 1.7fr) minmax(20em, 1fr);
    }
  }
  /* Zu schmal für drei Spalten: rechts rückt unter die Mitte. */
  @container blatt (min-width: 52rem) and (max-width: 69.99rem) {
    .links.rechts {
      grid-template-columns: 24em minmax(0, 1fr);
    }
    .links.rechts > :global(:nth-child(3)) {
      grid-column: 2;
    }
  }
  .anpassen {
    display: grid;
    gap: var(--abstand-2);
    padding: var(--abstand-2) var(--abstand-3);
    border: 2px solid var(--bogen-linie);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
  }
  p {
    margin: 0;
  }
  .knoepfe,
  .versteckt,
  .leiste,
  .zaehler,
  .einzeln,
  .frage {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1) var(--abstand-2);
  }
  .knoepfe {
    align-items: end;
  }
  .bereich {
    display: grid;
    gap: var(--abstand-2);
    padding: var(--abstand-2);
    border: 2px dashed var(--rand);
    border-radius: var(--ecke-1);
  }
  .bereich.ziel {
    border-color: var(--akzent);
  }
  .ortsname {
    font-size: var(--text-klein);
  }
  .leer {
    padding: var(--abstand-3);
    text-align: center;
  }
  .rahmen {
    display: grid;
    gap: var(--abstand-1);
    min-width: 0;
    border-top: 3px solid transparent;
  }
  .rahmen.ziel {
    border-top-color: var(--akzent);
  }
  .gezogen {
    opacity: 0.5;
  }
  .leiste {
    padding: var(--abstand-1) var(--abstand-2);
    border: var(--rahmen) solid var(--bogen-linie);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
    cursor: grab;
  }
  /* Was der Platz ist, sagt die Auswahl selbst. Vorgelesen wird sie mit Namen. */
  .leiste :global(label > span) {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
  .leiste strong {
    flex: 1 1 6em;
    min-width: 0;
  }
  .griff {
    color: var(--text-leise);
  }
  .einzeln {
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .einzeln.aus {
    opacity: 0.6;
  }
  .reiter {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
  }
  .reiter button {
    min-height: calc(var(--ziel) + 4px);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-bottom: 3px solid transparent;
    border-radius: var(--ecke-1) var(--ecke-1) 0 0;
    background: var(--bogen-feld);
    color: inherit;
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .reiter button[aria-selected="true"] {
    border-color: var(--bogen-linie);
    border-bottom-color: var(--bogen-siegel);
    background: var(--flaeche-1);
  }
  .neupunkt {
    display: inline-block;
    width: 0.6em;
    height: 0.6em;
    margin-left: var(--abstand-2);
    border-radius: 50%;
    background: var(--bogen-siegel);
  }
</style>
