<script lang="ts">
  // Quests pflegen (0.6.9). Der Stand ändert sich mit einem Klick, und neben
  // jeder Angabe steht, wer sie sieht.
  import Auswahl from "../../design/Auswahl.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import { neueZeile } from "../../lib/bogen";
  import { bogenliste } from "../../lib/bogenliste.svelte";
  import { lege, nameAus, nimm, schalte, SICHTBAR, zeilen } from "../../lib/kampagne";
  import type { Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import type { Quest, Questschritt, Sichtbar } from "../../lib/kern";
  import { reihe } from "../../lib/mappen";
  import { seitenblick } from "../../lib/seitenblick.svelte";
  import { neueQuest, QUESTARTEN, QUESTSTAENDE, setzeQuest } from "../../lib/sitzungen";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Artikelwahl from "../Artikelwahl.svelte";
  import Langtext from "../bogen/Langtext.svelte";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";
  import Reihenknoepfe from "../Reihenknoepfe.svelte";
  import Beute from "./Beute.svelte";
  import Queststand from "./Queststand.svelte";

  let { blatt }: { blatt: Kampagnenblatt } = $props();
  const z = holeZustand();
  const k = $derived(blatt.kampagne!);
  const alle = $derived(zeilen(k, "quests"));
  let gewaehlt = $state<string | null>(null);
  const q = $derived(alle.find((x) => x.id === gewaehlt) ?? alle[0] ?? null);
  const welt = $derived(z.bereiche?.find((x) => x.art === "welt" && x.id)?.id);
  const figuren = $derived((k.plaetze ?? []).flatMap((p) => (p.bogen ? [{ id: p.bogen, name: bogenliste.karten?.find((x) => x.id === p.bogen)?.name || "Ohne Namen" }] : [])));
  const mit = (id: string, neu: Partial<Quest>, was: string) => blatt.aendere((x) => setzeQuest(x, id, (y) => ({ ...y, ...neu })), was);
  const schritt = (id: string, s: string, neu: Partial<Questschritt>, was: string) => blatt.aendere((x) => setzeQuest(x, id, (y) => ({ ...y, schritte: (y.schritte ?? []).map((t) => (t.id === s ? { ...t, ...neu } : t)) })), was);
  async function neu() {
    const n = neueQuest();
    if (await blatt.aendere((x) => lege(x, "quests", n), "Quest angelegt")) gewaehlt = n.id;
  }
</script>

<div class="aufbau">
  <nav aria-label="Quests">
    {#each alle as x (x.id)}
      <div class="eintrag"><button type="button" class={x.stand} aria-current={q?.id === x.id ? "true" : undefined} onclick={() => (gewaehlt = x.id)}>{x.titel || "Ohne Titel"}<span class="leise">{nameAus(QUESTARTEN, x.art)} · {nameAus(QUESTSTAENDE, x.stand)}{x.sicht ? "" : " · nur du"}</span></button><Reihenknoepfe liste={alle.map((y) => y.id)} eintrag={x.id} name={x.titel ?? ""} onvor={(v) => blatt.aendere((y) => ({ ...y, quests: reihe(zeilen(y, "quests"), x.id, v ?? null) }), "Quest verschoben")} /></div>
    {:else}<p class="leise">Noch keine Quest.</p>{/each}
    <Knopf art="still" onclick={neu}>+ Quest anlegen</Knopf>
  </nav>
  {#if q}
    {#key q.id}
      {@const id = q.id}
      <div class="offen">
        <Queststand quest={q} onwahl={(s) => mit(id, { stand: s }, "Stand der Quest geändert")} />
        <Schreibfeld einzeilig beschriftung="Titel" text={q.titel ?? ""} onfertig={(t) => mit(id, { titel: t.trim() }, "Titel geändert")} />
        <div class="zeile">
          <Auswahl nebenbei beschriftung="Art" moeglichkeiten={QUESTARTEN} bind:wert={() => q.art || "haupt", (x) => void mit(id, { art: x }, "Art der Quest geändert")} />
          <Auswahl nebenbei beschriftung="Sichtbar für" aria-label="Wer sieht die Quest" moeglichkeiten={SICHTBAR} bind:wert={() => q.sicht ?? "", (x) => void mit(id, { sicht: x as Sichtbar }, "Sichtbarkeit geändert")} />
        </div>
        <p class="leise">{q.sicht ? "Sichtbar sind Titel, Art, Stand, Beschreibung, Auftraggeber und die Schritte. Die Belohnung gibst du einzeln frei." : "Die Spieler wissen nichts von dieser Quest."}</p>
        {#if q.sicht === "zugeordnet"}
          {#if figuren.length}<div class="zeile">{#each figuren as f (f.id)}<label><input type="checkbox" checked={(q.charaktere ?? []).some((c) => c.id === f.id)} onchange={(e) => void mit(id, { charaktere: schalte(q.charaktere, f.id, e.currentTarget.checked) }, "Zuordnung geändert")} /> {f.name}</label>{/each}</div>{:else}<p class="leise">Noch sitzt niemand auf einem Platz.</p>{/if}
        {/if}
        <h4>Beschreibung</h4>
        <Langtext text={q.text ?? ""} beschriftung="Beschreibung" onfertig={(t) => mit(id, { text: t }, "Beschreibung geändert")} />
        <Schreibfeld einzeilig beschriftung="Auftraggeber" text={q.auftrag ?? ""} onfertig={(t) => mit(id, { auftrag: t.trim() }, "Auftraggeber geändert")} />
        <div class="zeile">
          {#if q.artikel}<Knopf onclick={() => seitenblick.zeige(q.artikel!)}>Artikel lesen</Knopf><Knopf art="still" onclick={() => mit(id, { artikel: "" }, "Verweis gelöst")}>Verweis lösen</Knopf>
          {:else if welt}<Artikelwahl bereich={welt} beschriftung="Wikiartikel zu dieser Quest" platzhalter="Wikiartikel dazu …" onwahl={(a) => void mit(id, { artikel: `${welt}/${a.kennung}` }, "Artikel verbunden")} />{/if}
        </div>
        <h4>Schritte</h4>
        <ul>
          {#each q.schritte ?? [] as s (s.id)}
            <li>
              <input type="checkbox" aria-label={`Erledigt: ${s.text}`} checked={!!s.fertig} onchange={(e) => void schritt(id, s.id, { fertig: e.currentTarget.checked }, "Schritt abgehakt")} />
              <div class="breit"><Schreibfeld einzeilig beschriftung="Schritt" text={s.text ?? ""} onfertig={(t) => schritt(id, s.id, { text: t.trim() }, "Schritt geändert")} /></div>
              <label><input type="checkbox" checked={!!s.geheim} onchange={(e) => void schritt(id, s.id, { geheim: e.currentTarget.checked }, "Sichtbarkeit geändert")} /> Nur für mich</label>
              <Knopf art="still" aria-label={`Schritt entfernen: ${s.text}`} onclick={() => blatt.aendere((x) => setzeQuest(x, id, (y) => ({ ...y, schritte: y.schritte?.filter((t) => t.id !== s.id) })), "Schritt entfernt")}>Entfernen</Knopf>
            </li>
          {/each}
        </ul>
        <div><Knopf onclick={() => blatt.aendere((x) => setzeQuest(x, id, (y) => ({ ...y, schritte: [...(y.schritte ?? []), { id: neueZeile(), text: "" }] })), "Schritt angelegt")}>+ Schritt</Knopf></div>
        <h4>Belohnung</h4>
        <Schreibfeld einzeilig beschriftung="Belohnung" text={q.belohnung ?? ""} onfertig={(t) => mit(id, { belohnung: t.trim() }, "Belohnung geändert")} />
        <Schalter beschriftung="Die Spieler sehen die Belohnung" bind:an={() => !!q.belohnung_frei, (an) => void mit(id, { belohnung_frei: an }, "Sichtbarkeit geändert")} />
        <h4>Beute</h4>
        <p class="leise">Wer was bekam, siehst nur du. Die Spieler sehen ihren eigenen Anteil auf dem Bogen.</p>
        <Beute {blatt} quest={q} />
        <h4>Notiz, nur für dich</h4>
        <Langtext text={q.notiz ?? ""} beschriftung="Notiz" onfertig={(t) => mit(id, { notiz: t }, "Notiz geändert")} />
        <div><Knopf art="still" onclick={() => { const name = q.titel; void blatt.aendere((x) => nimm(x, "quests", id), `„${name}“ gelöscht`).then((ok) => ok && z.melde(`„${name}“ ist gelöscht. Strg+Z holt sie zurück.`)); }}>Quest löschen</Knopf></div>
      </div>
    {/key}
  {/if}
</div>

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
  .eintrag {
    display: flex;
    align-items: center;
  }
  .eintrag button {
    display: flex;
    flex: 1;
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
  .eintrag button.laeuft {
    border-left-color: var(--k-ton);
  }
  .eintrag button[aria-current] {
    background: color-mix(in oklab, var(--k-ton) 18%, transparent);
    font-weight: 600;
  }
  .eintrag .leise {
    font-weight: 400;
  }
  h4,
  p {
    margin: 0;
  }
  h4 {
    padding-top: var(--abstand-3);
    border-top: var(--rahmen) solid var(--k-linie);
    font-size: 1.15rem;
  }
  .zeile,
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .breit {
    flex: 1;
    min-width: 12rem;
  }
  label {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
  }
  @media (max-width: 55rem) {
    .aufbau {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
