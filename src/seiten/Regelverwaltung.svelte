<script lang="ts">
  // „Regeln ändern“ (0.6.1): der Entwurf, die Prüfung und das Übernehmen.
  // Nichts gilt, bevor man gesehen hat, bei wem sich was ändert.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Regeleintrag from "../ansichten/regeln/Regeleintrag.svelte";
  import { fehlertext, pruefeRegeln, sichereRegeldatei, type Regelfassung, type Regelpruefung } from "../lib/kern";
  import { regelbuch as buch } from "../lib/regelbuch.svelte";
  import { REGELWERK } from "../lib/seiten";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  $effect(() => buch.oeffne());

  let pruefung = $state.raw<Regelpruefung | null>(null);
  let arbeitet = $state(false);
  let fehler = $state<string | null>(null);
  let erfolg = $state<string | null>(null);
  let frage = $state<{ text: string; ja: string; tu: () => Promise<unknown> } | null>(null);
  /** Lange Listen zeigen erst nur den Anfang. */
  let alles = $state(false);
  const KURZ = 40;

  // Die Prüfung gehört zu genau diesem Entwurf. Ändert er sich, gilt sie nicht mehr.
  $effect(() => {
    void buch.entwurf;
    pruefung = null;
  });

  const aenderungen = $derived([
    ...buch.entwurf.eintraege.map((e) => ({ id: e.id, name: e.name, liste: e.liste, was: buch.geltend(e.id) ? "geändert" : "neu" })),
    ...buch.entwurf.entfernt.map((id) => ({ id, name: buch.finde(id)?.name ?? id, liste: buch.finde(id)?.liste ?? "", was: "gelöscht" })),
  ]);
  const blockiert = $derived(pruefung?.befunde.some((b) => b.fehler) ?? false);
  const charaktere = $derived(pruefung?.betroffen.filter((b) => !b.probefigur) ?? []);
  /** Je Kampagne eine Gruppe, wer in keiner ist am Ende, ganz zuletzt der Ruhestand (0.6.16). */
  const gruppen = $derived.by(() => {
    const aus = new Map<string, typeof charaktere>();
    for (const b of charaktere.filter((b) => !b.ruhestand)) aus.set(b.kampagne, [...(aus.get(b.kampagne) ?? []), b]);
    return [...aus].sort(([a], [b]) => Number(!a) - Number(!b) || a.localeCompare(b, "de"));
  });
  const ruhestand = $derived(charaktere.filter((b) => b.ruhestand));
  const figuren = $derived(pruefung?.betroffen.filter((b) => b.probefigur) ?? []);

  const zeit = new Intl.DateTimeFormat("de-DE", { dateStyle: "medium", timeStyle: "short" });
  const fassungstext = (f: Regelfassung) => `${zeit.format(new Date(f.am))}: ${f.geaendert === 1 ? "1 Änderung" : `${f.geaendert ?? 0} Änderungen`}${f.notiz ? `, ${f.notiz}` : ""}`;

  async function tu(was: () => Promise<unknown>, gut?: string) {
    fehler = erfolg = null;
    arbeitet = true;
    try {
      if ((await was()) !== false && gut) erfolg = gut;
    } catch (e) {
      fehler = fehlertext(e);
    } finally {
      arbeitet = false;
    }
  }
  const alsDatei = () => {
    // Beim Einlesen bleiben die Zauber einer Welt immer erhalten (0.6.5).
    const zauber = buch.entwurf.entfernt.some((id) => buch.geltend(id)?.liste === "zauber");
    return tu(async () => !!(await sichereRegeldatei(buch.entwurf)), `Die Regeldatei ist gespeichert. In einer anderen Welt liest du sie auf dieser Seite ein.${zauber ? " Gelöschte Zauber musst du dort noch einmal löschen." : ""}`);
  };
  const pruefe = () => tu(async () => void (pruefung = await pruefeRegeln(buch.entwurf)));
  const uebernimm = () => tu(() => buch.uebernimm(pruefung!.stand), "Die Regeln gelten jetzt. Die vorige Fassung kannst du unten zurückholen.");
  /** Was einen vorhandenen Entwurf ersetzt, fragt vorher. */
  function ersetze(ja: string, was: () => Promise<unknown>, gut: string) {
    const los = () => tu(was, gut);
    if (!buch.offen) return void los();
    frage = { text: `Dein Entwurf mit ${buch.offen === 1 ? "einer Änderung" : `${buch.offen} Änderungen`} geht dabei verloren.`, ja, tu: los };
  }
  function oeffne(id: string) {
    const e = buch.finde(id);
    if (!e) return;
    buch.suche = "";
    buch.liste = e.liste;
    buch.gewaehlt = id;
    z.flaeche.zeige(REGELWERK);
  }
</script>

{#snippet wechsel(b: Regelpruefung["betroffen"][number], offen: boolean)}
  <details open={offen}>
    <summary>{b.name || "Ohne Namen"} <span class="leise">({b.werte.length})</span></summary>
    {#each b.hinweise as h (h)}<Hinweis art="warnung" ruhig>Neu nach der Änderung: {h}</Hinweis>{/each}
    {#if b.werte.length}
      <table>
        <thead><tr><th scope="col">Wert</th><th scope="col">bisher</th><th scope="col">neu</th></tr></thead>
        <tbody>{#each b.werte as w (w.id)}<tr><td>{w.name}</td><td>{w.alt}</td><td>{w.neu}</td></tr>{/each}</tbody>
      </table>
    {/if}
  </details>
{/snippet}

<h2>Regeln ändern</h2>
{#if buch.fehler || fehler}<Hinweis art="fehler">{buch.fehler ?? fehler}</Hinweis>{/if}
{#if erfolg}<Hinweis art="erfolg">{erfolg}</Hinweis>{/if}
{#if frage}
  <Hinweis art="warnung">{frage.text}</Hinweis>
  <div class="reihe">
    <Knopf
      art="gefahr"
      onclick={() => {
        const f = frage!;
        frage = null;
        void f.tu();
      }}>{frage.ja}</Knopf
    >
    <Knopf onclick={() => (frage = null)}>Abbrechen</Knopf>
  </div>
{/if}

{#if buch.stand}
  <Karte titel="Entwurf">
    {#if !aenderungen.length}
      <p class="leise">Der Entwurf ist leer. Ändere Einträge im Regelwerk oder lies eine Regeldatei ein. Bis zum Übernehmen gelten die bisherigen Regeln.</p>
      <div class="reihe"><Knopf onclick={() => z.flaeche.zeige(REGELWERK)}>Zum Regelwerk</Knopf></div>
    {:else}
      <ul>
        {#each alles ? aenderungen : aenderungen.slice(0, KURZ) as a (a.id)}
          <li>
            <span class="marke">{a.was}</span>
            <button type="button" class="verweis" onclick={() => oeffne(a.id)}>{a.name}</button>
            <span class="leise">{buch.listentitel(a.liste)}</span>
            <span class="rechts"><Knopf art="still" aria-label={`Änderung an ${a.name} verwerfen`} disabled={arbeitet} onclick={() => tu(() => buch.verwirf(a.id))}>Verwerfen</Knopf></span>
          </li>
        {/each}
      </ul>
      {#if aenderungen.length > KURZ}<Knopf art="still" onclick={() => (alles = !alles)}>{alles ? "Weniger zeigen" : `Alle ${aenderungen.length} zeigen`}</Knopf>{/if}
      <label>Notiz zu dieser Fassung <input type="text" maxlength="200" value={buch.entwurf.notiz} onchange={(e) => tu(() => buch.setzeNotiz(e.currentTarget.value))} /></label>
      <div class="reihe">
        <Knopf art="haupt" disabled={arbeitet} onclick={pruefe}>Prüfen</Knopf>
        <Knopf disabled={arbeitet} onclick={alsDatei}>Als Regeldatei speichern …</Knopf>
        <Knopf art="still" disabled={arbeitet} onclick={() => (frage = { text: "Alle Änderungen im Entwurf werden verworfen. Die geltenden Regeln bleiben, wie sie sind.", ja: "Entwurf verwerfen", tu: () => tu(() => buch.leere()) })}>Ganzen Entwurf verwerfen</Knopf>
      </div>
    {/if}
  </Karte>

  {#if pruefung}
    <Karte titel="Das ändert sich">
      {#each pruefung.befunde as b, i (i)}
        <Hinweis art={b.fehler ? "fehler" : "warnung"} ruhig><button type="button" class="verweis" onclick={() => oeffne(b.eintrag)}>{b.name}</button>: {b.text}</Hinweis>
      {/each}
      {#if pruefung.unlesbar}<Hinweis art="warnung" ruhig>{pruefung.unlesbar === 1 ? "Ein Charakter ließ" : `${pruefung.unlesbar} Charaktere ließen`} sich nicht lesen und fehlt in diesem Vergleich.</Hinweis>{/if}
      <h3>Charaktere</h3>
      <p class="leise">Jeder rechnet nach den Regeln seiner Kampagne. Gefallene sind nicht dabei.</p>
      {#if !pruefung.charaktere}
        <p class="leise">Es gibt noch keine Charakterbögen in der App.</p>
      {:else if !charaktere.length}
        <p>{pruefung.charaktere === 1 ? "Beim einzigen Charakter" : `Bei keinem der ${pruefung.charaktere} Charaktere`} ändert sich {pruefung.charaktere === 1 ? "keine" : "eine"} Zahl.</p>
      {:else}
        <p>Bei {charaktere.length} von {pruefung.charaktere} ändert sich etwas:</p>
      {/if}
      {#each gruppen as [kampagne, wer] (kampagne)}
        <h4>{kampagne ? `Kampagne ${kampagne}` : "Ohne Kampagne"}</h4>
        {#each wer as b (b.bogen)}{@render wechsel(b, true)}{/each}
      {/each}
      {#if ruhestand.length}
        <details>
          <summary>Im Ruhestand <span class="leise">({ruhestand.length})</span></summary>
          {#each ruhestand as b (b.bogen)}{@render wechsel(b, false)}{/each}
        </details>
      {/if}
      {#if figuren.length}
        <h3>Erfundene Beispiele</h3>
        <p class="leise">Sie rechnen nach den Grundregeln.</p>
        {#each figuren as b, i (i)}{@render wechsel(b, false)}{/each}
      {/if}
      <div class="reihe">
        <Knopf art="haupt" disabled={arbeitet || blockiert} onclick={uebernimm}>Übernehmen</Knopf>
        <span class="leise">{blockiert ? "Erst müssen die Fehler oben weg." : "Übernommene Werte und eigene Zauber in den Bögen bleiben unverändert."}</span>
      </div>
    </Karte>
  {/if}

  {#if buch.stand.verdraengt.length}
    <Karte titel="Von einem anderen PC überschrieben">
      <p class="leise">Diese Einträge wurden auf zwei PCs zugleich geändert. Es gilt die neuere Änderung, die ältere steht hier.</p>
      {#each buch.stand.verdraengt as v (v.id)}
        <details>
          <summary>{v.eintrag?.name ?? "Ein Eintrag"} <span class="leise">vom {zeit.format(new Date(v.am))}</span></summary>
          {#if v.eintrag}<div class="stapel"><Regeleintrag eintrag={v.eintrag} /></div>{/if}
          <div class="reihe">
            {#if v.eintrag}<Knopf disabled={arbeitet} onclick={() => tu(async () => { await buch.aendere(v.eintrag!); await buch.erledige(v.id); }, "Die ältere Änderung steht jetzt im Entwurf.")}>In den Entwurf</Knopf>{/if}
            <Knopf art="still" disabled={arbeitet} onclick={() => tu(() => buch.erledige(v.id))}>Erledigt</Knopf>
          </div>
        </details>
      {/each}
    </Karte>
  {/if}

  <Karte titel="Regeldatei einlesen">
    <p class="leise">Vergleicht eine Regeldatei mit den geltenden Regeln und legt die Unterschiede in den Entwurf. Übernommen wird dabei nichts.</p>
    <div class="reihe"><Knopf disabled={arbeitet} onclick={() => ersetze("Trotzdem einlesen", () => buch.ausDatei(), "Die Datei steht im Entwurf. Prüfe ihn als Nächstes.")}>Datei auswählen …</Knopf></div>
  </Karte>

  <Karte titel="Frühere Fassungen">
    {#if !buch.stand.verlauf.length}
      <p class="leise">Noch keine.</p>
    {:else}
      <ul>
        {#each buch.stand.verlauf as f, i (f.id)}
          <li>
            <span>{fassungstext(f)}</span>
            <span class="rechts">
              {#if i === 0}<span class="leise">gilt gerade</span>
              {:else if buch.stand.vorhanden.includes(f.id)}<Knopf art="still" disabled={arbeitet} onclick={() => ersetze("Trotzdem zurückholen", () => buch.ausFassung(f.id), "Die frühere Fassung steht im Entwurf. Prüfe ihn als Nächstes.")}>Zurückholen</Knopf>
              {:else}<span class="leise">nicht mehr da</span>{/if}
            </span>
          </li>
        {/each}
      </ul>
    {/if}
  </Karte>
{:else if !buch.fehler}
  <p class="leise">Lädt …</p>
{/if}

<style>
  h2 {
    margin: 0;
    font-family: var(--schrift-titel);
    font-size: var(--text-haupttitel);
  }
  h3,
  h4,
  p {
    margin: 0;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li,
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  li {
    border-bottom: var(--rahmen) solid var(--rand);
    min-height: var(--ziel);
  }
  .rechts {
    margin-left: auto;
  }
  .stapel {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3) 0;
  }
  .marke {
    min-width: 4.5rem;
    font-size: var(--text-klein);
    color: var(--akzent-text);
  }
  .verweis {
    padding: 0;
    border: 0;
    background: none;
    color: var(--akzent-text);
    font: inherit;
    text-align: left;
    text-decoration: underline;
    cursor: pointer;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  input {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
  }
  summary {
    min-height: 2.25rem;
    cursor: pointer;
  }
  table {
    border-collapse: collapse;
    font-variant-numeric: tabular-nums;
  }
  th,
  td {
    padding: var(--abstand-1) var(--abstand-5) var(--abstand-1) 0;
    text-align: left;
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
