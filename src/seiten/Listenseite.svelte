<script lang="ts">
  // „Listen“: lebende Listen, die als eigene Ansicht gespeichert sind. Links
  // stehen ihre Namen, rechts die gewählte Liste, jedes Mal frisch aus dem Wiki.
  import LebendeListe from "../ansichten/LebendeListe.svelte";
  import Listenformular from "../ansichten/Listenformular.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { dieseAnmeldung } from "../lib/anmelderunde";
  import { nacheinander } from "../lib/reihe";
  import { fehlertext, ladeLebendeListe, ladeListen, speichereListen, type Abfrage, type GespeicherteListe, type Listenergebnis } from "../lib/kern";
  import { zahl } from "../lib/wiki.svelte";
  import { seitengedaechtnis } from "../lib/ort";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();

  let listen = $state<GespeicherteListe[] | null>(null);
  const gedaechtnis = seitengedaechtnis<string | null>(z.flaeche, "liste");
  let gewaehlt = $state<string | null>(null);
  let ergebnis = $state<Listenergebnis | null>(null);
  let fehler = $state<string | null>(null);
  /** Offenes Formular: null für eine neue Liste, sonst der Name der bearbeiteten. */
  let formular = $state<{ alt: string | null } | null>(null);

  $effect(() => {
    ladeListen(bereich).then(
      (l) => {
        listen = l;
        gewaehlt = l.find((x) => x.name === gedaechtnis.alt)?.name ?? l[0]?.name ?? null;
      },
      (f) => (fehler = fehlertext(f)),
    );
  });

  $effect(() => {
    if (gewaehlt) gedaechtnis.merke(gewaehlt);
  });

  const liste = $derived(listen?.find((l) => l.name === gewaehlt) ?? null);

  $effect(() => {
    const l = liste;
    ergebnis = null;
    if (!l) return;
    let aktuell = true;
    ladeLebendeListe(bereich, l).then(
      (e) => aktuell && (ergebnis = e),
      (f) => aktuell && (fehler = fehlertext(f)),
    );
    return () => (aktuell = false);
  });

  // Der Kern hält Namen für gleich, die sich nur in Groß, Klein und Akzenten unterscheiden.
  const form = (name: string) => name.trim().normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().replace(/[ßæøœ]/g, (c) => ({ ß: "s", æ: "a", ø: "o", œ: "o" })[c]!);
  const gleich = (a: string, b: string) => form(a) === form(b);

  /** Der Name selbst oder, wenn es ihn schon gibt, mit dem ersten freien Zusatz. */
  function freierName(name: string, da: GespeicherteListe[], zusatz: (nr: number) => string) {
    let frei = name;
    for (let nr = 1; da.some((l) => gleich(l.name, frei)); nr++) frei = `${name} (${zusatz(nr)})`;
    return frei;
  }

  /**
   * Ändert die Listen, wie sie jetzt gespeichert sind, nicht wie sie hier
   * gerade stehen. Änderungen laufen nacheinander. `waehle` ist danach gewählt.
   */
  const aendere = (aendern: (da: GespeicherteListe[]) => { neu: GespeicherteListe[]; waehle: string | null }) =>
    nacheinander(`listen:${bereich}`, async () => {
      const { neu, waehle } = aendern(await ladeListen(bereich));
      listen = await speichereListen(bereich, neu);
      gewaehlt = waehle;
      fehler = null;
    });

  async function fertig(abfrage: Abfrage, name: string) {
    const alt = formular?.alt ?? null;
    formular = null;
    let heisst = name;
    try {
      await aendere((da) => {
        const uebrige = da.filter((l) => l.name !== alt);
        // Eine andere Liste mit diesem Namen wird nie still ersetzt.
        heisst = freierName(name, uebrige, (nr) => String(nr + 1));
        return { neu: [...uebrige, { ...abfrage, name: heisst }], waehle: heisst };
      });
      if (heisst !== name) z.melde(`Eine Liste „${name}“ gibt es schon. Diese heißt jetzt „${heisst}“.`);
    } catch (f) {
      fehler = fehlertext(f);
    }
  }

  const FEHLT = { art: "liste_fehlt", meldung: "Diese Liste gibt es nicht mehr." };

  async function loesche(l: GespeicherteListe) {
    const gilt = dieseAnmeldung();
    let weg = $state.snapshot(l) as GespeicherteListe;
    /** Unter diesem Namen steht die Liste gerade da. */
    let heisst = l.name;
    const entferne = () =>
      aendere((da) => {
        const jetzt = da.find((x) => gleich(x.name, heisst));
        if (!jetzt) throw FEHLT;
        weg = { ...jetzt, name: l.name };
        return { neu: da.filter((x) => x !== jetzt), waehle: null };
      });
    try {
      await entferne();
    } catch (f) {
      fehler = fehlertext(f);
      return;
    }
    if (!gilt()) return;
    z.verlauf.merke({
      name: `Liste „${l.name}“ gelöscht`,
      zurueck: () =>
        aendere((da) => {
          // Heißt inzwischen eine andere so, bleiben beide.
          heisst = freierName(l.name, da, (nr) => (nr === 1 ? "wiederhergestellt" : `wiederhergestellt ${nr}`));
          return { neu: [...da, { ...weg, name: heisst }], waehle: heisst };
        }),
      wieder: entferne,
    });
    z.melde(`Die Liste „${l.name}“ ist gelöscht. Strg+Z holt sie zurück.`);
  }
</script>

<div class="listenseite">
  <header>
    <h2>Listen</h2>
    <p class="leise klein">Gespeicherte lebende Listen. Sie halten sich selbst aktuell, weil sie bei jedem Öffnen neu aus dem Wiki entstehen.</p>
  </header>

  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}

  {#if listen}
    <div class="aufteilung">
      <nav aria-label="Gespeicherte Listen">
        <ul>
          {#each listen as l (l.name)}
            <li><button type="button" class:aktiv={l.name === gewaehlt} aria-current={l.name === gewaehlt ? "true" : undefined} onclick={() => (gewaehlt = l.name)}>{l.name}</button></li>
          {/each}
        </ul>
        {#if z.darfVerwalten}<Knopf art="neben" onclick={() => (formular = { alt: null })}><Zeichen name="plus" /> Neue Liste</Knopf>{/if}
      </nav>

      <section class="inhalt" aria-label="Gewählte Liste">
        {#if liste}
          <div class="kopf">
            <div>
              <h3>{liste.name}</h3>
              {#if ergebnis}<p class="leise klein">{ergebnis.beschreibung} · {ergebnis.zeilen.length === 1 ? "1 Eintrag" : `${zahl(ergebnis.zeilen.length)} Einträge`}</p>{/if}
            </div>
            {#if z.darfVerwalten}
              <span class="knoepfe">
                <Knopf art="still" onclick={() => (formular = { alt: liste.name })}><Zeichen name="stift" /> Bearbeiten</Knopf>
                <Knopf art="still" onclick={() => loesche(liste)}><Zeichen name="papierkorb" /> Löschen</Knopf>
              </span>
            {/if}
          </div>
          {#if ergebnis}
            <LebendeListe
              {bereich}
              ueberschrift={liste.ueberschrift}
              form={liste.form}
              spalten={ergebnis.spalten.map((s) => s.name)}
              zeilen={ergebnis.zeilen}
              gehe={(s, e) => (e.ctrlKey || e.button === 1 ? z.flaeche.oeffne(s) : z.flaeche.zeige(s))}
            />
          {:else}
            <p class="leise">Lädt …</p>
          {/if}
        {:else}
          <p class="leise">{listen.length === 0 ? "Noch keine Liste gespeichert. Mit „Neue Liste“ klickst du eine zusammen." : "Wähle links eine Liste."}</p>
        {/if}
      </section>
    </div>
  {/if}
</div>

{#if formular}
  {@const alt = formular.alt}
  <Listenformular
    {bereich}
    abfrage={listen?.find((l) => l.name === alt) ?? {}}
    name={alt ?? ""}
    titel={alt ? `Liste „${alt}“ bearbeiten` : "Neue Liste"}
    knopf="Speichern"
    onfertig={fertig}
    onabbrechen={() => (formular = null)}
  />
{/if}

<style>
  .listenseite {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
  }
  h2,
  h3 {
    margin: 0;
    font-family: var(--schrift-titel);
  }
  .aufteilung {
    display: grid;
    grid-template-columns: minmax(12rem, 16rem) 1fr;
    gap: var(--abstand-5);
    align-items: start;
  }
  nav ul {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    margin: 0 0 var(--abstand-3);
    padding: 0;
    list-style: none;
  }
  nav button {
    width: 100%;
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: 0;
    border-radius: var(--ecke-1);
    background: none;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  nav button:hover,
  nav button.aktiv {
    background: var(--flaeche-2);
  }
  nav button.aktiv {
    font-weight: 600;
    box-shadow: inset 3px 0 0 var(--akzent);
  }
  .kopf {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
    align-items: start;
    justify-content: space-between;
  }
  .kopf p {
    margin: var(--abstand-1) 0 0;
  }
  .knoepfe {
    display: inline-flex;
    gap: var(--abstand-1);
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
