<script lang="ts">
  // Das Gespräch mit der eigenen Figur (0.6.22). Nur für die Spielleitung: Kein
  // Wort und kein Bild davon geht an einen Spieler. Sie liest nur, sie ändert nichts.
  import { untrack } from "svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import { anfangslage, gesichtZu, spruchZu, urteilslage, wartelage } from "../../lib/gespraech";
  import type { Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import { beurteileKiantwort, brichKiauftragAb, dateiUrl, fehlertext, frageKifigur, ladeKigespraech, ladeKistand, liesKigespraechsfigur, speichereKigespraechsblatt, speichereKigespraechsfigur, vergissKigespraech, type Kigespraech } from "../../lib/kern";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";
  import { inDollar } from "../../lib/ki";
  import { modellname } from "../ki/texte";

  let { blatt, onname }: { blatt: Kampagnenblatt; /** Wie die Figur heißt: So heißt auch der Reiter. */ onname?: (name: string) => void } = $props();
  const z = holeZustand();
  const id = $derived(blatt.kampagne!.id);
  const welt = $derived(z.bereiche?.find((x) => x.art === "welt" && x.id)?.id ?? null);

  let stand = $state.raw<Kigespraech | null>(null);
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  let fragt = $state(false);
  let vergisst = $state(false);
  let frage = $state("");
  let wiki = $state(false);
  let lage = $state("begruessung");
  let spruch = $state("");
  let zeige = $state(5);
  let modelle = $state.raw<{ id: string; name: string }[]>([]);
  const f = $derived(stand?.figur ?? null);
  const gespraech = $derived(stand?.blatt.gespraech ?? []);
  const bild = $derived(f && gesichtZu(f, lage));
  const modellwahl = $derived.by(() => {
    const alle = modelle.map((m) => ({ wert: m.id, anzeige: m.name }));
    return !f || alle.some((m) => m.wert === f.modell) ? alle : [{ wert: f.modell, anzeige: modellname(f.modell) }, ...alle];
  });

  /** Macht ein Gesicht und sagt etwas dazu, wenn sie zu der Lage etwas hat. */
  function reagiere(neu: string) {
    lage = neu;
    spruch = f ? spruchZu(f, neu, spruch) : "";
  }
  function nimm(s: Kigespraech) {
    stand = s;
    if (s.figur) onname?.(s.figur.name);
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
      z.melde(`„${s.figur?.name}“ ist eingelesen.`);
    });
  async function stelle() {
    const text = frage.trim();
    if (!f || !text || laeuft) return;
    const hier = id;
    fragt = true;
    reagiere(wartelage(f, wiki));
    const ging = await tu(async () => {
      const s = await frageKifigur(hier, text, wiki ? welt : null);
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
      const s = await beurteileKiantwort(id, antwort, urteil);
      nimm(s);
      if (urteil) reagiere(urteilslage(s.blatt.gespraech, urteil));
    });
  /** Für die Felder: Ein Fehler steht dann am Feld selbst. */
  const sichere = async (was: () => Promise<Kigespraech>) => nimm(await was());
  const URTEILE = [["gut", "Gefällt mir"], ["schlecht", "Gefällt mir nicht"], ["falsch_verstanden", "Falsch verstanden"]] as const;
  const zeit = (wann: string) => new Date(wann).toLocaleString("de-DE", { day: "numeric", month: "long", hour: "2-digit", minute: "2-digit" });
</script>

<p class="leise">Diesen Reiter siehst nur du. Nichts davon geht an die Geräte der Spieler. Die Figur liest nur, sie legt nichts an und ändert nichts.</p>
{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
{#if stand && !f}
  <p>Hier kannst du einer eigenen Figur Fragen zu dieser Kampagne stellen. Sie antwortet in ihrer Rolle aus den Unterlagen der Kampagne. Lies dazu zuerst ihre Datei ein.</p>
  <div class="zeile"><Knopf art="haupt" disabled={laeuft} onclick={liesEin}>Figur einlesen</Knopf></div>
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
          {#if welt}<Schalter beschriftung="Auch ins Wiki schauen" bind:an={wiki} disabled={fragt} />{/if}
        </div>
        <p class="leise">Eine Frage kostet höchstens {inDollar(stand.je_frage)}, meistens viel weniger. In diesem Monat hat {f.name} {inDollar(stand.im_monat)} gekostet, für die ganze KI sind noch {inDollar(stand.frei)} frei. Eingabe schickt die Frage ab, Umschalt und Eingabe macht eine neue Zeile.</p>
      </form>
      <ol aria-label="Das Gespräch, das Neueste zuerst">
        {#each gespraech.slice(-zeige).reverse() as a (a.id)}
          <li>
            <p class="frage"><strong>Du:</strong> {a.frage}</p>
            <p class="antwort">{a.antwort}</p>
            <div class="zeile unten">
              <span class="leise">{zeit(a.wann)} · {inDollar(a.kosten)}{a.wiki ? " · mit Wiki" : ""}{a.belegt ? "" : " · steht nicht in den Unterlagen"}</span>
              {#each URTEILE as [wert, name] (wert)}<button type="button" class="urteil" aria-pressed={a.urteil === wert} disabled={laeuft} onclick={() => void urteile(a.id, a.urteil === wert ? "" : wert)}>{name}</button>{/each}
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
      <p class="leise">Das Kampagnenblatt gilt nur in dieser Kampagne, das Profil in jeder.</p>
      {#key id}<Schreibfeld beschriftung="Kampagnenblatt: was nur hier gilt" text={stand.blatt.text} onfertig={(t) => sichere(() => speichereKigespraechsblatt(id, t))} />{/key}
      <Schreibfeld einzeilig beschriftung="Name" text={f.name} onfertig={(t) => sichere(() => speichereKigespraechsfigur(id, { ...f, name: t }))} />
      <Schreibfeld beschriftung="Profil: wer die Figur ist und wie sie spricht" text={f.profil} onfertig={(t) => sichere(() => speichereKigespraechsfigur(id, { ...f, profil: t }))} />
      <Auswahl beschriftung="Modell" moeglichkeiten={modellwahl} bind:wert={() => f.modell, (m) => void tu(() => sichere(() => speichereKigespraechsfigur(id, { ...f, modell: m })))} />
      <div class="zeile">
        <Knopf disabled={laeuft} onclick={liesEin}>Andere Figurdatei einlesen</Knopf>
        {#if vergisst}<span>Das ganze Gespräch dieser Kampagne vergessen? Das lässt sich nicht zurückholen.</span><Knopf art="gefahr" disabled={laeuft} onclick={() => void tu(() => sichere(() => vergissKigespraech(id))).then((ok) => ok && (vergisst = false))}>Ja, vergessen</Knopf><Knopf art="still" onclick={() => (vergisst = false)}>Nein</Knopf>
        {:else if gespraech.length}<Knopf art="still" onclick={() => (vergisst = true)}>Gespräch vergessen</Knopf>{/if}
      </div>
      <p class="leise">Eine neue Figurdatei ersetzt Name, Profil, Sprüche und Bilder. Ein ausgefülltes Kampagnenblatt und das Gespräch bleiben.</p>
    </div>
  </details>
{/if}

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
  ol {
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
