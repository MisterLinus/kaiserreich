<script lang="ts" module>
  // Das Formular einer Entscheidung (0.5.0, Schritt 5), beim Ablehnen und im
  // Archiv. Angefangenes übersteht den Wechsel zu einer anderen Seite, etwa zum
  // Nachlesen. Es steht nur im Speicher dieses Fensters.
  import { SvelteMap } from "svelte/reactivity";
  import type { Kibescheid, Kientscheidung, Kientwurf, Kipunkt } from "../../lib/kern";

  export interface Artikelname {
    kennung: string;
    /** Fehlt, wenn es den Artikel nicht mehr gibt. */
    titel: string | null;
  }

  export class Angefangen {
    thema = $state("");
    entscheidung = $state("");
    begruendung = $state("");
    weltjahr = $state("");
    artikel = $state.raw<Artikelname[]>([]);
    oeffentlich = $state(false);
    /** Beim Ablehnen: welcher Grund daraus wird. */
    grund: Kibescheid | null;
    /** Der Eintrag im Archiv, der geändert wird. Fehlt bei einem neuen. */
    id: string | null;
    /** Wann er zuletzt geändert war. */
    fassung: string | null;
    #anfang: string;

    constructor(werte: { thema: string; entscheidung?: string; artikel: Artikelname[] }, grund: Kibescheid | null = null, von?: Kientscheidung) {
      this.thema = werte.thema;
      this.entscheidung = werte.entscheidung ?? "";
      this.artikel = werte.artikel;
      this.begruendung = von?.begruendung ?? "";
      this.weltjahr = von?.weltjahr?.toString() ?? "";
      this.oeffentlich = von?.sicht === "alle";
      this.grund = grund;
      this.id = von?.id ?? null;
      this.fassung = von?.geaendert ?? null;
      this.#anfang = this.#inhalt();
    }
    #inhalt = () => JSON.stringify([this.thema, this.entscheidung, this.begruendung, this.weltjahr, this.artikel.map((a) => a.kennung), this.oeffentlich]);
    get geaendert(): boolean {
      return this.#inhalt() !== this.#anfang;
    }
    /** Leer oder eine ganze Zahl, auch vor dem Jahr 0. */
    get jahrStimmt(): boolean {
      return /^(-?\d{1,9})?$/.test(this.weltjahr.trim());
    }
    get fertig(): boolean {
      return !!this.thema.trim() && !!this.entscheidung.trim() && this.jahrStimmt;
    }
    entwurf(status: Kientwurf["status"], aus: Kipunkt | null, fassung = this.fassung): Kientwurf {
      const jahr = this.weltjahr.trim();
      return {
        id: this.id,
        thema: this.thema.trim(),
        entscheidung: this.entscheidung.trim(),
        begruendung: this.begruendung.trim(),
        weltjahr: jahr ? Number(jahr) : null,
        artikel: this.artikel.map((a) => a.kennung),
        status,
        sicht: this.oeffentlich ? "alle" : "spielleiter",
        aus,
        ...(fassung ? { fassung } : {}),
      };
    }
  }

  /** Alles Angefangene, je Punkt eines Berichts oder Eintrag im Archiv. */
  export const angefangene = new SvelteMap<string, Angefangen>();
  export const punktschluessel = (bereich: string, p: Kipunkt) => `${bereich}:${p.akte}:${p.was}:${p.nr}`;
</script>

<script lang="ts">
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import Artikelwahl from "../Artikelwahl.svelte";
  import Rueckfrage from "../Rueckfrage.svelte";

  let { bereich, a, laeuft, onspeichern, onabbrechen }: {
    bereich: string;
    a: Angefangen;
    laeuft: boolean;
    onspeichern: () => void;
    onabbrechen: () => void;
  } = $props();
  let verwerfen = $state(false);
  let offen = $state(false);
  // Sonst sperrt ein Feld das Speichern, das niemand sieht.
  $effect(() => {
    if (!a.jahrStimmt) offen = true;
  });
</script>

<div class="formular" role="group" aria-label="Eintrag für das Archiv">
  <Textfeld beschriftung="Thema" bind:wert={a.thema} disabled={laeuft} />
  <label class="feld">
    <span>Entscheidung</span>
    <textarea rows="3" bind:value={a.entscheidung} readonly={laeuft}></textarea>
  </label>
  <details bind:open={offen}>
    <summary>Begründung, Weltjahr, Artikel ({a.artikel.length})</summary>
    <div class="mehr">
      <label class="feld">
        <span>Begründung</span>
        <textarea rows="2" bind:value={a.begruendung} readonly={laeuft}></textarea>
      </label>
      <Textfeld beschriftung="Weltjahr" bind:wert={a.weltjahr} inputmode="numeric" disabled={laeuft} />
      {#if a.artikel.length}
        <div class="feld">
          <span aria-hidden="true">Artikel</span>
          <ul aria-label="Artikel">
            {#each a.artikel as x (x.kennung)}
              {@const name = x.titel ?? "Gelöschter Artikel"}
              <li><span>{name}</span> <Knopf art="still" disabled={laeuft} onclick={() => (a.artikel = a.artikel.filter((y) => y.kennung !== x.kennung))} aria-label={`„${name}“ weglassen`}>Weglassen</Knopf></li>
            {/each}
          </ul>
        </div>
      {/if}
      <div class="feld">
        <span aria-hidden="true">Artikel dazunehmen</span>
        <Artikelwahl {bereich} beschriftung="Artikel dazunehmen" ohne={a.artikel.map((x) => x.kennung)} onwahl={(k) => (a.artikel = [...a.artikel, { kennung: k.kennung, titel: k.titel }])} />
      </div>
    </div>
  </details>
  {#if !a.jahrStimmt}<Hinweis art="fehler" ruhig>Das Weltjahr ist eine ganze Zahl, zum Beispiel 1252.</Hinweis>{/if}
  {#if !a.artikel.length}<Hinweis art="warnung" ruhig>Ohne Artikel geht diese Entscheidung nie mit.</Hinweis>{/if}
  <div>
    <Schalter beschriftung="In der Welt öffentlich bekannt" bind:an={a.oeffentlich} disabled={laeuft} />
    <p class="leise">Nur dann darf sie in Aufträge für offene Stellen.</p>
  </div>
  <div class="reihe">
    <Knopf art="haupt" disabled={laeuft || !a.fertig} onclick={onspeichern}>{laeuft ? "Wird gespeichert …" : "Entscheidung speichern"}</Knopf>
    <Knopf art="still" disabled={laeuft} onclick={() => (a.geaendert ? (verwerfen = true) : onabbrechen())}>Abbrechen</Knopf>
  </div>
</div>

{#if verwerfen}
  <Rueckfrage titel="Deinen Text verwerfen?" text="Was du hier eingegeben hast, ist dann weg." knopf="Verwerfen" nein="Weiter bearbeiten" gefahr onja={() => ((verwerfen = false), onabbrechen())} onnein={() => (verwerfen = false)} />
{/if}

<style>
  .formular,
  .mehr {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  .formular {
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .mehr {
    padding-top: var(--abstand-2);
  }
  summary {
    cursor: pointer;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    color: var(--text);
    font-size: var(--text-normal);
  }
  li {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
  }
  li span {
    flex: 1;
    min-width: 0;
  }
  p {
    margin: 0;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .feld {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .feld,
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  textarea {
    width: 100%;
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
    resize: vertical;
  }
</style>
