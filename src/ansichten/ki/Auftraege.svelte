<script lang="ts">
  // Die laufenden und abgeschlossenen Aufträge eines Arbeitsbereichs (0.5.0,
  // Schritt 3).
  import { untrack } from "svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { brichKiauftragAb, fehlertext, ladeKiauftraege, type Kiauftragsliste, type Kilaufend } from "../../lib/kern";
  import { inDollar } from "../../lib/ki";
  import { kiseite } from "../../lib/wiki.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import { groesse, zeitpunkt } from "../../testversion/texte";
  import Rueckfrage from "../Rueckfrage.svelte";
  import Profilkopf from "./Profilkopf.svelte";
  import { Profilliste } from "./profilliste.svelte";
  import { anderswosatz, auftragsname, lausche, mehrzahl, modellname, STAENDE, STUFEN, unterbrochensatz } from "./texte";
  import { beimZurueckkommen } from "./zurueck.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();

  let liste = $state.raw<Kiauftragsliste | null>(null);
  let fehler = $state<string | null>(null);
  let abbruchfehler = $state<string | null>(null);
  /** Der Auftrag, bei dem gerade nachgefragt wird. */
  let frage = $state<Kilaufend | null>(null);
  /** Wo schon abgebrochen wird. Hakt danach die Platte, geht es um etwas Neues. */
  let bricht = $state<Record<string, "lauf" | "platte">>({});
  let runde = 0;
  const profile = new Profilliste();
  untrack(() => void profile.lade());

  async function lade(b: string) {
    const meine = ++runde;
    try {
      const neu = await ladeKiauftraege(b);
      if (meine !== runde) return;
      liste = neu;
      fehler = null;
      // Ist er inzwischen zu Ende, gibt es nichts mehr zu fragen.
      if (frage && !neu?.laufend.some((l) => l.id === frage?.id && l.stufe === frage?.stufe)) frage = null;
      bricht = Object.fromEntries(Object.entries(bricht).filter(([id]) => neu?.laufend.some((l) => l.id === id)));
    } catch (f) {
      if (meine === runde) fehler = fehlertext(f);
    }
  }
  $effect(() => {
    const b = bereich;
    untrack(() => {
      liste = null;
      void lade(b);
    });
    return lausche((n) => {
      if (n.bereich === b || n.id === "messung") void lade(b);
    });
  });

  // Wer in diesen Tab zurückkommt, sieht den neuen Stand.
  beimZurueckkommen(() => (void lade(bereich), void profile.lade()));
  /** Gezählt hat der Kern, wie für die Zahl in der Seitenleiste. */
  const offen = $derived(liste?.akten.reduce((n, a) => n + a.offen, 0) ?? 0);

  const hakt = (l: Kilaufend) => l.stufe === "wartet_auf_platte";
  const womit = (l: Kilaufend) => (hakt(l) ? "platte" : "lauf");

  async function brichAb(l: Kilaufend) {
    frage = null;
    abbruchfehler = null;
    bricht[l.id] = womit(l);
    try {
      await brichKiauftragAb(l.id);
    } catch (f) {
      abbruchfehler = fehlertext(f);
      delete bricht[l.id];
    }
    await lade(bereich);
  }
  const klickAb = (l: Kilaufend) => (l.stufe === "unterwegs" || hakt(l) ? (frage = l) : void brichAb(l));
  const oeffne = (id: string) => z.flaeche.zeige(kiseite(bereich, `bericht-${id}`));
</script>

<div class="kopf">
  <h1>KI-Aufträge</h1>
  <div class="reihe">
    <Knopf art="still" data-seite={kiseite(bereich, "posteingang")} onclick={() => z.flaeche.zeige(kiseite(bereich, "posteingang"))}>Posteingang{offen ? `: ${offen} offen` : ""}</Knopf>
    <Knopf art="still" data-seite={kiseite(bereich, "verlauf")} onclick={() => z.flaeche.zeige(kiseite(bereich, "verlauf"))}>Verlauf</Knopf>
    {#if z.info?.ki}<Knopf art="still" onclick={() => z.oeffneEinstellungen("messung")}>Zur Messung</Knopf>{/if}
  </div>
</div>

{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
{#if abbruchfehler}<Hinweis art="fehler">{abbruchfehler}</Hinweis>{/if}
{#if liste}
  {#if liste.laufend.length}
    <section aria-labelledby="kilaufend">
      <h2 id="kilaufend">Laufen gerade</h2>
      <ul>
        {#each liste.laufend as l (l.id)}
          <li>
            <div class="reihe">
              {#if l.id !== "messung"}<Profilkopf von={profile.mit(l.profil)} />{/if}
              <strong>{l.id === "messung" ? "Messung an der erfundenen Welt" : auftragsname(l)}</strong>
              <div class="paar">
                <span class="marke">{STUFEN[l.stufe]}</span>
                {#if l.stufe !== "wartet_auf_anmeldung"}
                  {@const schon = bricht[l.id] === womit(l)}
                  <Knopf art="still" onclick={() => klickAb(l)} disabled={schon} aria-label={`${l.id === "messung" ? "Messung" : l.titel || auftragsname(l)} ${hakt(l) ? "aufgeben" : "abbrechen"}`}
                    >{hakt(l) ? (schon ? "Wird aufgegeben …" : "Aufgeben") : schon ? "Wird abgebrochen …" : "Abbrechen"}</Knopf
                  >
                {/if}
              </div>
            </div>
            {#if hakt(l)}<p>Der Bericht ist bezahlt und wartet im Speicher. Mach Platz auf der Platte oder schließe, was die Datei sperrt. Die App versucht es weiter, solange sie offen ist.</p>{/if}
          </li>
        {/each}
      </ul>
    </section>
  {/if}

  {#if liste.akten.some((a) => a.stand !== "begonnen")}
    <section aria-labelledby="kiberichte">
      <h2 id="kiberichte">Berichte</h2>
      <ul>
        {#each liste.akten.filter((a) => a.stand !== "begonnen") as a (a.id)}
          <li>
            <div class="reihe">
              <Profilkopf von={profile.mit(a.profil)} />
              <strong>{auftragsname(a)}</strong>
              <div class="paar">
                <span class="marke">{STAENDE[a.stand]}</span>
                <Knopf art="still" data-seite={kiseite(bereich, `bericht-${a.id}`)} onclick={() => oeffne(a.id)} aria-label={`Bericht${a.titel ? ` zu ${a.titel}` : a.auszug ? ` „${a.auszug}“` : ""} öffnen`}>Öffnen</Knopf>
              </div>
            </div>
            <p class="leise">
              {a.profil_name}, {modellname(a.modell)}, {zeitpunkt(a.begonnen)}{a.kosten !== null ? `, ${inDollar(a.kosten)}` : ""}{a.stand === "fertig" ? `. ${a.offen ? `${a.offen} offen` : "Nichts offen"}${a.zurueckgestellt ? `, ${a.zurueckgestellt} zurückgestellt` : ""}.` : ""}
            </p>
            {#if a.stand === "unterbrochen"}<p class="leise">{unterbrochensatz(a.geraet, a.hoechstpreis)}</p>{:else if a.stand === "anderswo"}<p class="leise">{anderswosatz(a.geraet)}</p>{/if}
            {#if a.meldung}<p>{a.meldung}</p>{/if}
          </li>
        {/each}
      </ul>
    </section>
  {/if}

  {#if !liste.laufend.length && !liste.akten.length && !liste.unlesbar.length}
    <p>Noch gibt es keinen Auftrag.</p>
    <p class="leise">Du gibst einen auf der Seite eines Artikels: im Menü „…“ mit „KI-Auftrag …“.</p>
  {/if}
  {#if liste.unlesbar.length}<Hinweis art="warnung" ruhig>Diese Berichte lassen sich nicht lesen: {liste.unlesbar.join(", ")}</Hinweis>{/if}
  {#if liste.akten.length}<p class="leise">{mehrzahl(liste.akten.length, "Bericht", "Berichte")}, {groesse(liste.bytes)}. Die App löscht keinen.</p>{/if}
{:else if !fehler}
  <p role="status">Die Aufträge werden geladen …</p>
{/if}

{#if frage}
  {@const l = frage}
  {#if hakt(l)}
    <Rueckfrage titel="Bericht aufgeben?" text="Er ist bezahlt und noch nirgends gespeichert. Gibst du ihn auf, ist er weg." knopf="Aufgeben" nein="Weiter versuchen" gefahr onja={() => void brichAb(l)} onnein={() => (frage = null)} />
  {:else}
    <Rueckfrage
      titel="Auftrag abbrechen?"
      text="Der Auftrag ist schon bei Claude. Brichst du ab, zählt vorsichtshalber der Höchstpreis."
      knopf="Trotzdem abbrechen"
      nein="Weiterlaufen lassen"
      gefahr
      onja={() => void brichAb(l)}
      onnein={() => (frage = null)}
    />
  {/if}
{/if}

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  .kopf,
  .reihe,
  .paar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .kopf {
    justify-content: space-between;
  }
  /* Erst bricht der Titel um, dann rutschen Stand und Knopf gemeinsam nach unten. */
  .reihe strong {
    flex: 1 1 10rem;
    min-width: 0;
  }
  .paar {
    justify-content: flex-end;
    margin-left: auto;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  li {
    padding: var(--abstand-3) var(--abstand-4);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
  }
  li p {
    margin: 0;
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
