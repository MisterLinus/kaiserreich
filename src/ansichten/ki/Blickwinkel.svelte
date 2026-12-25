<script lang="ts">
  // „Blickwinkel“ (0.5.9): Vier Figuren sagen in je 4 bis 5 Sätzen ihre Meinung
  // zu einem Artikel. Erst steht da, was gelesen wird und was es höchstens
  // kostet. Gesendet wird nichts vor dem Klick, geändert wird hier nie etwas.
  import { onDestroy, onMount } from "svelte";
  import Artikelwahl from "../Artikelwahl.svelte";
  import Rueckfrage from "../Rueckfrage.svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import { dialogfokus } from "../../design/dialogfokus";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import {
    brichKiauftragAb, fehlertext, holeKiblickwinkel, ladeKiblickwinkel, ladeKiblickwinkelvorschau,
    type Kiblickwinkel, type Kiblickwinkelvorschau, type Kistimme, type Kiwunsch,
  } from "../../lib/kern";
  import { inDollar } from "../../lib/ki";
  import { figurname, spruch, spruecheVon } from "../../lib/kifigur";
  import { artikelseite } from "../../lib/wiki.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import { zeitpunkt } from "../../testversion/texte";
  import { auftragAus, rollenname, URTEILE } from "./blickwinkel";
  import Mitgeschickt from "./Mitgeschickt.svelte";
  import Profilkopf from "./Profilkopf.svelte";
  import { Profilliste } from "./profilliste.svelte";
  import { geheZu, GRUENDE, lausche, mehrzahl, modellname } from "./texte";

  let { bereich, kennung, titel, onschliessen, onauftrag }: {
    bereich: string;
    kennung: string;
    titel: string;
    onschliessen: () => void;
    /** Öffnet den gewohnten Auftragsdialog, schon ausgefüllt. */
    onauftrag: (wunsch: Partial<Kiwunsch>) => void;
  } = $props();
  const z = holeZustand();
  const profile = new Profilliste();
  const VERBUNDENE = 5;

  let runden = $state.raw<Kiblickwinkel[] | null>(null);
  let gezeigt = $state<string | null>(null);
  /** Hier wird gerade etwas Neues vorbereitet: eine Runde, oder die fehlenden Stimmen dieser. */
  let bereitet = $state<{ zu: string | null } | null>(null);
  let fehler = $state<string | null>(null);
  const runde = $derived(runden?.find((r) => r.id === gezeigt) ?? runden?.[0]);
  const fehlen = $derived(runde && !runde.laeuft ? runde.stimmen.filter((s) => s.stand !== "fertig").length : 0);

  async function lade() {
    try {
      runden = await ladeKiblickwinkel(bereich, kennung);
      if (!runden.length && !bereitet) bereite(null);
    } catch (f) {
      fehler = fehlertext(f);
    }
  }
  onMount(() => {
    void profile.lade();
    void lade();
    return lausche((n) => n.bereich === bereich && (n.id === runde?.id || runden?.some((r) => r.id === n.id)) && void lade());
  });

  // ---------- Vorschau ----------
  type Verbunden = { kennung: string; titel: string; grund: string };
  /** Zum Ankreuzen: was die App vorschlägt und was jemand dazugenommen hat. */
  let wahl = $state.raw<Verbunden[]>([]);
  /** Null heißt: noch der Vorschlag der App. */
  let dabei = $state.raw<string[] | null>(null);
  let vorschau = $state.raw<Kiblickwinkelvorschau | null>(null);
  let rechnet = $state(false);
  let startet = $state(false);
  let nummer = 0;
  onDestroy(() => (nummer = -1));

  function bereite(zu: string | null) {
    [bereitet, wahl, dabei, vorschau, fehler] = [{ zu }, [], null, null, null];
    void rechne();
  }
  const wunsch = () => ({ bereich, artikel: kennung, ...(dabei ? { dazu: dabei } : {}), ...(bereitet?.zu ? { zu: bereitet.zu } : {}) });
  async function rechne() {
    const meine = ++nummer;
    [rechnet, fehler] = [true, null];
    try {
      const v = await ladeKiblickwinkelvorschau(wunsch());
      if (meine !== nummer) return;
      vorschau = v;
      if (!dabei) {
        // Was dem Preis zum Opfer fiel, bleibt angekreuzt: Die Meldung nennt es.
        dabei = bereitet?.zu ? null : [...v.artikel.slice(1), ...v.ausgelassen].map((a) => a.kennung);
        wahl = v.angebot.map((a) => ({ ...a, grund: GRUENDE[a.grund] }));
      }
    } catch (f) {
      if (meine === nummer) [vorschau, fehler] = [null, fehlertext(f)];
    }
    if (meine === nummer) rechnet = false;
  }
  function nimm(k: string, an: boolean) {
    dabei = an ? [...(dabei ?? []), k] : (dabei ?? []).filter((x) => x !== k);
    void rechne();
  }
  function nimmDazu(a: { kennung: string; titel: string }) {
    if (!wahl.some((w) => w.kennung === a.kennung)) wahl = [...wahl, { kennung: a.kennung, titel: a.titel, grund: GRUENDE.gewaehlt }];
    nimm(a.kennung, true);
  }
  async function einholen() {
    if (!vorschau || startet) return;
    startet = true;
    fehler = null;
    try {
      gezeigt = await holeKiblickwinkel(wunsch(), vorschau.abdruck);
      bereitet = null;
      await lade();
    } catch (f) {
      const warum = fehlertext(f);
      // Hat sich seit der Vorschau etwas geändert, steht gleich die neue da.
      await rechne();
      fehler = warum;
    }
    startet = false;
  }

  // ---------- Die Karten ----------
  let bricht = $state(false);
  let fragtAbbruch = $state(false);
  async function brichAb(id: string) {
    [fragtAbbruch, bricht, fehler] = [false, true, null];
    try {
      await brichKiauftragAb(id);
    } catch (f) {
      fehler = fehlertext(f);
      bricht = false;
    }
    await lade();
  }
  $effect(() => {
    if (!runde?.laeuft) [bricht, fragtAbbruch] = [false, false];
  });
  const kosten = (r: Kiblickwinkel) => r.stimmen.reduce((n, s) => n + s.kosten, 0);
  const geheim = (r: Kiblickwinkel) => r.gelesen.some((g) => g.geheim);
  /** Nacheinander: Die erste offene ist gerade dran. */
  const dran = (r: Kiblickwinkel, s: Kistimme) => r.laeuft && r.stimmen.find((x) => x.stand === "offen") === s;
  const name = (s: Kistimme) => {
    const p = profile.mit(s.profil);
    return p ? figurname(p.profil) : rollenname(s.profil);
  };
</script>

<div class="hintergrund" use:dialogfokus={() => !startet && onschliessen()}>
  <div class="fenster" role="dialog" aria-modal="true" aria-labelledby="blickwinkel-titel">
    <h2 id="blickwinkel-titel">Blickwinkel: {titel}</h2>
    {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}

    {#if bereitet}
      <p>
        {#if bereitet.zu}Gefragt wird nur, wer noch fehlt. Gelesen werden dieselben Artikel wie vorher.
        {:else}Vier Figuren lesen den Artikel und bis zu {VERBUNDENE} verbundene und sagen in 4 bis 5 Sätzen ihre Meinung. Am Artikel ändert sich dabei nichts.{/if}
      </p>
      {#if !bereitet.zu && dabei}
        <fieldset>
          <legend>Verbundene Artikel, {dabei.length} von höchstens {VERBUNDENE}</legend>
          {#each wahl as w (w.kennung)}
            {@const an = dabei.includes(w.kennung)}
            <label class="zeile">
              <input type="checkbox" checked={an} disabled={startet || (!an && dabei.length >= VERBUNDENE)} onchange={(e) => nimm(w.kennung, e.currentTarget.checked)} />
              <span>{w.titel}</span> <span class="leise">{w.grund}</span>
            </label>
          {:else}
            <p class="leise">Zu diesem Artikel findet die App keine verbundenen.</p>
          {/each}
        </fieldset>
        {#if dabei.length < VERBUNDENE}
          <Artikelwahl {bereich} beschriftung="Anderen Artikel dazunehmen" platzhalter="Anderen Artikel dazunehmen …" ohne={[kennung, ...dabei]} onwahl={nimmDazu} />
        {/if}
      {/if}
      <div class="stand" aria-live="polite" class:blass={rechnet}>
        {#if vorschau}
          <Mitgeschickt titel={`Gelesen ${vorschau.artikel.length === 1 ? "wird" : "werden"} ${mehrzahl(vorschau.artikel.length, "Artikel", "Artikel")}${vorschau.mit_bild ? " und das Titelbild" : ""}`} artikel={vorschau.artikel} ausgelassen={vorschau.ausgelassen} entscheidungen={vorschau.entscheidungen} />
          {#if vorschau.mit_geheimem}<Hinweis art="info" ruhig>Die Figuren lesen Geheimes mit. Ihre Antworten können es verraten und bleiben nur bei dir.</Hinweis>{/if}
          <p><strong>Höchstens {inDollar(vorschau.hoechstens)}</strong> bei Claude ({modellname(vorschau.modell)}).</p>
          {#if vorschau.hindernis}<Hinweis art="warnung">{vorschau.hindernis}</Hinweis>{/if}
        {:else if rechnet}
          <p class="leise">Stellt die Artikel zusammen …</p>
        {/if}
      </div>
      <div class="reihe">
        <Knopf art="haupt" disabled={!vorschau || !!vorschau.hindernis || rechnet || startet} onclick={einholen}>{startet ? "Startet …" : "Einholen"}</Knopf>
        {#if runden?.length}<Knopf art="still" disabled={startet} onclick={() => ((bereitet = null), (fehler = null))}>Zurück</Knopf>{/if}
        <Knopf art="still" disabled={startet} onclick={onschliessen}>Schließen</Knopf>
      </div>
    {:else if runde && runden}
      {#if runden.length > 1}
        <Auswahl nebenbei beschriftung="Eingeholt am" bind:wert={() => runde.id, (id) => (gezeigt = id)} moeglichkeiten={runden.map((r) => ({ wert: r.id, anzeige: zeitpunkt(r.wann) }))} />
      {/if}
      <p class="leise" role="status">
        {#if runde.laeuft}Die Figuren antworten nacheinander. Du kannst das Fenster schließen, das Ergebnis bleibt am Artikel.
        {:else}Eingeholt am {zeitpunkt(runde.wann)} für {inDollar(kosten(runde))} von {modellname(runde.modell)}.{/if}
      </p>
      {#if runde.geaendert}<Hinweis art="info" ruhig>Der Artikel hat sich seitdem geändert. Die Meinungen gelten der alten Fassung.</Hinweis>{/if}
      {#if geheim(runde)}<Hinweis art="info" ruhig>Gelesen wurde auch Geheimes. Zeig die Antworten keinem Spieler.</Hinweis>{/if}
      <div class="karten">
        {#each runde.stimmen as s (s.profil)}
          {@const p = profile.mit(s.profil)}
          {@const ausruf = p && s.urteil === "bedenken" && spruecheVon(p.profil.figur, "bedenken").length ? spruch(p.profil, "bedenken", { artikel: titel }, `blickwinkel/${runde.id}`) : null}
          <article aria-label={`${name(s)}, ${rollenname(s.profil)}`} style:--profilfarbe={p?.profil.figur.farbe}>
            <header>
              <Profilkopf von={p} lage={s.urteil && URTEILE[s.urteil].lage} />
              <div>
                <h3>{name(s)}</h3>
                <span class="leise">{rollenname(s.profil)}</span>
              </div>
              {#if s.urteil}<span class="marke" data-urteil={s.urteil}>{URTEILE[s.urteil].name}</span>{/if}
            </header>
            {#if s.stand === "fertig"}
              {#if ausruf}<p class="ausruf">{ausruf}</p>{/if}
              <p>{s.saetze.join(" ")}</p>
              {#if s.belege.length}
                <details>
                  <summary>{mehrzahl(s.belege.length, "Fundstelle", "Fundstellen")}</summary>
                  <ul>
                    {#each s.belege as b, i (i)}
                      <li>
                        <q>{b.zitat}</q>
                        <span class="leise">
                          <a href="#{artikelseite(bereich, b.artikel)}" data-artikel={b.artikel} onclick={(e) => (geheZu(z, bereich, b.artikel, e), onschliessen())}>{b.titel}</a>{b.geheim ? ", geheim" : ""}
                        </span>
                        {b.was}
                      </li>
                    {/each}
                  </ul>
                </details>
              {:else if s.urteil !== "traegt"}
                <p class="leise">Ohne Beleg: Keine Fundstelle ließ sich im Artikel wiederfinden. Nimm dieses Urteil mit Vorsicht.</p>
              {/if}
              {#if s.verworfen && s.belege.length}<p class="leise">{mehrzahl(s.verworfen, "Fundstelle stand", "Fundstellen standen")} nicht wörtlich im Artikel und {s.verworfen === 1 ? "fehlt" : "fehlen"} hier.</p>{/if}
              {#if s.urteil !== "traegt"}
                <Knopf art="still" aria-label={`Auftrag aus der Antwort von ${name(s)} machen`} onclick={() => onauftrag(auftragAus(s, kennung))}>Auftrag daraus machen …</Knopf>
              {/if}
            {:else if s.stand === "gescheitert"}
              <Hinweis art="warnung" ruhig>{s.meldung}</Hinweis>
            {:else}
              <p class="leise">{dran(runde, s) ? "Liest gerade …" : runde.laeuft ? "Kommt noch dran." : "Unterbrochen, bevor eine Antwort da war."}</p>
            {/if}
          </article>
        {/each}
      </div>
      <details class="gelesen"><summary>Was gelesen wurde</summary><Mitgeschickt titel={`${mehrzahl(runde.gelesen.length, "Artikel", "Artikel")}${runde.mit_bild ? " und das Titelbild" : ""}`} artikel={runde.gelesen} ausgelassen={runde.ausgelassen} /></details>
      <p class="leise">Hinter allen vier steht dasselbe Claude. Sind sie sich einig, ist das kein Beweis.</p>
      <div class="reihe">
        {#if runde.laeuft}<Knopf disabled={bricht} onclick={() => (fragtAbbruch = true)}>{bricht ? "Wird abgebrochen …" : "Abbrechen"}</Knopf>
        {:else}
          {#if fehlen}<Knopf art="haupt" disabled={runde.geaendert} onclick={() => bereite(runde.id)}>{fehlen === 1 ? "Fehlende Antwort" : `${fehlen} fehlende Antworten`} nachholen …</Knopf>{/if}
          <Knopf art={fehlen ? "still" : "haupt"} onclick={() => bereite(null)}>Neu einholen …</Knopf>
        {/if}
        <Knopf art="still" onclick={onschliessen}>Schließen</Knopf>
      </div>
    {:else}
      {#if !fehler}<p class="leise">Lädt …</p>{/if}
      <div class="reihe"><Knopf art="still" onclick={onschliessen}>Schließen</Knopf></div>
    {/if}
  </div>
</div>

{#if fragtAbbruch && runde}
  <Rueckfrage
    titel="Einholen abbrechen?"
    text="Eine Figur antwortet gerade. Brichst du ab, zählt für ihre Antwort vorsichtshalber der Höchstpreis. Fertige Antworten bleiben, die übrigen kannst du später nachholen."
    knopf="Trotzdem abbrechen"
    nein="Weiterlaufen lassen"
    gefahr
    onja={() => void brichAb(runde.id)}
    onnein={() => (fragtAbbruch = false)}
  />
{/if}

<style>
  .hintergrund {
    position: fixed;
    inset: var(--testband) 0 0 0;
    z-index: 60;
    display: grid;
    place-items: center;
    padding: var(--abstand-4);
    background: color-mix(in srgb, var(--flaeche-0) 60%, transparent);
  }
  .fenster {
    width: min(64rem, 100%);
    max-height: 100%;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    padding: var(--abstand-5);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  h2,
  h3,
  p {
    margin: 0;
  }
  h3 {
    font-size: var(--text-gross, 1.1rem);
  }
  fieldset {
    margin: 0;
    padding: var(--abstand-2) var(--abstand-3);
    max-height: 16rem;
    overflow: auto;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .zeile {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .stand,
  article {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .stand {
    min-height: 5rem;
  }
  .blass {
    opacity: 0.6;
  }
  .karten {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(24rem, 100%), 1fr));
    gap: var(--abstand-3);
  }
  article {
    align-items: flex-start;
    padding: var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-left: 4px solid var(--profilfarbe, var(--rand));
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--abstand-3);
    width: 100%;
  }
  header > div {
    flex: 1;
    min-width: 0;
  }
  header :global(.kopf) {
    width: 4.5rem;
    height: 4.5rem;
  }
  .marke {
    padding: var(--abstand-1) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-3);
    white-space: nowrap;
  }
  .marke[data-urteil="bedenken"] {
    border-color: currentColor;
    font-weight: 700;
  }
  .ausruf {
    font-style: italic;
  }
  summary {
    cursor: pointer;
  }
  ul {
    display: grid;
    gap: var(--abstand-2);
    margin: var(--abstand-2) 0 0;
    padding-left: var(--abstand-5);
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
</style>
