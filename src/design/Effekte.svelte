<script lang="ts">
  // Legt bewegte Effekte über ein Hintergrundbild. Die Zeichenflächen liegen
  // genau über dem Bild und rechnen mit dessen Maßen, damit alles an seiner
  // Stelle bleibt, egal wie groß das Fenster ist.
  //
  // Je Mischart gibt es eine eigene Fläche, die sich im Browser mit dem Bild
  // darunter mischt (aufhellen, Bildschirm, abdunkeln). Effekte, die einen
  // Bildteil bewegen, holen ihn aus dem Bild selbst; Ebenen-Bilder lädt die
  // Fläche einmal und behält sie.
  //
  // Für die Leistung: höchstens 30 Bilder je Sekunde, eine begrenzte
  // Auflösung (die Effekte sind weich, mehr sähe man nicht; nur bewegte
  // Bildteile bekommen mehr), und Pause, solange das Fenster nicht zu sehen ist.
  import { bildflaeche, brauchtBild, schichten, zeichne, type Bildquelle, type Effekt, type Hilfsflaeche, type Mischung } from "../lib/effekte";

  type Props = {
    effekte: readonly Effekt[];
    /** Maße des Bildes in Bildpunkten. */
    bildbreite: number;
    bildhoehe: number;
    /** Wie das Bild in seiner Fläche liegt. */
    passung?: "cover" | "contain";
    /** Falsch hält die Effekte an und räumt die Fläche leer. */
    laeuft?: boolean;
    /** Das Bild selbst, für Effekte, die einen Bildteil bewegen. */
    bildelement?: HTMLImageElement | null;
    /** Die Adresse eines Ebenen-Bildes zu seinem Namen. */
    ebenen?: ((name: string) => string) | null;
  };
  let { effekte, bildbreite, bildhoehe, passung = "cover", laeuft = true, bildelement = null, ebenen = null }: Props = $props();

  const HOECHSTBREITE = 1600;
  const HOECHSTBREITE_BILDTEILE = 3200;
  const TAKT = 1000 / 30;
  const MISCHEN: Record<Mischung | "", string> = { "": "normal", aufhellen: "plus-lighter", bildschirm: "screen", abdunkeln: "multiply", normal: "normal" };

  const sichtbar = $derived(effekte.some((e) => e.an));
  const liste = $derived(schichten(effekte));
  const flaechen = $state<Record<string, HTMLCanvasElement | undefined>>({});

  // Ebenen-Bilder: einmal geladen, dann behalten.
  const geladen = new Map<string, HTMLImageElement>();
  function ebeneHolen(name: string): Bildquelle | null {
    if (!ebenen || typeof Image !== "function") return null;
    let bild = geladen.get(name);
    if (!bild) {
      bild = new Image();
      bild.src = ebenen(name);
      geladen.set(name, bild);
    }
    return bild.complete && bild.naturalWidth > 0 ? { bild, b: bild.naturalWidth, h: bild.naturalHeight } : null;
  }

  // Hilfsflächen für weiche Ränder, je Effekt eine, so groß wie nötig.
  const hilfen = new Map<string, Hilfsflaeche & { b: number; h: number }>();
  function hilfeHolen(schluessel: string, b: number, h: number): Hilfsflaeche | null {
    let hilfe = hilfen.get(schluessel);
    if (!hilfe || hilfe.b !== b || hilfe.h !== h) {
      if (typeof document === "undefined") return null;
      const flaeche = document.createElement("canvas");
      flaeche.width = b;
      flaeche.height = h;
      let c: CanvasRenderingContext2D | null = null;
      try {
        c = flaeche.getContext("2d");
      } catch {
        c = null;
      }
      if (!c) return null;
      hilfe = { flaeche, c, b, h };
      hilfen.set(schluessel, hilfe);
    }
    return hilfe;
  }

  $effect(() => {
    const schichtliste = liste;
    const leinwaende = schichtliste.map((s) => flaechen[s]);
    if (!laeuft || !sichtbar || typeof requestAnimationFrame !== "function" || leinwaende.some((l) => !l)) return;
    const stifte: { schicht: Mischung | ""; leinwand: HTMLCanvasElement; c: CanvasRenderingContext2D }[] = [];
    for (const [i, schicht] of schichtliste.entries()) {
      const leinwand = leinwaende[i]!;
      let c: CanvasRenderingContext2D | null = null;
      try {
        c = leinwand.getContext("2d");
      } catch {
        c = null;
      }
      if (c) stifte.push({ schicht, leinwand, c });
    }
    if (stifte.length === 0) return;
    const alle = effekte;
    const fein = alle.some((e) => e.an && brauchtBild(e));
    const element = bildelement;
    let bild = 0;
    let zuletzt = 0;
    const beginn = performance.now();

    function male(jetzt: number) {
      bild = requestAnimationFrame(male);
      if (document.hidden || jetzt - zuletzt < TAKT) return;
      zuletzt = jetzt;
      const quelle: Bildquelle | null = element && element.complete && element.naturalWidth > 0 ? { bild: element, b: element.naturalWidth, h: element.naturalHeight } : null;
      for (const { schicht, leinwand, c } of stifte) {
        const breite = leinwand.clientWidth;
        const hoehe = leinwand.clientHeight;
        if (breite < 2 || hoehe < 2) continue;
        const dichte = fein ? Math.min(2, window.devicePixelRatio || 1) : 1;
        const f = Math.min(dichte, (fein ? HOECHSTBREITE_BILDTEILE : HOECHSTBREITE) / breite);
        const b = Math.round(breite * f);
        const h = Math.round(hoehe * f);
        if (leinwand.width !== b || leinwand.height !== h) {
          leinwand.width = b;
          leinwand.height = h;
        }
        c.clearRect(0, 0, b, h);
        zeichne(c, alle, (jetzt - beginn) / 1000, bildflaeche(b, h, bildbreite, bildhoehe, passung), { mischung: schicht, quelle, ebene: ebeneHolen, hilfe: hilfeHolen });
      }
    }
    bild = requestAnimationFrame(male);
    return () => {
      cancelAnimationFrame(bild);
      for (const { leinwand, c } of stifte) c.clearRect(0, 0, leinwand.width, leinwand.height);
    };
  });
</script>

{#if sichtbar && laeuft}
  {#each liste as schicht (schicht)}
    <canvas bind:this={flaechen[schicht]} class="effekte" style:mix-blend-mode={MISCHEN[schicht]} data-testid="effekte" data-schicht={schicht || "standard"} aria-hidden="true"></canvas>
  {/each}
{/if}

<style>
  .effekte {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
</style>
