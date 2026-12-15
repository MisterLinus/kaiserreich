<script lang="ts">
  // Das Hauptmenü, mit dem die App beginnt: Logo in der Ecke, große Knöpfe
  // und dahinter die Hintergründe des Datenordners, die sich abwechseln.
  // Im Sparmodus bleibt es bei einem ruhigen Bild.
  import { fade } from "svelte/transition";
  import Effektbild from "../design/Effektbild.svelte";
  import { ebenenpfad } from "../lib/effekte";
  import Zeichen from "../design/Zeichen.svelte";
  import { dateiUrl, fensterAktion } from "../lib/kern";
  import { menuepunkte, mische, type Menuepunkt, type Rolle } from "../lib/menue";
  import { seitentitel } from "../lib/seiten";
  import { BEFEHLE, tasteFuer } from "../lib/tasten";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  // Bis zum Admin-Schutz (Schritt 8) arbeitet die App immer als Spielleitung.
  const rolle: Rolle = "spielleitung";
  const punkte = menuepunkte(rolle);

  const einstellung = $derived(z.menue?.einstellung);
  // Auf Wunsch zufällig, einmal beim Start der App gemischt.
  const hintergruende = $derived(einstellung?.zufaellig ? mische(z.menue?.hintergruende ?? []) : (z.menue?.hintergruende ?? []));
  const sparmodus = $derived(z.aussehen?.aussehen.sparmodus ?? false);
  // Effekte ruhen im Sparmodus, wenn sie abgeschaltet sind, und solange
  // der Bildschirmschoner das Menü verdeckt.
  const bewegt = $derived(!sparmodus && einstellung?.effekte !== false && !z.schonerAktiv);
  const wechselt = $derived(!!einstellung?.wechsel && !sparmodus && hintergruende.length > 1);

  let stelle = $state(0);
  const bild = $derived(hintergruende.length > 0 ? hintergruende[stelle % hintergruende.length] : null);

  $effect(() => {
    if (!wechselt) return;
    const takt = Math.max(3, einstellung?.takt ?? 10) * 1000;
    const uhr = setInterval(() => (stelle = (stelle + 1) % hintergruende.length), takt);
    return () => clearInterval(uhr);
  });

  /** Was „Weiter“ wieder öffnet, in Worten. */
  const zuletzt = $derived.by(() => {
    if (z.begonnen) return seitentitel(z.flaeche.aktiveSeite, z.bereiche);
    const b = z.sitzung?.bereiche[z.sitzung.fokus] ?? z.sitzung?.bereiche[0];
    const seite = b?.tabs[b.aktiv];
    return seite ? seitentitel(seite, z.bereiche) : null;
  });

  function waehle(punkt: Menuepunkt) {
    switch (punkt.id) {
      case "weiter":
        return z.weiter();
      case "wiki":
        return z.oeffneWiki();
      case "einstellungen":
        return z.oeffneSeite("einstellungen");
      case "schliessen":
        return void z.sichereSitzung().then(() => fensterAktion("schliessen").catch(() => {}));
    }
  }

  // ---------- Musik ----------
  const stuecke = $derived(z.menue?.musik ?? []);
  let stueck = $state(0);
  let spieler = $state<HTMLAudioElement | null>(null);
  let laeuft = $state(false);

  function spiele() {
    if (!spieler) return;
    spieler.volume = Math.min(100, Math.max(0, einstellung?.lautstaerke ?? 40)) / 100;
    // Der Bildschirmschoner läuft ohne Ton.
    if (einstellung?.musik && !z.schonerAktiv) {
      // Verweigert der eingebaute Browser den Start ohne Klick, beginnt die
      // Musik mit dem ersten Klick ins Menü.
      Promise.resolve(spieler.play?.()).catch(() => {});
    } else {
      spieler.pause?.();
    }
  }

  $effect(() => {
    void [einstellung?.musik, einstellung?.lautstaerke, stueck, spieler, z.schonerAktiv];
    spiele();
  });

  function schalteMusik() {
    if (einstellung) z.speichereMenue({ ...einstellung, musik: !einstellung.musik });
  }

  const hauptmenueTaste = $derived(tasteFuer(BEFEHLE.find((b) => b.id === "ansicht.hauptmenue")!, z.kuerzel));
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<main class="menue" class:ruhig={sparmodus} onpointerdown={() => !laeuft && spiele()}>
  <div class="hintergrund" aria-hidden="true">
    {#if bild}
      {#key bild.pfad}
        <div class="schicht" transition:fade={{ duration: sparmodus ? 0 : 1200 }}>
          {#if bild.art === "video"}
            <video src={dateiUrl(bild.pfad)} autoplay={!sparmodus} muted loop playsinline></video>
          {:else}
            <Effektbild quelle={dateiUrl(bild.pfad)} effekte={bild.effekte ?? []} ebenen={(name) => dateiUrl(ebenenpfad(bild.pfad, name))} bewegt={bewegt} fahrt={sparmodus ? 0 : Math.max(3, einstellung?.takt ?? 10) + 3} />
          {/if}
        </div>
      {/key}
    {:else}
      <div class="schicht ersatz"><img src="/logo.png" alt="" /></div>
    {/if}
  </div>
  <div class="schleier" aria-hidden="true"></div>

  <header class="ecke">
    <img src="/logo.png" alt="Kaiserreich-Logo" width="64" height="64" />
    <div>
      <h1>{z.info?.name ?? "Kaiserreich"}</h1>
      {#if z.info}
        <p class="leise klein" data-testid="version">Version {z.info.version}</p>
      {/if}
    </div>
    <!-- Die Schatztruhe führt zu allem, was gesichert ist. -->
    <button type="button" class="truhe" title="Sicherungen, Speicherplätze und Papierkorb" onclick={() => z.oeffneSeite("gesichertes")}>
      <Zeichen name="truhe" /> <span>Gesichertes</span>
    </button>
  </header>

  <nav aria-label="Hauptmenü">
    {#each punkte as punkt (punkt.id)}
      <button type="button" class:haupt={punkt.id === "weiter"} onclick={() => waehle(punkt)}>
        <span>{punkt.name}</span>
        {#if punkt.id === "weiter" && zuletzt}
          <span class="zusatz">Zuletzt: {zuletzt}</span>
        {/if}
      </button>
    {/each}
  </nav>

  <footer>
    <div class="musik">
      {#if stuecke.length > 0}
        <!-- svelte-ignore a11y_media_has_caption -->
        <audio
          bind:this={spieler}
          src={dateiUrl(stuecke[stueck % stuecke.length])}
          loop={stuecke.length === 1}
          onplaying={() => (laeuft = true)}
          onpause={() => (laeuft = false)}
          onended={() => (stueck = (stueck + 1) % stuecke.length)}
        ></audio>
        <button type="button" class="klein-knopf" aria-pressed={!!einstellung?.musik} onclick={schalteMusik}>
          Musik {einstellung?.musik ? "an" : "aus"}
        </button>
        <span class="leise klein" data-testid="musikstand">
          {!einstellung?.musik ? "" : laeuft ? "läuft" : "beginnt mit dem ersten Klick"}
        </span>
      {:else}
        <span class="leise klein" data-testid="musikstand" title={z.menue ? `Musikdateien gehören in den Ordner ${z.menue.musik_ordner}` : undefined}>
          Noch keine Menümusik hinterlegt
        </span>
      {/if}
    </div>
    <div class="rechts leise klein">
      {#if bild?.markierung}
        <span data-testid="hintergrund-von">{bild.markierung}</span>
      {/if}
      {#if hauptmenueTaste}
        <span>{hauptmenueTaste} führt jederzeit hierher zurück</span>
      {/if}
    </div>
  </footer>
</main>

<style>
  .menue {
    position: relative;
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-rows: auto 1fr auto;
    overflow: hidden;
    isolation: isolate;
    background: var(--flaeche-0);
  }
  .hintergrund,
  .schicht,
  .schleier {
    position: absolute;
    inset: 0;
  }
  .hintergrund {
    z-index: -2;
  }
  /* Bilder bringen ihr sanftes Heranfahren und ihre Effekte selbst mit. */
  .schicht img,
  .schicht video {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  /* Ohne eigene Hintergründe: ein ruhiger Verlauf mit dem Wappen. */
  .ersatz {
    display: grid;
    place-items: center;
    background: radial-gradient(ellipse at 70% 40%, var(--flaeche-3), var(--flaeche-0) 70%);
  }
  .ersatz img {
    width: min(60vh, 50vw);
    height: auto;
    margin-left: 35%;
    object-fit: contain;
    opacity: 0.16;
  }
  /* Der Schleier hält Knöpfe und Schrift vor jedem Bild lesbar. */
  .schleier {
    z-index: -1;
    background:
      linear-gradient(90deg, color-mix(in oklab, var(--flaeche-0) 88%, transparent), transparent 62%),
      linear-gradient(0deg, color-mix(in oklab, var(--flaeche-0) 70%, transparent), transparent 30%);
  }
  .ecke {
    display: flex;
    align-items: center;
    gap: var(--abstand-3);
    padding: var(--abstand-5) var(--abstand-6);
  }
  .ecke h1 {
    font-size: var(--text-titel);
  }
  .truhe {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-2);
    margin-left: auto;
    min-height: var(--ziel);
    padding: 0 var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    background: color-mix(in oklab, var(--flaeche-1) 82%, transparent);
    color: var(--text);
    font: inherit;
    cursor: pointer;
    box-shadow: var(--schatten-1);
    transition: border-color var(--tempo);
  }
  .truhe:hover {
    border-color: var(--akzent);
  }
  .truhe :global(svg) {
    width: 1.5rem;
    height: 1.5rem;
    color: var(--akzent);
  }
  nav {
    align-self: center;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    width: min(24rem, 100%);
    max-height: 100%;
    overflow-y: auto;
    padding: var(--abstand-2) var(--abstand-6);
  }
  nav button {
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: var(--abstand-1);
    min-height: 4rem;
    padding: var(--abstand-3) var(--abstand-5);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: color-mix(in oklab, var(--flaeche-1) 82%, transparent);
    color: var(--text);
    font: inherit;
    font-family: var(--schrift-titel);
    font-size: var(--text-gross);
    text-align: left;
    cursor: pointer;
    box-shadow: var(--schatten-1);
    transition:
      background var(--tempo),
      transform var(--tempo),
      border-color var(--tempo);
  }
  nav button:hover {
    background: var(--flaeche-2);
    border-color: var(--akzent);
    transform: translateX(var(--abstand-1));
  }
  nav button.haupt {
    background: var(--verlauf-akzent);
    border-color: transparent;
    color: var(--auf-akzent);
  }
  .zusatz {
    font-family: var(--schrift-text);
    font-size: var(--text-klein);
    opacity: 0.85;
  }
  footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-3);
    padding: var(--abstand-4) var(--abstand-6);
  }
  .musik,
  .rechts {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-4);
  }
  .klein-knopf {
    min-height: var(--ziel);
    padding: 0 var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    background: color-mix(in oklab, var(--flaeche-1) 82%, transparent);
    color: var(--text);
    font: inherit;
    font-size: var(--text-klein);
    cursor: pointer;
  }
  .klein-knopf:hover {
    border-color: var(--akzent);
  }
</style>
