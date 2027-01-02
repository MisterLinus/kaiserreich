<script lang="ts">
  // Das Gespräch mit der Figur dieser Kampagne (0.6.22, 0.6.25). Nur für die Spielleitung: Kein
  // Wort und kein Bild davon geht an einen Spieler. Sie liest nur, sie ändert nichts.
  import { untrack } from "svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import { anfangslage, gesichtZu, loeschfrage, spruchZu, urteilslage, wartelage } from "../../lib/gespraech";
  import type { Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import { beurteileKiantwort, brichKiauftragAb, dateiUrl, fehlertext, frageKifigur, ladeKigespraech, ladeKistand, liesKigespraechsfigur, merkeKiantwort, loescheKifigur, vergissKigespraech, waehleKifigur, type Kifigurwahl, type Kigespraech } from "../../lib/kern";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Figurangaben from "./Figurangaben.svelte";
  import { inDollar } from "../../lib/ki";

  let { blatt, onname }: { blatt: Kampagnenblatt; /** Wie die Figur heißt: So heißt auch der Reiter. */ onname?: (name: string) => void } = $props();
  const z = holeZustand();
  const id = $derived(blatt.kampagne!.id);
  const welt = $derived(z.bereiche?.find((x) => x.art === "welt" && x.id)?.id ?? null);

  let stand = $state.raw<Kigespraech | null>(null);
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  let fragt = $state(false);
  let vergisst = $state(false);
  let loescht = $state<string | null>(null);
  let frage = $state("");
  let wiki = $state(false);
  let lage = $state("begruessung");
  let spruch = $state("");
  let zeige = $state(5);
  let modelle = $state.raw<{ id: string; name: string }[]>([]);
  const f = $derived(stand?.figur ?? null);
  const gespraech = $derived(stand?.blatt.gespraech ?? []);
  const gemerkt = $derived(stand?.blatt.gemerkt ?? []);
  /** Wer nur Gespieltes kennt, erfährt auch nichts aus dem Wiki (0.6.28). */
  const erzaehlt = $derived(f?.liest === "gespielt");
  const bild = $derived(f && gesichtZu(f, lage));

  /** Macht ein Gesicht und sagt etwas dazu, wenn sie zu der Lage etwas hat. */
  function reagiere(neu: string) {
    lage = neu;
    spruch = f ? spruchZu(f, neu, spruch) : "";
  }
  function nimm(s: Kigespraech) {
    stand = s;
    onname?.(s.figur?.name ?? "Figur");
  }
  async function tu(was: () => Promise<void>): Promise<boolean> {
    laeuft = true;
    fehler = null;
    try {
      await was();
      return true;
    } catch (e) {
      fehler = fehlertext(e);
      return false;
    } finally {
      laeuft = false;
    }
  }
  $effect(() => {
    const hier = id;
    untrack(() => {
      stand = null;
      void tu(async () => {
        const s = await ladeKigespraech(hier);
        if (hier !== id) return;
        nimm(s);
        if (s.figur) reagiere(anfangslage(s.figur));
      });
      void ladeKistand().then((s) => (modelle = s.modelle), () => {});
    });
  });

  const liesEin = () =>
    tu(async () => {
      const s = await liesKigespraechsfigur(id);
      if (!s) return;
      nimm(s);
      if (s.figur) reagiere(anfangslage(s.figur));
      zeige = 5;
      z.melde(`„${s.figur?.name}“ ist eingelesen und steht jetzt in dieser Kampagne.`);
    });
  /** Blatt und Gespräch der bisherigen Figur bleiben liegen. */
  const waehle = (figur: string | null) =>
    tu(async () => {
      const hier = id;
      const s = await waehleKifigur(hier, figur);
      if (hier !== id) return;
      nimm(s);
      vergisst = false;
      zeige = 5;
      if (s.figur) reagiere(anfangslage(s.figur));
    });
  const loesche = (w: Kifigurwahl) =>
    tu(async () => {
      const s = await loescheKifigur(id, w.id, w.kampagnen);
      nimm(s);
      loescht = null;
      z.melde(`„${w.name}“ ist gelöscht.`);
    });
  async function stelle() {
    const text = frage.trim();
    if (!f || !text || laeuft) return;
    const hier = id;
    fragt = true;
    const imWiki = wiki && !erzaehlt;
    reagiere(wartelage(f, imWiki));
    const ging = await tu(async () => {
      const s = await frageKifigur(hier, f.id, text, imWiki ? welt : null);
      if (hier !== id) return;
      nimm(s);
      frage = "";
      // Ihre Spitze steht schon in der Antwort. Ein Spruch dazu wäre zu viel.
      lage = s.blatt.gespraech.at(-1)?.lage ?? "fertig";
      spruch = "";
    });
    fragt = false;
    if (!ging) reagiere("gescheitert");
  }
  const urteile = (antwort: string, urteil: string) =>
    tu(async () => {
      const s = await beurteileKiantwort(id, f!.id, antwort, urteil);
      nimm(s);
      if (urteil) reagiere(urteilslage(s.blatt.gespraech, urteil));
    });
  const merke = (antwort: string, an: boolean) => tu(async () => nimm(await merkeKiantwort(id, f!.id, antwort, an)));
  const URTEILE = [["gut", "Gefällt mir"], ["schlecht", "Gefällt mir nicht"], ["falsch_verstanden", "Falsch verstanden"]] as const;
  const zeit = (wann: string) => new Date(wann).toLocaleString("de-DE", { day: "numeric", month: "long", hour: "2-digit", minute: "2-digit" });
</script>

<p class="leise">Diesen Reiter siehst nur du. Nichts davon geht an die Geräte der Spieler. Die Figur liest nur, sie legt nichts an und ändert nichts.</p>
{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
{#if stand && !f}
  <p>Hier kannst du einer eigenen Figur Fragen zu dieser Kampagne stellen. Sie antwortet in ihrer Rolle aus den Unterlagen der Kampagne. {stand.auswahl.length ? "Wähle dazu eine Figur aus oder lies eine neue ein." : "Lies dazu zuerst ihre Datei ein. Auch die Dateien deiner KI-Profile gehen."}</p>
  {@render auswahl(stand)}
{:else if stand && f}
  <div class="aufbau" style:--figurfarbe={f.farbe}>
    <aside>
      {#if bild}<img src={dateiUrl(bild)} alt={f.name} />{/if}
      <h3>{f.name}</h3>
      <p class="spruch" aria-live="polite">{spruch}</p>
    </aside>
    <div class="rede">
      {#if stand.gesperrt}<Hinweis art="warnung">{stand.gesperrt}</Hinweis>{/if}
      <form onsubmit={(e) => (e.preventDefault(), void stelle())}>
        <label><span>Deine Frage an {f.name}</span>
          <textarea rows="3" maxlength="4000" bind:value={frage} disabled={fragt} onkeydown={(e) => e.key === "Enter" && !e.shiftKey && !e.isComposing && (e.preventDefault(), void stelle())}></textarea></label>
        <div class="zeile">
          <Knopf art="haupt" type="submit" disabled={laeuft || !frage.trim() || !!stand.gesperrt}>Fragen</Knopf>
          {#if fragt}<Knopf onclick={() => void brichKiauftragAb("gespraech").catch(() => {})}>Abbrechen</Knopf>{/if}
          {#if welt && !erzaehlt}<Schalter beschriftung="Auch ins Wiki schauen" bind:an={wiki} disabled={fragt} />{/if}
        </div>
        <p class="leise">Eine Frage kostet höchstens {inDollar(stand.je_frage)}, meistens viel weniger. In diesem Monat haben alle Gespräche zusammen {inDollar(stand.im_monat)} gekostet, für die ganze KI sind noch {inDollar(stand.frei)} frei. Eingabe schickt die Frage ab, Umschalt und Eingabe macht eine neue Zeile.</p>
      </form>
      <ol aria-label="Das Gespräch, das Neueste zuerst">
        {#each gespraech.slice(-zeige).reverse() as a (a.id)}
          <li>
            <p class="frage"><strong>Du:</strong> {a.frage}</p>
            <p class="antwort">{a.antwort}</p>
            <div class="zeile unten">
              <span class="leise">{zeit(a.wann)} · {inDollar(a.kosten)}{a.wiki ? " · mit Wiki" : ""}{a.belegt || a.liest === "gespielt" ? "" : " · steht nicht in den Unterlagen"}</span>
              {#each URTEILE as [wert, name] (wert)}<button type="button" class="urteil" aria-pressed={a.urteil === wert} disabled={laeuft} onclick={() => void urteile(a.id, a.urteil === wert ? "" : wert)}>{name}</button>{/each}
              <button type="button" class="urteil" aria-pressed={gemerkt.some((g) => g.id === a.id)} disabled={laeuft} onclick={() => void merke(a.id, !gemerkt.some((g) => g.id === a.id))}>Merken</button>
            </div>
          </li>
        {/each}
      </ol>
      {#if gespraech.length > zeige}<Knopf art="still" onclick={() => (zeige += 20)}>Ältere zeigen</Knopf>{/if}
    </div>
  </div>
  <details>
    <summary>{f.name} einrichten</summary>
    <div class="einrichten">
      <p class="leise">Das Kampagnenblatt gilt nur für {f.name} in dieser Kampagne. Name, Profil und Modell gelten in jeder Kampagne, in der diese Figur steht.</p>
      {#key `${id} ${f.id}`}<Figurangaben kampagne={id} figur={f} blatt={stand.blatt.text} {modelle} onstand={(s, k) => k === id && nimm(s)} />{/key}
      <div class="zeile">
        {#if vergisst}<span>Das ganze Gespräch mit {f.name} in dieser Kampagne vergessen? Das lässt sich nicht zurückholen.</span><Knopf art="gefahr" disabled={laeuft} onclick={() => void tu(async () => nimm(await vergissKigespraech(id, f.id))).then((ok) => ok && (vergisst = false))}>Ja, vergessen</Knopf><Knopf art="still" onclick={() => (vergisst = false)}>Nein</Knopf>
        {:else if gespraech.length}<Knopf art="still" onclick={() => (vergisst = true)}>Gespräch vergessen</Knopf>{/if}
      </div>
    </div>
  </details>
  {#if gemerkt.length}
    <details>
      <summary>Gemerkte Antworten ({gemerkt.length} von 30)</summary>
      <div class="einrichten">
        <p class="leise">Diese Antworten gehen bei jeder Frage mit, auch wenn das Gespräch sie längst verloren hat oder du es vergessen lässt.{erzaehlt && gemerkt.some((g) => g.liest !== "gespielt") ? ` Was ${f.name} sagte, als noch alle Unterlagen offen waren, bleibt dabei außen vor.` : ""}</p>
        <ul class="gemerkt">
          {#each gemerkt as g (g.id)}<li><p class="frage"><strong>Du:</strong> {g.frage}</p><p class="antwort">{g.antwort}</p><div><Knopf art="still" disabled={laeuft} onclick={() => void merke(g.id, false)}>Nicht mehr merken</Knopf></div></li>{/each}
        </ul>
      </div>
    </details>
  {/if}
  <details>
    <summary>Andere Figur für diese Kampagne</summary>
    <div class="einrichten">{@render auswahl(stand)}</div>
  </details>
{/if}

{#snippet auswahl(s: Kigespraech)}
  {#if s.unlesbar}<Hinweis art="warnung">{s.unlesbar === 1 ? "Eine Figur lässt" : `${s.unlesbar} Figuren lassen`} sich nicht lesen. Die anderen sind nicht betroffen.</Hinweis>{/if}
  {#if s.auswahl.length}
    <ul class="figuren" aria-label="Deine Figuren">
      {#each s.auswahl as w (w.id)}
        <li>
          <button type="button" class="wahl" aria-pressed={w.id === s.figur?.id} disabled={laeuft} onclick={() => w.id !== s.figur?.id && void waehle(w.id)}>
            {#if w.bild}<img src={dateiUrl(w.bild)} alt="" />{/if}
            <strong>{w.name}</strong>
            <span class="leise">{w.id === s.figur?.id ? "in dieser Kampagne" : "auswählen"}</span>
          </button>
          <Knopf art="still" disabled={laeuft} aria-label={`${w.name} löschen`} onclick={() => (loescht = w.id)}>Löschen</Knopf>
        </li>
      {/each}
    </ul>
  {/if}
  {#each s.auswahl.filter((w) => w.id === loescht) as w (w.id)}
    <div class="zeile" role="alert"><span>{loeschfrage(w)}</span><Knopf art="gefahr" disabled={laeuft} onclick={() => void loesche(w)}>Ja, löschen</Knopf><Knopf art="still" onclick={() => (loescht = null)}>Nein</Knopf></div>
  {/each}
  <div class="zeile">
    <Knopf art={s.auswahl.length ? undefined : "haupt"} disabled={laeuft} onclick={liesEin}>Figur einlesen</Knopf>
    {#if s.figur}<Knopf art="still" disabled={laeuft} onclick={() => void waehle(null)}>Ohne Figur</Knopf>{/if}
  </div>
  <p class="leise">Beim Wechseln geht nichts verloren: Kampagnenblatt und Gespräch gehören zu Figur und Kampagne und liegen bereit, wenn du zurückwechselst. Liest du eine Datei ein, deren Figur schon da ist, ersetzt sie Profil, Modell, Sprüche und Bilder. Die KI-Profile im Wiki ändern sich dadurch nicht.</p>
{/snippet}

<style>
  p, h3 {
    margin: 0;
  }
  .aufbau {
    display: grid;
    grid-template-columns: minmax(12rem, 20rem) minmax(0, 1fr);
    align-items: start;
    gap: var(--abstand-5);
  }
  aside {
    position: sticky;
    top: var(--abstand-3);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--abstand-2);
    text-align: center;
  }
  aside img {
    width: 100%;
    max-height: 26rem;
    object-fit: contain;
  }
  .spruch {
    min-height: 3em;
    font-style: italic;
  }
  .rede, form, .einrichten {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  .einrichten {
    padding-top: var(--abstand-3);
  }
  label {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  textarea {
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: var(--text);
    font: inherit;
    resize: vertical;
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  ol,
  .gemerkt {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3) var(--abstand-4);
    border-left: 4px solid var(--figurfarbe, var(--akzent));
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
  }
  .figuren {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(10rem, 1fr));
    gap: var(--abstand-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .figuren li {
    align-items: center;
    padding: var(--abstand-2);
    border-left: 0;
  }
  .wahl {
    display: flex;
    flex: 1;
    flex-direction: column;
    align-items: center;
    justify-content: flex-end;
    gap: var(--abstand-1);
    width: 100%;
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: transparent;
    color: var(--text);
    font: inherit;
    overflow-wrap: anywhere;
    cursor: pointer;
  }
  .wahl[aria-pressed="true"] {
    border-color: var(--akzent);
    background: var(--flaeche-2);
  }
  .wahl img {
    width: 100%;
    height: 9rem;
    object-fit: contain;
  }
  .frage, .antwort {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .urteil {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: transparent;
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  .urteil[aria-pressed="true"] {
    border-color: var(--akzent);
    background: var(--flaeche-2);
    font-weight: 600;
  }
  summary {
    min-height: var(--ziel);
    cursor: pointer;
    font-weight: 600;
  }
  @media (max-width: 800px) {
    .aufbau {
      grid-template-columns: minmax(0, 1fr);
    }
    aside {
      position: static;
    }
    aside img {
      max-height: 14rem;
    }
  }
</style>
