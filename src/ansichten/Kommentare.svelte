<script lang="ts">
  // „Kommentare“ unter einem Artikel (0.5.3). Ein Spieler schreibt, die
  // Spielleitung gibt im Postfach oder gleich hier frei. Bis dahin sieht ihn
  // nur, wer ihn geschrieben hat. Der Text ist immer reiner Text.
  import { getContext, onDestroy } from "svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import Rueckfrage from "./Rueckfrage.svelte";
  import { entscheideKommentar, fehlertext, hoere, ladeKommentare, loescheKommentar, schreibeKommentar, type Artikelkommentar, type Kommentarschritt } from "../lib/kern";
  import { ungespeichert } from "../lib/ungespeichert.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich, kennung }: { bereich: string; kennung: string } = $props();
  const z = holeZustand();
  const HOECHSTENS = 4000;

  let liste = $state<Artikelkommentar[]>([]);
  /** Kennung des Kommentars im Schreibfeld, „neu“ oder nichts. */
  let offen = $state<string | null>(null);
  let text = $state("");
  /** Womit das Schreibfeld aufging. */
  let anfang = $state("");
  const angefangen = $derived(offen !== null && !!text.trim() && text !== anfang);
  let laeuft = $state(false);
  let fehler = $state<string | null>(null);
  let loeschen = $state<Artikelkommentar | null>(null);

  const spieler = $derived(!!z.schutz?.spieler);
  const spielleitung = $derived(z.rolle === "admin");

  let runde = 0;
  async function lade(b: string, k: string) {
    const meine = ++runde;
    try {
      const neu = (await ladeKommentare(b, k)) ?? [];
      if (meine === runde) liste = neu;
    } catch {
      // Ohne Liste fehlt nur dieser Abschnitt; der Artikel steht schon da.
      if (meine === runde) liste = [];
    }
  }
  $effect(() => {
    const [b, k] = [bereich, kennung];
    liste = [];
    offen = null;
    text = "";
    fehler = null;
    void lade(b, k);
    let vorbei = false;
    const loesen: (() => void)[] = [];
    // „feedback“: Im Postfach hat sich etwas getan. „arbeitsbereiche“: Ein
    // neuer Stand kam vom Server oder von einem anderen Gerät.
    for (const was of ["feedback", "arbeitsbereiche"] as const) {
      Promise.resolve(hoere(was, () => void lade(b, k)))
        .then((f) => f && (vorbei ? f() : loesen.push(f)))
        .catch(() => {});
    }
    return () => {
      vorbei = true;
      for (const f of loesen) f();
    };
  });

  function oeffne(k: Artikelkommentar | null) {
    offen = k?.id ?? "neu";
    text = anfang = k?.text ?? "";
    fehler = null;
  }

  /** Führt aus und übernimmt die neue Liste, wenn noch derselbe Artikel offen ist. Liefert, ob es geklappt hat. */
  async function tu(was: () => Promise<Artikelkommentar[] | void>, danach?: () => void): Promise<boolean> {
    if (laeuft) return false;
    const [b, k] = [bereich, kennung];
    const hier = () => b === bereich && k === kennung;
    laeuft = true;
    try {
      const neu = await was();
      if (!hier()) return true;
      fehler = null;
      if (neu) {
        runde++;
        liste = neu;
      } else await lade(b, k);
      danach?.();
      return true;
    } catch (f) {
      if (hier()) fehler = fehlertext(f);
      return false;
    } finally {
      laeuft = false;
    }
  }

  const sende = () =>
    tu(
      () => schreibeKommentar(bereich, kennung, offen === "neu" ? null : offen, text),
      () => {
        offen = null;
        text = "";
        z.melde("Dein Kommentar ist unterwegs. Andere sehen ihn, sobald die Spielleitung ihn freigibt.");
      },
    );
  // Anders als eine Notiz geht ein Kommentar an die Spielleitung. Deshalb
  // schickt die App einen angefangenen nicht still ab, sondern fragt.
  const tab = getContext<number>("tab") ?? 0;
  onDestroy(ungespeichert.melde(tab, { name: () => "Dein Kommentar („Speichern“ schickt ihn an die Spielleitung)", offen: () => angefangen, sichere: sende }));

  const entscheide = (k: Artikelkommentar, schritt: Kommentarschritt) => tu(() => entscheideKommentar(bereich, k.id, k.fassung, schritt));

  function loesche(k: Artikelkommentar) {
    loeschen = null;
    void tu(() => (spielleitung ? entscheideKommentar(bereich, k.id, k.fassung, "loeschen") : loescheKommentar(bereich, kennung, k.id)));
  }

  const datum = (s: number) => new Date(s * 1000).toLocaleString("de-DE", { dateStyle: "medium", timeStyle: "short" });
</script>

{#if spieler || liste.length > 0}
  <section class="kommentare" aria-labelledby="kommentare-titel" data-testid="kommentare">
    <div class="reihe">
      <h2 id="kommentare-titel"><Zeichen name="sprechblase" /> Kommentare{liste.length ? ` · ${liste.length}` : ""}</h2>
      {#if spieler && offen !== "neu"}<Knopf art="still" disabled={angefangen} onclick={() => oeffne(null)}><Zeichen name="plus" /> Kommentar schreiben</Knopf>{/if}
    </div>

    {#snippet schreibfeld()}
      <form class="schreiben" onsubmit={(ev) => (ev.preventDefault(), void sende())}>
        <!-- svelte-ignore a11y_autofocus -->
        <textarea bind:value={text} readonly={laeuft} rows="4" maxlength={HOECHSTENS} aria-label="Mein Kommentar" autofocus></textarea>
        <p class="leise klein">Die Spielleitung liest ihn zuerst. Gibt sie ihn frei, sehen ihn alle, die diesen Artikel sehen.</p>
        <div class="reihe links">
          <Knopf art="neben" type="submit" disabled={!text.trim() || laeuft}>Abschicken</Knopf>
          <Knopf art="still" disabled={laeuft} onclick={() => (offen = null)}>Abbrechen</Knopf>
        </div>
      </form>
    {/snippet}

    {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
    {#if offen === "neu"}{@render schreibfeld()}{/if}

    {#if liste.length > 0}
      <ul>
        {#each liste as k (k.id)}
          <li class:wartet={k.stand !== "freigegeben"}>
            {#if offen === k.id}
              {@render schreibfeld()}
            {:else}
              <span class="kopf">
                <strong>{k.eigen ? "Du" : k.name}</strong>
                <span class="leise klein">{datum(k.zeit)}</span>
                {#if k.stand === "wartet"}<span class="marke">{spielleitung ? "Wartet auf deine Freigabe" : "Noch nicht freigegeben"}</span>
                {:else if k.stand === "verdeckt"}<span class="marke">Verdeckt</span>{/if}
              </span>
              <p class="text">{k.text}</p>
              {#if k.sichtbar}
                <details class="klein">
                  <summary>Andere sehen noch die frühere Fassung</summary>
                  <p class="text">{k.sichtbar}</p>
                </details>
              {/if}
              {#if spielleitung}
                <div class="reihe links klein">
                  {#if k.stand !== "freigegeben"}<Knopf art="neben" disabled={laeuft} onclick={() => entscheide(k, "freigeben")}>Freigeben</Knopf>{/if}
                  {#if k.stand === "wartet"}<Knopf art="still" disabled={laeuft} onclick={() => entscheide(k, "verdecken")}>Verdeckt lassen</Knopf>{/if}
                  {#if k.stand === "freigegeben" || k.sichtbar}<Knopf art="still" disabled={laeuft} onclick={() => entscheide(k, "zurueckziehen")}>Freigabe zurücknehmen</Knopf>{/if}
                  <Knopf art="still" disabled={laeuft} onclick={() => (loeschen = k)}>Löschen</Knopf>
                </div>
              {:else if spieler && k.eigen}
                <div class="reihe links klein">
                  <Knopf art="still" disabled={laeuft || angefangen} onclick={() => oeffne(k)}>Ändern</Knopf>
                  <Knopf art="still" disabled={laeuft} onclick={() => (loeschen = k)}>Löschen</Knopf>
                </div>
              {/if}
            {/if}
          </li>
        {/each}
      </ul>
    {:else if offen !== "neu"}
      <p class="leise klein">Noch keine Kommentare.</p>
    {/if}
  </section>
{/if}

{#if loeschen}
  {@const k = loeschen}
  <Rueckfrage
    titel="Kommentar löschen?"
    text={spielleitung ? `Der Kommentar von ${k.name} verschwindet bei dir und bei allen Spielern. Zurückholen lässt er sich nicht.` : "Dein Kommentar verschwindet auch bei allen anderen. Zurückholen lässt er sich nicht."}
    knopf="Löschen"
    gefahr
    onja={() => loesche(k)}
    onnein={() => (loeschen = null)}
  />
{/if}

<style>
  .kommentare {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    margin-top: var(--abstand-6);
    padding: var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    font-size: var(--text-normal);
  }
  .reihe,
  .kopf {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  .reihe {
    justify-content: space-between;
  }
  .reihe.links {
    justify-content: flex-start;
  }
  .kopf {
    align-items: baseline;
  }
  h2 {
    margin: 0;
    font-family: var(--schrift-titel);
    font-size: var(--text-gross);
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
  }
  li {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    padding-left: var(--abstand-3);
    border-left: 3px solid var(--akzent);
  }
  li.wartet {
    border-left-style: dashed;
  }
  .schreiben {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  textarea {
    width: 100%;
    box-sizing: border-box;
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    resize: vertical;
  }
  p {
    margin: 0;
  }
  .text {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .marke {
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--akzent);
    border-radius: var(--ecke-rund);
    color: var(--akzent-text);
    font-size: 0.85em;
  }
  summary {
    cursor: pointer;
  }
</style>
