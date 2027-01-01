<script lang="ts">
  // Der Bildschirmschoner: Rührt sich eine Weile weder Maus noch Tastatur,
  // legt er sich über das Fenster und zeigt Bilder im Wechsel, ohne Ton.
  // Die erste Bewegung oder Taste beendet ihn.
  import { fade } from "svelte/transition";
  import Effektbild from "../design/Effektbild.svelte";
  import Hintergrundfilm from "../design/Hintergrundfilm.svelte";
  import { REGUNG } from "../lib/deckcraft";
  import { ebenenpfad } from "../lib/effekte";
  import { dateiUrl, type Menuehintergrund } from "../lib/kern";
  import { festerHintergrund, mische, ohneVideos } from "../lib/menue";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const e = $derived(z.schoner?.einstellung);
  const sparmodus = $derived(z.ruhig);

  // Eigene Bilder, wenn gewünscht und vorhanden, sonst die des Hauptmenüs.
  const bilder = $derived.by(() => {
    // Steht im Menü ein interaktiver Hintergrund, zeigt er hier sein einfaches Video (0.6.27).
    const fest = festerHintergrund(z.menue);
    const still = (l: Menuehintergrund[]) => (sparmodus || (!fest && z.menue?.einstellung.fassung === "standbild") ? ohneVideos(l) : l);
    const eigene = still(z.schoner?.eigene ?? []);
    const liste = z.menue?.hintergruende ?? [];
    const menue = still(fest ? [fest] : z.menue?.einstellung.zufaellig ? mische(liste) : liste);
    return e?.quelle === "eigene" && eigene.length > 0 ? eigene : menue.length > 0 ? menue : eigene;
  });
  const takt = $derived(Math.max(3, z.menue?.einstellung.takt ?? 10) * 1000);

  let stelle = $state(0);
  const bild = $derived(bilder.length > 0 ? bilder[stelle % bilder.length] : null);
  /** Kurz nach dem Erscheinen zählt eine Bewegung noch nicht, damit der
      Klick auf „Jetzt ansehen“ ihn nicht gleich wieder beendet. */
  let erschienen = 0;

  // Die Uhr läuft, solange der Schoner eingeschaltet und nicht zu sehen ist.
  let uhr: ReturnType<typeof setTimeout> | null = null;
  function stelleUhr() {
    if (uhr) clearTimeout(uhr);
    uhr = null;
    if (!e?.an || z.schonerAktiv || z.kinoAktiv || !z.bereit || z.einrichtung) return;
    uhr = setTimeout(() => {
      // Während einer Vorführung im Vollbild kommt er nie.
      if (document.fullscreenElement) stelleUhr();
      else z.schonerAktiv = true;
    }, Math.max(1, e.minuten) * 60_000);
  }

  $effect(() => {
    void [e?.an, e?.minuten, z.schonerAktiv, z.kinoAktiv, z.bereit, z.einrichtung];
    stelleUhr();
    return () => {
      if (uhr) clearTimeout(uhr);
    };
  });

  $effect(() => {
    if (!z.schonerAktiv) return;
    erschienen = Date.now();
    stelle = 0;
    if (bilder.length < 2) return;
    // Bei der Bewegung „aus“ bleibt ein Bild stehen.
    const fest = z.steht;
    const wechsel = setInterval(() => !fest && (stelle = (stelle + 1) % bilder.length), takt);
    return () => clearInterval(wechsel);
  });

  // Auch im Präsentations-Editor wird gearbeitet; er meldet es selbst.
  $effect(() => {
    window.addEventListener(REGUNG, regung);
    return () => window.removeEventListener(REGUNG, regung);
  });

  function regung() {
    if (z.schonerAktiv) {
      if (Date.now() - erschienen > 600) z.schonerAktiv = false;
    } else {
      stelleUhr();
    }
  }
</script>

<svelte:window onpointermove={regung} onpointerdown={regung} onwheel={regung} onkeydown={regung} ontouchstart={regung} />

{#if z.schonerAktiv}
  <div class="schoner" data-testid="bildschirmschoner" role="img" aria-label="Bildschirmschoner. Eine Taste oder Mausbewegung beendet ihn." transition:fade={{ duration: sparmodus ? 0 : 800 }}>
    {#if bild}
      {#key bild.pfad}
        <div class="schicht" transition:fade={{ duration: z.steht ? 0 : 1500 }}>
          {#if bild.art === "video"}
            <Hintergrundfilm film={bild} fassung={z.menue?.einstellung.fassung} />
          {:else}
            <Effektbild quelle={dateiUrl(bild.pfad)} effekte={bild.effekte ?? []} ebenen={(name) => dateiUrl(ebenenpfad(bild.pfad, name))} bewegt={!sparmodus && e?.effekte !== false} />
          {/if}
        </div>
      {/key}
    {:else}
      <div class="schicht ersatz"><img src="/logo.png" alt="" /></div>
    {/if}
  </div>
{/if}

<style>
  .schoner {
    position: fixed;
    inset: 0;
    z-index: 100;
    background: var(--flaeche-0);
    cursor: none;
  }
  .schicht {
    position: absolute;
    inset: 0;
  }
  .schicht img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .ersatz {
    display: grid;
    place-items: center;
    background: radial-gradient(ellipse at center, var(--flaeche-3), var(--flaeche-0) 70%);
  }
  .ersatz img {
    width: min(50vh, 50vw);
    height: auto;
    object-fit: contain;
    opacity: 0.25;
  }
</style>
