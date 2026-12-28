<script lang="ts">
  // „Werte bei Level“ (0.6.4): dieselben Werte auf einem späteren Level, so wie
  // der Charakter jetzt gebaut ist. Nur zum Ansehen, der Bogen bleibt, wie er ist.
  // Was man bis dahin noch aussucht, wird genannt und nicht geraten.
  import Auswahl from "../../design/Auswahl.svelte";
  import { hoechstesLevel, kurzwerte, wahltitel } from "../../lib/bogen";
  import { fehlertext, rechneBeiLevel, type Bogen, type Rechnung } from "../../lib/kern";
  import { blick } from "../../lib/wertblick.svelte";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { regelnFuer } from "../../lib/kampagne";
  import { kampagnen } from "../../lib/kampagnen.svelte";

  let { bogen, rechnung }: { bogen: Bogen; rechnung: Rechnung } = $props();
  let level = $state("");
  let wohin = $state("");
  let schau = $state.raw<Awaited<ReturnType<typeof rechneBeiLevel>> | null>(null);
  let fehler = $state<string | null>(null);
  const level_jetzt = $derived(rechnung.level);
  /** In einer Kampagne reicht ihre eigene Leveltabelle (0.6.12). */
  const regeln = $derived(regelnFuer(buch.eintraege, bogen.art === "baukasten" ? null : kampagnen.regeln(bogen.kampagnen)));
  const stufen = $derived(Array.from({ length: Math.max(0, hoechstesLevel(regeln) - level_jetzt) }, (_, i) => String(level_jetzt + 1 + i)));
  const vorraete = $derived(buch.eintraege.filter((e) => e.liste === "vorrat" && buch.finde(`${e.id}_je_level`)));
  const ziel = $derived(wohin || (vorraete[0]?.id ?? ""));

  $effect(() => {
    if (!level) return void (schau = null);
    let vorbei = false;
    rechneBeiLevel($state.snapshot(bogen) as Bogen, Number(level), ziel).then(
      (s) => !vorbei && ([schau, fehler] = [s, null]),
      (e) => !vorbei && ([schau, fehler] = [null, fehlertext(e)]),
    );
    return () => void (vorbei = true);
  });
  const jetzt = $derived(new Map(rechnung.werte.map((w) => [w.id, w.zahl])));
  const offen = $derived.by(() => {
    if (!schau) return [];
    const frei = schau.rechnung.wahlen.filter((w) => w.hat > w.ausgegeben && !w.id.endsWith("tausch")).map((w) => `${wahltitel(w.id)} (${w.hat - w.ausgegeben})`);
    const punkte = schau.rechnung.budgets.reduce((n, x) => n + Math.max(0, x.hat - x.ausgegeben), 0);
    return [...(schau.nebenklasse ? ["Nebenklasse"] : []), ...frei, ...(punkte ? [`Punkte (${punkte})`] : [])];
  });
</script>

<section aria-label="Werte bei Level">
  <Auswahl beschriftung="Werte bei Level" bind:wert={level} moeglichkeiten={[{ wert: "", anzeige: "Aussuchen …" }, ...stufen.map((s) => ({ wert: s, anzeige: `Level ${s}` }))]} />
  {#if fehler}<p class="leise">{fehler}</p>{/if}
  {#if schau}
    {#if vorraete.length > 1}<Auswahl beschriftung="Zuwachs geht in" bind:wert={() => ziel, (x) => (wohin = x)} moeglichkeiten={vorraete.map((v) => ({ wert: v.id, anzeige: v.name }))} />{/if}
    <dl aria-label={`Werte bei Level ${schau.rechnung.level}`}>
      {#each kurzwerte(schau.rechnung, buch.finde) as w (w.id)}
        {@const mehr = w.zahl - (jetzt.get(w.id) ?? 0)}
        <div><dt><button type="button" class="wert" use:blick={{ wert: w, tippen: true }} aria-label={`${w.name}: ${w.zahl}. Herkunft zeigen`}>{w.name}</button></dt><dd>{#if mehr}<span class="mehr">{mehr > 0 ? "+" : "−"}{Math.abs(mehr)}</span>{/if} {w.zahl}</dd></div>
      {/each}
    </dl>
    {#if schau.geschaetzt}<p class="leise">{schau.geschaetzt === 1 ? "Ein Wurf zählt" : `${schau.geschaetzt} Würfe zählen`} mit dem Durchschnitt.</p>{/if}
    {#if offen.length}<p class="leise">Noch offen und nicht mitgerechnet: {offen.join(", ")}.</p>{/if}
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  dl,
  p {
    margin: 0;
  }
  p {
    font-size: var(--text-klein);
  }
  dl div {
    display: flex;
    justify-content: space-between;
    gap: var(--abstand-2);
    border-bottom: var(--rahmen) solid var(--rand);
  }
  dd {
    margin: 0;
    font-weight: 600;
    white-space: nowrap;
  }
  .wert {
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: help;
  }
  .mehr {
    color: var(--akzent-text);
    font-size: var(--text-klein);
    font-weight: 400;
  }
</style>
