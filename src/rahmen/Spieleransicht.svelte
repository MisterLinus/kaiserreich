<script lang="ts">
  // Das Band „Spieleransicht“ (Schritt 9): Solange die Spielleitung als
  // Spieler oder Gruppe schaut, steht es oben, damit sie nie vergisst, dass
  // sie gerade nichts ändern kann.
  import Zeichen from "../design/Zeichen.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const ansicht = $derived(z.schutz?.ansicht ?? null);
  const wer = $derived(!ansicht ? "" : ansicht.art === "ich" ? `${ansicht.name}, Spielleitung ausgeschaltet` : ansicht.art === "gruppe" ? `Gruppe ${ansicht.name}` : ansicht.name);
</script>

{#if ansicht}
  <div class="band" role="status" data-testid="spieleransicht">
    <Zeichen name="auge" />
    <strong>Spieleransicht</strong>
    <span>{wer}</span>
    <button type="button" onclick={() => z.zeigeAls(null)}>Zurück zur Spielleitung</button>
  </div>
{/if}

<style>
  .band {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    flex: none;
    padding: var(--abstand-1) var(--abstand-3);
    background: color-mix(in srgb, var(--akzent) 22%, var(--flaeche-1));
    border-bottom: var(--rahmen) solid var(--akzent);
    color: var(--text);
    font-size: 0.9rem;
  }
  span {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  button {
    border: var(--rahmen) solid var(--akzent);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: var(--text);
    font: inherit;
    padding: 0.15rem var(--abstand-2);
    cursor: pointer;
  }
</style>
