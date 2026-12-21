<script lang="ts">
  // Die Bühne der Anmeldung: das Tor von Graugraben (Schritt 8). Solange
  // niemand angemeldet ist, steht die Szene im Leerlauf hinter dem Formular.
  // Nach der Anmeldung zaubert Arvid, das Tor öffnet sich, und erst danach
  // erscheint die App. Esc überspringt das. Im Sparmodus (oder bei
  // „Bewegung reduzieren“ in Windows) zeigt die Szene ein Standbild und
  // blendet nach der Anmeldung nur kurz ab. Der Ton ist ab Werk an und lässt
  // sich oben rechts ausschalten.
  import { untrack, type Snippet } from "svelte";
  import { holeZustand } from "../lib/zustand.svelte";
  import { beendeTor, gemerkteLautstaerke, ladeSzenenskript, merkeLautstaerke, merkeTon, setzeSzene, tonAn, tor, type Szene } from "../lib/tor.svelte";

  let { children }: { children?: Snippet } = $props();

  const z = holeZustand();
  let leinwand = $state<HTMLCanvasElement | null>(null);
  let ton = $state(tonAn());
  /** Erst wenn das Aussehen da ist, steht fest, ob der Sparmodus gilt. */
  let wartezeitUm = $state(false);
  const sparmodus = $derived(z.aussehen?.aussehen.sparmodus === true);
  /** Nur ob das Aussehen da ist; ein neu geladenes, gleiches Aussehen baut die Szene nicht neu. */
  const aussehenDa = $derived(z.aussehen !== null);
  const ruhig = () =>
    sparmodus || (typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches);

  let szene: Szene | null = null;

  /** 0.4.1: dieselbe Lautstärke wie die Menümusik. */
  const lautstaerke = $derived(z.menue?.einstellung.lautstaerke ?? gemerkteLautstaerke());
  $effect(() => {
    if (z.menue) merkeLautstaerke(z.menue.einstellung.lautstaerke);
  });
  $effect(() => {
    void lautstaerke;
    untrack(() => szene)?.volume?.(lautstaerke / 100);
  });

  $effect(() => {
    const t = setTimeout(() => (wartezeitUm = true), 1500);
    return () => clearTimeout(t);
  });

  $effect(() => {
    if (!leinwand || (!aussehenDa && !wartezeitUm)) return;
    // Öffnet sich das Tor gerade, bleibt die Szene, wie sie ist (Schritt 10:
    // nach der Anmeldung lädt die App das Aussehen neu, und eine zweite Szene
    // übermalte das öffnende Tor).
    if (untrack(() => tor.laeuft)) return;
    const ziel = leinwand;
    const reduced = ruhig();
    let vorbei = false;
    ladeSzenenskript()
      .then(() => window.Graugraben!(ziel, { reduced, volume: untrack(() => lautstaerke) / 100, onBlack: () => beendeTor() }))
      .then((neu) => {
        if (vorbei) {
          neu.destroy();
          return;
        }
        szene = neu;
        neu.audio(ton);
        setzeSzene(neu);
      })
      .catch(() => {
        // Ohne Szene meldet die Anmeldung wie bisher sofort an.
      });
    return () => {
      vorbei = true;
      if (!tor.laeuft) {
        szene?.destroy();
        setzeSzene(null);
      }
      szene = null;
    };
  });

  // Sicherheitsnetz: Bleibt das Ende der Szene aus (etwa im verdeckten
  // Fenster), geht es trotzdem weiter.
  $effect(() => {
    if (!tor.laeuft) return;
    const t = setTimeout(() => beendeTor(), ruhig() ? 2000 : 9000);
    return () => clearTimeout(t);
  });

  let freigeschaltet = false;
  /** Der eingebaute Browser startet Ton oft erst nach dem ersten Klick oder Tastendruck. */
  function erstesZeichen() {
    if (freigeschaltet || !szene) return;
    freigeschaltet = true;
    if (ton) szene.audio(true);
  }

  function taste(ereignis: KeyboardEvent) {
    erstesZeichen();
    if (!tor.laeuft) return;
    // Während sich das Tor öffnet, gehört die Tastatur der Szene.
    ereignis.preventDefault();
    ereignis.stopPropagation();
    if (ereignis.key === "Escape") beendeTor();
  }

  function schalteTon() {
    ton = !ton;
    merkeTon(ton);
    szene?.audio(ton);
  }
</script>

<svelte:window onkeydowncapture={taste} onpointerdowncapture={erstesZeichen} />

<div class="buehne buehne-16-9" class:bereit={tor.bereit} data-testid="torszene">
  <canvas bind:this={leinwand} class="leinwand" aria-hidden="true"></canvas>
  <div class="ebene">
    {#if tor.bereit && !tor.laeuft}
      <button type="button" class="ton" onclick={schalteTon} aria-pressed={ton} title={ton ? "Ton ausschalten" : "Ton einschalten"}>
        {ton ? "Ton an" : "Ton aus"}
      </button>
    {/if}
    {#if !tor.laeuft}
      {@render children?.()}
    {/if}
  </div>
</div>

<style>
  .buehne {
    flex: 1;
    position: relative;
    min-height: 0;
    /* Maße des 16:9-Bildes: .buehne-16-9 in design.css. */
    container-type: size;
  }
  .buehne.bereit {
    background: var(--buehne-grund);
  }
  .leinwand {
    position: absolute;
    left: var(--buehne-x);
    top: var(--buehne-y);
    width: var(--buehne-w);
    height: var(--buehne-h);
    visibility: hidden;
  }
  .bereit .leinwand {
    visibility: visible;
  }
  .ebene {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
  }
  .ton {
    position: absolute;
    top: calc(var(--buehne-y) + 0.75rem);
    right: calc(var(--buehne-x) + 0.75rem);
    z-index: 2;
    padding: 0.25rem 0.75rem;
    border: 1px solid var(--buehne-knopf-rand);
    border-radius: 999px;
    background: var(--buehne-knopf);
    color: var(--buehne-knopf-text);
    font-size: 0.8rem;
    cursor: pointer;
  }
  .ton:hover,
  .ton:focus-visible {
    background: var(--buehne-knopf-stark);
    color: var(--buehne-knopf-text-stark);
  }
</style>
