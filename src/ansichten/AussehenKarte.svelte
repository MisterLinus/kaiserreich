<script lang="ts">
  import { untrack } from "svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import { aussehenfrei } from "../lib/aussehenfrei.svelte";
  import { holeZustand } from "../lib/zustand.svelte";
  import { designwahl, farbwelt, GROESSEN as STUFEN, kompaktgrad, mitDesign, wendeAussehenAn } from "../design/aussehen";
  import {
    fehlertext,
    fuegeSchriftHinzu,
    hintergrundUrl,
    schriftUrl,
    speichereAussehen,
    waehleHintergrund,
    type Aussehen,
    type AussehenAntwort,
  } from "../lib/kern";

  // `stand` meldet den jeweils gespeicherten Stand nach außen, damit die
  // Karte beim nächsten Öffnen dort weitermacht.
  let {
    start,
    stand = $bindable(),
    mitSeitenleiste = true,
    mitBogen = false,
    mitDesignwahl = true,
  }: { start: AussehenAntwort; stand?: AussehenAntwort | null; mitSeitenleiste?: boolean; /** Wer Pen & Paper sieht, erfährt hier, wo dessen Größe steht (0.6.18). */ mitBogen?: boolean; /** In den Einstellungen stehen die Designs in einer eigenen Karte (0.6.27). */ mitDesignwahl?: boolean } = $props();

  // Eigene Schrift und Hintergrundbild legen Dateien im Datenordner ab; das
  // darf nur die Spielleitung (Schritt 15: Spieler sehen die Karte jetzt auch).
  const z = holeZustand() as ReturnType<typeof holeZustand> | undefined;
  const spielleitung = $derived(z?.rolle !== "spieler");

  // svelte-ignore state_referenced_locally
  let antwort = $state(start);
  // svelte-ignore state_referenced_locally
  let aussehen = $state<Aussehen>({ ...start.aussehen });
  // svelte-ignore state_referenced_locally
  let fehler = $state<string | null>(start.warnung);

  // Neben dieser Karte stehen „Lesen“, „Grafik“ und „Bewegung“. Was die
  // eine Karte speichert, übernimmt die andere, sonst schriebe sie Altes zurück.
  $effect(() => {
    const neu = stand;
    if (!neu) return;
    untrack(() => {
      if (JSON.stringify(neu.aussehen) === JSON.stringify(antwort.aussehen)) return;
      antwort = neu;
      aussehen = { ...neu.aussehen };
    });
  });

  const welt = $derived(farbwelt(designwahl(aussehen)));
  const STANDARDFARBE = "#6b5a45";
  $effect(() => void (mitDesignwahl && aussehenfrei.lade()));
  const SCHRIFTEN: { wert: string; anzeige: string }[] = [
    { wert: "standard", anzeige: "Standard (Segoe UI)" },
    { wert: "serife", anzeige: "Mit Serifen (Georgia)" },
    { wert: "breit", anzeige: "Breit (Verdana)" },
  ];
  const SEITENLEISTEN: { wert: "gemalt" | "gezeichnet"; anzeige: string }[] = [
    { wert: "gemalt", anzeige: "Gemalt (Holz und Pergament)" },
    { wert: "gezeichnet", anzeige: "Gezeichnet (wie bisher)" },
  ];
  // Hochgeladene Schriften stehen in derselben Auswahl, als „eigen:<Datei>“.
  const EIGEN = "eigen:";
  const schriften = $derived([
    ...SCHRIFTEN,
    ...(antwort.schriften ?? []).map((name) => ({ wert: EIGEN + name, anzeige: `Eigene: ${name.replace(/\.[^.]+$/, "")}` })),
  ]);
  const schriftwahl = $derived(aussehen.eigene_schrift ? EIGEN + aussehen.eigene_schrift : aussehen.schrift);
  // Vor dem Hochladen steht eine Warnung, die man bestätigt.
  let schriftFrage = $state(false);

  function waehleSchrift(wert: string) {
    if (wert.startsWith(EIGEN)) {
      aussehen.eigene_schrift = wert.slice(EIGEN.length);
    } else {
      if (aussehen.eigene_schrift) aussehen.eigene_schrift = null;
      aussehen.schrift = wert as Aussehen["schrift"];
    }
    speichere();
  }

  async function schriftHochladen() {
    schriftFrage = false;
    try {
      const neu = await fuegeSchriftHinzu();
      if (neu) {
        antwort = neu;
        stand = neu;
        aussehen = { ...neu.aussehen };
        fehler = null;
        zeige();
      }
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  const GROESSEN = STUFEN.map((wert) => ({ wert, anzeige: `${wert} %` }));

  /** Zeigt die Änderung sofort, ohne zu speichern (etwa beim Ziehen). */
  function zeige() {
    // Eine eben gewählte Schrift kennt ihren Pfad erst nach dem Speichern.
    const schrift = aussehen.eigene_schrift === antwort.aussehen.eigene_schrift ? schriftUrl(antwort) : null;
    wendeAussehenAn(aussehen, hintergrundUrl(antwort), undefined, schrift);
  }

  async function speichere() {
    zeige();
    try {
      antwort = await speichereAussehen($state.snapshot(aussehen) as Aussehen);
      stand = antwort;
      aussehen = { ...antwort.aussehen };
      fehler = null;
      zeige();
    } catch (e) {
      fehler = fehlertext(e);
    }
  }

  async function bildWaehlen() {
    try {
      const neu = await waehleHintergrund();
      if (neu) {
        antwort = neu;
        stand = neu;
        aussehen = { ...neu.aussehen };
        fehler = null;
        zeige();
      }
    } catch (e) {
      fehler = fehlertext(e);
    }
  }

  function bildEntfernen() {
    aussehen.hintergrund = null;
    antwort = { ...antwort, hintergrund_pfad: null };
    speichere();
  }

  function farbeZuruecksetzen() {
    aussehen.fensterfarbe = null;
    speichere();
  }
</script>

<Karte titel="Farben und Schrift">
  <div class="reihe">
    {#if mitDesignwahl}<Auswahl beschriftung="Design" bind:wert={() => designwahl(aussehen), (w) => (aussehen = { ...aussehen, ...mitDesign(w) })} moeglichkeiten={aussehenfrei.designs} onchange={speichere} />{/if}
    {#if welt}<p class="leise">{welt.erklaerung}, immer {welt.neben}. Eine eigene Fensterfarbe ruht solange. Kampagnen mit eigenem Aussehen und Bögen mit eigenem Stil sehen aus wie sonst.</p>{/if}
    <Auswahl beschriftung="Schrift" wert={schriftwahl} moeglichkeiten={schriften} onchange={(e) => waehleSchrift(e.currentTarget.value)} />
    <Auswahl beschriftung="Schriftgröße" bind:wert={aussehen.schriftgrad} moeglichkeiten={GROESSEN} onchange={speichere} />
    <Auswahl beschriftung="Kompakte Ansicht" title="So groß ist alles, wenn du oben in der Leiste die kompakte Ansicht einschaltest. Strg+Minus und Strg+Plus ändern die Größe in Stufen." wert={kompaktgrad(aussehen)} moeglichkeiten={GROESSEN.filter((g) => g.wert <= 100)} onchange={(e) => ((aussehen.kompakt_grad = Number(e.currentTarget.value)), speichere())} />
    {#if mitSeitenleiste}<Auswahl
      beschriftung="Seitenleiste"
      wert={aussehen.seitenleiste ?? "gemalt"}
      moeglichkeiten={SEITENLEISTEN}
      onchange={(e) => {
        aussehen.seitenleiste = e.currentTarget.value as "gemalt" | "gezeichnet";
        speichere();
      }}
    />{/if}
  </div>

  {#if mitBogen}<p class="leise">Regelbuch und Charakterbögen haben eine eigene Größe: Klein, Mittel oder Groß. Du stellst sie oben im Regelbuch ein oder am Bogen unter „Darstellung“.</p>{/if}

  {#if spielleitung}
    <div class="reihe">
      <Knopf art="still" onclick={() => (schriftFrage = true)} disabled={schriftFrage}>Eigene Schrift hochladen …</Knopf>
    </div>
  {/if}
  {#if schriftFrage}
    <div class="frage" data-testid="schrift-warnung">
      <Hinweis art="warnung">
        Die App ist mit den Standardschriften getestet. Mit einer eigenen Schrift können Texte anders umbrechen, über den Rand
        ragen oder einzelne Zeichen fehlen. Erlaubt sind TTF, OTF, WOFF und WOFF2.
      </Hinweis>
      <div class="reihe">
        <Knopf art="haupt" onclick={schriftHochladen}>Verstanden, Datei wählen …</Knopf>
        <Knopf art="still" onclick={() => (schriftFrage = false)}>Abbrechen</Knopf>
      </div>
    </div>
  {:else if aussehen.eigene_schrift}
    <p class="leise klein" data-testid="schrift-hinweis">
      Eigene Schrift aktiv. Die App ist mit den Standardschriften getestet; sieht etwas falsch aus, wähle oben wieder eine
      Standardschrift.
    </p>
  {/if}

  <div class="reihe">
    <label class="farbe zeile">
      <span class="leise klein">Fensterfarbe</span>
      <input
        type="color"
        value={aussehen.fensterfarbe ?? STANDARDFARBE}
        oninput={(e) => {
          aussehen.fensterfarbe = e.currentTarget.value;
          zeige();
        }}
        onchange={speichere}
      />
    </label>
    <Knopf art="still" onclick={farbeZuruecksetzen} disabled={!aussehen.fensterfarbe}>Standardfarbe</Knopf>
  </div>
  <Schalter beschriftung="Texturen zeigen" an={!aussehen.gestaltung?.texturen_aus} onchange={(an) => {
    aussehen.gestaltung = { ...aussehen.gestaltung, texturen_aus: !an };
    speichere();
  }} />
  <p class="leise klein">Aus heißt: kein Pergament, Holz und Leder. Dann färbt die Fensterfarbe das ganze Wiki. Siegel und Bilder bleiben.</p>

  <div class="reihe">
    {#if spielleitung || aussehen.hintergrund}<Knopf onclick={bildWaehlen} disabled={!spielleitung}>Hintergrundbild wählen …</Knopf>{/if}
    {#if aussehen.hintergrund}
      <Knopf art="still" onclick={bildEntfernen}>Bild entfernen</Knopf>
      <label class="regler zeile">
        <span class="leise klein">Stärke des Bildes: {aussehen.hintergrund_staerke} %</span>
        <input type="range" min="5" max="100" step="5" bind:value={aussehen.hintergrund_staerke} oninput={zeige} onchange={speichere} />
      </label>
    {/if}
  </div>
  {#if aussehen.hintergrund}
    <p class="leise klein" data-testid="hintergrundname">Aktuelles Bild: {aussehen.hintergrund}</p>
  {/if}

  {#if fehler}
    <Hinweis art="fehler">{fehler}</Hinweis>
  {/if}
</Karte>

<style>
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-3) var(--abstand-4);
  }
  .frage {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .farbe,
  .regler {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .regler {
    flex: 1 1 12rem;
  }
  input[type="color"] {
    width: calc(var(--ziel) * 1.6);
    height: var(--ziel);
    padding: var(--abstand-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    cursor: pointer;
  }
  input[type="range"] {
    width: 100%;
    height: var(--ziel);
    accent-color: var(--akzent);
  }
</style>
