<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";

  type Props = HTMLButtonAttributes & {
    /** haupt: die eine wichtigste Handlung. neben: alles andere. still: unauffällig. gefahr: löschen und Ähnliches. holz: Holztafel mit Goldrand, nur an den vereinbarten Stellen (Phase 4, Schritt C). */
    art?: "haupt" | "neben" | "still" | "gefahr" | "holz";
    children: Snippet;
  };
  let { art = "neben", type = "button", children, ...rest }: Props = $props();
</script>

<button class="knopf {art}" class:holztafel={art === "holz"} {type} {...rest}>{@render children()}</button>

<style>
  .knopf {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
    min-width: var(--ziel);
    padding: 0 var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
    color: var(--text);
    font: inherit;
    font-weight: 600;
    /* Knopftext bleibt einzeilig. */
    white-space: nowrap;
    cursor: pointer;
    transition:
      background var(--tempo),
      border-color var(--tempo),
      transform var(--tempo);
  }
  /* `:where` zählt nicht mit: Sonst gewänne diese Regel gegen die Farben von „haupt“ und „gefahr“ unten. */
  .knopf:hover:not(:disabled):where(:not(.holz)) {
    background: var(--flaeche-3);
  }
  .knopf:active:not(:disabled) {
    transform: translateY(1px);
  }
  .knopf:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .haupt {
    border-color: transparent;
    background: var(--verlauf-akzent);
    color: var(--auf-akzent);
    box-shadow: var(--schatten-1);
  }
  .haupt:hover:not(:disabled) {
    background: var(--akzent-stark);
  }
  .holz {
    padding: 0 var(--abstand-5);
    font-family: var(--schrift-foliant);
  }
  .still {
    border-color: transparent;
    background: transparent;
  }
  .gefahr {
    border-color: var(--gefahr);
    color: var(--gefahr);
  }
  .gefahr:hover:not(:disabled) {
    background: color-mix(in oklab, var(--gefahr) 18%, var(--flaeche-2));
  }
</style>
