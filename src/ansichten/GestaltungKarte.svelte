<script lang="ts">
  // Das Gestaltungsmenü (0.4.5): wie sich die App liest, wie viel Bild sie
  // zeigt und wie viel sich bewegt. Jede Änderung gilt sofort überall, die
  // Vorschau zeigt nur die betroffenen Stellen nebeneinander.
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Regler from "../design/Regler.svelte";
  import Schalter from "../design/Schalter.svelte";
  import { fehlertext, speichereAussehen, type Aussehen, type Gestaltung } from "../lib/kern";
  import { bewegungVon, type Bewegung } from "../design/aussehen";
  import { farbeAnStelle, lesbarerTon, type Rgb } from "../lib/farben";
  import { holeZustand } from "../lib/zustand.svelte";

  let { teil }: { teil: "vorschau" | "lesen" | "grafik" | "bewegung" } = $props();
  const z = holeZustand();
  const a = $derived(z.aussehen?.aussehen);
  const g = $derived<Gestaltung>(a?.gestaltung ?? {});
  let fehler = $state<string | null>(null);
  let grund = $state<HTMLElement>();

  function zeige(neu: Partial<Aussehen>) {
    if (z.aussehen) z.uebernimmAussehen({ ...z.aussehen, aussehen: { ...z.aussehen.aussehen, ...neu } });
  }
  async function speichere(neu: Partial<Aussehen> = {}) {
    zeige(neu);
    if (!z.aussehen) return;
    try {
      z.uebernimmAussehen(await speichereAussehen($state.snapshot(z.aussehen.aussehen) as Aussehen));
      fehler = null;
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  const mit = (neu: Gestaltung) => ({ gestaltung: { ...g, ...neu } });
  const setze = (neu: Gestaltung) => void speichere(mit(neu));

  const HELL = "#f3ece0";
  const DUNKEL = "#2a2018";
  const farbwahl = $derived(!g.schriftfarbe ? "standard" : g.schriftfarbe === HELL ? "hell" : g.schriftfarbe === DUNKEL ? "dunkel" : "eigene");
  const FARBEN = [
    { wert: "standard", anzeige: "Standard" },
    { wert: "hell", anzeige: "Hell" },
    { wert: "dunkel", anzeige: "Dunkel" },
    { wert: "eigene", anzeige: "Eigene Farbe" },
  ];
  function waehleFarbe(wahl: string) {
    setze({ schriftfarbe: wahl === "hell" ? HELL : wahl === "dunkel" ? DUNKEL : wahl === "eigene" ? "#8a5a2b" : null });
  }
  /** Gesetzt, wenn die gewählte Farbe gerade schlecht lesbar ist. */
  const besser = $derived.by(() => {
    void [a?.design, a?.fensterfarbe];
    if (!g.schriftfarbe || !grund) return null;
    const stelle = grund;
    const gruende = ["--flaeche-0", "--flaeche-1", "--flaeche-2"].map((f) => farbeAnStelle(stelle, `var(${f})`)).filter((f): f is Rgb => !!f);
    return lesbarerTon(g.schriftfarbe, gruende);
  });

  const BREITEN = [
    { wert: 0, anzeige: "Ganze Breite" },
    { wert: 56, anzeige: "Breit" },
    { wert: 44, anzeige: "Mittel" },
    { wert: 34, anzeige: "Schmal" },
  ];
  const ABSTAENDE = [
    { wert: 88, anzeige: "Eng" },
    { wert: 100, anzeige: "Normal" },
    { wert: 115, anzeige: "Weit" },
    { wert: 135, anzeige: "Sehr weit" },
  ];
  const ERKLAERTEXTE = [
    { wert: 100, anzeige: "Normal" },
    { wert: 115, anzeige: "Größer" },
    { wert: 130, anzeige: "Groß" },
  ];
  const SEITENLEISTEN: { wert: "gemalt" | "gezeichnet"; anzeige: string }[] = [
    { wert: "gemalt", anzeige: "Gemalt (Holz und Pergament)" },
    { wert: "gezeichnet", anzeige: "Gezeichnet (wie bisher)" },
  ];
  /** Der Sparmodus ist in dieser Auswahl aufgegangen (0.5.6). */
  const waehleBewegung = (bewegung: Bewegung) => void speichere({ sparmodus: false, ...mit({ bewegung }) });
  const BEWEGUNGEN: { wert: Bewegung; anzeige: string }[] = [
    { wert: "normal", anzeige: "Normal" },
    { wert: "ruhig", anzeige: "Ruhig" },
    { wert: "aus", anzeige: "Aus" },
  ];
  const zahl = (e: Event) => Number((e.currentTarget as HTMLSelectElement).value);
</script>

{#snippet zurueck(tat: () => void)}
  <div><Knopf art="still" onclick={tat}>Zurück auf Standard</Knopf></div>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
{/snippet}

{#if !a}
  <Karte titel="Gestaltung"><p class="leise">Das Aussehen ließ sich nicht laden.</p></Karte>
{:else if teil === "vorschau"}
  <Karte gross titel="Vorschau">
    <div class="vorschau foliant-farben">
      <div class="seitenleiste leistengemalt"><strong>Lebewesen</strong><span>Völker</span><span class="leise">Welt</span></div>
      <div class="artikel">
        <div class="titelschrift gross">Burg Beispielstein</div>
        <p class="textprobe">Die Burg steht seit dem Jahr 1012 über dem Mustertal. Von ihren Zinnen sieht man bei klarem Wetter bis zum Meer.</p>
        <p class="leise klein">Ein Erklärtext, klein und zurückhaltend.</p>
        <div><Knopf art="holz">Bearbeiten</Knopf></div>
      </div>
    </div>
  </Karte>
{:else if teil === "lesen"}
  <Karte titel="Lesen">
    <span class="grund foliant-farben" bind:this={grund} aria-hidden="true"></span>
    <Auswahl beschriftung="Schriftfarbe" wert={farbwahl} moeglichkeiten={FARBEN} onchange={(e) => waehleFarbe(e.currentTarget.value)} />
    {#if g.schriftfarbe}
      <label class="farbe zeile">
        <span class="leise klein">Eigene Schriftfarbe</span>
        <input type="color" value={g.schriftfarbe} oninput={(e) => zeige(mit({ schriftfarbe: e.currentTarget.value }))} onchange={() => void speichere()} />
      </label>
      <!-- Auf der Akzentfarbe, damit er bei jeder Schriftfarbe lesbar bleibt. -->
      <div><Knopf art="haupt" aria-label="Standardfarbe der Schrift" onclick={() => setze({ schriftfarbe: null })}>Standardfarbe</Knopf></div>
      {#if besser}
        <div class="schwach">
          <span>Diese Farbe ist hier schwer zu lesen.</span>
          <button type="button" onclick={() => setze({ schriftfarbe: besser })}><span class="ton" style:background={besser}></span>Nächsten lesbaren Ton nehmen</button>
        </div>
      {/if}
    {/if}
    <Auswahl beschriftung="Zeilenbreite in Artikeln" wert={g.textbreite ?? 0} moeglichkeiten={BREITEN} onchange={(e) => setze({ textbreite: zahl(e) })} />
    <Auswahl beschriftung="Zeilenabstand" wert={g.zeilenabstand ?? 100} moeglichkeiten={ABSTAENDE} onchange={(e) => setze({ zeilenabstand: zahl(e) })} />
    <Auswahl beschriftung="Größe der Erklärtexte" wert={g.erklaertexte ?? 100} moeglichkeiten={ERKLAERTEXTE} onchange={(e) => setze({ erklaertexte: zahl(e) })} />
    <Schalter beschriftung="Stärkerer Kontrast" an={g.kontrast === true} onchange={(an) => setze({ kontrast: an })} />
    {@render zurueck(() => setze({ schriftfarbe: null, textbreite: 0, zeilenabstand: 100, erklaertexte: 100, kontrast: false }))}
  </Karte>
{:else if teil === "grafik"}
  <Karte titel="Grafik">
    <Schalter beschriftung="Titelschrift" an={!g.titelschrift_aus} onchange={(an) => setze({ titelschrift_aus: !an })} />
    <Schalter beschriftung="Holzknöpfe" disabled={g.texturen_aus} an={!g.holz_aus && !g.texturen_aus} onchange={(an) => setze({ holz_aus: !an })} />
    <Schalter beschriftung="Buchrahmen der Historikbäume" disabled={g.texturen_aus} an={!g.buch_aus && !g.texturen_aus} onchange={(an) => setze({ buch_aus: !an })} />
    {#if g.texturen_aus}<p class="leise">Die Texturen sind bei „Farben und Schrift“ ausgeschaltet. Holz, Buchrahmen, gemalte Seitenleiste und Baummuster ruhen solange.</p>{/if}
    <Auswahl
      beschriftung="Seitenleiste"
      disabled={g.texturen_aus}
      wert={a.seitenleiste ?? "gemalt"}
      moeglichkeiten={SEITENLEISTEN}
      onchange={(e) => void speichere({ seitenleiste: e.currentTarget.value as "gemalt" | "gezeichnet" })}
    />
    <Regler beschriftung="Muster hinter den Stammbäumen" wert={g.baummuster ?? 100} schritt={5} einheit="%" onchange={(w) => setze({ baummuster: w })} />
    {@render zurueck(() => void speichere({ seitenleiste: "gemalt", ...mit({ titelschrift_aus: false, holz_aus: false, buch_aus: false, baummuster: 100 }) }))}
  </Karte>
{:else}
  <Karte titel="Bewegung">
    <Auswahl beschriftung="Bewegung" wert={bewegungVon(a)} moeglichkeiten={BEWEGUNGEN} onchange={(e) => waehleBewegung(e.currentTarget.value as Bewegung)} />
    <p class="leise">
      Bei „Ruhig“ ruhen Effekte und Videos, Hintergründe wechseln weiter. Bei „Aus“ bewegt sich nichts mehr von selbst, auch
      Übergänge entfallen. Das schont schwächere Rechner und den Akku.
    </p>
    {@render zurueck(() => waehleBewegung("normal"))}
  </Karte>
{/if}

<style>
  .vorschau {
    display: grid;
    grid-template-columns: 7rem minmax(0, 1fr);
    overflow: hidden;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .seitenleiste {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    background: var(--leistengrund);
  }
  .artikel {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
  }
  .gross {
    color: var(--akzent-text);
    font-size: var(--text-gross);
  }
  .textprobe {
    max-width: var(--textbreite);
    line-height: calc(1.7 * var(--zeilenfaktor));
  }
  .grund {
    position: absolute;
    width: 0;
    height: 0;
  }
  .farbe {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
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
  .schwach {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
    padding: var(--abstand-2) var(--abstand-3);
    border-radius: var(--ecke-1);
    background: var(--verlauf-akzent);
    color: var(--auf-akzent);
  }
  .schwach button {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
    border: var(--rahmen) solid currentColor;
    border-radius: var(--ecke-1);
    background: none;
    color: inherit;
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .ton {
    width: 1.25rem;
    height: 1.25rem;
    border: var(--rahmen) solid currentColor;
    border-radius: var(--ecke-rund);
  }
</style>
