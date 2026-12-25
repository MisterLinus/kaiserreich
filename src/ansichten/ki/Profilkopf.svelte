<script lang="ts">
  // Der Kopf der Figur neben einem Auftrag (0.5.8): ihr Bild, sonst ihr
  // Emblem. Nur Schmuck, der Name des Profils steht immer daneben. Zu einem
  // gelöschten Profil gibt es nur das Zeichen der KI.
  import Emblem from "../../design/Emblem.svelte";
  import Zeichen from "../../design/Zeichen.svelte";
  import { dateiUrl, type Kilage, type Kiprofilanzeige } from "../../lib/kern";
  import { mimik } from "../../lib/kifigur";

  let { von, lage = null }: { von: Kiprofilanzeige | undefined; lage?: Kilage | null } = $props();
  let fehlt = $state.raw<string[]>([]);
  const bild = $derived(von ? mimik(von, lage, fehlt) : null);
</script>

<span class="kopf" aria-hidden="true" style:--profilfarbe={von?.profil.figur.farbe}>
  {#if bild}<img src={dateiUrl(bild, 160)} alt="" loading="lazy" draggable="false" onerror={() => (fehlt = [...fehlt, bild])} />
  {:else if von}<Emblem name={von.profil.figur.emblem} farbe={von.profil.figur.farbe} />
  {:else}<Zeichen name="ki" />{/if}
</span>

<style>
  .kopf {
    display: grid;
    place-items: center;
    flex: none;
    width: 2.75rem;
    height: 2.75rem;
    overflow: hidden;
    border: 2px solid var(--profilfarbe, var(--rand));
    border-radius: 50%;
    background: var(--flaeche-1);
    color: var(--text-leise);
  }
  /* Das Gesicht sitzt bei einem Porträt oben. */
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: 50% 12%;
  }
  .kopf :global(svg[data-emblem]) {
    width: 85%;
    height: 85%;
  }
</style>
