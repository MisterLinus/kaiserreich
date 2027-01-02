<script lang="ts">
  // Die Vorderseite eines Tagebuchbands (0.6.28): das gewählte Bild, darauf in
  // Druckbuchstaben der Titel und darunter klein die Nummer. Ohne Bild liegt
  // ein schlichter Einband da. Lange Titel werden kleiner, bis sie passen.
  let { bild = null, titel = "", nummer = "" }: { bild?: string | null; titel?: string; nummer?: string } = $props();
  let hell = $state(false);
  let feld = $state<HTMLElement>();
  let wort = $state<HTMLElement>();
  let breite = $state(0);

  /** Wie hell das Bild dort ist, wo der Titel steht: Danach richtet sich die Druckfarbe. */
  function miss(e: Event) {
    try {
      const c = document.createElement("canvas");
      [c.width, c.height] = [8, 8];
      const b = e.currentTarget as HTMLImageElement;
      const x = c.getContext("2d", { willReadFrequently: true });
      if (!x) return;
      x.drawImage(b, b.naturalWidth * 0.19, b.naturalHeight * 0.58, b.naturalWidth * 0.64, b.naturalHeight * 0.29, 0, 0, 8, 8);
      const d = x.getImageData(0, 0, 8, 8).data;
      let summe = 0;
      for (let i = 0; i < d.length; i += 4) summe += 0.3 * d[i] + 0.59 * d[i + 1] + 0.11 * d[i + 2];
      hell = summe / 64 > 112;
    } catch {
      hell = false;
    }
  }
  function passe() {
    if (!feld || !wort || !breite) return;
    let g = feld.clientWidth / 5.2;
    wort.style.fontSize = `${g}px`;
    while (g > 5 && (feld.scrollHeight > feld.clientHeight || wort.scrollWidth > feld.clientWidth)) wort.style.fontSize = `${(g -= 0.5)}px`;
  }
  $effect(() => {
    void [titel, nummer, breite];
    passe();
    void document.fonts?.load('600 20px "Tagebuch Lettern"').then(passe, () => {});
  });
</script>

<div class="einband" class:schlicht={!bild} class:hell bind:clientWidth={breite}>
  {#if bild}<img src={bild} alt="" draggable="false" onload={miss} />{/if}
  {#if titel || nummer}
    <div class="aufdruck" lang="de" bind:this={feld}>
      {#if titel}<b bind:this={wort}>{titel}</b>{/if}
      {#if nummer}<i>{nummer}</i>{/if}
    </div>
  {/if}
</div>

<style>
  .einband {
    position: relative;
    aspect-ratio: 2 / 3;
    border-radius: 4px 8px 8px 4px;
    overflow: hidden;
    box-shadow: var(--schatten-2);
  }
  .schlicht {
    background: linear-gradient(90deg, var(--tagebuch-falz), transparent 9%), var(--tagebuch-leder);
  }
  .schlicht::before {
    content: "";
    position: absolute;
    inset: 6% 6% 6% 12%;
    border: 2px solid var(--tagebuch-praegung);
    border-radius: 4px;
    opacity: 0.6;
  }
  img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: fill;
  }
  .aufdruck {
    position: absolute;
    left: 19%;
    right: 17%;
    top: 58%;
    bottom: 13%;
    display: grid;
    align-content: center;
    justify-items: center;
    gap: 6%;
    overflow: hidden;
    color: var(--tagebuch-praegung);
    font-family: "Tagebuch Lettern", var(--schrift-foliant);
    text-align: center;
    text-shadow: 0 1px 1px var(--tagebuch-falz);
  }
  .hell .aufdruck {
    color: var(--tagebuch-tinte);
    text-shadow: none;
  }
  b {
    max-width: 100%;
    font-weight: 600;
    line-height: 1.15;
    overflow-wrap: anywhere;
    hyphens: auto;
  }
  i {
    font-size: 0.8rem;
    font-style: normal;
  }
</style>
