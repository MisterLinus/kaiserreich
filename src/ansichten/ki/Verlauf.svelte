<script lang="ts">
  // Was aus Vorschlägen der KI in Artikeln steht, mit „Zurücknehmen“ (0.5.0,
  // Schritt 4). Eine Frist gibt es nicht. Hat jemand die Stelle inzwischen
  // geändert, schreibt die App nichts und zeigt beide Fassungen. Darüber steht
  // der Prüfstand: was wann geprüft wurde (Schritt 5).
  import { tick, untrack } from "svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { fehlertext, ladeKiprotokoll, ladeKipruefstand, nimmKiaenderungZurueck, type Kiprotokollzeile, type Kipruefstand, type Kiruecknahme } from "../../lib/kern";
  import { artikelseite, kiseite, stosseTextAn } from "../../lib/wiki.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import { zeitpunkt } from "../../testversion/texte";
  import Profilkopf from "./Profilkopf.svelte";
  import { Profilliste } from "./profilliste.svelte";
  import { geheZu, lausche, modellname } from "./texte";
  import Vergleich from "./Vergleich.svelte";
  import { beimZurueckkommen } from "./zurueck.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();

  let zeilen = $state.raw<Kiprotokollzeile[] | null>(null);
  let unlesbar = $state.raw<string[]>([]);
  let fehler = $state<string | null>(null);
  let geprueft = $state.raw<Kipruefstand[] | null>(null);
  let prueffehler = $state<string | null>(null);
  let laeuft = $state<string | null>(null);
  /** Was der Kern zu einer Zeile geantwortet hat, die noch nicht zurückgenommen ist. */
  let antwort = $state.raw<{ id: string; a: Exclude<Kiruecknahme, { art: "zurueckgenommen" }> } | null>(null);
  let zeilenfehler = $state.raw<{ id: string; text: string } | null>(null);
  let runde = 0;
  const profile = new Profilliste();
  untrack(() => void profile.lade());

  async function lade(b: string) {
    const meine = ++runde;
    // Scheitert der Prüfstand, bleibt das Zurücknehmen trotzdem erreichbar.
    void ladePruefstand(b, meine);
    try {
      const neu = await ladeKiprotokoll(b);
      if (meine === runde) [zeilen, unlesbar, fehler] = [neu.zeilen, neu.unlesbar, null];
    } catch (f) {
      if (meine === runde) fehler = fehlertext(f);
    }
  }
  async function ladePruefstand(b: string, meine: number) {
    try {
      const neu = await ladeKipruefstand(b);
      // Seitdem Geändertes zuerst, sonst das zuletzt Geprüfte.
      if (meine === runde) [geprueft, prueffehler] = [[...neu].sort((x, y) => Number(x.aktuell) - Number(y.aktuell) || Date.parse(y.wann) - Date.parse(x.wann)), null];
    } catch (f) {
      if (meine === runde) prueffehler = fehlertext(f);
    }
  }
  const geaendert = $derived(geprueft?.filter((p) => !p.aktuell).length ?? 0);
  $effect(() => {
    const b = bereich;
    untrack(() => {
      zeilen = null;
      geprueft = null;
      prueffehler = null;
      antwort = null;
      zeilenfehler = null;
      void lade(b);
    });
    return lausche((n) => {
      if (n.bereich === b) void lade(b);
    });
  });
  // Wer aus dem Editor in diesen Tab zurückkommt, sieht den neuen Stand.
  beimZurueckkommen(() => (void lade(bereich), void profile.lade()));

  let liste = $state<HTMLElement>();
  /** Der gedrückte Knopf ist weg. Wer schon woanders ist, bleibt dort. */
  async function fokus(id: string) {
    await tick();
    const [hier, zeile] = [document.activeElement, liste?.querySelector<HTMLElement>(`[data-eintrag="${id}"]`)];
    if (!hier || hier === document.body || zeile?.contains(hier)) zeile?.focus();
  }
  function schliesse(id: string) {
    antwort = null;
    void fokus(id);
  }

  async function nimmZurueck(e: Kiprotokollzeile, bestaetigt = false) {
    if (laeuft) return;
    const b = bereich;
    laeuft = e.id;
    antwort = null;
    zeilenfehler = null;
    try {
      const a = await nimmKiaenderungZurueck(b, e.id, bestaetigt);
      if (a.art === "zurueckgenommen") {
        // Ein schon offener Tab mit dem Artikel lädt neu.
        stosseTextAn(b, e.artikel);
        z.melde("Die alte Fassung steht wieder da.");
      } else antwort = { id: e.id, a };
    } catch (f) {
      zeilenfehler = { id: e.id, text: fehlertext(f) };
    } finally {
      laeuft = null;
    }
    await lade(bereich);
    if (antwort?.id !== e.id) void fokus(e.id);
  }
  const stand = (e: Kiprotokollzeile) =>
    e.zurueckgenommen ? `Zurückgenommen am ${zeitpunkt(e.zurueckgenommen)}` : { angenommen: "Angenommen", geaendert: "Seitdem geändert", nicht_geschehen: "Nicht geschehen" }[e.lage];
  const hinsehen = (e: HTMLElement) => e.focus();
</script>

<div class="kopf">
  <h1>KI-Verlauf</h1>
  <Knopf art="still" data-seite={kiseite(bereich, "auftraege")} onclick={() => z.flaeche.zeige(kiseite(bereich, "auftraege"))}>Alle Aufträge</Knopf>
</div>

{#snippet zumBericht(akte: string, name?: string)}
  {@const seite = kiseite(bereich, `bericht-${akte}`)}
  <a href="#{seite}" data-seite={seite} aria-label={name} onclick={(ev) => (ev.preventDefault(), z.flaeche.zeige(seite))}>Zum Bericht</a>
{/snippet}

{#if prueffehler}<Hinweis art="fehler">Der Prüfstand lässt sich nicht laden. {prueffehler}</Hinweis>{/if}
{#if geprueft?.length}
  <details class="pruefstand" data-welt={bereich}>
    <summary>Prüfstand: {geprueft.length} Artikel geprüft, {geaendert ? `${geaendert} seitdem geändert` : "alle seitdem unverändert"}</summary>
    <ul>
      {#each geprueft as p (p.artikel)}
        <li>
          <strong><a href="#{artikelseite(bereich, p.artikel)}" data-artikel={p.artikel} onclick={(ev) => geheZu(z, bereich, p.artikel, ev)}>{p.titel}</a></strong>
          <p>Geprüft am {zeitpunkt(p.wann)}. {p.aktuell ? "Seitdem unverändert." : "Seitdem geändert."}</p>
          <p class="leise">{modellname(p.modell)}. {@render zumBericht(p.akte, `Zum Bericht der Prüfung von „${p.titel}“`)}</p>
        </li>
      {/each}
    </ul>
  </details>
{:else if geprueft && !prueffehler}
  <p class="leise">Prüfstand: Noch kein Artikel geprüft.</p>
{/if}

{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
{#if unlesbar.length}
  <Hinweis art="warnung" ruhig>Diese Einträge lassen sich nicht lesen und deshalb nicht zurücknehmen: {unlesbar.join(", ")}. Im Bericht steht ihr Vorschlag nicht als angenommen.</Hinweis>
{/if}
{#if zeilen?.length}
  <ul data-welt={bereich} bind:this={liste}>
    {#each zeilen as e (e.id)}
      {@const offen = antwort?.id === e.id ? antwort.a : null}
      <li data-eintrag={e.id} tabindex="-1">
        <div class="reihe">
          <Profilkopf von={profile.genannt(e.profil_name)} />
          <strong><a href="#{artikelseite(bereich, e.artikel)}" data-artikel={e.artikel} onclick={(ev) => geheZu(z, bereich, e.artikel, ev, e.absatz)}>{e.titel}</a></strong>
          <span class="marke">{stand(e)}</span>
          {#if !e.zurueckgenommen && e.lage !== "nicht_geschehen" && !offen}
            <Knopf disabled={laeuft !== null} onclick={() => nimmZurueck(e)} aria-label={`Änderung an „${e.titel}“ vom ${zeitpunkt(e.wann)} zurücknehmen`}>{laeuft === e.id ? "Wird zurückgenommen …" : "Zurücknehmen"}</Knopf>
          {/if}
        </div>
        <p class="leise">
          {zeitpunkt(e.wann)}, {e.profil_name}, {modellname(e.modell)}{e.bearbeitet ? ", von dir bearbeitet" : ""}{e.neuigkeit ? ", als Neuigkeit gezeigt" : ""}.
          {@render zumBericht(e.akte)}
        </p>
        {#if e.lage === "nicht_geschehen" && !e.zurueckgenommen}<p>Die App endete, bevor der Artikel geschrieben war. Dort steht noch die alte Fassung.</p>{/if}
        {#if zeilenfehler?.id === e.id}<Hinweis art="fehler">{zeilenfehler.text}</Hinweis>{/if}
        {#if offen}
          <div class="frage" role="group" aria-label="Rückfrage" tabindex="-1" use:hinsehen>
            {#if offen.art === "nachfragen"}
              {@const worte = offen.verdacht.map((v) => `„${v.wort}“`)}
              {#if worte.length}<Hinweis art="warnung" ruhig>Die alte Fassung nennt {worte.join(", ")}. {worte.length === 1 ? "Das ist" : "Sie sind"} inzwischen geheim, die Stelle ist offen.</Hinweis>{/if}
              {#if offen.unvollstaendig}<Hinweis art="warnung" ruhig>In der Welt, im Archiv oder beim Bericht ist eine Datei beschädigt oder doppelt. Ob die alte Fassung {worte.length ? "noch mehr" : "etwas"} Geheimes nennt, kann die App deshalb nicht sicher sagen. Die Stelle ist offen.</Hinweis>{/if}
              <Vergleich links={{ name: "Steht jetzt da", text: offen.neu }} rechts={{ name: "Alte Fassung", text: offen.alt }} verdacht={offen.verdacht} />
              <div class="reihe">
                <Knopf art="gefahr" disabled={laeuft !== null} onclick={() => nimmZurueck(e, true)}>Trotzdem zurücknehmen</Knopf>
                <Knopf art="still" onclick={() => schliesse(e.id)}>Abbrechen</Knopf>
              </div>
            {:else}
              <Hinweis art="info" ruhig>
                {offen.jetzt === offen.neu ? "Der Text ist noch der angenommene, aber wer die Stelle sieht, hat sich seit dem Annehmen geändert." : "Die Stelle hat sich seit dem Annehmen geändert."} Es wurde nichts überschrieben. Hier sind beide Fassungen.
              </Hinweis>
              <Vergleich links={{ name: "Steht jetzt da", text: offen.jetzt ?? "Diese Stelle gibt es nicht mehr." }} rechts={{ name: "Alte Fassung", text: offen.alt }} />
              <div><Knopf art="still" onclick={() => schliesse(e.id)}>Schließen</Knopf></div>
            {/if}
          </div>
        {:else}
          <details>
            <summary>Beide Fassungen</summary>
            <Vergleich links={{ name: "Vorher", text: e.alt }} rechts={{ name: "Angenommen", text: e.neu }} />
          </details>
        {/if}
      </li>
    {/each}
  </ul>
{:else if zeilen && !unlesbar.length}
  <p>Noch ist nichts angenommen. Was du in einem Bericht annimmst, steht dann hier und lässt sich zurücknehmen.</p>
{:else if !zeilen && !fehler}
  <p role="status">Der Verlauf wird geladen …</p>
{/if}

<style>
  .kopf,
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .kopf {
    justify-content: space-between;
  }
  .reihe strong {
    margin-right: auto;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  li,
  .frage {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  li {
    padding: var(--abstand-3) var(--abstand-4);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
  }
  li p {
    margin: 0;
  }
  .pruefstand {
    margin-bottom: var(--abstand-4);
  }
  .pruefstand ul {
    margin-top: var(--abstand-2);
  }
  summary {
    cursor: pointer;
  }
  .marke {
    padding: 0 var(--abstand-2);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-3);
    font-size: var(--text-klein);
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
