<script lang="ts">
  // Nutzungszeit: wie lange die App geöffnet war. Gezählt wird gesamt, je
  // Tag, je Arbeitsbereich und je Sitzung, ohne Abzug von Leerlauf.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { fehlertext, ladeNutzung, type Nutzungsstand } from "../lib/kern";

  let stand = $state<Nutzungsstand | null>(null);
  let fehler = $state<string | null>(null);

  const lade = () =>
    Promise.resolve(ladeNutzung())
      .then((s) => {
        stand = s ?? null;
        fehler = null;
      })
      .catch((e) => (fehler = fehlertext(e)));

  $effect(() => {
    lade();
  });

  /** Aus Sekunden wird „3 Std. 12 Min.“. */
  function dauer(sekunden: number): string {
    const minuten = Math.floor(sekunden / 60);
    if (minuten < 1) return "unter 1 Min.";
    const stunden = Math.floor(minuten / 60);
    return stunden > 0 ? `${stunden} Std. ${minuten % 60} Min.` : `${minuten} Min.`;
  }

  const tagform = new Intl.DateTimeFormat("de-DE", { weekday: "short", day: "2-digit", month: "2-digit", year: "numeric" });
  const zeitform = new Intl.DateTimeFormat("de-DE", { dateStyle: "medium", timeStyle: "short" });
  /** Der Tag steht als JJJJ-MM-TT da und meint die Uhr dieses Geräts. */
  function tag(text: string): string {
    const [jahr, monat, t] = text.split("-").map(Number);
    const datum = new Date(jahr, (monat ?? 1) - 1, t ?? 1);
    return Number.isNaN(datum.getTime()) ? text : tagform.format(datum);
  }
  const wann = (text: string) => {
    const datum = new Date(text);
    return Number.isNaN(datum.getTime()) ? text : zeitform.format(datum);
  };
  const laengster = $derived(Math.max(1, ...(stand?.tage ?? []).map((t) => t.sekunden)));
</script>

<Karte titel="Nutzungszeit">
  <p class="leise">
    Die App zählt, wie lange sie geöffnet ist. Leerlauf wird nicht abgezogen. Die Zahlen bleiben auf diesem Gerät im Datenordner.
  </p>
  {#if stand}
    <dl class="zahlen">
      <div><dt>Insgesamt</dt><dd data-testid="nutzung-gesamt">{dauer(stand.gesamt)}</dd></div>
      <div><dt>Heute</dt><dd data-testid="nutzung-heute">{dauer(stand.heute)}</dd></div>
      <div><dt>Seit dem Start</dt><dd data-testid="nutzung-sitzung">{dauer(stand.sitzung)}</dd></div>
    </dl>
    {#if stand.seit}
      <p class="leise klein">Gezählt wird seit {tag(stand.seit)}.</p>
    {/if}

    <h3>Je Arbeitsbereich</h3>
    {#if stand.bereiche.length === 0}
      <p class="leise klein">Noch nichts gezählt. Die Zeit läuft, solange ein Arbeitsbereich im Tab vorn ist.</p>
    {:else}
      <table data-testid="nutzung-bereiche">
        <tbody>
          {#each stand.bereiche as bereich (bereich.id)}
            <tr>
              <th scope="row">{bereich.name ?? "Gelöschter Arbeitsbereich"}</th>
              <td>{dauer(bereich.sekunden)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}

    <h3>Die letzten Tage</h3>
    {#if stand.tage.length === 0}
      <p class="leise klein">Noch nichts gezählt.</p>
    {:else}
      <table data-testid="nutzung-tage">
        <tbody>
          {#each stand.tage as t (t.tag)}
            <tr>
              <th scope="row">{tag(t.tag)}</th>
              <td>{dauer(t.sekunden)}</td>
              <td class="balken" aria-hidden="true"><span style:width={`${Math.max(2, Math.round((t.sekunden / laengster) * 100))}%`}></span></td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}

    <h3>Die letzten Sitzungen</h3>
    {#if stand.sitzungen.length === 0}
      <p class="leise klein">Noch nichts gezählt.</p>
    {:else}
      <table data-testid="nutzung-sitzungen">
        <tbody>
          {#each stand.sitzungen as s (s.beginn)}
            <tr>
              <th scope="row">{wann(s.beginn)}</th>
              <td>{dauer(s.sekunden)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
    <div><Knopf art="still" onclick={lade}>Aktualisieren</Knopf></div>
  {/if}
  {#if fehler}
    <Hinweis art="fehler">{fehler}</Hinweis>
  {/if}
</Karte>

<style>
  .zahlen {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
    margin: 0;
  }
  .zahlen div {
    flex: 1 1 10rem;
    padding: var(--abstand-3) var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
  }
  dt {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  dd {
    margin: 0;
    font-size: var(--text-titel);
    font-weight: 600;
  }
  h3 {
    margin-top: var(--abstand-2);
    font-size: 1rem;
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th,
  td {
    padding: var(--abstand-1) var(--abstand-3) var(--abstand-1) 0;
    border-bottom: var(--rahmen) solid var(--rand);
    text-align: left;
    font-weight: normal;
    white-space: nowrap;
  }
  .balken {
    width: 50%;
    padding-right: 0;
  }
  .balken span {
    display: block;
    height: 0.6rem;
    border-radius: var(--ecke-rund);
    background: var(--akzent);
  }
</style>
