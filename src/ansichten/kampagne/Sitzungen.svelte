<script lang="ts" module>
  // Welche Sitzung zuletzt offen war, je Kampagne: Wer kurz in einen anderen
  // Reiter geht, schreibt danach an derselben weiter (0.6.15).
  const zuletzt = new Map<string, string>();
</script>

<script lang="ts">
  // Die Spielabende einer Kampagne (0.6.9). Vorbereitung und Protokoll
  // bleiben bei der Spielleitung, die Zusammenfassung gibt sie frei.
  import { untrack } from "svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import { neueZeile } from "../../lib/bogen";
  import { bogenliste } from "../../lib/bogenliste.svelte";
  import { aendere, lege, nameAus, nimm, schalte, zeilen } from "../../lib/kampagne";
  import type { Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import type { Spielabend } from "../../lib/kern";
  import { tischseite } from "../../lib/seiten";
  import { beginne, gefiltert, laufende, loescheSitzung, neueSitzung, SITZUNGSSTAENDE, sitzungen, sitzungsname, tag } from "../../lib/sitzungen";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Langtext from "../bogen/Langtext.svelte";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";

  let { blatt }: { blatt: Kampagnenblatt } = $props();
  const z = holeZustand();
  const k = $derived(blatt.kampagne!);
  const alle = $derived(sitzungen(k));
  const jetzt = $derived(laufende(k));
  let gewaehlt = $state<string | null>(untrack(() => zuletzt.get(blatt.id) ?? null));
  $effect(() => void (gewaehlt && zuletzt.set(blatt.id, gewaehlt)));
  const s = $derived(alle.find((x) => x.id === gewaehlt) ?? jetzt ?? alle[0] ?? null);
  const figuren = $derived((k.plaetze ?? []).flatMap((p) => (p.bogen ? [{ id: p.bogen, name: bogenliste.karten?.find((x) => x.id === p.bogen)?.name || "Ohne Namen" }] : [])));
  const gruppen = $derived([...zeilen(k, "kapitel").map((x) => ({ id: x.id, titel: x.titel || "Ohne Namen" })), { id: "", titel: "Ohne Kapitel" }].map((g) => ({ ...g, liste: alle.filter((x) => (k.kapitel?.some((y) => y.id === x.kapitel) ? x.kapitel : "") === g.id) })).filter((g) => g.id || g.liste.length));
  const mit = (id: string, neu: Partial<Spielabend>, was: string) => blatt.aendere((x) => aendere(x, "sitzungen", id, neu), was);
  let kapitelauf = $state(false);

  async function neu() {
    const n = neueSitzung(k);
    if (await blatt.aendere((x) => lege(x, "sitzungen", n), "Sitzung angelegt")) gewaehlt = n.id;
  }
  async function los(x: Spielabend) {
    if (x.stand === "laeuft" || (await blatt.aendere((y) => beginne(y, x.id), "Sitzung begonnen"))) z.flaeche.zeige(tischseite(k.id, x.id));
  }
</script>

{#if !alle.length}
  <p class="leise">Noch keine Sitzung. Eine Sitzung sammelt deine Vorbereitung, das Protokoll und alles, was am Abend geschieht.</p>
  <div><Knopf art="haupt" onclick={neu}>Erste Sitzung anlegen</Knopf></div>
{:else}
  <div class="aufbau">
    <nav aria-label="Sitzungen">
      <Knopf onclick={neu}>+ Neue Sitzung</Knopf>
      {#each gruppen as g (g.id)}
        {#if gruppen.length > 1 || g.id}<h4>{g.titel}</h4>{/if}
        {#each g.liste as x (x.id)}
          <button type="button" aria-current={s?.id === x.id ? "true" : undefined} onclick={() => (gewaehlt = x.id)}>{sitzungsname(x)}<span class="leise">{[tag(x.datum), nameAus(SITZUNGSSTAENDE, x.stand)].filter(Boolean).join(" · ")}</span></button>
        {/each}
      {/each}
      <Knopf art="still" aria-expanded={kapitelauf} onclick={() => (kapitelauf = !kapitelauf)}>Kapitel verwalten</Knopf>
      {#if kapitelauf}
        {#each zeilen(k, "kapitel") as x (x.id)}
          <Schreibfeld einzeilig beschriftung="Kapitel" text={x.titel ?? ""} onfertig={(t) => blatt.aendere((y) => aendere(y, "kapitel", x.id, { titel: t.trim() }), "Kapitel umbenannt")} />
          <Knopf art="still" onclick={() => blatt.aendere((y) => nimm(y, "kapitel", x.id), "Kapitel entfernt")}>„{x.titel || "Ohne Namen"}“ entfernen</Knopf>
        {/each}
        <Knopf onclick={() => blatt.aendere((y) => lege(y, "kapitel", { id: neueZeile(), titel: `Kapitel ${zeilen(y, "kapitel").length + 1}` }), "Kapitel angelegt")}>+ Kapitel</Knopf>
        <p class="leise">Entfernst du ein Kapitel, bleiben seine Sitzungen.</p>
      {/if}
    </nav>
    {#if s}
      {#key s.id}
        {@const id = s.id}
        {@const offene = gefiltert(k, { sitzung: id, kapitel: "", art: "offen" }).length}
        <div class="offen">
          <div class="zeile">
            {#if s.stand === "laeuft"}
              <Knopf art="haupt" onclick={() => los(s)}>Mein Spielleiterschirm (privat)</Knopf>
              <Knopf onclick={() => mit(id, { stand: "beendet" }, "Sitzung beendet")}>Sitzung beenden</Knopf>
            {:else}
              <Knopf art={s.stand === "beendet" ? undefined : "haupt"} onclick={() => los(s)}>{s.stand === "beendet" ? "Sitzung fortsetzen" : "Sitzung beginnen"}</Knopf>
              {#if jetzt}<span class="leise">„{sitzungsname(jetzt)}“ läuft noch und endet damit.</span>{/if}
            {/if}
            {#if offene}<span class="leise">{offene === 1 ? "Ein Ereignis steht" : `${offene} Ereignisse stehen`} noch nicht im Wiki.</span>{/if}
          </div>
          <div class="felder">
            <Schreibfeld einzeilig beschriftung="Titel" text={s.titel ?? ""} onfertig={(t) => mit(id, { titel: t.trim() }, "Titel geändert")} />
            <label>Nummer <input type="number" min="0" value={s.nummer ?? 0} onchange={(e) => void mit(id, { nummer: Math.max(0, Math.round(e.currentTarget.valueAsNumber || 0)) }, "Nummer geändert")} /></label>
            <label>Datum <input type="date" value={s.datum ?? ""} onchange={(e) => void mit(id, { datum: e.currentTarget.value }, "Datum geändert")} /></label>
            <Schreibfeld einzeilig beschriftung="In der Spielwelt von" text={s.welt_von ?? ""} onfertig={(t) => mit(id, { welt_von: t.trim() }, "Zeitraum geändert")} />
            <Schreibfeld einzeilig beschriftung="bis" text={s.welt_bis ?? ""} onfertig={(t) => mit(id, { welt_bis: t.trim() }, "Zeitraum geändert")} />
            {#if k.kapitel?.length}<Auswahl nebenbei beschriftung="Kapitel" moeglichkeiten={[{ wert: "", anzeige: "Keines" }, ...zeilen(k, "kapitel").map((x) => ({ wert: x.id, anzeige: x.titel || "Ohne Namen" }))]} bind:wert={() => s.kapitel ?? "", (x) => void mit(id, { kapitel: x }, "Kapitel geändert")} />{/if}
          </div>
          {#if figuren.length}
            <fieldset><legend>Dabei</legend>{#each figuren as f (f.id)}<label><input type="checkbox" checked={(s.charaktere ?? []).some((c) => c.id === f.id)} onchange={(e) => void mit(id, { charaktere: schalte(s.charaktere, f.id, e.currentTarget.checked) }, "Anwesende geändert")} /> {f.name}</label>{/each}</fieldset>
          {/if}
          <h4>Vorbereitung <span class="leise">nur für dich</span></h4>
          <Langtext text={s.plan ?? ""} beschriftung="Vorbereitung" onfertig={(t) => mit(id, { plan: t }, "Vorbereitung geändert")} />
          <h4>Protokoll <span class="leise">nur für dich</span></h4>
          <Langtext text={s.protokoll ?? ""} beschriftung="Protokoll" onfertig={(t) => mit(id, { protokoll: t }, "Protokoll geändert")} />
          <h4>Zusammenfassung für die Spieler</h4>
          <Schalter beschriftung="Für die Spieler freigeben" bind:an={() => !!s.frei, (an) => void mit(id, { frei: an }, an ? "Zusammenfassung freigegeben" : "Freigabe zurückgenommen")} />
          {#if s.frei && s.zusammenfassung?.trim()}<Hinweis ruhig>Alle mit einem Platz lesen jetzt Nummer, Titel, Datum, Zeitraum, Kapitel und diesen Text.</Hinweis>{/if}
          <Langtext text={s.zusammenfassung ?? ""} beschriftung="Zusammenfassung" onfertig={(t) => mit(id, { zusammenfassung: t }, "Zusammenfassung geändert")} />
          <div><Knopf art="still" onclick={() => { const name = sitzungsname(s); void blatt.aendere((x) => loescheSitzung(x, id), `„${name}“ gelöscht`).then((ok) => ok && z.melde(`„${name}“ ist gelöscht, ihre Ereignisse bleiben. Strg+Z holt sie zurück.`)); }}>Sitzung löschen</Knopf></div>
        </div>
      {/key}
    {/if}
  </div>
{/if}

<style>
  .aufbau {
    display: grid;
    grid-template-columns: minmax(12rem, 17rem) minmax(0, 1fr);
    gap: var(--abstand-5);
  }
  nav,
  .offen {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    min-width: 0;
  }
  .offen {
    gap: var(--abstand-3);
  }
  nav button {
    display: flex;
    flex-direction: column;
    padding: var(--abstand-2) var(--abstand-3);
    border: 0;
    border-left: 5px solid var(--k-linie);
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  nav button[aria-current] {
    border-left-color: var(--k-ton);
    background: color-mix(in oklab, var(--k-ton) 18%, transparent);
    font-weight: 600;
  }
  nav button .leise {
    font-weight: 400;
  }
  h4,
  p {
    margin: 0;
  }
  .offen h4 {
    padding-top: var(--abstand-3);
    border-top: var(--rahmen) solid var(--k-linie);
    font-size: 1.15rem;
  }
  h4 .leise {
    font-weight: 400;
    font-size: 0.9rem;
  }
  .zeile,
  fieldset {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  fieldset {
    margin: 0;
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--k-linie);
    border-radius: var(--ecke-1);
  }
  fieldset label {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
  }
  .felder {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(11rem, 1fr));
    align-items: end;
    gap: var(--abstand-3);
  }
  .felder > label {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .felder input {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: inherit;
    font: inherit;
  }
  @media (max-width: 55rem) {
    .aufbau {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
