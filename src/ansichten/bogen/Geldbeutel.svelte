<script lang="ts">
  // Der Geldbeutel (0.6.3): einnehmen, ausgeben, umtauschen. Welche Münzen es
  // gibt, steht in den Regeln, gerechnet wird in `geld.ts`.
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { neueZeile } from "../../lib/bogen";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { beutelVon, dazu, freiesGeld, geldsatz, gibAus, muenzenAus, nurVon, setzeBeutel, setzeFreiesGeld, summe, tauscheUm, waehrungen, type Beutel } from "../../lib/geld";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import Fenster from "./Fenster.svelte";

  let { blatt }: { blatt: Bogenblatt } = $props();
  const muenzen = $derived(muenzenAus(buch.eintraege));
  const arten = $derived(waehrungen(muenzen));
  const beutel = $derived(blatt.bogen ? beutelVon(blatt.bogen) : {});
  const frei = $derived(blatt.bogen ? freiesGeld(blatt.bogen) : []);
  const gesamt = $derived(summe(beutel, muenzen));

  let was = $state<"ein" | "aus" | "tausch" | "frei" | null>(null);
  let waehrung = $state("");
  let stueck = $state<Record<string, string>>({});
  let gebuehr = $state("0");
  let freiname = $state("");
  let freizahl = $state("");
  let freiId = $state("");
  const hier = $derived(nurVon(muenzen, waehrung));
  const zahl = (t: string | number | undefined) => Math.max(0, Math.trunc(Number(t ?? 0)) || 0);
  const betrag = $derived<Beutel>(Object.fromEntries(hier.map((m) => [m.id, zahl(stueck[m.id])])));
  const wert = $derived(summe(betrag, hier));
  const nach = $derived(arten.find((a) => a !== waehrung) ?? "");
  const nachher = $derived(was === "aus" ? gibAus(beutel, wert, hier) : was === "ein" ? dazu(beutel, betrag) : null);
  const prozentsatz = $derived(Number(String(gebuehr).trim().replace(",", ".") || "0"));
  const tausch = $derived(was === "tausch" && prozentsatz >= 0 && prozentsatz < 100 ? tauscheUm(beutel, wert, hier, nurVon(muenzen, nach), prozentsatz) : null);

  function oeffne(w: NonNullable<typeof was>) {
    [was, stueck, waehrung] = [w, {}, arten.includes(waehrung) ? waehrung : (arten[0] ?? "")];
  }
  function oeffneFrei(f?: (typeof frei)[number]) {
    [was, freiId, freiname, freizahl] = ["frei", f?.id ?? neueZeile(), f?.name ?? "", f ? String(f.zahl) : ""];
  }
  async function buche() {
    const neu = was === "tausch" ? tausch?.beutel : nachher;
    const name = { ein: "Geld eingenommen", aus: "Geld ausgegeben", tausch: "Geld umgetauscht", frei: "" }[was!];
    if (neu && wert && (await blatt.aendere((b) => setzeBeutel(b, neu), name))) was = null;
  }
  const bucheFrei = async (z: number | null) => (await blatt.aendere((b) => setzeFreiesGeld(b, freiId, freiname.trim(), z), z === null ? `„${freiname}“ weggenommen` : `„${freiname}“ geändert`)) && (was = null);
</script>

<section aria-label="Geldbeutel">
  {#if muenzen.length}
    {#each arten as a (a)}
      <p class="reihe"><span class="leise">{a}</span>
        {#each nurVon(muenzen, a).filter((m) => beutel[m.id]).reverse() as m (m.id)}<span class="muenze"><strong>{beutel[m.id].toLocaleString("de-DE")}</strong> {m.name}</span>{:else}<span class="leise">nichts</span>{/each}
      </p>
    {/each}
    <p class="leise klein">Zusammen wert: {arten.map((a) => `${gesamt % (nurVon(muenzen, a)[0]?.wert ?? 1) ? "gut " : ""}${geldsatz(gesamt, nurVon(muenzen, a))} (${a})`).join(" oder ")}</p>
  {:else}
    <p class="leise">In den Regeln stehen noch keine Münzen. Lies die neue Regeldatei unter „Regeln ändern“ ein.</p>
  {/if}
  {#each frei as f (f.id)}<p class="reihe"><button type="button" class="muenze" onclick={() => oeffneFrei(f)}><strong>{f.zahl.toLocaleString("de-DE")}</strong> {f.name || "ohne Namen"}</button></p>{/each}
  <div class="knoepfe">
    {#if muenzen.length}
      <Knopf onclick={() => oeffne("ein")}>Einnehmen</Knopf>
      <Knopf disabled={!gesamt} onclick={() => oeffne("aus")}>Ausgeben</Knopf>
      {#if arten.length > 1}<Knopf disabled={!gesamt} onclick={() => oeffne("tausch")}>Umtauschen</Knopf>{/if}
    {/if}
    <Knopf art="still" onclick={() => oeffneFrei()}>Anderes Geld</Knopf>
  </div>
</section>

{#if was === "frei"}
  <Fenster titel="Anderes Geld" onschliessen={() => (was = null)}>
    <p class="leise">Für alles, was die Regeln nicht kennen. Es wird nicht umgerechnet.</p>
    <div class="felder" data-zuerst>
      <Textfeld beschriftung="Name" bind:wert={freiname} maxlength={60} />
      <Textfeld beschriftung="Anzahl" bind:wert={freizahl} inputmode="numeric" />
    </div>
    {#snippet fuss()}
      <Knopf art="haupt" disabled={!freiname.trim()} onclick={() => bucheFrei(zahl(freizahl))}>Eintragen</Knopf>
      <Knopf art="still" onclick={() => (was = null)}>Abbrechen</Knopf>
      {#if frei.some((f) => f.id === freiId)}<Knopf art="still" onclick={() => bucheFrei(null)}>Wegnehmen</Knopf>{/if}
    {/snippet}
  </Fenster>
{:else if was}
  <Fenster titel={{ ein: "Geld einnehmen", aus: "Geld ausgeben", tausch: "Geld umtauschen" }[was]} onschliessen={() => (was = null)}>
    <Auswahl nebenbei beschriftung={was === "tausch" ? "Von" : "Währung"} bind:wert={() => waehrung, (w) => ([waehrung, stueck] = [w, {}])} moeglichkeiten={arten.map((a) => ({ wert: a, anzeige: a }))} />
    <div class="felder" data-zuerst>
      {#each [...hier].reverse() as m (m.id)}<Textfeld beschriftung={`${m.name} (du hast ${beutel[m.id] ?? 0})`} type="number" min="0" bind:wert={() => stueck[m.id] ?? "", (w) => (stueck = { ...stueck, [m.id]: String(w ?? "") })} />{/each}
    </div>
    {#if was === "tausch"}
      <Textfeld beschriftung="Gebühr in Prozent" bind:wert={gebuehr} inputmode="decimal" />
      {#if tausch}
        <p>Du gibst <strong>{geldsatz(tausch.kostet, hier)}</strong> und bekommst <strong>{geldsatz(tausch.wert, nurVon(muenzen, nach))}</strong> ({nach}).{tausch.gebuehr ? ` Davon sind ${geldsatz(tausch.gebuehr, nurVon(muenzen, muenzen[0].waehrung))} Gebühr.` : ""}</p>
        {#if tausch.kostet < wert}<p class="leise">{geldsatz(wert - tausch.kostet, hier)} geht nicht auf und bleibt bei dir.</p>{/if}
      {:else if wert}<Hinweis art="warnung">{summe(beutel, hier) < wert ? `Das hast du nicht: Es fehlen ${geldsatz(wert - summe(beutel, hier), hier)}.` : "Dafür gibt es drüben noch keine einzige Münze."}</Hinweis>{/if}
    {:else if was === "aus" && wert}
      {#if nachher}<p class="leise">Danach hast du noch {geldsatz(summe(nachher, hier), hier)}. Gewechselt wird nur, wenn es nicht passend geht.</p>
      {:else}<Hinweis art="warnung">Das reicht nicht: Es fehlen {geldsatz(wert - summe(beutel, hier), hier)}.</Hinweis>{/if}
    {/if}
    {#if blatt.fehler}<Hinweis art="fehler">{blatt.fehler}</Hinweis>{/if}
    {#snippet fuss()}
      <Knopf art="haupt" disabled={!wert || (was === "tausch" ? !tausch : !nachher)} onclick={buche}>{{ ein: "Einnehmen", aus: "Ausgeben", tausch: "Umtauschen", frei: "" }[was!]}</Knopf>
      <Knopf art="still" onclick={() => (was = null)}>Abbrechen</Knopf>
    {/snippet}
  </Fenster>
{/if}

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  p {
    margin: 0;
  }
  .reihe,
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--abstand-1) var(--abstand-2);
  }
  .muenze {
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--bogen-linie);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-1);
    color: inherit;
    font: inherit;
    font-variant-numeric: tabular-nums;
  }
  button.muenze {
    min-height: var(--ziel);
    cursor: pointer;
  }
  .felder {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 9rem), 1fr));
    gap: var(--abstand-3);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
