<script lang="ts">
  // „Ausschnitt ändern“ (0.6.27): das Profilbild im Kreis verschieben und
  // zoomen, mit Maus, Fingern oder Tasten. Gespeichert werden nur Lage und Zoom.
  import { untrack } from "svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { HOECHSTER_ZOOM, zoomVon } from "../../lib/bildlage";
  import type { Bildmitte, Spielersicht } from "../../lib/kern";
  import { geschoben, gezoomt, lageVon, UEBLICH } from "../../lib/profilbild";
  import { spielerwelt as welt } from "../../lib/spielerwelt.svelte";
  import Fenster from "../bogen/Fenster.svelte";
  import Profilbild from "./Profilbild.svelte";

  let { s, laeuft = false, onfertig, onschliessen }: { s: Spielersicht; laeuft?: boolean; /** `null` heißt: der übliche Ausschnitt. */ onfertig: (m: Bildmitte | null) => void; onschliessen: () => void } = $props();
  const p = $derived(s.profil);
  const src = $derived(p.bilddatei ? welt.bild(p.bildwer ?? "", p.bilddatei) : (welt.artikel[p.bild]?.bild ?? null));
  let wahl = $state.raw<Bildmitte | null>(untrack(() => s.profil.ausschnitt ?? null));
  const m = $derived(wahl ?? UEBLICH);
  let breite = $state(0);
  let hoehe = $state(0);
  const mass = $derived(breite && hoehe ? { width: breite, height: hoehe } : null);
  let kreis = $state<HTMLElement | null>(null);
  const schiebe = (dx: number, dy: number) => void (mass && (wahl = geschoben(mass, m, dx, dy)));
  const zoome = (zoom: number) => void (mass && (wahl = gezoomt(mass, m, zoom)));

  // Ein Finger schiebt, zwei zoomen.
  const finger = new Map<number, { x: number; y: number }>();
  const abstand = () => { const [a, b] = [...finger.values()]; return Math.hypot(a.x - b.x, a.y - b.y); };
  function an(e: PointerEvent) {
    if (finger.size > 1 || e.button > 0) return;
    (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
    finger.set(e.pointerId, { x: e.clientX, y: e.clientY });
  }
  function bewegt(e: PointerEvent) {
    const vorher = finger.get(e.pointerId);
    if (!vorher || !kreis) return;
    const weite = kreis.getBoundingClientRect().width || 1;
    const davor = finger.size === 2 ? abstand() : 0;
    finger.set(e.pointerId, { x: e.clientX, y: e.clientY });
    // Bei zweien zählt die Mitte zwischen ihnen, also je Finger die Hälfte.
    schiebe((e.clientX - vorher.x) / weite / finger.size, (e.clientY - vorher.y) / weite / finger.size);
    if (davor > 10) zoome((zoomVon(m) * abstand()) / davor);
  }
  const ab = (e: PointerEvent) => void finger.delete(e.pointerId);
  // Die Seite darunter soll nicht mitrollen, deshalb von Hand und nicht still.
  $effect(() => {
    const k = kreis;
    if (!k) return;
    const rad = (e: WheelEvent) => {
      e.preventDefault();
      zoome(zoomVon(m) * (e.deltaY < 0 ? 1.1 : 1 / 1.1));
    };
    k.addEventListener("wheel", rad, { passive: false });
    return () => k.removeEventListener("wheel", rad);
  });
  function taste(e: KeyboardEvent) {
    const weg = e.shiftKey ? 0.1 : 0.02;
    const richtung: Record<string, [number, number]> = { ArrowLeft: [-weg, 0], ArrowRight: [weg, 0], ArrowUp: [0, -weg], ArrowDown: [0, weg] };
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    if (richtung[e.key]) schiebe(...richtung[e.key]);
    else if (e.key === "+" || e.key === "=") zoome(zoomVon(m) + 0.1);
    else if (e.key === "-") zoome(zoomVon(m) - 0.1);
    else return;
    e.preventDefault();
  }
</script>

<Fenster titel="Ausschnitt ändern" {onschliessen}>
  {#if src}
    <p class="leise">Zieh das Bild an die richtige Stelle. Näher heran geht es mit dem Regler, dem Mausrad oder zwei Fingern. Auf der Tastatur schieben die Pfeiltasten, Plus und Minus zoomen.</p>
    <div class="werkbank">
      <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
      <div class="kreis" bind:this={kreis} role="group" aria-label="Ausschnitt, mit Pfeiltasten, Plus und Minus" tabindex="0" onpointerdown={an} onpointermove={bewegt} onpointerup={ab} onpointercancel={ab} onkeydown={taste}>
        <img {src} alt="" draggable="false" style={lageVon(m)} bind:naturalWidth={breite} bind:naturalHeight={hoehe} />
      </div>
      <div class="vorschau">
        <figure><Profilbild {s} groesse={128} ring ausschnitt={m} /><figcaption>Im Profil</figcaption></figure>
        <figure><Profilbild {s} groesse={72} ausschnitt={m} /><figcaption>Seite „Spieler“</figcaption></figure>
      </div>
    </div>
    <label class="zoom">Zoom <input type="range" min="1" max={HOECHSTER_ZOOM} step="0.05" value={zoomVon(m)} disabled={!mass} oninput={(e) => zoome(+e.currentTarget.value)} /> <span>{zoomVon(m).toLocaleString("de-DE", { maximumFractionDigits: 2 })}-fach</span></label>
  {:else}
    <p>Das Bild ist noch nicht auf diesem PC angekommen. Nach dem nächsten Abgleich geht es.</p>
  {/if}
  {#snippet fuss()}
    <Knopf art="haupt" disabled={laeuft || !mass} onclick={() => onfertig(wahl)}>Übernehmen</Knopf>
    <Knopf onclick={onschliessen}>Abbrechen</Knopf>
    <Knopf art="still" disabled={!wahl} onclick={() => (wahl = null)}>Zurücksetzen</Knopf>
  {/snippet}
</Fenster>

<style>
  p,
  figure {
    margin: 0;
  }
  .leise,
  figcaption {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .werkbank {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: center;
    gap: var(--abstand-5);
  }
  .kreis {
    width: min(18rem, 100%);
    aspect-ratio: 1;
    overflow: hidden;
    border-radius: 50%;
    outline: 2px solid var(--rand);
    cursor: grab;
    touch-action: none;
    user-select: none;
  }
  .kreis:active {
    cursor: grabbing;
  }
  .kreis:focus-visible {
    outline: 3px solid var(--akzent-text);
  }
  .kreis img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
    pointer-events: none;
  }
  /* Ein Rahmen steht über das Bild hinaus. Der Abstand lässt ihm Platz. */
  .vorschau {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: center;
    gap: var(--abstand-5);
    padding: var(--abstand-4);
  }
  figure {
    display: grid;
    justify-items: center;
    gap: var(--abstand-5);
  }
  .zoom {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  .zoom input {
    flex: 1;
    min-width: 10rem;
    min-height: var(--ziel);
  }
</style>
