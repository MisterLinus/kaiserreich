<script lang="ts">
  // Die Suche auf der Seite (Strg+F): markiert und zählt die Treffer, Enter
  // springt zum nächsten, Umschalt+Enter zum vorigen. Eingeklappte Beiträge
  // mit Treffern klappen auf. „Nur Treffer zeigen“ blendet die übrigen
  // Absätze aus, die Überschriften der Abschnitte mit Treffern bleiben.
  // Esc schließt die Suche, und die Seite sieht aus wie vorher. Die Suche
  // ändert nichts an den Daten.
  import { onDestroy, untrack } from "svelte";
  import Knopf from "../design/Knopf.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { bleibende, einheiten, sucheAufSeite, type Seitentreffer } from "../lib/seitensuche";

  let { wurzel, ruf, onschliessen }: { wurzel: () => HTMLElement | null; ruf: number; onschliessen: () => void } = $props();

  let eingabe = $state("");
  let nurTreffer = $state(false);
  let treffer = $state.raw<Seitentreffer[]>([]);
  let jetzt = $state(0);
  let feld = $state<HTMLInputElement | undefined>();

  /** Was die Suche an der Seite geändert hat, um es wieder zurückzusetzen. */
  const geoeffnet = new Set<HTMLDetailsElement>();
  const ausgeblendet = new Map<HTMLElement, string>();

  const kannMarkieren = typeof CSS !== "undefined" && "highlights" in CSS && typeof Highlight !== "undefined";

  function markiere() {
    if (!kannMarkieren) return;
    CSS.highlights.set("seitensuche", new Highlight(...treffer.map((t) => t.range)));
    const j = treffer[jetzt];
    if (j) CSS.highlights.set("seitensuche-jetzt", new Highlight(j.range));
    else CSS.highlights.delete("seitensuche-jetzt");
  }

  function zeigeAlles() {
    for (const [e, alt] of ausgeblendet) e.style.display = alt;
    ausgeblendet.clear();
  }

  function filtere() {
    zeigeAlles();
    const w = wurzel();
    if (!nurTreffer || !w || !eingabe.trim()) return;
    const bleibt = bleibende(w, treffer);
    for (const e of einheiten(w)) {
      if (bleibt.has(e)) continue;
      ausgeblendet.set(e, e.style.display);
      e.style.display = "none";
    }
  }

  /** Öffnet eingeklappte Beiträge, in denen ein Treffer steht. */
  function klappeAuf() {
    for (const t of treffer) {
      for (let d = t.einheit.closest("details"); d; d = d.parentElement?.closest("details") ?? null) {
        if (!d.open) {
          d.open = true;
          geoeffnet.add(d);
        }
      }
    }
  }

  function suche() {
    const w = wurzel();
    treffer = w ? sucheAufSeite(w, eingabe) : [];
    jetzt = 0;
    klappeAuf();
    filtere();
    markiere();
    zeigeJetzt();
  }

  function zeigeJetzt() {
    const t = treffer[jetzt];
    if (!t) return;
    const ziel = t.range.startContainer.parentElement ?? t.einheit;
    ziel.scrollIntoView?.({ block: "center", behavior: "smooth" });
  }

  function springe(um: 1 | -1) {
    if (!treffer.length) return;
    jetzt = (jetzt + um + treffer.length) % treffer.length;
    markiere();
    zeigeJetzt();
  }

  function schliesse() {
    zeigeAlles();
    for (const d of geoeffnet) d.open = false;
    geoeffnet.clear();
    if (kannMarkieren) {
      CSS.highlights.delete("seitensuche");
      CSS.highlights.delete("seitensuche-jetzt");
    }
    onschliessen();
  }

  function taste(e: KeyboardEvent) {
    if (e.key === "Enter") {
      e.preventDefault();
      springe(e.shiftKey ? -1 : 1);
    } else if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      schliesse();
    }
  }

  // Bei jeder Eingabe neu suchen, kurz nach dem Tippen.
  $effect(() => {
    void eingabe;
    const uhr = setTimeout(() => untrack(suche), 120);
    return () => clearTimeout(uhr);
  });

  // Strg+F noch einmal: ins Feld und alles markiert.
  $effect(() => {
    void ruf;
    feld?.focus();
    feld?.select();
  });

  onDestroy(() => {
    zeigeAlles();
    if (kannMarkieren) {
      CSS.highlights.delete("seitensuche");
      CSS.highlights.delete("seitensuche-jetzt");
    }
  });
</script>

<div class="seitensuche" role="search" aria-label="Auf der Seite suchen" data-seitensuche-aus>
  <input bind:this={feld} bind:value={eingabe} onkeydown={taste} placeholder="Auf der Seite suchen …" aria-label="Auf der Seite suchen" spellcheck="false" autocomplete="off" />
  <span class="zahl" role="status" aria-live="polite">{eingabe.trim() ? (treffer.length ? `${jetzt + 1} von ${treffer.length}` : "Keine Treffer") : ""}</span>
  <Knopf art="still" disabled={!treffer.length} onclick={() => springe(-1)} aria-label="Voriger Treffer" title="Voriger Treffer (Umschalt+Enter)"><span aria-hidden="true">↑</span></Knopf>
  <Knopf art="still" disabled={!treffer.length} onclick={() => springe(1)} aria-label="Nächster Treffer" title="Nächster Treffer (Enter)"><span aria-hidden="true">↓</span></Knopf>
  <label class="nur">
    <input type="checkbox" bind:checked={nurTreffer} onchange={() => (filtere(), markiere())} />
    Nur Treffer zeigen
  </label>
  <Knopf art="still" onclick={schliesse} aria-label="Suche schließen" title="Schließen (Esc)"><Zeichen name="schliessen" /></Knopf>
</div>

<style>
  .seitensuche {
    position: sticky;
    top: 0;
    z-index: 30;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
    margin: var(--abstand-2) auto 0;
    width: min(46rem, calc(100% - 2 * var(--abstand-3)));
    padding: var(--abstand-1) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  input:not([type]) {
    flex: 1;
    min-width: 10rem;
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .zahl {
    min-width: 6rem;
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .nur {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
  }
  :global(::highlight(seitensuche)) {
    background-color: color-mix(in srgb, var(--akzent) 35%, transparent);
  }
  :global(::highlight(seitensuche-jetzt)) {
    background-color: var(--akzent);
    color: var(--auf-akzent);
  }
</style>
