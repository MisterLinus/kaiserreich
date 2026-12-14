<script lang="ts">
  // Ein Hintergrundbild samt seinen bewegten Effekten. Bild und Effekte
  // liegen in derselben Hülle, damit beide gemeinsam heranfahren und die
  // Effekte an ihrer Stelle im Bild bleiben.
  import type { Effekt } from "../lib/effekte";
  import Effekte from "./Effekte.svelte";

  type Props = {
    quelle: string;
    effekte?: readonly Effekt[];
    /** Falsch zeigt nur das ruhige Bild. */
    bewegt?: boolean;
    passung?: "cover" | "contain";
    /** Sekunden für das sanfte Heranfahren. 0 lässt das Bild stehen. */
    fahrt?: number;
  };
  let { quelle, effekte = [], bewegt = true, passung = "cover", fahrt = 0 }: Props = $props();

  // Bis das Bild geladen ist, kennt niemand seine Maße.
  let masse = $state<{ b: number; h: number } | null>(null);
  const ruhe = typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;

  function geladen(ereignis: Event) {
    const bild = ereignis.currentTarget as HTMLImageElement;
    masse = { b: bild.naturalWidth || 16, h: bild.naturalHeight || 9 };
  }
</script>

<div class="bild" class:faehrt={fahrt > 0} style:animation-duration={`${fahrt}s`}>
  <img src={quelle} alt="" style:object-fit={passung} onload={geladen} />
  {#if masse && effekte.length > 0}
    <Effekte {effekte} bildbreite={masse.b} bildhoehe={masse.h} {passung} laeuft={bewegt && !ruhe} />
  {/if}
</div>

<style>
  .bild {
    position: absolute;
    inset: 0;
  }
  img {
    display: block;
    width: 100%;
    height: 100%;
  }
  .faehrt {
    animation: heranfahren 13s ease-out both;
  }
  @media (prefers-reduced-motion: reduce) {
    .faehrt {
      animation: none;
    }
  }
  @keyframes heranfahren {
    from {
      transform: scale(1);
    }
    to {
      transform: scale(1.06);
    }
  }
</style>
