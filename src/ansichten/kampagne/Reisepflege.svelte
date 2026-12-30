<script lang="ts">
  // Wege, Tempo und Zuschläge pflegen (0.6.21), nur für die Spielleitung.
  import Auswahl from "../../design/Auswahl.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { neueZeile } from "../../lib/bogen";
  import type { Landkarte, Reiseart, Weg, Zuschlag } from "../../lib/kern";
  import { findeOrt, lege, nimm, setze, WEGARTEN } from "../../lib/landkarte";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";

  let { karte: x, mit }: { karte: Landkarte; mit: (tu: (x: Landkarte) => Landkarte, was: string) => Promise<unknown> } = $props();

  const orte = $derived([{ wert: "", anzeige: "Ort wählen …" }, ...(x.orte ?? []).map((o) => ({ wert: o.id, anzeige: o.name || "Ohne Namen" })).sort((a, b) => a.anzeige.localeCompare(b.anzeige, "de"))]);
  const name = (wer: string | undefined) => findeOrt(x, wer)?.name || "?";
  const weg = (id: string, neu: Partial<Weg>) => mit((x) => setze(x, "wege", id, neu), "Weg geändert");
  const art = (id: string, neu: Partial<Reiseart>) => mit((x) => setze(x, "reisearten", id, neu), "Tempo geändert");
  const zuschlag = (id: string, neu: Partial<Zuschlag>) => mit((x) => setze(x, "zuschlaege", id, neu), "Zuschlag geändert");
  /** Nur ganze Zahlen ab null. */
  const zahl = (e: Event & { currentTarget: HTMLInputElement }) => {
    const n = Math.min(1_000_000, Math.max(0, Math.trunc(e.currentTarget.valueAsNumber) || 0));
    e.currentTarget.value = String(n);
    return n;
  };
</script>

<details>
  <summary>Wege und Tempo ({x.wege?.length ?? 0} Wege, {x.reisearten?.length ?? 0} Reisearten), nur für dich</summary>
  <h4>Wege</h4>
  <p class="leise">Jeder Weg gilt in beide Richtungen. Wird ein Ort gelöscht, gehen seine Wege mit.</p>
  <ul>
    {#each x.wege ?? [] as w (w.id)}
      <li>
        <Auswahl nebenbei beschriftung="Von" moeglichkeiten={orte} bind:wert={() => findeOrt(x, w.von)?.id ?? "", (von) => void weg(w.id, { von })} />
        <Auswahl nebenbei beschriftung="Nach" moeglichkeiten={orte} bind:wert={() => findeOrt(x, w.nach)?.id ?? "", (nach) => void weg(w.id, { nach })} />
        <Auswahl nebenbei beschriftung="Art" moeglichkeiten={[...WEGARTEN]} bind:wert={() => (w.art || "strasse") as (typeof WEGARTEN)[number]["wert"], (a) => void weg(w.id, { art: a })} />
        <label>Kilometer <input type="number" min="0" step="1" value={w.km ?? 0} onchange={(e) => void weg(w.id, { km: zahl(e) })} /></label>
        <div class="breit"><Schreibfeld einzeilig beschriftung="Notiz" text={w.notiz ?? ""} onfertig={(t) => weg(w.id, { notiz: t.trim() })} /></div>
        <Knopf art="still" aria-label={`Weg löschen: ${name(w.von)} nach ${name(w.nach)}`} onclick={() => mit((x) => nimm(x, "wege", w.id), "Weg gelöscht")}>Löschen</Knopf>
      </li>
    {:else}<li class="leise">Noch keine Wege.</li>{/each}
  </ul>
  <div><Knopf onclick={() => mit((x) => lege(x, "wege", { id: neueZeile(), art: "strasse" }), "Weg angelegt")}>+ Weg</Knopf></div>

  <h4>Tempo in Kilometern am Tag</h4>
  <p class="leise">0 heißt: Dort kommt diese Reiseart nicht voran. Ein neues Tempo gilt sofort für jede neue Berechnung, Termine und Pläne bleiben stehen.</p>
  <ul>
    {#each x.reisearten ?? [] as r (r.id)}
      <li>
        <div class="breit"><Schreibfeld einzeilig beschriftung="Reiseart" text={r.name ?? ""} onfertig={(t) => art(r.id, { name: t.trim() })} /></div>
        {#each WEGARTEN as a (a.wert)}<label>{a.anzeige} <input type="number" min="0" step="1" value={r[a.wert] ?? 0} aria-label={`${r.name || "Reiseart"}: ${a.anzeige}`} onchange={(e) => void art(r.id, { [a.wert]: zahl(e) })} /></label>{/each}
        <Knopf art="still" aria-label={`Reiseart löschen: ${r.name}`} onclick={() => mit((x) => nimm(x, "reisearten", r.id), "Reiseart gelöscht")}>Löschen</Knopf>
      </li>
    {:else}<li class="leise">Noch keine Reisearten.</li>{/each}
  </ul>
  <div><Knopf onclick={() => mit((x) => lege(x, "reisearten", { id: neueZeile(), name: "Neue Reiseart" }), "Reiseart angelegt")}>+ Reiseart</Knopf></div>

  <h4>Zuschläge zum Anhaken</h4>
  <ul>
    {#each x.zuschlaege ?? [] as s (s.id)}
      <li>
        <div class="breit"><Schreibfeld einzeilig beschriftung="Zuschlag" text={s.name ?? ""} onfertig={(t) => zuschlag(s.id, { name: t.trim() })} /></div>
        <div class="breit"><Schreibfeld einzeilig beschriftung="Wann" text={s.wann ?? ""} onfertig={(t) => zuschlag(s.id, { wann: t.trim() })} /></div>
        <label>Tage <input type="number" min="0" step="1" value={s.tage ?? 0} onchange={(e) => void zuschlag(s.id, { tage: zahl(e) })} /></label>
        <Knopf art="still" aria-label={`Zuschlag löschen: ${s.name}`} onclick={() => mit((x) => nimm(x, "zuschlaege", s.id), "Zuschlag gelöscht")}>Löschen</Knopf>
      </li>
    {:else}<li class="leise">Noch keine Zuschläge.</li>{/each}
  </ul>
  <div><Knopf onclick={() => mit((x) => lege(x, "zuschlaege", { id: neueZeile(), name: "Neuer Zuschlag", tage: 1 }), "Zuschlag angelegt")}>+ Zuschlag</Knopf></div>
  <label>Breite der Karte in Kilometern <input type="number" min="0" step="1" value={x.breite_km ?? 0} onchange={(e) => { const breite_km = zahl(e); void mit((x) => ({ ...x, breite_km }), "Maßstab geändert"); }} /></label>
  <p class="leise">Nur damit misst die App eine Luftlinie, wenn jemand ohne eingetragenen Weg fliegt. Das Ergebnis heißt dann „geschätzt“.</p>
</details>

<style>
  details,
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  ul {
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2);
    padding-bottom: var(--abstand-2);
    border-bottom: var(--rahmen) solid var(--k-linie);
  }
  .breit {
    flex: 1 1 12rem;
  }
  label {
    font-size: var(--text-klein);
  }
  input {
    width: 5.5rem;
    min-height: var(--ziel);
  }
  summary {
    min-height: var(--ziel);
    line-height: var(--ziel);
    cursor: pointer;
  }
  ul,
  p,
  h4 {
    margin: 0;
  }
</style>
