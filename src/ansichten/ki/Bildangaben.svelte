<script lang="ts">
  // Angenommene Beschreibungen und Schlagworte zu Bildern (0.5.0, Schritt 6).
  // Nur für die Spielleitung: Eine Beschreibung kann Geheimes verraten.
  import { tick, untrack } from "svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { dateiUrl, entferneKibildangabe, fehlerart, fehlertext, ladeKibildangaben, legeKibildangabenBeiseite, type Kibildangabenzeile } from "../../lib/kern";
  import { artikelseite, kiseite } from "../../lib/wiki.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import { zeitpunkt } from "../../testversion/texte";
  import Rueckfrage from "../Rueckfrage.svelte";
  import { geheZu, lausche, modellname } from "./texte";
  import { beimZurueckkommen } from "./zurueck.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();

  let zeilen = $state.raw<Kibildangabenzeile[] | null>(null);
  let fehler = $state<string | null>(null);
  /** Die Datei selbst ist hin. Dann hilft nur, sie beiseitezulegen. */
  let beschaedigt = $state(false);
  let frage = $state.raw<Kibildangabenzeile | "datei" | null>(null);
  let titel = $state<HTMLElement>();
  let reihe = $state<HTMLElement>();
  let laeuft = $state(false);
  let runde = 0;

  /** Ob es geklappt hat. Eine ältere Antwort, die noch unterwegs ist, zählt nicht mehr. */
  async function zeige(was: Promise<Kibildangabenzeile[]>): Promise<boolean> {
    const meine = ++runde;
    try {
      const neu = await was;
      if (meine === runde) [zeilen, fehler, beschaedigt] = [neu, null, false];
      return true;
    } catch (f) {
      if (meine !== runde) return false;
      beschaedigt = fehlerart(f) === "bildangaben_beschaedigt";
      if (beschaedigt) zeilen = null;
      fehler = beschaedigt ? "Die Datei mit den Bildangaben ist beschädigt. Lege sie beiseite, dann kannst du wieder Beschreibungen annehmen." : fehlertext(f);
      return false;
    }
  }
  const lade = (b: string) => zeige(ladeKibildangaben(b));
  $effect(() => {
    const b = bereich;
    untrack(() => {
      [zeilen, fehler, beschaedigt] = [null, null, false];
      void lade(b);
    });
    return lausche((n) => {
      if (n.bereich === b) void lade(b);
    });
  });
  beimZurueckkommen(() => void lade(bereich));

  async function entferne(a: Kibildangabenzeile) {
    frage = null;
    if (laeuft) return;
    laeuft = true;
    const platz = zeilen?.findIndex((x) => x.pfad === a.pfad) ?? 0;
    const weg = await zeige(entferneKibildangabe(bereich, a.pfad));
    laeuft = false;
    // Der gedrückte Knopf ist weg. Weiter geht es beim nächsten Bild.
    await tick();
    const da = [...(reihe?.querySelectorAll<HTMLElement>("h2") ?? [])];
    (weg ? (da[Math.min(platz, da.length - 1)] ?? titel) : titel)?.focus();
  }
  async function legeBeiseite() {
    frage = null;
    if (laeuft) return;
    laeuft = true;
    if (await zeige(legeKibildangabenBeiseite(bereich))) z.melde("Die beschädigte Datei liegt jetzt daneben. Neue Angaben gehen wieder.");
    laeuft = false;
    await tick();
    titel?.focus();
  }
  const dateiname = (pfad: string) => pfad.split("/").at(-1) ?? pfad;
</script>

<h1 tabindex="-1" bind:this={titel}>KI-Bildangaben</h1>
<p class="leise">Das siehst nur du. Spieler bekommen diese Angaben nie, auch nicht zu Bildern in offenen Artikeln.</p>
{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
{#if beschaedigt}<div><Knopf disabled={laeuft} onclick={() => (frage = "datei")}>Datei beiseitelegen</Knopf></div>{/if}
{#if zeilen}
  {#if zeilen.length}
    <ul data-welt={bereich} bind:this={reihe}>
      {#each zeilen as a (a.pfad)}
        <li>
          <img src={dateiUrl(a.datei, 480)} alt="" loading="lazy" />
          <div class="angaben">
            <h2 tabindex="-1">{dateiname(a.pfad)}</h2>
            {#if a.ausgetauscht}<Hinweis art="warnung" ruhig>Das Bild wurde seitdem ausgetauscht. Die Angaben beschreiben noch das alte.</Hinweis>{/if}
            <p class="text">{a.beschreibung}</p>
            {#if a.schlagworte.length}<p>Schlagworte: {a.schlagworte.join(", ")}</p>{/if}
            {#if a.artikel.length}
              <p>Zeigt: {#each a.artikel as x, i (x.kennung)}{i ? ", " : ""}<a href="#{artikelseite(bereich, x.kennung)}" data-artikel={x.kennung} onclick={(e) => geheZu(z, bereich, x.kennung, e)}>{x.titel}</a>{/each}</p>
            {/if}
            <p class="leise">{a.modell ? `Von ${modellname(a.modell)}, angenommen` : "Angenommen"} am {zeitpunkt(a.geaendert)}</p>
            <div class="reihe">
              {#if a.akte}{@const s = kiseite(bereich, `bericht-${a.akte}`)}<Knopf art="still" data-seite={s} aria-label={`Bericht zu „${dateiname(a.pfad)}“ öffnen`} onclick={() => z.flaeche.zeige(s)}>Im Bericht bearbeiten</Knopf>{/if}
              <Knopf art="still" disabled={laeuft} aria-label={`Angaben zu „${dateiname(a.pfad)}“ entfernen`} onclick={() => (frage = a)}>Entfernen</Knopf>
            </div>
          </div>
        </li>
      {/each}
    </ul>
  {:else}
    <p>Noch gibt es keine Angaben.</p>
    <p class="leise">Lass die Bilder eines Artikels beschreiben: im Menü „…“ mit „KI-Auftrag …“ und dem Profil „Bildarchivar“.</p>
  {/if}
{:else if !fehler}
  <p role="status">Die Angaben werden geladen …</p>
{/if}

{#if frage === "datei"}
  <Rueckfrage titel="Beschädigte Datei beiseitelegen?" text="Die App hebt sie im selben Ordner auf und beginnt eine leere. Was hier stand, ist dann nicht mehr zu sehen, außer dein anderes Gerät hat es noch. In den Berichten kannst du Beschreibungen neu annehmen." knopf="Beiseitelegen" gefahr onja={() => void legeBeiseite()} onnein={() => (frage = null)} />
{:else if frage}
  {@const a = frage}
  <Rueckfrage titel={`Angaben zu „${dateiname(a.pfad)}“ entfernen?`} text="Beschreibung und Schlagworte sind danach hier weg. Das Bild bleibt." knopf="Entfernen" gefahr onja={() => void entferne(a)} onnein={() => (frage = null)} />
{/if}

<style>
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  li,
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-4);
  }
  li {
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  img {
    width: 14rem;
    max-width: 100%;
    max-height: 14rem;
    object-fit: contain;
  }
  .angaben {
    flex: 1 1 18rem;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    min-width: 0;
  }
  h2,
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  h2 {
    font-size: var(--text-normal);
  }
  .text {
    white-space: pre-line;
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
