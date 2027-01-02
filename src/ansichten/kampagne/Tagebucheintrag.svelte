<script lang="ts">
  // Einen Tagebucheintrag schreiben oder ändern (0.6.28). Was man tippt, liegt
  // sofort als Entwurf auf diesem PC und übersteht jedes Schließen.
  import { onDestroy, untrack } from "svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { fehlertext, liesTagebuchdatum, loescheTagebuch, merkeTagebuchentwurf, speichereTagebuch, type Bucheintrag, type Tagebuchstand } from "../../lib/kern";
  import { ausSitzung, baende, bandname, bandVon } from "../../lib/tagebuch";
  import { feldwert, setzeFeld } from "../../lib/werkzeug";
  import Fenster from "../bogen/Fenster.svelte";

  let { kampagne, werkzeug, stand, eintrag, basis = null, entwurf = false, onfertig, onschliessen }: {
    kampagne: string;
    werkzeug: string;
    stand: Tagebuchstand;
    eintrag: Bucheintrag;
    /** Der Eintrag, wie er beim Öffnen war. */
    basis?: Bucheintrag | null;
    /** Ob das hier ein angefangener Text von vorhin ist. */
    entwurf?: boolean;
    onfertig: (id: string | null) => void;
    onschliessen: () => void;
  } = $props();
  const ganz = untrack(() => $state.snapshot(stand)) as Tagebuchstand;
  // svelte-ignore state_referenced_locally
  let e = $state.raw<Bucheintrag>({ ...eintrag });
  // svelte-ignore state_referenced_locally
  let geaendert = $state(entwurf);
  let fehler = $state<string | null>(null);
  let datumsfehler = $state<string | null>(null);
  let laeuft = $state(false);
  let fragt = $state<"" | "loeschen" | "verwerfen">("");
  let sitzung = $state("");

  let uhr: ReturnType<typeof setTimeout> | undefined;
  let offenerText = false;
  const merke = () => {
    clearTimeout(uhr);
    if (!offenerText) return;
    offenerText = false;
    return merkeTagebuchentwurf(kampagne, werkzeug, ganz.bogen, JSON.stringify({ eintrag: e, basis })).catch((f) => (fehler = fehlertext(f)));
  };
  function mit(neu: Bucheintrag) {
    e = neu;
    [geaendert, offenerText, fragt] = [true, true, ""];
    clearTimeout(uhr);
    uhr = setTimeout(merke, 400);
  }
  onDestroy(() => void merke());
  const feld = (id: string, wert: string) => mit(setzeFeld(e, id, wert));

  async function pruefeDatum() {
    const [von, bis] = [feldwert(e, "Datum").trim(), feldwert(e, "Bis").trim()];
    datumsfehler = von || bis ? await liesTagebuchdatum(von, bis).then(() => null, fehlertext) : null;
  }
  async function spaeter() {
    await merke();
    onschliessen();
  }
  async function tu(was: () => Promise<string | null>) {
    [laeuft, fehler] = [true, null];
    clearTimeout(uhr);
    try {
      const id = await was();
      offenerText = false;
      await merkeTagebuchentwurf(kampagne, werkzeug, ganz.bogen, null);
      onfertig(id);
    } catch (f) {
      fehler = fehlertext(f);
      await merke();
    }
    laeuft = false;
  }
  const sichere = () => tu(() => speichereTagebuch(kampagne, werkzeug, ganz.bogen, e, basis));
  function uebernimm() {
    const a = ganz.sitzungen.find((s) => s.id === sitzung);
    if (a) mit(ausSitzung(e, a));
  }
  const gewaehlt = $derived(ganz.sitzungen.find((s) => s.id === sitzung));
  const schon = $derived(!!sitzung && ganz.eintraege.some((x) => x.id !== e.id && feldwert(x, "Sitzung") === sitzung));
</script>

<Fenster breit titel={e.id ? "Eintrag ändern" : "Neuer Eintrag"} onschliessen={() => void spaeter()}>
  <form id="tagebucheintrag" onsubmit={(ev) => { ev.preventDefault(); void sichere(); }}>
    {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
    {#if entwurf}<Hinweis ruhig>Das ist dein angefangener Text von vorhin. Speichere oder verwirf ihn, bevor du etwas anderes schreibst.</Hinweis>{/if}
    {#if ganz.leitung}<Hinweis ruhig>{ganz.name || "Der Spieler"} liest, was du hier schreibst, und darf es ändern.</Hinweis>{/if}
    <Textfeld beschriftung="Überschrift" bind:wert={() => e.name ?? "", (v) => mit({ ...e, name: v })} maxlength={200} />
    <div class="reihe">
      <Textfeld beschriftung="Tag in der Spielwelt" placeholder="3. Xanuar 1237" bind:wert={() => feldwert(e, "Datum"), (v) => feld("Datum", v)} onblur={pruefeDatum} maxlength={120} />
      <Textfeld beschriftung="Bis (freiwillig)" bind:wert={() => feldwert(e, "Bis"), (v) => feld("Bis", v)} onblur={pruefeDatum} maxlength={120} />
      <Auswahl nebenbei beschriftung="Band" bind:wert={() => bandVon(ganz, e), (v) => feld("Band", v)} moeglichkeiten={baende(ganz).map((b) => ({ wert: b.id, anzeige: bandname(ganz, b.id) }))} />
    </div>
    {#if datumsfehler}<Hinweis art="warnung" ruhig>{datumsfehler} Du kannst trotzdem speichern. Der Eintrag steht dann hinten.</Hinweis>{/if}
    {#if ganz.sitzungen.length}
      <div class="reihe unten">
        <Auswahl nebenbei beschriftung="Sitzung" bind:wert={sitzung} moeglichkeiten={[{ wert: "", anzeige: "Keine" }, ...ganz.sitzungen.map((s) => ({ wert: s.id, anzeige: `${s.nummer}. ${s.titel || "Ohne Titel"}` }))]} />
        <Knopf disabled={!sitzung} onclick={uebernimm}>Aus Sitzung übernehmen</Knopf>
      </div>
      {#if gewaehlt && !gewaehlt.frei}<Hinweis art="warnung" ruhig>Diese Zusammenfassung ist für die Spieler noch nicht freigegeben. Im Tagebuch kann der Spieler sie lesen.</Hinweis>{/if}
      {#if schon}<Hinweis ruhig>Zu dieser Sitzung gibt es schon einen Eintrag.</Hinweis>{/if}
    {/if}
    <label class="text"><span>Text</span><textarea rows="14" value={feldwert(e, "Text")} oninput={(ev) => feld("Text", ev.currentTarget.value)}></textarea></label>
  </form>
  {#snippet fuss()}
    {#if fragt === "loeschen"}
      <span>Den Eintrag wirklich löschen?</span>
      <Knopf art="gefahr" disabled={laeuft} onclick={() => tu(async () => (await loescheTagebuch(kampagne, werkzeug, ganz.bogen, e.id), null))}>Wirklich löschen</Knopf>
      <Knopf art="still" onclick={() => (fragt = "")}>Nein</Knopf>
    {:else if fragt === "verwerfen"}
      <span>Deine Änderungen wegwerfen?</span>
      <Knopf art="gefahr" disabled={laeuft} onclick={() => tu(async () => basis?.id ?? null)}>Verwerfen</Knopf>
      <Knopf art="still" onclick={() => (fragt = "")}>Nein</Knopf>
    {:else}
      {#if basis}<Knopf art="still" onclick={() => (fragt = "loeschen")}>Löschen</Knopf>{/if}
      {#if geaendert}<Knopf art="still" onclick={() => (fragt = "verwerfen")}>Verwerfen</Knopf>{/if}
      <Knopf onclick={spaeter}>{geaendert ? "Später weiterschreiben" : "Schließen"}</Knopf>
      <Knopf art="haupt" type="submit" form="tagebucheintrag" disabled={laeuft || !e.name?.trim() || !feldwert(e, "Text").trim()}>Speichern</Knopf>
    {/if}
  {/snippet}
</Fenster>

<style>
  form {
    display: grid;
    gap: var(--abstand-3);
  }
  .reihe {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(12rem, 100%), 1fr));
    gap: var(--abstand-3);
  }
  .unten {
    align-items: end;
  }
  .text {
    display: grid;
    gap: var(--abstand-1);
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  textarea {
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
    line-height: 1.5;
    resize: vertical;
  }
</style>
