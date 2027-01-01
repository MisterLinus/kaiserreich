<script lang="ts">
  // Ein Blog (0.6.9). `mein` ist der eigene mit Entwürfen und Schreibfeld,
  // sonst die Kennung eines Bogens, und es gibt nur etwas zu lesen.
  import Blogansicht from "../ansichten/kampagne/Blogansicht.svelte";
  import Schreibfeld from "../ansichten/Schreibfeld.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import { bogenansicht as wie } from "../lib/bogenansicht.svelte";
  import { neueZeile } from "../lib/bogen";
  import { kampagnen as alle } from "../lib/kampagnen.svelte";
  import { fehlertext, ladeBogenbild, ladeEigenenBlog, loescheBeitrag, speichereBeitrag, waehleBlogbild, type EigenerBeitrag, type EigenerBlog } from "../lib/kern";
  import { kampagnenseite } from "../lib/seiten";
  import { spielerwelt } from "../lib/spielerwelt.svelte";
  import Siegel from "../ansichten/welt/Siegel.svelte";
  import { holeZustand } from "../lib/zustand.svelte";
  import { ungespeichert } from "../lib/ungespeichert.svelte";
  import { getContext, onDestroy } from "svelte";

  let { kampagne, blog }: { kampagne: string; blog: string } = $props();
  const z = holeZustand();
  $effect(() => spielerwelt.oeffne());
  $effect(() => alle.oeffne());
  const name = $derived([...(alle.stand?.kampagnen ?? []), ...(alle.stand?.sichten ?? [])].find((k) => k.id === kampagne)?.name || "Kampagne");
  const blogs = $derived(alle.stand?.blogs?.[kampagne] ?? alle.stand?.sichten.find((k) => k.id === kampagne)?.blogs ?? []);
  const eigen = $derived(blog === "mein");
  const fremder = $derived(blogs.find((b) => b.id === blog));
  const welt = $derived(z.bereiche?.find((b) => b.art === "welt" && b.id)?.id ?? "");

  let mein = $state.raw<EigenerBlog | null>(null);
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  let bilder = $state.raw<Record<string, string>>({});
  async function lade() {
    if (!eigen) return;
    try {
      mein = await ladeEigenenBlog(kampagne);
      for (const b of [...mein.entwuerfe, ...mein.beitraege]) for (const x of b.bilder ?? []) void holeBild(b.bogen, x.id);
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  async function holeBild(bogen: string, bild: string) {
    if (bilder[bild]) return;
    const d = await ladeBogenbild(bogen, bild).catch(() => null);
    if (d) bilder = { ...bilder, [bild]: d };
  }
  $effect(() => {
    void alle.stand;
    void lade();
  });

  // Geschrieben wird immer an genau einem Beitrag. Er liegt als Entwurf auf
  // der Platte, bis er veröffentlicht wird.
  let offen = $state<(EigenerBeitrag & { titel: string; text: string }) | null>(null);
  /** Schon veröffentlicht: Dann speichert nichts von selbst. */
  let schon = $state(false);
  let gemerkt = "";
  const alsText = () => JSON.stringify($state.snapshot(offen));
  function beginne(b?: EigenerBeitrag, veroeffentlicht = false) {
    offen = { id: neueZeile(), bogen: mein!.bogen, kampagne, bilder: [], ...b, titel: b?.titel ?? "", text: b?.text ?? "" };
    schon = veroeffentlicht;
    gemerkt = alsText();
  }
  async function tu(was: () => Promise<unknown>): Promise<boolean> {
    laeuft = true;
    fehler = null;
    let gut = true;
    try {
      await was();
      await lade();
    } catch (e) {
      fehler = fehlertext(e);
      gut = false;
    }
    laeuft = false;
    return gut;
  }
  let uhr: ReturnType<typeof setTimeout> | undefined;
  /** Legt den Entwurf ab. Falsch heißt: Es hat nicht geklappt, und der Text steht nur im Schreibfeld. */
  async function merke(): Promise<boolean> {
    clearTimeout(uhr);
    if (!offen || schon || alsText() === gemerkt) return true;
    const stand = alsText();
    try {
      await speichereBeitrag(JSON.parse(stand), false);
      gemerkt = stand;
      fehler = null;
      return true;
    } catch (e) {
      fehler = `Der Entwurf ließ sich nicht speichern. Dein Text steht noch hier. ${fehlertext(e)}`;
      return false;
    }
  }
  $effect(() => {
    if (!offen || schon) return;
    void [offen.titel, offen.text, offen.bilder];
    clearTimeout(uhr);
    uhr = setTimeout(merke, 1500);
  });
  onDestroy(() => void merke());
  async function veroeffentliche(): Promise<boolean> {
    clearTimeout(uhr);
    const b = $state.snapshot(offen)!;
    if (!(await tu(() => speichereBeitrag(b, true)))) return false;
    z.melde(schon ? "Die Änderung ist veröffentlicht." : "Veröffentlicht. Bei den anderen steht er, sobald auch die App deiner Spielleitung abgeglichen hat.");
    offen = null;
    return true;
  }
  /** „Als Entwurf behalten“ und „Abbrechen“. Scheitert das Speichern, bleibt das Schreibfeld offen (0.6.11). */
  const schliesse = async () => {
    if (!(await merke())) return;
    offen = null;
    await lade();
  };
  // Wer den Tab oder die App schließt, verliert nichts (0.6.11): Ein Entwurf
  // wird still abgelegt, bei einem veröffentlichten Beitrag fragt die App.
  const tab = getContext<number>("tab") ?? 0;
  onDestroy(ungespeichert.melde(tab, { name: () => `Entwurf im Blog „${offen?.titel || "Ohne Titel"}“`, offen: () => !!offen && !schon && alsText() !== gemerkt, sichere: merke, still: true }));
  onDestroy(
    ungespeichert.melde(tab, {
      name: () => `Änderung am Beitrag „${offen?.titel || "Ohne Titel"}“ („Speichern“ veröffentlicht sie)`,
      offen: () => !!offen && schon && alsText() !== gemerkt,
      sichere: veroeffentliche,
    }),
  );
  async function nimmBild() {
    fehler = null;
    try {
      const b = await waehleBlogbild(offen!.bogen);
      if (!b || !offen) return;
      offen.bilder = [...(offen.bilder ?? []), b];
      void holeBild(offen.bogen, b.id);
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  let fragt = $state<string | null>(null);
  const weg = async (b: EigenerBeitrag, entwurf: boolean) => {
    if (await tu(() => loescheBeitrag(b.bogen, b.id, entwurf))) z.melde(entwurf ? "Der Entwurf ist gelöscht." : "Der Beitrag ist gelöscht. Bei den anderen verschwindet er mit dem nächsten Abgleich.");
    fragt = null;
  };
  const tag = (am: number | undefined) => new Date(am ?? 0).toLocaleDateString("de-DE", { dateStyle: "long" });
</script>

{#snippet knoepfe(b: EigenerBeitrag, entwurf: boolean)}
  <div class="zeile">
    <Knopf disabled={laeuft} aria-label={`${entwurf ? "Weiterschreiben" : "Ändern"}: ${b.titel || "Ohne Titel"}`} onclick={() => beginne(b, !entwurf)}>{entwurf ? "Weiterschreiben" : "Ändern"}</Knopf>
    {#if fragt === b.id}<span>Endgültig löschen?</span><Knopf art="gefahr" disabled={laeuft} onclick={() => weg(b, entwurf)}>Ja, löschen</Knopf><Knopf art="still" onclick={() => (fragt = null)}>Nein</Knopf>
    {:else}<Knopf art="still" aria-label={`Löschen: ${b.titel || "Ohne Titel"}`} onclick={() => (fragt = b.id)}>Löschen</Knopf>{/if}
  </div>
{/snippet}

<div class="bogenstil seite {wie.groesse}">
  <div class="zeile"><Knopf art="still" onclick={() => z.flaeche.zeige(kampagnenseite(kampagne))}>Zur Kampagne „{name}“</Knopf></div>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#if !eigen}
    {#if fremder}<h2>Blog von {fremder.name || "Ohne Namen"} <Siegel bogen={fremder.id} /></h2><Blogansicht {kampagne} beitraege={fremder.beitraege} />
    {:else if alle.stand}<p>Hier steht nichts, oder der Blog ist gerade nicht für dich sichtbar.</p>{/if}
  {:else if mein}
    <h2>Mein Blog</h2>
    {#if offen}
      <Textfeld beschriftung="Titel" bind:wert={offen.titel} />
      <Schreibfeld bereich={welt} bind:wert={offen.text} beschriftung="Beitrag" zeilen={14} nurtext />
      {#if offen.bilder?.length}
        <ul class="bilder">{#each offen.bilder as b, i (b.id)}<li>{#if bilder[b.id]}<img src={bilder[b.id]} alt={`Bild ${i + 1}`} />{/if}<Knopf art="still" aria-label={`Bild ${i + 1} entfernen`} onclick={() => offen && (offen.bilder = offen.bilder?.filter((x) => x.id !== b.id))}>Entfernen</Knopf></li>{/each}</ul>
      {/if}
      <div class="zeile">
        <Knopf disabled={laeuft || (offen.bilder?.length ?? 0) >= 6} onclick={nimmBild}>Bild hinzufügen</Knopf>
        <Knopf art="haupt" disabled={laeuft || (!offen.text.trim() && !offen.bilder?.length)} onclick={veroeffentliche}>{schon ? "Änderung veröffentlichen" : "Veröffentlichen"}</Knopf>
        <Knopf art="still" disabled={laeuft} onclick={schliesse}>{schon ? "Abbrechen" : "Als Entwurf behalten"}</Knopf>
      </div>
      <p class="leise">{schon ? "Bis du auf „Änderung veröffentlichen“ gehst, lesen die anderen die alte Fassung." : "Entwürfe liegen nur auf diesem PC. Niemand sonst sieht sie, auch deine Spielleitung nicht."}</p>
    {:else}
      <p class="leise">Für Gedanken, Rückblicke und Tagebuch. Lesen können ihn alle, die in dieser Kampagne einen Platz haben, und deine Spielleitung. Solange er leer ist, sehen ihn die anderen nicht.</p>
      {#if mein.bogen}<div><Knopf art="haupt" onclick={() => beginne()}>Neuer Beitrag</Knopf></div>{:else}<p>Neue Beiträge schreibst du, sobald du in dieser Kampagne einen Platz hast. Was hier steht, bleibt.</p>{/if}
      {#each mein.entwuerfe as b (b.id)}<article class="entwurf"><h3>{b.titel || "Ohne Titel"} <span class="leise">Entwurf, nur auf diesem PC</span></h3><p class="anfang">{b.text}</p>{@render knoepfe(b, true)}</article>{/each}
      {#each mein.beitraege as b (b.id)}
        <article><h3>{b.titel || "Ohne Titel"} <span class="leise">{tag(b.am)}</span></h3><p class="anfang">{b.text}</p>
          {#if b.bilder?.length}<ul class="bilder">{#each b.bilder as x (x.id)}<li>{#if bilder[x.id]}<img src={bilder[x.id]} alt="" />{/if}</li>{/each}</ul>{/if}
          {@render knoepfe(b, false)}</article>
      {/each}
    {/if}
  {/if}
</div>

<style>
  .seite {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
    padding: var(--abstand-5);
    border-radius: var(--ecke-2);
    background: var(--bogen-grundbild) center top / 900px auto var(--bogen-grund);
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  h2,
  h3,
  p {
    margin: 0;
  }
  h3 .leise {
    font-weight: 400;
    font-size: 0.9rem;
  }
  article {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .entwurf {
    border-style: dashed;
  }
  .anfang {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .bilder {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .bilder li {
    display: flex;
    flex-direction: column;
  }
  .bilder img {
    max-width: 14rem;
    max-height: 10rem;
    border-radius: var(--ecke-1);
  }
</style>
