<script lang="ts" module>
  // Fassungen, die auf diesem PC nicht starten wollten. Bis zum nächsten
  // Start der App versucht sie niemand noch einmal.
  const gescheitert = new Set<string>();
</script>

<script lang="ts">
  // Ein Hintergrundvideo in der gewählten Fassung (0.5.3). Fehlt sie oder
  // startet sie nicht, kommt die nächste an die Reihe: 4K, 1080p, Standbild.
  import { dateiUrl, type Menuehintergrund, type Videofassung } from "../lib/kern";
  import { filmstufen } from "../lib/menue";

  type Props = { film: Menuehintergrund; fassung?: Videofassung };
  let { film, fassung = "1080p" }: Props = $props();

  /** So lange darf ein Video brauchen, bis das erste Bild da ist. */
  const GEDULD = 20_000;

  const stufen = $derived(filmstufen(film, fassung));
  let runde = $state(0);
  const quelle = $derived.by(() => {
    void runde;
    return stufen.find((s) => !gescheitert.has(s)) ?? null;
  });

  function naechste(pfad: string) {
    gescheitert.add(pfad);
    runde++;
  }

  /** Überwacht den Start und gibt das Video beim Verlassen ganz frei. */
  function waechter(video: HTMLVideoElement, pfad: string) {
    let uhr: ReturnType<typeof setTimeout> | undefined = setTimeout(() => naechste(pfad), GEDULD);
    const ruhe = () => {
      clearTimeout(uhr);
      uhr = undefined;
    };
    video.addEventListener("loadeddata", ruhe);
    return {
      destroy() {
        ruhe();
        video.removeEventListener("loadeddata", ruhe);
        video.pause();
        video.removeAttribute("src");
        video.load();
      },
    };
  }
</script>

{#if quelle}
  {#key quelle}
    <!-- Beim Freigeben meldet der Browser selbst noch einmal einen Fehler; dann ist kein `src` mehr da. -->
    <video
      src={dateiUrl(quelle)}
      autoplay
      muted
      loop
      playsinline
      use:waechter={quelle}
      onerror={(e) => e.currentTarget.hasAttribute("src") && naechste(quelle)}
    ></video>
  {/key}
{:else if film.standbild}
  <img src={dateiUrl(film.standbild)} alt="" />
{:else}
  <img class="ersatz" src="/logo.png" alt="" />
{/if}

<style>
  video,
  img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .ersatz {
    object-fit: contain;
    opacity: 0.25;
  }
</style>
