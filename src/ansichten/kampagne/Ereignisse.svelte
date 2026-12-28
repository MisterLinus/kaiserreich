<script lang="ts">
  // Der Zwischenspeicher (0.6.9): Was am Tisch geschieht, landet hier mit
  // einer Zeile und Enter. Ins Wiki kommt es später, oder gar nicht.
  import Auswahl from "../../design/Auswahl.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { artikelnamen as namen } from "../../lib/artikelnamen.svelte";
  import { bogenliste } from "../../lib/bogenliste.svelte";
  import { schalte, zeilen } from "../../lib/kampagne";
  import type { Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import type { Ereignis } from "../../lib/kern";
  import { seitenblick } from "../../lib/seitenblick.svelte";
  import { gefiltert, laufende, legeEreignis, neuesEreignis, setzeEreignis, sitzungen, sitzungsname, type Ereignisfilter } from "../../lib/sitzungen";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Artikelwahl from "../Artikelwahl.svelte";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";
  import Uebernahme from "./Uebernahme.svelte";

  let { blatt, sitzung = null }: { blatt: Kampagnenblatt; /** Am Tisch: nur diese Sitzung, ohne Filter. */ sitzung?: string | null } = $props();
  const z = holeZustand();
  const k = $derived(blatt.kampagne!);
  const welt = $derived(z.bereiche?.find((x) => x.art === "welt" && x.id)?.id);
  const jetzt = $derived(laufende(k));
  let filter = $state<Ereignisfilter>({ sitzung: "", kapitel: "", art: "offen" });
  const liste = $derived(gefiltert(k, sitzung ? { sitzung, kapitel: "", art: "offen" } : filter));
  // Am Tisch zählt das Letzte. Quests und Fraktionen sollen ohne Rollen erreichbar bleiben.
  let ganz = $state(false);
  const gezeigt = $derived(sitzung && !ganz ? liste.slice(0, 5) : liste);
  const zahl = $derived({ offen: gefiltert(k, { sitzung: "", kapitel: "", art: "offen" }).length, wiki: gefiltert(k, { sitzung: "", kapitel: "", art: "wiki" }).length, geloescht: gefiltert(k, { sitzung: "", kapitel: "", art: "geloescht" }).length });
  const figuren = $derived((k.plaetze ?? []).flatMap((p) => (p.bogen ? [{ id: p.bogen, name: bogenliste.karten?.find((x) => x.id === p.bogen)?.name || "Ohne Namen" }] : [])));
  const figur = (id: string) => bogenliste.karten?.find((x) => x.id === id)?.name || "Ohne Namen";
  $effect(() => namen.hole(liste.flatMap((e) => [e.wohin, ...(e.artikel ?? []).map((a) => a.id)])));

  let text = $state("");
  async function merke(e: SubmitEvent) {
    e.preventDefault();
    const t = text.trim();
    if (!t) return;
    // Sofort leer: Am Tisch kommt gleich das Nächste.
    text = "";
    if (!(await blatt.aendere((x) => legeEreignis(x, neuesEreignis(x, t, Date.now(), sitzung ?? undefined)), "Ereignis notiert"))) text = text ? `${t} ${text}` : t;
  }
  let offen = $state<string | null>(null);
  let nimmt = $state.raw<Ereignis | null>(null);
  const setze = (e: Ereignis, neu: Partial<Ereignis>, was: string) => blatt.aendere((x) => setzeEreignis(x, e.id, neu), was);
  const uhr = (am: number | undefined) => new Date(am ?? 0).toLocaleString("de-DE", { day: "2-digit", month: "2-digit", hour: "2-digit", minute: "2-digit" });
</script>

<form onsubmit={merke}>
  <input type="text" bind:value={text} aria-label="Was ist passiert?" placeholder="Was ist passiert? Enter merkt es sich." autocomplete="off" />
  <Knopf art="haupt" type="submit" disabled={!text.trim()}>Merken</Knopf>
</form>
{#if !sitzung}
  <p class="leise">{jetzt ? `Neues gehört zu „${sitzungsname(jetzt)}“, sie läuft gerade.` : "Gerade läuft keine Sitzung. Neues steht ohne Sitzung hier, du kannst sie nachtragen."} Nichts davon geht an die Spieler.</p>
  <div class="zeile">
    <Auswahl nebenbei beschriftung="Zeigen" moeglichkeiten={[{ wert: "offen", anzeige: `Noch nicht im Wiki (${zahl.offen})` }, { wert: "wiki", anzeige: `Im Wiki (${zahl.wiki})` }, { wert: "geloescht", anzeige: `Gelöscht (${zahl.geloescht})` }]} bind:wert={() => filter.art, (x) => (filter.art = x as Ereignisfilter["art"])} />
    <Auswahl nebenbei beschriftung="Sitzung" moeglichkeiten={[{ wert: "", anzeige: "Alle" }, ...sitzungen(k).map((s) => ({ wert: s.id, anzeige: sitzungsname(s) })), { wert: "-", anzeige: "Ohne Sitzung" }]} bind:wert={filter.sitzung} />
    {#if k.kapitel?.length}<Auswahl nebenbei beschriftung="Kapitel" moeglichkeiten={[{ wert: "", anzeige: "Alle" }, ...zeilen(k, "kapitel").map((x) => ({ wert: x.id, anzeige: x.titel || "Ohne Namen" }))]} bind:wert={filter.kapitel} />{/if}
  </div>
{/if}
<ul>
  {#each gezeigt as e (e.id)}
    <li>
      <p class="text">{e.text}</p>
      <p class="leise">{[uhr(e.am), sitzung ? "" : sitzungsname(sitzungen(k).find((s) => s.id === e.sitzung)), e.welt, (e.charaktere ?? []).map((c) => figur(c.id)).join(", ")].filter(Boolean).join(" · ")}</p>
      <div class="zeile">
        {#if e.weg}<Knopf onclick={() => setze(e, { weg: 0 }, "Ereignis zurückgeholt")}>Zurückholen</Knopf><span class="leise">Verschwindet 30 Tage nach dem Löschen.</span>
        {:else}
          {#if e.wohin}<Knopf onclick={() => seitenblick.zeige(e.wohin!)}>Steht in „{namen.name(e.wohin)}“</Knopf>{/if}
          {#if !sitzung}<Knopf art={e.wohin ? "still" : undefined} onclick={() => (nimmt = e)}>{e.wohin ? "Noch einmal übernehmen" : "Ins Wiki übernehmen"}</Knopf>{/if}
          <Knopf art="still" aria-expanded={offen === e.id} onclick={() => (offen = offen === e.id ? null : e.id)}>{offen === e.id ? "Fertig" : "Ergänzen"}</Knopf>
          <Knopf art="still" onclick={() => void setze(e, { weg: Date.now() }, "Ereignis gelöscht").then((ok) => ok && z.melde("Gelöscht. 30 Tage lang holst du es unter „Gelöscht“ zurück."))}>Löschen</Knopf>
        {/if}
      </div>
      {#if offen === e.id && !e.weg}
        <div class="mehr">
          <Schreibfeld einzeilig beschriftung="Text" text={e.text ?? ""} onfertig={(t) => setze(e, { text: t.trim() }, "Ereignis geändert")} />
          <Schreibfeld einzeilig beschriftung="Datum in der Spielwelt" text={e.welt ?? ""} onfertig={(t) => setze(e, { welt: t.trim() }, "Weltdatum geändert")} />
          <Auswahl nebenbei beschriftung="Sitzung" moeglichkeiten={[{ wert: "", anzeige: "Keine" }, ...sitzungen(k).map((s) => ({ wert: s.id, anzeige: sitzungsname(s) }))]} bind:wert={() => e.sitzung ?? "", (x) => void setze(e, { sitzung: x }, "Sitzung geändert")} />
          {#if figuren.length}<div class="zeile">{#each figuren as f (f.id)}<label><input type="checkbox" checked={(e.charaktere ?? []).some((c) => c.id === f.id)} onchange={(x) => void setze(e, { charaktere: schalte(e.charaktere, f.id, x.currentTarget.checked) }, "Beteiligte geändert")} /> {f.name}</label>{/each}</div>{/if}
          <div class="zeile">{#each e.artikel ?? [] as a (a.id)}<Knopf art="still" title="Verweis entfernen" onclick={() => setze(e, { artikel: schalte(e.artikel, a.id, false) }, "Artikel entfernt")}>{namen.name(a.id)} ×</Knopf>{/each}</div>
          {#if welt}<Artikelwahl bereich={welt} beschriftung="Wikiartikel dazu" platzhalter="Wikiartikel dazu …" onwahl={(a) => void setze(e, { artikel: schalte(e.artikel, `${welt}/${a.kennung}`, true) }, "Artikel vermerkt")} />{/if}
        </div>
      {/if}
    </li>
  {:else}<li class="leise">{filter.art === "offen" || sitzung ? "Noch nichts notiert." : "Hier steht nichts."}</li>{/each}
</ul>
{#if gezeigt.length < liste.length}<div><Knopf art="still" onclick={() => (ganz = true)}>Alle {liste.length} Ereignisse zeigen</Knopf></div>{/if}
{#if nimmt}<Uebernahme kampagne={k.id} ereignis={nimmt} onschliessen={() => (nimmt = null)} />{/if}

<style>
  form,
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  input[type="text"] {
    flex: 1;
    min-width: 12rem;
    min-height: calc(var(--ziel) + 6px);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--k-linie, var(--rand));
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: inherit;
    font: inherit;
  }
  p {
    margin: 0;
  }
  .text {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li,
  .mehr {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  li {
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--k-linie, var(--rand));
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .mehr {
    padding-top: var(--abstand-2);
    border-top: var(--rahmen) dashed var(--k-linie, var(--rand));
  }
  label {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
  }
</style>
