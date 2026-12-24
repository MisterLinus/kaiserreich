<script lang="ts">
  // Das Formular, in dem eine lebende Liste zusammengeklickt wird:
  // Kategorie, Unter-Kategorie, Bedingungen „Feld = Wert“, Spalten und Form.
  // Unten steht laufend, wie viele Artikel passen.
  import { untrack } from "svelte";
  import { dialogfokus } from "../design/dialogfokus";
  import Knopf from "../design/Knopf.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import {
    fehlertext,
    ladeFormular,
    ladeLebendeListe,
    ladeWikiuebersicht,
    type Abfrage,
    type Bedingung,
    type Formularfeld,
    type Kategorieinfo,
    type Listenform,
  } from "../lib/kern";
  import { zahl } from "../lib/wiki.svelte";
  import Artikelwahl from "./Artikelwahl.svelte";
  import Rueckfrage from "./Rueckfrage.svelte";

  let {
    bereich,
    abfrage = {},
    titel,
    knopf = "Übernehmen",
    name = null,
    onfertig,
    onabbrechen,
  }: {
    bereich: string;
    abfrage?: Abfrage;
    titel: string;
    knopf?: string;
    /** Mit Namen (für gespeicherte Listen); null blendet das Feld aus. */
    name?: string | null;
    onfertig: (abfrage: Abfrage, name: string) => void;
    onabbrechen: () => void;
  } = $props();

  // Das Formular beginnt mit der übergebenen Abfrage und arbeitet dann mit eigenen Werten.
  const anfang = untrack(() => $state.snapshot(abfrage));
  let ueberschrift = $state(anfang.ueberschrift ?? "");
  let kategorie = $state(anfang.kategorie ?? "");
  let unter = $state(anfang.unter ?? "");
  let bedingungen = $state<Bedingung[]>(anfang.bedingung ?? []);
  let spalten = $state<string[]>(anfang.spalten ?? []);
  let form = $state<Listenform>(anfang.form ?? "tabelle");
  let listenname = $state(untrack(() => name ?? ""));

  let kategorien = $state<Kategorieinfo[]>([]);
  let felder = $state<Formularfeld[]>([]);
  let namen = $state<Record<string, string>>({});
  let anzahl = $state<number | null>(null);
  let fehler = $state<string | null>(null);
  let neuesFeld = $state("");

  $effect(() => {
    ladeWikiuebersicht(bereich).then(
      (u) => (kategorien = u.kategorien),
      (f) => (fehler = fehlertext(f)),
    );
  });

  $effect(() => {
    const k = kategorie;
    if (!k) {
      felder = [];
      return;
    }
    ladeFormular(bereich, k).then(
      (f) => (felder = f.felder),
      (f) => (fehler = fehlertext(f)),
    );
  });

  const aktuell = $derived<Abfrage>({
    ueberschrift: ueberschrift.trim() || null,
    kategorie: kategorie || null,
    unter: (kategorie && unter) || null,
    spalten: kategorie ? spalten : [],
    form,
    bedingung: kategorie ? bedingungen.filter((b) => b.feld && b.wert.trim()) : [],
  });

  $effect(() => {
    const a = $state.snapshot(aktuell);
    const warten = setTimeout(() => {
      ladeLebendeListe(bereich, a).then(
        (e) => {
          anzahl = e.zeilen.length;
          namen = { ...namen, ...e.namen };
        },
        () => (anzahl = null),
      );
    }, 200);
    return () => clearTimeout(warten);
  });

  const unterliste = $derived(kategorien.find((k) => k.kennung === kategorie)?.unter ?? []);
  const feld = (kennung: string) => felder.find((f) => f.kennung === kennung);

  function waehleKategorie(k: string) {
    kategorie = k;
    unter = "";
    bedingungen = [];
    spalten = [];
  }

  function bedingungDazu(kennung: string) {
    if (!kennung) return;
    bedingungen = [...bedingungen, { feld: kennung, wert: "" }];
    neuesFeld = "";
  }

  function schalteSpalte(kennung: string, an: boolean) {
    spalten = an ? [...spalten.filter((s) => s !== kennung), kennung] : spalten.filter((s) => s !== kennung);
  }

  function fertig(e: SubmitEvent) {
    e.preventDefault();
    if (name !== null && !listenname.trim()) return;
    onfertig($state.snapshot(aktuell), listenname.trim());
  }

  const eingaben = () => JSON.stringify([aktuell, listenname.trim()]);
  const zuBeginn = untrack(eingaben);
  let verwerfen = $state(false);
  /** Was schon eingegeben ist, geht nicht ohne Nachfrage verloren. */
  function schliesse() {
    if (eingaben() === zuBeginn) onabbrechen();
    else verwerfen = true;
  }
</script>

<div class="hintergrund" use:dialogfokus={schliesse}>
  <div class="formular" role="dialog" aria-modal="true" aria-labelledby="listenformular-titel">
  <form data-zuerst onsubmit={fertig}>
    <h2 id="listenformular-titel">{titel}</h2>
    {#if fehler}<p class="fehler" role="alert">{fehler}</p>{/if}

    {#if name !== null}
      <label class="zeile">
        <span>Name der Liste</span>
        <input bind:value={listenname} required />
      </label>
    {/if}
    <label class="zeile">
      <span>Überschrift (frei)</span>
      <input bind:value={ueberschrift} placeholder="etwa „Die Zwerge des Nordens“" />
    </label>

    <div class="paar">
      <label class="zeile">
        <span>Kategorie</span>
        <select value={kategorie} onchange={(e) => waehleKategorie(e.currentTarget.value)}>
          <option value="">Alle Kategorien</option>
          {#each kategorien as k (k.kennung)}<option value={k.kennung}>{k.name}</option>{/each}
        </select>
      </label>
      {#if unterliste.length > 0}
        <label class="zeile">
          <span>Unter-Kategorie</span>
          <select bind:value={unter}>
            <option value="">alle</option>
            {#each unterliste as u (u.name)}<option value={u.name}>{u.name}</option>{/each}
          </select>
        </label>
      {/if}
    </div>

    {#if kategorie && felder.length > 0}
      <fieldset>
        <legend>Bedingungen</legend>
        {#if bedingungen.length === 0}<p class="leise klein">Keine: Die Liste zeigt alle Artikel der Kategorie.</p>{/if}
        {#each bedingungen as b, i (i)}
          {@const f = feld(b.feld)}
          <div class="bedingung">
            <span class="feldname">{f?.name ?? b.feld} =</span>
            {#if f?.art === "verweis"}
              {#if b.wert}
                <span class="gewaehlt">{namen[b.wert] ?? b.wert}</span>
                <button type="button" class="weg" aria-label={`${f.name}: anderen Artikel wählen`} onclick={() => (bedingungen[i].wert = "")}>×</button>
              {:else}
                <Artikelwahl {bereich} beschriftung={`Wert für ${f.name}`} kategorie={f.ziel.length === 1 ? f.ziel[0] : null} onwahl={(a) => {
                  namen = { ...namen, [a.kennung]: a.titel };
                  bedingungen[i].wert = a.kennung;
                }} />
              {/if}
            {:else if f?.art === "auswahl"}
              <select bind:value={bedingungen[i].wert} aria-label={`Wert für ${f.name}`}>
                <option value="">bitte wählen</option>
                {#each f.optionen as o (o)}<option value={o}>{o}</option>{/each}
              </select>
            {:else}
              <input bind:value={bedingungen[i].wert} aria-label={`Wert für ${f?.name ?? b.feld}`} list={`werte-${b.feld}`} />
              {#if f}<datalist id={`werte-${b.feld}`}>{#each f.vorschlaege as v (v.wert)}<option value={v.wert}>{v.text}</option>{/each}</datalist>{/if}
            {/if}
            <button type="button" class="weg" aria-label={`Bedingung ${f?.name ?? b.feld} entfernen`} onclick={() => (bedingungen = bedingungen.filter((_, j) => j !== i))}>
              <Zeichen name="papierkorb" />
            </button>
          </div>
        {/each}
        <label class="zeile schmal">
          <span class="klein">Bedingung hinzufügen</span>
          <select bind:value={neuesFeld} onchange={() => bedingungDazu(neuesFeld)}>
            <option value="">Feld wählen …</option>
            {#each felder as f (f.kennung)}<option value={f.kennung}>{f.name}</option>{/each}
          </select>
        </label>
      </fieldset>

      <fieldset>
        <legend>Spalten neben Titel und Bild</legend>
        <div class="spalten">
          {#each felder as f (f.kennung)}
            <label class="haken">
              <input type="checkbox" checked={spalten.includes(f.kennung)} onchange={(e) => schalteSpalte(f.kennung, e.currentTarget.checked)} />
              {f.name}
            </label>
          {/each}
        </div>
      </fieldset>
    {/if}

    <fieldset>
      <legend>Darstellung</legend>
      <div class="spalten">
        <label class="haken"><input type="radio" bind:group={form} value="tabelle" /> Tabelle</label>
        <label class="haken"><input type="radio" bind:group={form} value="aufzaehlung" /> Aufzählung</label>
      </div>
    </fieldset>

    <p class="anzahl" role="status">
      {#if anzahl === null}…{:else if anzahl === 1}Passt auf 1 Artikel.{:else}Passt auf {zahl(anzahl)} Artikel.{/if}
    </p>

    <div class="knoepfe">
      <Knopf art="still" onclick={schliesse}>Abbrechen</Knopf>
      <Knopf art="haupt" type="submit" disabled={name !== null && !listenname.trim()}>{knopf}</Knopf>
    </div>
  </form>
  </div>
</div>

{#if verwerfen}
  <Rueckfrage
    titel="Eingaben verwerfen?"
    text="Was du in diesem Formular gewählt und geschrieben hast, ist noch nicht übernommen."
    knopf="Verwerfen"
    nein="Weiter bearbeiten"
    gefahr
    onja={onabbrechen}
    onnein={() => (verwerfen = false)}
  />
{/if}

<style>
  .hintergrund {
    position: fixed;
    inset: var(--testband) 0 0 0;
    z-index: 50;
    display: grid;
    place-items: center;
    padding: var(--abstand-4);
    background: color-mix(in srgb, var(--flaeche-0) 60%, transparent);
  }
  .formular {
    width: min(40rem, 100%);
    max-height: 100%;
    overflow: auto;
    padding: var(--abstand-5);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  form {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  h2 {
    margin: 0;
    font-family: var(--schrift-titel);
  }
  .zeile {
    display: flex;
    flex: 1 1 12rem;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  /* Untereinander im Formular ist die Grundgröße sonst eine Höhe und reißt Lücken. */
  form > .zeile {
    flex: none;
  }
  .zeile span {
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .schmal {
    max-width: 20rem;
  }
  .paar {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
  }
  fieldset {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: 0;
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  legend {
    padding: 0 var(--abstand-1);
    font-weight: 600;
  }
  .bedingung {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: center;
  }
  .feldname {
    font-weight: 600;
  }
  .gewaehlt {
    padding: 0.1rem var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
  }
  .spalten {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-4);
  }
  .haken {
    display: inline-flex;
    gap: var(--abstand-1);
    align-items: center;
    cursor: pointer;
  }
  input:not([type="checkbox"]):not([type="radio"]),
  select {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .weg {
    min-width: 1.8rem;
    min-height: 1.8rem;
    border: 0;
    border-radius: var(--ecke-rund);
    background: none;
    color: var(--text-leise);
    cursor: pointer;
  }
  .anzahl {
    margin: 0;
    color: var(--text-leise);
  }
  .fehler {
    margin: 0;
    color: var(--warnung);
  }
  .knoepfe {
    display: flex;
    gap: var(--abstand-2);
    justify-content: flex-end;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
