<script lang="ts">
  // Ein Grundwert oder eine Probe mit Plus und Minus (0.6.2).
  import type { Rechnung } from "../../lib/kern";
  import { blick, type Blickwert } from "../../lib/wertblick.svelte";
  import Punktzahl from "./Punktzahl.svelte";
  type Props = { /** Woraus der Wert am Ende besteht (0.6.4). */ herkunft?: Blickwert; name: string; zahl: number; dazu?: string; punkte: number; preis: Rechnung["preise"][string] | undefined; beschreibung?: string; /** Ob man die Zahl auch tippen kann, bei Proben (0.6.18). */ tippbar?: boolean; /** Warum es nicht höher geht (0.6.21). */ voll?: string; onpunkte: (n: number) => void };
  let { name, zahl, dazu = "", punkte, preis, beschreibung = "", herkunft, tippbar = false, voll = "Höchstwert", onpunkte }: Props = $props();
</script>

<li>
  <span class="name">{#if herkunft}<button type="button" class="wert" use:blick={{ wert: herkunft, tippen: true }} aria-label={`${name}: Herkunft zeigen`}>{name}</button>{:else}{name}{/if}{#if beschreibung}<span class="beschreibung">{beschreibung}</span>{/if}</span>
  <span class="knoepfe">
    <button type="button" aria-label={`${name}: einen Punkt weniger`} disabled={punkte <= 0} onclick={() => onpunkte(punkte - 1)}>−</button>
    {#if tippbar}<Punktzahl {name} {zahl} {punkte} {preis} {onpunkte} />{:else}<strong aria-live="polite" aria-label={`${name}: ${zahl}`}>{zahl}</strong>{/if}
    <button type="button" aria-label={`${name}: einen Punkt mehr`} disabled={!preis || preis.naechster === null} onclick={() => onpunkte(punkte + 1)}>+</button>
  </span>
  <span class="preis">
    {#if !preis || preis.naechster === null}{voll}{:else}nächster: {preis.naechster === 1 ? "1 Punkt" : `${preis.naechster} Punkte`}{/if}{dazu ? `, ${dazu}` : ""}
  </span>
</li>

<style>
  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 0 var(--abstand-3);
    padding: var(--abstand-1) 0;
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .name {
    font-weight: 600;
  }
  .beschreibung {
    display: block;
    font-size: var(--text-klein);
    font-weight: 400;
    color: var(--text-leise);
  }
  .knoepfe {
    display: grid;
    grid-template-columns: var(--ziel) 2em var(--ziel);
    align-items: center;
    text-align: center;
  }
  button {
    width: var(--ziel);
    height: var(--ziel);
    border: var(--rahmen) solid var(--bogen-linie);
    border-radius: 50%;
    background: var(--flaeche-1);
    color: inherit;
    font: inherit;
    font-size: var(--text-gross);
    line-height: 1;
    cursor: pointer;
  }
  .wert {
    width: auto;
    height: auto;
    padding: 0;
    border: 0;
    border-radius: 0;
    background: none;
    font-size: inherit;
    text-decoration: underline dotted;
    text-underline-offset: 3px;
  }
  .knoepfe button:hover:not(:disabled) {
    background: color-mix(in oklab, var(--bogen-messing-hell) 30%, var(--flaeche-1));
  }
  button:disabled {
    opacity: 0.4;
    cursor: default;
  }
  strong {
    font-size: 1.3em;
    font-variant-numeric: tabular-nums;
  }
  .preis {
    grid-column: 1 / -1;
    font-size: var(--text-klein);
    color: var(--text-leise);
    text-align: right;
  }
</style>
