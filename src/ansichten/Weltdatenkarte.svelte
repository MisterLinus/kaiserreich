<script lang="ts">
  // Weltdaten einlesen: eine Markdown-Übersicht (etwa von ChatGPT), die jedem
  // Kanka-Artikel einen Stand zuordnet. Erst kommt die Vorschau, dann
  // übernimmt ein Klick Stände und das Schlagwort „abgeschlossen“. Was
  // „Prüfen“ trägt, landet im Lese-Ecke-Ordner „Weltdaten prüfen“.
  // Strg+Z nimmt alles zurück.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { fehlertext, pruefeWeltdaten, uebernimmWeltdaten, type LeseEcke, type Weltdatenplan } from "../lib/kern";
  import { aendereLeseecke } from "../lib/leseecke.svelte";
  import { ladeUebersicht } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();

  /** Der Lese-Ecke-Ordner für unsichere Zuordnungen. */
  const PRUEFORDNER = "Weltdaten prüfen";

  let plan = $state<Weltdatenplan | null>(null);
  let liest = $state(false);
  let laeuft = $state(false);
  let fehler = $state<string | null>(null);
  let filter = $state<"alle" | "anders" | "pruefen" | "abgeschlossen" | "name">("anders");

  const zahl = (n: number) => n.toLocaleString("de-DE");
  const u = $derived(plan?.uebernahmen ?? []);
  const anders = $derived(u.filter((x) => x.alt_stand !== x.stand));
  const pruefen = $derived(u.filter((x) => x.pruefen));
  const abgeschlossen = $derived(u.filter((x) => x.abgeschlossen));
  const abweichend = $derived(u.filter((x) => !x.name_passt));
  const gezeigt = $derived(
    (filter === "anders" ? anders : filter === "pruefen" ? pruefen : filter === "abgeschlossen" ? abgeschlossen : filter === "name" ? abweichend : u).slice(0, 300),
  );
  const proStand = $derived.by(() => {
    const m = new Map<string, number>();
    for (const x of u) m.set(x.stand, (m.get(x.stand) ?? 0) + 1);
    return [...m.entries()];
  });

  async function waehle() {
    liest = true;
    fehler = null;
    try {
      const neu = await pruefeWeltdaten(bereich);
      if (neu) {
        plan = neu;
        filter = "anders";
      }
    } catch (f) {
      fehler = fehlertext(f);
    } finally {
      liest = false;
    }
  }

  /** Die Prüf-Artikel kommen in den Lese-Ecke-Ordner, ohne Doppelte. */
  function mitPruefordner(e: LeseEcke, kennungen: string[]): LeseEcke {
    const ordner = [...(e.ordner ?? [])];
    const i = ordner.findIndex((o) => o.name === PRUEFORDNER);
    const alt = i >= 0 ? ordner[i].artikel : [];
    const neu = { name: PRUEFORDNER, artikel: [...alt, ...kennungen.filter((k) => !alt.includes(k))] };
    if (i >= 0) ordner[i] = { ...ordner[i], ...neu };
    else ordner.push(neu);
    return { ...e, ordner };
  }

  /** Nimmt Artikel wieder aus dem Prüfordner; ein leerer Ordner verschwindet. */
  function ohneAusPruefordner(e: LeseEcke, kennungen: string[]): LeseEcke {
    const ordner = (e.ordner ?? [])
      .map((o) => (o.name === PRUEFORDNER ? { ...o, artikel: o.artikel.filter((k) => !kennungen.includes(k)) } : o))
      .filter((o) => o.name !== PRUEFORDNER || o.artikel.length > 0);
    return { ...e, ordner };
  }

  async function uebernimm() {
    if (!plan || laeuft) return;
    const liste = plan.uebernahmen;
    const staende = plan.neue_staende;
    const zuPruefen = liste.filter((x) => x.pruefen).map((x) => x.kennung);
    laeuft = true;
    fehler = null;
    try {
      const n = await uebernimmWeltdaten(bereich, liste, staende, false);
      // Nur was wirklich neu in den Prüfordner kam, nimmt Rückgängig wieder heraus.
      let neuImOrdner: string[] = [];
      if (zuPruefen.length) {
        const vorher = await aendereLeseecke(bereich, (e) => mitPruefordner(e, zuPruefen));
        const schon = vorher.ordner?.find((o) => o.name === PRUEFORDNER)?.artikel ?? [];
        neuImOrdner = zuPruefen.filter((k) => !schon.includes(k));
      }
      z.verlauf.merke({
        name: `Weltdaten für ${zahl(n)} Artikel eingelesen`,
        zurueck: async () => {
          await uebernimmWeltdaten(bereich, liste, [], true);
          if (neuImOrdner.length) await aendereLeseecke(bereich, (e) => ohneAusPruefordner(e, neuImOrdner));
          await ladeUebersicht(bereich);
        },
        wieder: async () => {
          await uebernimmWeltdaten(bereich, liste, staende, false);
          if (zuPruefen.length) await aendereLeseecke(bereich, (e) => mitPruefordner(e, zuPruefen));
          await ladeUebersicht(bereich);
        },
      });
      await ladeUebersicht(bereich).catch(() => {});
      z.melde(
        `Weltdaten eingelesen: ${zahl(n)} Artikel geändert${zuPruefen.length ? `, ${zahl(zuPruefen.length)} liegen in der Lese-Ecke unter „${PRUEFORDNER}“` : ""}. Strg+Z nimmt das zurück.`,
      );
      plan = null;
    } catch (f) {
      fehler = fehlertext(f);
    } finally {
      laeuft = false;
    }
  }
</script>

<Karte titel="Weltdaten einlesen">
  <p class="leise">
    Liest eine Übersicht der Weltdaten (Markdown, etwa von ChatGPT) mit den Spalten Artikel, Kanka-ID, Weltdatum, Grundlage und Begründung. Zugeordnet
    wird über die Kanka-Nummer. Jeder Artikel bekommt das Weltdatum als Stand, abgeschlossene das Schlagwort „abgeschlossen“, und was geprüft werden
    soll, kommt in die Lese-Ecke unter „{PRUEFORDNER}“. Vorher siehst du alles; der Änderungszeitpunkt der Artikel bleibt.
  </p>
  <div><Knopf art="neben" disabled={liest || laeuft} onclick={waehle}>{liest ? "Liest …" : "Weltdaten-Datei wählen …"}</Knopf></div>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#if plan}
    <div class="plan" role="region" aria-label="Vorschau der Weltdaten">
      <p>
        <strong>{zahl(u.length)} Artikel</strong> gefunden, bei {zahl(anders.length)} ändert sich der Stand. {zahl(abgeschlossen.length)} bekommen das
        Schlagwort „abgeschlossen“, {zahl(pruefen.length)} kommen in den Ordner „{PRUEFORDNER}“.
      </p>
      <p class="klein">Stände: {proStand.map(([s, n]) => `${s} ${zahl(n)}`).join(" · ")}</p>
      {#if plan.neue_staende.length}
        <p class="klein">Diese Stände gibt es noch nicht, sie kommen in die Liste der Stände: {plan.neue_staende.join(", ")}</p>
      {/if}
      {#if plan.ohne_artikel.length}
        <p class="klein">
          Ohne passenden Artikel ({zahl(plan.ohne_artikel.length)}): {plan.ohne_artikel
            .slice(0, 20)
            .map(([n, name]) => `${name || "ohne Namen"} (${n})`)
            .join(", ")}{plan.ohne_artikel.length > 20 ? " …" : ""}
        </p>
      {/if}
      {#if plan.doppelt.length}<p class="klein">Mehrfach in der Datei, es gilt die letzte Zeile: {plan.doppelt.join(", ")}</p>{/if}
      <div class="filter" role="radiogroup" aria-label="Welche Artikel zeigen">
        {#each [["anders", `Stand ändert sich (${zahl(anders.length)})`], ["pruefen", `Prüfen (${zahl(pruefen.length)})`], ["abgeschlossen", `Abgeschlossen (${zahl(abgeschlossen.length)})`], ["name", `Name weicht ab (${zahl(abweichend.length)})`], ["alle", `Alle (${zahl(u.length)})`]] as [wert, text] (wert)}
          <label class="haken klein"><input type="radio" name="weltfilter-{bereich}" value={wert} bind:group={filter} /> {text}</label>
        {/each}
      </div>
      <div class="planliste">
        <table>
          <thead><tr><th>Artikel</th><th>Stand</th><th>Bisher</th><th>Begründung</th></tr></thead>
          <tbody>
            {#each gezeigt as x (x.kennung)}
              <tr>
                <td>
                  {x.titel}{#if !x.name_passt}<span class="abweichung"> · in der Datei „{x.name}“</span>{/if}
                  {#if x.pruefen}<span class="marke">Prüfen</span>{/if}
                  {#if x.abgeschlossen}<span class="marke">abgeschlossen</span>{/if}
                </td>
                <td>{x.stand}</td>
                <td class="leise">{x.alt_stand ?? "keiner"}</td>
                <td class="leise klein">{x.grundlage} · {x.begruendung}</td>
              </tr>
            {:else}
              <tr><td colspan="4" class="leise">Keine.</td></tr>
            {/each}
          </tbody>
        </table>
        {#if gezeigt.length === 300}<p class="leise klein">Gezeigt werden die ersten 300.</p>{/if}
      </div>
      <div class="reihe">
        <Knopf art="haupt" disabled={laeuft || u.length === 0} onclick={uebernimm}>{laeuft ? "Läuft …" : `Für ${zahl(u.length)} Artikel übernehmen`}</Knopf>
        <Knopf art="still" disabled={laeuft} onclick={() => (plan = null)}>Verwerfen</Knopf>
      </div>
    </div>
  {/if}
</Karte>

<style>
  .plan {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-2);
  }
  p {
    margin: 0;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
  .filter,
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-4);
    align-items: center;
  }
  .haken {
    display: inline-flex;
    gap: var(--abstand-1);
    align-items: center;
  }
  .planliste {
    max-height: 22rem;
    overflow: auto;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-klein);
  }
  th,
  td {
    padding: var(--abstand-1) var(--abstand-2);
    border-bottom: var(--rahmen) solid var(--rand);
    text-align: left;
    vertical-align: top;
  }
  .abweichung {
    color: var(--warnung);
  }
  .marke {
    margin-left: var(--abstand-1);
    padding: 0 var(--abstand-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    font-size: 0.75rem;
    color: var(--akzent-text);
  }
</style>
