<script lang="ts">
  // Der Papierkorb: alles, was gelöscht wurde, mit dem Weg zurück. Er leert
  // sich nie von selbst.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Leerbild from "../design/Leerbild.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { fehlertext, holeAusPapierkorb, ladePapierkorb, leerePapierkorb, loescheEndgueltig, type Papierkorbeintrag } from "../lib/kern";
  import { stosseLesenAn } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const ARTEN: Record<Papierkorbeintrag["art"], string> = {
    arbeitsbereich: "Arbeitsbereich",
    hintergrund: "Hintergrund des Hauptmenüs",
    schonerbild: "Bild des Bildschirmschoners",
    artikel: "Artikel",
    praesentation: "Präsentation",
    text: "Früherer Text eines Artikels",
    bilder: "Doppelte Bilder",
    unbekannt: "Unbekannt",
  };

  let eintraege = $state<Papierkorbeintrag[] | null>(null);
  let meldung = $state<{ art: "erfolg" | "fehler"; text: string } | null>(null);
  /** Kennung des Eintrags, bei dem gerade nachgefragt wird, oder "alle". */
  let frage = $state<string | null>(null);
  let beschaeftigt = $state(false);

  $effect(() => {
    void z.gesichertesStand;
    void z.bereiche;
    ladePapierkorb()
      .then((liste) => (eintraege = liste))
      .catch((e) => (meldung = { art: "fehler", text: fehlertext(e) }));
  });

  /** Was mit einem Arbeitsbereich sonst noch verschwindet. */
  const aufzaehlung = new Intl.ListFormat("de");
  const kisatz = (namen: string[]) =>
    `Mit ${aufzaehlung.format(namen.map((n) => `„${n}“`))} verschwinden auch alle Berichte, Entscheidungen und Bildangaben der KI dazu. Das gilt auch für deine anderen Geräte, sobald sie abgleichen.`;
  const mitKi = $derived((eintraege ?? []).filter((e) => e.mit_ki).map((e) => e.name));

  const zeit = new Intl.DateTimeFormat("de-DE", { dateStyle: "medium", timeStyle: "short" });
  const wann = (text: string | null) => {
    const datum = text ? new Date(text) : null;
    return datum && !Number.isNaN(datum.getTime()) ? zeit.format(datum) : "";
  };

  async function tue(tat: () => Promise<Papierkorbeintrag[]>, erfolg: string) {
    beschaeftigt = true;
    frage = null;
    try {
      eintraege = await tat();
      stosseLesenAn();
      await z.ladeBereiche();
      await z.ladeMenue().catch(() => {});
      await z.ladeSchoner().catch(() => {});
      meldung = { art: "erfolg", text: erfolg };
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    } finally {
      beschaeftigt = false;
    }
  }
</script>

<h2>Papierkorb</h2>

<Karte titel="Gelöschtes">
  <p class="leise">
    Was du löschst, landet hier und lässt sich zurückholen. Der Papierkorb leert sich nie von selbst. Erst „Endgültig löschen“ entfernt etwas
    wirklich; das lässt sich dann nicht mehr rückgängig machen.
  </p>
  {#if eintraege === null}
    <p class="leise">Lade …</p>
  {:else if eintraege.length === 0}
    <Leerbild bild="papierkorb"><p data-testid="papierkorb-leer">Der Papierkorb ist leer.</p></Leerbild>
  {:else}
    <ul>
      {#each eintraege as e (e.id)}
        <li data-testid="papierkorb-eintrag">
          <div class="kopf">
            <strong>{e.name}</strong>
            <span class="marke">{ARTEN[e.art] ?? ARTEN.unbekannt}</span>
            {#if e.bereich}<span class="leise klein">aus „{e.bereich}“</span>{/if}
            {#if e.geloescht}<span class="leise klein">gelöscht am {wann(e.geloescht)}</span>{/if}
          </div>
          {#if e.problem}
            <Hinweis art="warnung">Dieser Eintrag ist beschädigt und lässt sich nicht zurückholen: {e.problem}</Hinweis>
          {/if}
          {#if frage === e.id && e.mit_ki}<div role="status"><Hinweis art="warnung" ruhig>{kisatz([e.name])}</Hinweis></div>{/if}
          <div class="reihe">
            {#if !e.problem}
              <Knopf onclick={() => tue(() => holeAusPapierkorb(e.id), `„${e.name}“ ist wieder da.`)} disabled={beschaeftigt}>Wiederherstellen</Knopf>
            {/if}
            <Knopf
              art={frage === e.id ? "gefahr" : "still"}
              onclick={() => (frage === e.id ? tue(() => loescheEndgueltig(e.id), `„${e.name}“ ist endgültig gelöscht.`) : (frage = e.id))}
              disabled={beschaeftigt}
            >
              {frage === e.id ? "Wirklich endgültig löschen" : "Endgültig löschen"}
            </Knopf>
            {#if frage === e.id}
              <Knopf art="still" onclick={() => (frage = null)}>Abbrechen</Knopf>
            {/if}
          </div>
        </li>
      {/each}
    </ul>
    {#if frage === "alle" && mitKi.length}<div role="status"><Hinweis art="warnung" ruhig>{kisatz(mitKi)}</Hinweis></div>{/if}
    <div class="reihe">
      <Knopf
        art={frage === "alle" ? "gefahr" : "neben"}
        onclick={() => (frage === "alle" ? tue(() => leerePapierkorb(), "Der Papierkorb ist geleert.") : (frage = "alle"))}
        disabled={beschaeftigt}
      >
        {frage === "alle" ? "Wirklich alles endgültig löschen" : "Papierkorb leeren"}
      </Knopf>
      {#if frage === "alle"}
        <Knopf art="still" onclick={() => (frage = null)}>Abbrechen</Knopf>
      {/if}
    </div>
  {/if}
  {#if meldung}
    <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
  {/if}
</Karte>

<style>
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  li {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3) var(--abstand-4);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
  }
  .kopf,
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .marke {
    padding: 0 var(--abstand-2);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-3);
    font-size: var(--text-klein);
  }
</style>
