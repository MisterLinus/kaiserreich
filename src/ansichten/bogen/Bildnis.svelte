<script lang="ts">
  // Das Bild des Charakters im Rahmen (0.6.2). Der Rahmen richtet sich nach
  // dem Bild, auch nach einem quadratischen (0.6.4).
  let { bild, name, klein = false }: { bild: string | null; name: string; klein?: boolean } = $props();
  let form = $state(2 / 3);
  $effect(() => {
    if (!bild) form = 2 / 3;
  });
  function miss(e: Event) {
    const b = e.currentTarget as HTMLImageElement;
    if (b.naturalWidth && b.naturalHeight) form = Math.min(1.4, Math.max(0.6, b.naturalWidth / b.naturalHeight));
  }
</script>

<div class="bildnis" class:klein style:aspect-ratio={form}>
  {#if bild}<img src={bild} onload={miss} alt={name ? `Bild von ${name}` : "Bild des Charakters"} />{:else}<span aria-hidden="true">{name.trim().charAt(0).toLocaleUpperCase("de") || "?"}</span>{/if}
</div>

<style>
  .bildnis {
    position: relative;
    box-sizing: border-box;
    width: 100%;
    max-width: 13rem;
    container-type: inline-size;
    border-radius: var(--ecke-1);
    background: var(--bogen-messing);
    box-shadow: var(--schatten-2);
  }
  .bildnis::after {
    content: "";
    position: absolute;
    inset: 0;
    border: 9.4cqw solid transparent;
    border-image: var(--bogen-rahmen) 45 / 9.4cqw stretch;
  }
  img,
  span {
    position: absolute;
    inset: 6cqw;
    width: calc(100% - 12cqw);
    height: calc(100% - 12cqw);
  }
  img {
    object-fit: cover;
    object-position: 50% 20%;
  }
  span {
    display: grid;
    place-items: center;
    background: var(--flaeche-3);
    color: var(--text-leise);
    font-family: var(--bogen-schrift-titel);
    font-size: 5rem;
  }
  .klein {
    max-width: 5.4rem;
  }
  .klein span {
    font-size: 2.2rem;
  }
</style>
