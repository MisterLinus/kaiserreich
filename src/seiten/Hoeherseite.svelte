<script lang="ts">
  // Höher oder Tiefer (0.6.24): zwanzig Artikel nacheinander, der erste
  // Fehler beendet. Den nächsten Wert schickt der Kern erst nach der Antwort.
  import { onMount, untrack } from "svelte";
  import Andere from "../ansichten/spiele/Andere.svelte";
  import Artikelverweis from "../ansichten/spiele/Artikelverweis.svelte";
  import Spielbild from "../ansichten/spiele/Spielbild.svelte";
  import Spielkopf from "../ansichten/spiele/Spielkopf.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import bild from "../design/wiki/spiele/hoeher.webp";
  import { antworteHoeher, ladeHoeher, type Hoeherkarte, type Hoeherseite } from "../lib/kern";
  import { tagInWorten, Tagesspiel } from "../lib/spiele.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();
  const t = untrack(() => new Tagesspiel<Hoeherseite>(bereich, () => ladeHoeher(bereich)));
  $effect(() => {
    void z.schutz;
    untrack(() => t.lade());
  });
  onMount(() => t.wache());

  const GRUPPE = { charaktere: "Charaktere", orte: "Orte", voelker: "Völker", organisationen: "Organisationen", familien: "Familien", ereignisse: "Ereignisse", "": "" } as const;
  const MESSUNG = {
    laenge: { was: "Länge des Artikels", frage: "Ist der Artikel länger oder kürzer?", ja: "Länger", nein: "Kürzer", einheit: (w: string) => `${w} ${w === "1" ? "Wort" : "Wörter"}` },
    erwaehnungen: { was: "Erwähnungen in anderen Artikeln", frage: "Wird der Artikel öfter oder seltener erwähnt?", ja: "Öfter", nein: "Seltener", einheit: (w: string) => `in ${w} Artikel${w === "1" ? "" : "n"}` },
    geburt: { was: "Geburtsjahr", frage: "Später oder früher geboren?", ja: "Später", nein: "Früher", einheit: (w: string) => w },
    tod: { was: "Todesjahr", frage: "Später oder früher gestorben?", ja: "Später", nein: "Früher", einheit: (w: string) => w },
  } as const;
  const s = $derived(t.seite?.spiel);
  const m = $derived(MESSUNG[s?.messung || "laenge"]);
  const paar = $derived(s && s.lage !== "fertig" ? s.karten.slice(-2) : []);
  const gelaufen = $derived(s ? (s.lage === "fertig" ? s.karten : s.karten.slice(0, -2)) : []);
  let meldung = $state<string | null>(null);
  let ansage = $state("");
  async function antworte(hoeher: boolean) {
    if (!t.seite || t.laeuft || !s) return;
    const { tag } = t.seite;
    const schritt = s.karten.length - 2;
    const davor = s.punkte;
    meldung = await t.zug(() => antworteHoeher(bereich, tag, schritt, hoeher));
    const jetzt = t.seite.spiel;
    if (meldung || jetzt.lage === "fehlt") return;
    const k = jetzt.karten[schritt + 1];
    ansage = `${jetzt.punkte > davor ? "Richtig" : "Falsch"}: ${k.titel}, ${m.einheit(k.wert ?? "")}.`;
  }
</script>

{#snippet karte(k: Hoeherkarte, frage: boolean)}
  <div class="karte">
    <Spielbild {bereich} kennung={k.kennung} />
    <strong>{k.titel}</strong>
    {#if frage}
      <p>{m.frage}</p>
      <div class="knoepfe">
        <!-- Nicht gesperrt während des Ladens: Sonst verlöre die Tastatur ihren Platz. -->
        <Knopf art="haupt" onclick={() => antworte(true)}><span aria-hidden="true">▲</span> {m.ja}</Knopf>
        <Knopf art="haupt" onclick={() => antworte(false)}><span aria-hidden="true">▼</span> {m.nein}</Knopf>
      </div>
    {:else}
      <p class="wert">{m.einheit(k.wert ?? "")}</p>
    {/if}
  </div>
{/snippet}

<div class="seite">
  <Spielkopf {bereich} {bild} titel="Höher oder Tiefer" liste="hoeher">
    {#if t.seite}<p>{tagInWorten(t.seite.tag)}</p>{/if}
    <p>Zwanzig Artikel, ein Vergleich. Der erste Fehler beendet das Spiel.</p>
  </Spielkopf>
  {#if t.fehler}<Hinweis art="fehler">{t.fehler}</Hinweis>{/if}
  {#if meldung}<Hinweis art="warnung">{meldung}</Hinweis>{/if}

  {#if s?.lage === "fehlt"}
    <Hinweis>Für heute ist noch kein Spiel da. Es kommt mit dem nächsten Abgleich.</Hinweis>
  {:else if s}
    <section>
      <h2>{GRUPPE[s.gruppe]}: {m.was}</h2>
      <p class="unsichtbar" aria-live="polite">{ansage}</p>
      {#if s.lage === "fertig"}
        <p class="ausgang">{s.geloest ? `Alles richtig! Du hast alle ${s.hoechstens} Entscheidungen geschafft.` : `${s.punkte} von ${s.hoechstens} richtig. ${s.punkte ? "Morgen gibt es ein neues Spiel." : "Morgen läuft es besser."}`}</p>
      {:else}
        <p class="leise mitte">{s.punkte} von {s.hoechstens} richtig</p>
        <div class="paar">
          {#each paar as k, i (k.kennung)}{@render karte(k, i === 1)}{/each}
        </div>
      {/if}
      {#if gelaufen.length}
        <h3>{s.lage === "fertig" ? "Alle gespielten Werte" : "Bisher"}</h3>
        <ol aria-label="Gespielte Werte">
          {#each gelaufen as k (k.kennung)}
            <li>
              <span class="name">{#if s.lage === "fertig"}<Artikelverweis {bereich} kennung={k.kennung} titel={k.titel} />{:else}{k.titel}{/if}</span>
              <span>{m.einheit(k.wert ?? "")}</span>
              <span class="urteil" class:gut={k.richtig} class:schlecht={k.richtig === false}>{k.richtig == null ? "Start" : k.richtig ? "✓ richtig" : "✗ falsch"}</span>
            </li>
          {/each}
        </ol>
      {/if}
      {#if s.lage === "fertig"}
        <Andere andere={t.andere?.hoeher ?? (t.andere ? [] : null)} ohneServer={t.ohneServer} wort={(x) => `${x.punkte} richtig`} />
      {/if}
    </section>
    <p class="leise klein mitte">Gezählt wird nur, was alle sehen dürfen. Ein neues Spiel gibt es um Mitternacht deutscher Zeit.</p>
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
  h2,
  h3,
  p {
    margin: 0;
  }
  h2,
  .mitte,
  .ausgang {
    text-align: center;
  }
  h3 {
    font-size: var(--text-normal);
  }
  .ausgang {
    font-size: var(--text-gross);
  }
  .paar {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 18rem));
    justify-content: center;
    gap: var(--abstand-5);
  }
  .karte {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-2);
    text-align: center;
    overflow-wrap: anywhere;
  }
  .wert {
    font-size: var(--text-gross);
    font-weight: 700;
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--abstand-2);
  }
  .knoepfe > :global(button) {
    flex: 1 1 7rem;
  }
  h3,
  ol,
  section > :global(ul) {
    box-sizing: border-box;
    width: min(100%, 44rem);
    margin-inline: auto;
  }
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
    font-variant-numeric: tabular-nums;
  }
  li {
    display: grid;
    grid-template-columns: 1fr auto 6rem;
    gap: var(--abstand-3);
    padding: var(--abstand-1) 0;
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .name {
    overflow-wrap: anywhere;
  }
  .urteil {
    color: var(--text-leise);
    text-align: right;
  }
  .gut {
    color: var(--erfolg);
  }
  .schlecht {
    color: var(--gefahr);
  }
  @container (max-width: 34rem) {
    .paar {
      gap: var(--abstand-2);
    }
    section {
      padding: var(--abstand-3);
    }
  }
</style>
