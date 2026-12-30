<script lang="ts">
  // Woher eine Zahl kommt (0.6.2), und die freien Einträge dazu: immer mit
  // einem Grund, jederzeit wieder wegzunehmen.
  import { dialogfokus } from "../../design/dialogfokus";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { abweichungssatz, jeLevelSeitWahl, neueZeile } from "../../lib/bogen";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import type { Rechenteil } from "../../lib/kern";
  import Teiltabelle from "./Teiltabelle.svelte";
  import { liesZahl, wertVonBruch } from "../../lib/regelwerk";

  type Zahl = { titel: string; zahl: string; dazu?: string; teile: Rechenteil[]; genau?: string; gedeckelt?: number | null; erklaerung?: string };
  let { blatt, ziel, altziel = ziel, wert, onschliessen }: { blatt: Bogenblatt; /** Welcher übernommene Wert es ist, wenn es einer ist. */ altziel?: string; /** Worauf ein freier Eintrag wirkt, leer: hier geht keiner. */ ziel: string; wert: Zahl; onschliessen: () => void } = $props();

  const eigene = $derived((blatt.bogen?.abweichungen ?? []).filter((a) => a.ziel === ziel));
  /** Skills, die hier je Level selbst etwas dazugeben, während noch ein Eintrag von Hand gilt (0.6.19). */
  const doppelt = $derived(eigene.some((a) => a.art === "plus" && !a.ruht && !a.zeitweilig && wertVonBruch(a.wert ?? 0) > 0) ? jeLevelSeitWahl(blatt.bogen, ziel, buch.finde) : []);
  // Ein Wert aus einem alten Bogen gilt, bis jemand ihn ändert oder die App rechnen lässt (0.6.4).
  const alt = $derived((blatt.bogen?.uebernommen ?? []).find((u) => u.ziel === altziel));
  let altzahl = $state("");
  const altgelesen = $derived(liesZahl(altzahl));
  const setzeAlt = (zahl: ReturnType<typeof liesZahl>) =>
    blatt.aendere((b) => ({ ...b, uebernommen: (b.uebernommen ?? []).flatMap((u) => (u.id !== alt?.id ? [u] : zahl === null ? [] : [{ ...u, zahl }])) }), zahl === null ? `„${wert.titel}“ rechnet wieder die App` : `„${wert.titel}“ geändert`).then((ok) => ok && (altzahl = ""));
  let neu = $state(false);
  let art = $state<"plus" | "setzt" | "mal">("plus");
  let zahl = $state("");
  let grund = $state("");
  let zeitweilig = $state(false);
  const gelesen = $derived(liesZahl(zahl));
  const fehlt = $derived(!zahl.trim() || !grund.trim());

  async function traegeEin() {
    if (gelesen === null || !grund.trim()) return;
    const a = { id: neueZeile(), ziel, art, wert: gelesen, grund: grund.trim(), von: "spielleitung", ...(zeitweilig ? { zeitweilig } : {}) };
    if (await blatt.aendere((b) => ({ ...b, abweichungen: [...(b.abweichungen ?? []), a] }), `Freier Eintrag bei „${wert.titel}“`)) [neu, zahl, grund, zeitweilig] = [false, "", "", false];
  }
  const nimm = (id: string) => blatt.aendere((b) => ({ ...b, abweichungen: (b.abweichungen ?? []).filter((a) => a.id !== id) }), `Freier Eintrag bei „${wert.titel}“ entfernt`);
  const ruhe = (id: string, ruht: boolean) => blatt.aendere((b) => ({ ...b, abweichungen: (b.abweichungen ?? []).map((a) => (a.id === id ? { ...a, ruht, genullt: false } : a)) }), `Freier Eintrag bei „${wert.titel}“ ${ruht ? "ausgesetzt" : "wieder aktiv"}`);
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="hintergrund" use:dialogfokus={onschliessen} onclick={(e) => e.target === e.currentTarget && onschliessen()}>
  <div class="fenster" role="dialog" aria-modal="true" aria-labelledby="herkunft-titel">
    <header>
      <h2 id="herkunft-titel">{wert.titel}</h2>
      <strong>{wert.zahl}</strong>
    </header>
    {#if wert.erklaerung}<p>{wert.erklaerung}</p>{/if}
    {#if wert.dazu}<p class="leise">{wert.dazu}</p>{/if}
    <Teiltabelle teile={wert.teile} zahl={wert.zahl} genau={wert.genau} gedeckelt={wert.gedeckelt} />

    {#if alt}
      <h3>Aus dem alten Bogen</h3>
      <p>{alt.quelle ?? "Übernommen"}{alt.text ? `: „${alt.text}“` : ""}. Diese Zahl gilt statt der Rechnung. Bei einem Aufstieg kommt dazu, was er bringt. Eigene Boni und Mali trägst du im Reiter „Besonderheiten“ ein.</p>
      <div class="formular">
        <Textfeld beschriftung="Neue Zahl" bind:wert={altzahl} inputmode="text" />
        <div class="reihe">
          <Knopf disabled={!altzahl.trim() || altgelesen === null} onclick={() => setzeAlt(altgelesen)}>Ändern</Knopf>
          <Knopf art="still" title="Die Zahl aus dem alten Bogen fällt weg" onclick={() => setzeAlt(null)}>Von der App rechnen lassen</Knopf>
        </div>
      </div>
    {:else if ziel}
      <h3>Freie Einträge</h3>
      {#each eigene as a (a.id)}
        <div class="eintrag">
          <span><strong>{abweichungssatz(a)}</strong> {a.grund || "ohne Grund"}{a.ruht ? (a.zeitweilig ? " (ruht gerade)" : " (ausgeschaltet)") : ""}</span>
          {#if a.zeitweilig || a.ruht}<Knopf art="still" onclick={() => ruhe(a.id, !a.ruht)}>{a.ruht ? "Wieder an" : "Aussetzen"}</Knopf>{/if}
          <Knopf art="still" aria-label={`Freien Eintrag „${a.grund}“ zurücknehmen`} onclick={() => nimm(a.id)}>Zurücknehmen</Knopf>
        </div>
      {:else}
        {#if !neu}<p class="leise">Weicht dieser Wert von den Regeln ab, etwa durch ein Geschenk oder einen Fluch, trag es hier mit seinem Grund ein.</p>{/if}
      {/each}
      {#each doppelt as d (d)}<Hinweis art="warnung" ruhig>„{d}“ rechnet die App jetzt selbst. Meint ein freier Eintrag hier dasselbe, zählt es doppelt: Nimm ihn dann zurück.</Hinweis>{/each}
      {#if neu}
        <div class="formular" data-zuerst>
          <Auswahl beschriftung="Was geschieht" bind:wert={art} moeglichkeiten={[{ wert: "plus", anzeige: "dazu oder weg" }, { wert: "setzt", anzeige: "fest auf" }, { wert: "mal", anzeige: "malnehmen mit" }]} />
          <Textfeld beschriftung="Zahl (weg: mit Minus)" bind:wert={zahl} inputmode="text" placeholder="2" />
          <div class="grund"><Textfeld beschriftung="Grund (nötig)" bind:wert={grund} placeholder="Warum weicht es ab?" /></div>
          <Schalter beschriftung="Nur zeitweilig" bind:an={zeitweilig} />
          {#if zahl.trim() && gelesen === null}<Hinweis art="warnung">„{zahl}“ ist keine Zahl.</Hinweis>{/if}
          <div class="reihe">
            <Knopf art="haupt" disabled={fehlt || gelesen === null} onclick={traegeEin}>Eintragen</Knopf>
            <Knopf art="still" onclick={() => (neu = false)}>Abbrechen</Knopf>
          </div>
        </div>
      {/if}
    {/if}
    {#if blatt.fehler}<Hinweis art="fehler">{blatt.fehler}</Hinweis>{/if}
    <div class="reihe">
      {#if ziel && !alt && !neu}<Knopf onclick={() => (neu = true)}>Freien Eintrag hinzufügen</Knopf>{/if}
      <Knopf art="still" onclick={onschliessen}>Schließen</Knopf>
    </div>
  </div>
</div>

<style>
  .hintergrund {
    position: fixed;
    inset: var(--testband) 0 0 0;
    z-index: 60;
    display: grid;
    place-items: center;
    padding: var(--abstand-3);
    background: var(--schleier);
  }
  .fenster {
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    width: min(34rem, 100%);
    max-height: 100%;
    padding: var(--abstand-5);
    overflow: auto;
    border: var(--rahmen) solid var(--bogen-linie, var(--rand));
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  header {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--abstand-3);
  }
  h2,
  h3,
  p {
    margin: 0;
  }
  h2 {
    font-family: var(--bogen-schrift-titel, var(--schrift-titel));
    font-weight: 400;
  }
  h3 {
    margin-top: var(--abstand-2);
    font-size: var(--text-gross);
  }
  header strong {
    font-size: 2rem;
  }
  .eintrag {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1) var(--abstand-2);
  }
  .eintrag > span {
    flex: 1 1 12rem;
  }
  .formular {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(11rem, 1fr));
    gap: var(--abstand-3);
  }
  .grund,
  .formular :global(.hinweis),
  .formular .reihe {
    grid-column: 1 / -1;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
</style>
