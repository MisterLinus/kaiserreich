<script lang="ts">
  // Ein Abend einer Serie (0.6.27). Was man hier ändert, gilt erst nach der
  // Wahl „Nur dieser Abend“ oder „Dieser und alle folgenden“.
  import { untrack } from "svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Knopf from "../design/Knopf.svelte";
  import type { Spielserie, Spieltermin } from "../lib/kern";
  import { heute, regeltag, rhythmus, type Aenderung } from "../lib/spieltermine";

  let { t, serie, kampagnen, konten, laeuft, nur, abHier, endet }: {
    t: Spieltermin;
    serie: Spielserie;
    kampagnen: { wert: string; anzeige: string }[];
    konten: { id: string; name: string }[];
    laeuft: boolean;
    nur: (neu: Aenderung & { aus?: boolean }, was: string) => void;
    abHier: (neu: Aenderung & { takt?: number; bis?: string }) => void;
    /** `mit`: Dieser Abend bleibt als letzter stehen. */
    endet: (mit: boolean) => void;
  } = $props();

  const anfang = untrack(() => ({ datum: t.datum ?? "", zeit: t.zeit ?? "", text: t.text ?? "", kampagne: t.kampagne ?? "", fuer: (t.fuer ?? []).map((f) => f.id) }));
  let datum = $state(anfang.datum);
  let zeit = $state(anfang.zeit);
  let text = $state(anfang.text);
  let kampagne = $state(anfang.kampagne);
  let fuer = $state(anfang.fuer);
  let takt = $state(untrack(() => String(serie.takt)));
  let bis = $state(untrack(() => serie.bis ?? ""));
  let fragt = $state(false);

  const neu = $derived<Aenderung>({
    ...(datum && datum !== anfang.datum && { datum }),
    ...(zeit !== anfang.zeit && { zeit: zeit.slice(0, 5) }),
    ...(text.trim() !== anfang.text && { text: text.trim() }),
    ...(kampagne !== anfang.kampagne && { kampagne }),
    ...([...fuer].sort().join() !== [...anfang.fuer].sort().join() && { fuer: fuer.map((id) => ({ id })) }),
  });
  const regel = $derived({ ...(Number(takt) !== serie.takt && { takt: Number(takt) }), ...(bis !== (serie.bis ?? "") && { bis }) });
  const anders = $derived(Object.keys(neu).length > 0);
  const regelAnders = $derived(Object.keys(regel).length > 0);
  /** Was vorbei ist, ändert sich nur einzeln. */
  const vorbei = $derived(regeltag(t) < heute());
  const zuFrueh = $derived(!!bis && bis < (datum || regeltag(t)));
  const erster = $derived(regeltag(t) <= serie.beginn);
</script>

<div class="form">
  <p class="leise">Gehört zu einer Serie: {rhythmus(serie)}.</p>
  <div class="zeile">
    <label>Tag <input type="date" bind:value={datum} /></label>
    <label>Beginn, deutsche Zeit <input type="time" bind:value={zeit} /></label>
    <Auswahl nebenbei beschriftung="Kampagne" moeglichkeiten={[{ wert: "", anzeige: "Keine" }, ...kampagnen]} bind:wert={kampagne} />
  </div>
  <label class="lang">Text, freiwillig <input type="text" bind:value={text} /></label>
  <fieldset>
    <legend>Wer dabei ist. Nur diese Spieler und du sehen den Termin.</legend>
    {#each konten as s (s.id)}<label><input type="checkbox" value={s.id} bind:group={fuer} /> {s.name}</label>{:else}<p class="leise">Es gibt noch keine Spielerkonten.</p>{/each}
  </fieldset>
  {#if !vorbei}
    <div class="zeile">
      <Auswahl nebenbei beschriftung="Wiederholen" moeglichkeiten={[{ wert: "1", anzeige: "Jede Woche" }, { wert: "2", anzeige: "Alle zwei Wochen" }]} bind:wert={takt} />
      <label>Ende der Serie, freiwillig <input type="date" bind:value={bis} /></label>
    </div>
  {/if}
  {#if zuFrueh && regelAnders}<p>Das Ende liegt vor diesem Abend.</p>{/if}
  {#if anders || regelAnders}
    <div class="zeile" role="group" aria-label="Wofür die Änderung gilt">
      <span>Wofür gilt die Änderung?</span>
      <Knopf art="haupt" disabled={laeuft || !anders || regelAnders} onclick={() => nur(neu, "Nur dieser Abend ist geändert.")}>Nur dieser Abend</Knopf>
      {#if !vorbei}<Knopf disabled={laeuft || (zuFrueh && regelAnders)} onclick={() => abHier({ ...neu, ...regel })}>Dieser und alle folgenden</Knopf>{/if}
    </div>
    {#if regelAnders}<p class="leise">Wiederholung und Ende gelten immer ab diesem Abend für alle folgenden.</p>{/if}
  {/if}
  <div class="zeile">
    {#if fragt}
      <span>Alle Abende davor bleiben stehen. Was danach käme, entfällt. Das lässt sich nicht zurücknehmen.</span>
      <Knopf disabled={laeuft} onclick={() => endet(true)}>Dieser ist der letzte Abend</Knopf>
      <Knopf art="gefahr" disabled={laeuft} onclick={() => endet(false)}>{erster ? "Ganze Serie löschen" : "Auch diesen Abend löschen"}</Knopf>
      <Knopf onclick={() => (fragt = false)}>Serie behalten</Knopf>
    {:else}
      <Knopf art="still" disabled={laeuft} onclick={() => nur({ aus: !t.aus }, t.aus ? "Der Abend findet wieder statt." : "Der Abend fällt aus. Die anderen bleiben.")}>{t.aus ? "Findet doch statt" : "Dieser Abend fällt aus"}</Knopf>
      {#if !vorbei}<Knopf art="still" onclick={() => (fragt = true)}>Serie beenden …</Knopf>{/if}
    {/if}
  </div>
</div>
