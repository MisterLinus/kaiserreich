<script lang="ts">
  import type { Snippet } from "svelte";

  type Art = "info" | "erfolg" | "warnung" | "fehler";
  type Props = {
    art?: Art;
    /** Für Muster und Dauertexte: wird Vorleseprogrammen nicht als neue Meldung angesagt. */
    ruhig?: boolean;
    children: Snippet;
  };
  let { art = "info", ruhig = false, children }: Props = $props();

  // Der Status steht immer auch als Wort da, nie nur als Farbe.
  const WORT: Record<Art, string> = {
    info: "Hinweis",
    erfolg: "Erledigt",
    warnung: "Achtung",
    fehler: "Fehler",
  };
</script>

<p class="hinweis {art}" role={ruhig ? undefined : art === "fehler" ? "alert" : "status"}>
  <strong>{WORT[art]}:</strong>
  {@render children()}
</p>

<style>
  .hinweis {
    --farbe: var(--info);
    padding: var(--abstand-2) var(--abstand-3);
    border-left: 4px solid var(--farbe);
    border-radius: var(--ecke-1);
    background: color-mix(in oklab, var(--farbe) 14%, var(--flaeche-1));
  }
  strong {
    color: var(--farbe);
  }
  .erfolg {
    --farbe: var(--erfolg);
  }
  .warnung {
    --farbe: var(--warnung);
  }
  .fehler {
    --farbe: var(--gefahr);
  }
</style>
