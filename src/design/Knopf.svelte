<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";

  type Props = HTMLButtonAttributes & {
    /** haupt: die eine wichtigste Handlung. neben: alles andere. still: unauffällig. gefahr: löschen und Ähnliches. */
    art?: "haupt" | "neben" | "still" | "gefahr";
    children: Snippet;
  };
  let { art = "neben", type = "button", children, ...rest }: Props = $props();
</script>

<button class="knopf {art}" {type} {...rest}>{@render children()}</button>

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
  .knopf:hover:not(:disabled) {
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
