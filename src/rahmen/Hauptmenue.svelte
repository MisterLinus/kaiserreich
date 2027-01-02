<script lang="ts">
  // Das Hauptmenü, mit dem die App beginnt: Logo in der Ecke, große Knöpfe
  // und dahinter die Hintergründe des Datenordners, die sich abwechseln.
  // Im Sparmodus bleibt es bei einem ruhigen Bild.
  import { untrack } from "svelte";
  import { fade } from "svelte/transition";
  import Effektbild from "../design/Effektbild.svelte";
  import { ebenenpfad } from "../lib/effekte";
  import Hintergrundfilm from "../design/Hintergrundfilm.svelte";
  import Szenenfilm from "../design/Szenenfilm.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import NeuFuerDich from "../ansichten/NeuFuerDich.svelte";
  import { dateiUrl, ladeSpiele } from "../lib/kern";
  import { beiNeuerWelt } from "../lib/spiele.svelte";
  import { spieleseite } from "../lib/wiki.svelte";
  import { menuepunkte, festerHintergrund, mische, ohneVideos, type Menuepunkt, type Rolle } from "../lib/menue";
  import { FEEDBACK, seitentitel } from "../lib/seiten";
  import { BEFEHLE, tasteFuer } from "../lib/tasten";
  import { szeneBrauchbar } from "../lib/szene/ablauf";
  import { bogenliste } from "../lib/bogenliste.svelte";
  import { kampagnen } from "../lib/kampagnen.svelte";
  import { neues } from "../lib/neues.svelte";
  import { ladeAlleLeseecken } from "../lib/leseecke.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  // Ein angemeldeter Spieler sieht nur, was für Spieler gedacht ist (Schritt 8).
  const rolle: Rolle = $derived(z.rolle === "spieler" ? "spieler" : "spielleitung");
  // „Spiele“ (0.6.25) führt zur ersten Welt, in der es welche gibt. Ein Spieler
  // sieht den Knopf erst, wenn bei ihm Spiele angekommen sind.
  const spielwelten = $derived((z.bereiche ?? []).filter((b) => b.art === "welt" && b.id && b.einstellungen?.wiki?.raetsel !== false).map((b) => b.id!));
  let beimSpieler = $state<string | null>(null);
  const spielwelt = $derived(rolle === "spieler" ? (beimSpieler && spielwelten.includes(beimSpieler) ? beimSpieler : null) : (spielwelten[0] ?? null));
  async function sucheSpiele(welten: string[], gilt: () => boolean) {
    for (const id of welten) {
      const da = await ladeSpiele(id).then((s) => !!s?.spiele, () => false);
      if (!gilt()) return;
      if (da) return void (beimSpieler = id);
    }
    beimSpieler = null;
  }
  $effect(() => {
    if (rolle !== "spieler") return;
    const welten = spielwelten;
    let gilt = true;
    void sucheSpiele(welten, () => gilt);
    const ab = beiNeuerWelt(() => void sucheSpiele(welten, () => gilt));
    return () => {
      gilt = false;
      ab();
    };
  });
  const punkte = $derived(menuepunkte(rolle).filter((p) => (p.id !== "penpaper" || z.darfPenPaper) && (p.id !== "spiele" || !!spielwelt)));

  // Neues aus den Kampagnen eines Spielers (0.6.23), als Zahl an „Pen & Paper“.
  $effect(() => (rolle === "spieler" && z.darfPenPaper ? untrack(() => kampagnen.oeffne()) : undefined));
  const neueKampagnen = $derived((kampagnen.stand?.sichten ?? []).map((k) => ({ name: k.name || "Ohne Namen", zahl: neues.in(k).length })).filter((k) => k.zahl));

  const einstellung = $derived(z.menue?.einstellung);
  // Auf Wunsch zufällig, einmal beim Start der App gemischt.
  const gemischt = $derived(einstellung?.zufaellig ? mische(z.menue?.hintergruende ?? []) : (z.menue?.hintergruende ?? []));
  const sparmodus = $derived(z.ruhig);
  // Die Art „interaktiv“ (0.6.27): Ein Hintergrund bleibt stehen. Wechsel,
  // Zufall und Markierung ruhen solange.
  const fest = $derived(festerHintergrund(z.menue));
  const fassung = $derived(fest && einstellung?.fassung === "standbild" ? "1080p" : einstellung?.fassung);
  const hintergruende = $derived.by(() => {
    if (!sparmodus && fassung !== "standbild") return fest ? [fest] : gemischt;
    const still = ohneVideos(fest ? [fest] : gemischt);
    return still.length > 0 ? still : ohneVideos(gemischt);
  });
  // Effekte ruhen im Sparmodus, wenn sie abgeschaltet sind, und solange
  // der Bildschirmschoner das Menü verdeckt.
  const bewegt = $derived(!sparmodus && einstellung?.effekte !== false && !z.schonerAktiv);
  const wechselt = $derived(!!einstellung?.wechsel && !z.steht && hintergruende.length > 1);

  let stelle = $state(0);
  const bild = $derived(hintergruende.length > 0 ? hintergruende[stelle % hintergruende.length] : null);

  // ---------- Interaktive Fassung (0.5.4, 0.6.27) ----------
  // Sie läuft statt des kurzen Videos, mit eigenem Ton in der Lautstärke der
  // Menümusik, und bleibt stehen. Startet sie nicht, kommt das kurze Video.
  let ohneLang = $state<string[]>([]);
  const lang = $derived(bild && bild === fest && bild.lang && !ohneLang.includes(bild.pfad) ? bild.lang : null);
  const szene = $derived(lang && szeneBrauchbar(lang.szene) ? lang.szene : null);
  const filmMitTon = $derived(!!szene?.spuren?.length);
  // Vor den übrigen Effekten: Sonst klingt die Menümusik kurz an.
  $effect.pre(() => {
    z.filmMitTon = filmMitTon;
    return () => void (z.filmMitTon = false);
  });
  let filmToent = $state(false);
  let mappeOffen = $state(false);
  function oeffneMappe() {
    mappeOffen = true;
    z.kinoAktiv = true;
  }
  $effect(() => {
    if (!z.kinoAktiv) mappeOffen = false;
  });

  $effect(() => {
    if (!wechselt) return;
    const takt = Math.max(3, einstellung?.takt ?? 10) * 1000;
    const uhr = setInterval(() => (stelle = (stelle + 1) % hintergruende.length), takt);
    return () => clearInterval(uhr);
  });

  /** Was „Weiter“ wieder öffnet, in Worten. */
  const letzte = $derived.by(() => {
    if (z.begonnen) return z.flaeche.aktiveSeite;
    const b = z.sitzung?.bereiche[z.sitzung.fokus] ?? z.sitzung?.bereiche[0];
    return b?.tabs[b.aktiv];
  });
  const zuletzt = $derived(letzte ? seitentitel(letzte, z.bereiche, z.mitKi) : null);
  // Nach dem Start ist der Name des Charakters noch nicht geladen.
  $effect(() => {
    if (letzte && /^bogen(assistent)?:/.test(letzte) && !untrack(() => bogenliste.karten)) void bogenliste.lade();
  });

  function waehle(punkt: Menuepunkt) {
    switch (punkt.id) {
      case "weiter":
        return z.weiter();
      case "wiki":
        return z.oeffneWiki();
      case "penpaper":
        return z.oeffnePenPaper();
      case "leseecke":
        return z.oeffneSeite("lese-ecke");
      case "spiele":
        return spielwelt ? z.oeffneSeite(spieleseite(spielwelt)) : undefined;
      case "einstellungen":
        return z.oeffneSeite("einstellungen");
      case "patchnotes":
        return z.oeffneSeite("patchnotes");
      case "schliessen":
        return void z.schliesseFenster();
    }
  }

  // ---------- „Neu für dich“ nur in der Lese-Ecke (0.5.7) ----------
  // Ausgeblendet bleibt es hier nur, solange es wirklich in einer Lese-Ecke
  // steht. Fehlt es dort, erscheint es wieder: Sonst wäre es nirgends.
  let neuInEcke = $state<boolean | null>(null);
  $effect(() => {
    if (!z.schutz?.spieler || !einstellung?.neu_nur_leseecke) return;
    let gilt = true;
    ladeAlleLeseecken().then(
      (alle) => gilt && (neuInEcke = alle.some((b) => [...(b.ecke.baustein ?? []), ...(b.ecke.startbaustein ?? [])].some((x) => x.art === "neu"))),
      () => gilt && (neuInEcke = false),
    );
    return () => (gilt = false);
  });
  const neuVersteckt = $derived(!!einstellung?.neu_nur_leseecke && neuInEcke !== false);

  // ---------- Musik ----------
  // Gespielt wird in rahmen/Menuemusik.svelte, damit die Musik in den
  // Einstellungen weiterläuft.
  const stuecke = $derived(z.menue?.musik ?? []);

  /** Der Knopf im Menü betrifft nur das Menü; ob sie im Wiki läuft, steht in den Einstellungen. */
  function schalteMusik() {
    if (einstellung) z.speichereMenue({ ...einstellung, musik: !einstellung.musik });
  }

  // ---------- Kino-Modus (0.5.1) ----------
  // Blendet alles aus und zeigt nur den Hintergrund, bis zum ersten Klick
  // oder zur ersten Taste (App.svelte). Musik und Wechsel laufen weiter.
  const ZEIGER_RUHE = 2000;
  let zeigerWeg = $state(false);
  let zeigeruhr: ReturnType<typeof setTimeout> | undefined;
  let kinoknopf = $state<HTMLButtonElement | null>(null);
  let leinwand = $state<HTMLButtonElement | null>(null);
  function zeigerRegt() {
    zeigerWeg = false;
    clearTimeout(zeigeruhr);
    zeigeruhr = setTimeout(() => (zeigerWeg = true), ZEIGER_RUHE);
  }
  $effect(() => {
    if (!z.kinoAktiv) return;
    leinwand?.focus();
    zeigerRegt();
    return () => {
      clearTimeout(zeigeruhr);
      // Erst nach dem Umbau ist der Knopf wieder zu sehen.
      setTimeout(() => kinoknopf?.focus());
    };
  });
  // Verschwindet das Menü, etwa durch die Sperre, endet auch der Kino-Modus.
  $effect(() => () => void (z.kinoAktiv = false));

  const hauptmenueTaste = $derived(tasteFuer(BEFEHLE.find((b) => b.id === "ansicht.hauptmenue")!, z.kuerzel));
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<main class="menue" class:ruhig={sparmodus} class:kino={z.kinoAktiv} onpointerdown={() => z.musikStart?.()}>
  <div class="hintergrund" aria-hidden="true">
    {#if bild}
      {#key bild.pfad}
        <div class="schicht" transition:fade={{ duration: z.steht ? 0 : 1200 }}>
          {#if bild.art === "video"}
            {#if bild === fest && bild.lang && !ohneLang.includes(bild.pfad)}
              {@const diese = bild}
              <Szenenfilm
                lang={diese.lang!}
                {fassung}
                ton={einstellung?.musik ? Math.min(100, Math.max(0, einstellung.lautstaerke)) / 100 : 0}
                angehalten={z.schonerAktiv}
                lesen={mappeOffen}
                onscheitern={() => (ohneLang = [...ohneLang, diese.pfad])}
                ontonlage={(an) => (filmToent = an)}
              />
            {:else}
              <Hintergrundfilm film={bild} {fassung} />
            {/if}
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
      <h1 class="titelschrift">{z.info?.name ?? "Kaiserreich"}</h1>
      {#if z.info}
        <p class="leise klein" data-testid="version">Version {z.info.version}</p>
      {/if}
    </div>
    <!-- Die Schatztruhe führt zu allem, was gesichert ist. Sichern ist Sache
         der Spielleitung; ein Spieler bekommt neue Pakete von ihr. -->
    {#if rolle === "spielleitung"}
    <div class="ecke-knoepfe">
      <!-- 0.5.3: das Postfach mit der Zahl des Neuen. -->
      <button type="button" class="truhe holztafel" title="Feedback, Notizen und Kommentare der Spieler" onclick={() => z.oeffneSeite(FEEDBACK)}>
        <Zeichen name="sprechblase" /> <span>Postfach</span>
        {#if z.postNeu > 0}<span class="zahl" data-testid="feedback-neu">{z.postNeu} neu</span>{/if}
      </button>
      <button type="button" class="truhe holztafel" title="Sicherungen, Speicherplätze und Papierkorb" onclick={() => z.oeffneSeite("gesichertes")}>
        <Zeichen name="truhe" /> <span>Gesichertes</span>
      </button>
    </div>
    {/if}
  </header>

  <nav aria-label="Hauptmenü">
    {#each punkte as punkt (punkt.id)}
      {@const wartet = punkt.id === "weiter" && z.wikiVorgelesen === "laeuft"}
      <button type="button" class="holztafel gross" class:leuchtet={punkt.id === "weiter" && !wartet} disabled={wartet} onclick={() => waehle(punkt)}>
        <span class="titelschrift">{punkt.name}</span>
        {#if wartet}
          <span class="zusatz" data-testid="weiter-wartet">
            {z.wikiLaden ? `Wiki wird gelesen: ${z.wikiLaden.fertig.toLocaleString("de-DE")} von ${z.wikiLaden.gesamt.toLocaleString("de-DE")}` : "Wiki wird gelesen …"}
          </span>
        {:else if punkt.id === "penpaper" && neueKampagnen.length}
          <span class="zusatz" data-testid="kampagnen-neu">{neueKampagnen.map((k) => `${k.name}: ${k.zahl} neu`).join(", ")}</span>
        {:else if punkt.id === "weiter" && zuletzt}
          <span class="zusatz">Zuletzt: {zuletzt}</span>
        {/if}
      </button>
    {/each}
    {#if z.wikiVorgelesen === "fehler"}
      <p class="vorlesefehler" role="status">Das Wiki ließ sich beim Start nicht vorlesen. „Weiter“ geht trotzdem, die erste Seite braucht dann etwas länger.</p>
    {/if}
  </nav>
  {#if z.schutz?.spieler && !neuVersteckt}
    <div class="neuigkeiten"><NeuFuerDich /></div>
  {/if}

  <footer>
    <div class="musik">
      {#if stuecke.length > 0 || filmMitTon}
        <button type="button" class="klein-knopf holztafel" aria-pressed={!!einstellung?.musik} onclick={schalteMusik}>
          {filmMitTon ? "Ton" : "Musik"} {einstellung?.musik ? "an" : "aus"}
        </button>
        <span class="leise klein" data-testid="musikstand">
          {!einstellung?.musik ? "" : (filmMitTon ? filmToent : z.musikLaeuft) ? "läuft" : "beginnt mit dem ersten Klick"}
        </span>
      {:else}
        <span class="leise klein" data-testid="musikstand" title={z.menue ? `Musikdateien gehören in den Ordner ${z.menue.musik_ordner}` : undefined}>
          Noch keine Menümusik hinterlegt
        </span>
      {/if}
      {#if bild}
        <button type="button" class="klein-knopf holztafel" title="Zeigt nur den Hintergrund. Ein Klick oder eine Taste beendet es." bind:this={kinoknopf} onclick={() => (z.kinoAktiv = true)}>Kino-Modus</button>
      {/if}
      {#if szene?.mappe}
        <button type="button" class="klein-knopf holztafel" title="Zeigt die Mappe groß. Ein Klick oder eine Taste schließt sie." onclick={oeffneMappe}>Mappe ansehen</button>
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
  {#if z.kinoAktiv}
    <button
      type="button"
      class="leinwand"
      class:ohne-zeiger={zeigerWeg}
      aria-label={mappeOffen ? "Mappe schließen" : "Kino-Modus beenden"}
      bind:this={leinwand}
      onpointermove={zeigerRegt}
      onclick={() => (z.kinoAktiv = false)}
      oncontextmenu={() => (z.kinoAktiv = false)}
    ></button>
  {/if}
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
  /* Im Kino-Modus liegt das Menü über dem ganzen Fenster, samt Leiste und
     Hinweisen, und zeigt nur noch den Hintergrund. */
  .menue.kino {
    position: fixed;
    inset: 0;
    z-index: 90;
  }
  .menue.kino > :not(.hintergrund, .leinwand) {
    visibility: hidden;
  }
  .leinwand {
    position: absolute;
    inset: 0;
    padding: 0;
    border: 0;
    outline: none;
    background: none;
  }
  .leinwand.ohne-zeiger {
    cursor: none;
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
  .schicht img {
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
    padding: 0 var(--abstand-5);
    font: 600 var(--text-normal) var(--schrift-foliant);
    cursor: pointer;
  }
  .ecke-knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    margin-left: auto;
  }
  .ecke-knoepfe .truhe {
    margin-left: 0;
  }
  .zahl {
    padding: 0 var(--abstand-2);
    border-radius: var(--ecke-rund);
    background: var(--holz-schein);
    color: var(--auf-holz-schein);
    text-shadow: none;
    font-size: 0.85em;
    font-weight: 600;
  }
  .truhe :global(svg) {
    width: 1.5rem;
    height: 1.5rem;
    color: var(--holz-text);
  }
  .neuigkeiten {
    position: absolute;
    top: 6rem;
    right: var(--abstand-6);
    bottom: 5rem;
    display: flex;
    align-items: flex-start;
    pointer-events: none;
  }
  .neuigkeiten > :global(*) {
    pointer-events: auto;
  }
  nav {
    align-self: center;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    width: min(24rem, 100%);
    max-height: 100%;
    overflow-y: auto;
    /* Oben und unten Platz für den Schein um „Weiter“. */
    padding: var(--abstand-5) var(--abstand-6);
  }
  nav button {
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: var(--abstand-1);
    min-height: 4rem;
    padding: var(--abstand-3) var(--abstand-6);
    font: inherit;
    font-size: 1.4rem;
    line-height: 1.15;
    text-align: left;
    cursor: pointer;
    transition: transform var(--tempo);
  }
  nav button:hover:not(:disabled) {
    transform: translateX(var(--abstand-1));
  }
  /* Bis das Wiki vorgelesen ist, wartet „Weiter“ (Schritt 11). */
  nav button:disabled {
    cursor: progress;
    transform: none;
  }
  .vorlesefehler {
    margin: 0;
    padding: var(--abstand-2) var(--abstand-3);
    border-radius: var(--ecke-2);
    background: color-mix(in oklab, var(--flaeche-1) 88%, transparent);
    font-size: var(--text-klein);
  }
  .zusatz {
    font-family: var(--schrift-foliant);
    font-size: var(--text-klein);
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
    padding: 0 var(--abstand-5);
    font: 600 var(--text-normal) var(--schrift-foliant);
    cursor: pointer;
  }
</style>
