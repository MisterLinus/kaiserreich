<script lang="ts">
  // Vierergruppen (0.6.25): sechzehn Namen, vier Gruppen. Was zusammengehört,
  // schickt der Kern erst, wenn es gefunden oder das Spiel zu Ende ist.
  import { onMount, untrack } from "svelte";
  import Andere from "../ansichten/spiele/Andere.svelte";
  import Artikelverweis from "../ansichten/spiele/Artikelverweis.svelte";
  import Spielkopf from "../ansichten/spiele/Spielkopf.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { ladeVierer, pruefeVierer, type Viererseite } from "../lib/kern";
  import { SPIELBILD, tagInWorten, Tagesspiel } from "../lib/spiele.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();
  const t = untrack(() => new Tagesspiel<Viererseite>(bereich, () => ladeVierer(bereich)));
  $effect(() => {
    void z.schutz;
    untrack(() => t.lade());
  });
  onMount(() => t.wache());

  const s = $derived(t.seite?.spiel);
  let wahl = $state<number[]>([]);
  /** Die Reihenfolge nach „Mischen“, nur auf diesem Bildschirm. */
  let reihe = $state<number[]>([]);
  let meldung = $state<string | null>(null);
  let ansage = $state<{ art: "erfolg" | "warnung" | "info"; text: string } | null>(null);
  const felder = $derived([...(s?.felder ?? [])].sort((a, b) => reihe.indexOf(a.nr) - reihe.indexOf(b.nr)));
  // Ein anderer Tag oder ein Zug auf einem anderen PC: Nur offene Namen bleiben markiert.
  const markiert = $derived(wahl.filter((n) => felder.some((f) => f.nr === n)));

  function waehle(nr: number) {
    wahl = markiert.includes(nr) ? markiert.filter((n) => n !== nr) : markiert.length < 4 ? [...markiert, nr] : markiert;
  }
  function mische() {
    const neu = Array.from({ length: 16 }, (_, i) => i);
    for (let i = neu.length - 1; i > 0; i--) {
      const j = Math.floor(Math.random() * (i + 1));
      [neu[i], neu[j]] = [neu[j], neu[i]];
    }
    reihe = neu;
  }
  const ERGEBNIS = {
    richtig: { art: "erfolg", text: "Richtig, eine Gruppe ist gefunden." },
    fast: { art: "info", text: "Fast! Drei davon gehören zusammen." },
    falsch: { art: "warnung", text: "Diese vier gehören nicht zusammen." },
    schon: { art: "info", text: "Genau diese vier hattest du schon. Das zählt nicht noch einmal." },
  } as const;
  async function pruefe() {
    if (!t.seite || t.laeuft || markiert.length !== 4) return;
    const { tag } = t.seite;
    const vier = markiert;
    ansage = null;
    meldung = await t.zug(() => pruefeVierer(bereich, tag, vier));
    const e = t.seite.ergebnis;
    if (meldung || !e) return;
    ansage = ERGEBNIS[e];
    if (e === "richtig") wahl = [];
  }
</script>

<div class="seite">
  <Spielkopf {bereich} bild={SPIELBILD.vierer} titel="Vierergruppen" liste="vierer">
    {#if t.seite}<p>{tagInWorten(t.seite.tag)}</p>{/if}
    <p>Sechzehn Namen, vier Gruppen. Was gehört zusammen?</p>
  </Spielkopf>
  {#if t.fehler}<Hinweis art="fehler">{t.fehler}</Hinweis>{/if}
  {#if meldung}<Hinweis art="warnung">{meldung}</Hinweis>{/if}

  {#if s?.lage === "fehlt"}
    <Hinweis>Für heute ist noch kein Spiel da. Es kommt, sobald die Spielleitung Rätsel eingelesen hat.</Hinweis>
  {:else if s}
    <section>
      {#if s.lage === "fertig"}
        <p class="ausgang">
          {#if s.geloest}Alle vier Gruppen gefunden! Das gibt {s.punkte} Punkte.{:else}{s.punkte} von 4 Gruppen gefunden, das gibt {s.punkte} {s.punkte === 1 ? "Punkt" : "Punkte"}.{/if} Morgen gibt es ein neues Rätsel.
        </p>
      {/if}
      {#each s.gruppen as g (g.name)}
        <div class="gruppe" data-stufe={g.stufe}>
          <h3>{g.name}{#if !g.gefunden}{" "}<span class="leise klein">nicht gefunden</span>{/if}</h3>
          <p>{#each g.mitglieder as m, i (m.kennung)}{i ? ", " : ""}{#if s.lage === "fertig"}<Artikelverweis {bereich} kennung={m.kennung} titel={m.titel} />{:else}{m.titel}{/if}{/each}</p>
        </div>
      {/each}
      {#if s.lage !== "fertig"}
        <div class="felder" role="group" aria-label="Namen">
          {#each felder as f (f.nr)}
            <button type="button" lang="de" aria-pressed={markiert.includes(f.nr)} onclick={() => waehle(f.nr)}>{f.titel}</button>
          {/each}
        </div>
        <div aria-live="polite">{#if ansage}<Hinweis art={ansage.art}>{ansage.text}</Hinweis>{/if}</div>
        <div class="leiste">
          <Knopf art="haupt" disabled={markiert.length !== 4} onclick={pruefe}>Prüfen</Knopf>
          <Knopf onclick={mische}>Mischen</Knopf>
          <Knopf disabled={!markiert.length} onclick={() => (wahl = [])}>Auswahl aufheben</Knopf>
          <span>Fehler: {s.fehler} von {s.hoechstens}</span>
        </div>
      {:else}
        <Andere andere={t.andere?.vierer ?? (t.andere ? [] : null)} ohneServer={t.ohneServer} wort={(x) => `${x.punkte} ${x.punkte === 1 ? "Punkt" : "Punkte"}`} />
      {/if}
    </section>
    <p class="leise klein mitte">Ohne Fehler gibt es 10 Punkte, danach 8, 6 und 4. Beim vierten Fehler ist Schluss, dann zählt jede gefundene Gruppe einen Punkt.</p>
  {/if}
</div>

<style>
  .seite {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-5);
    container-type: inline-size;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
    padding: var(--abstand-5);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-1);
  }
  h3,
  p {
    margin: 0;
  }
  h3 {
    font-size: var(--text-normal);
  }
  .mitte,
  .ausgang,
  .gruppe {
    text-align: center;
  }
  .ausgang {
    font-size: var(--text-gross);
  }
  .gruppe {
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-left: 0.4rem solid var(--akzent);
    border-radius: var(--ecke-2);
    background: var(--flaeche-2);
    overflow-wrap: anywhere;
  }
  .felder {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: var(--abstand-2);
  }
  .felder button {
    min-height: 4.5rem;
    padding: var(--abstand-2);
    border: 2px solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-2);
    color: var(--text);
    font: inherit;
    font-weight: 600;
    hyphens: auto;
    overflow-wrap: anywhere;
    cursor: pointer;
  }
  .felder button:hover {
    border-color: var(--akzent);
  }
  .felder button[aria-pressed="true"] {
    border-color: var(--akzent);
    background: var(--akzent);
    color: var(--auf-akzent);
  }
  .leiste {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: center;
    gap: var(--abstand-3);
  }
  @container (max-width: 40rem) {
    section {
      padding: var(--abstand-3);
    }
    .felder {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
</style>
