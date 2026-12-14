<script lang="ts">
  import AussehenKarte from "./ansichten/AussehenKarte.svelte";
  import BausteineKarte from "./ansichten/BausteineKarte.svelte";
  import Auswahl from "./design/Auswahl.svelte";
  import Hinweis from "./design/Hinweis.svelte";
  import Karte from "./design/Karte.svelte";
  import Knopf from "./design/Knopf.svelte";
  import Textfeld from "./design/Textfeld.svelte";
  import { wendeAussehenAn } from "./design/aussehen";
  import {
    fehlertext,
    hintergrundUrl,
    ladeAppInfo,
    ladeArbeitsbereiche,
    ladeAussehen,
    ladeDatenort,
    legeArbeitsbereichAn,
    type AppInfo,
    type Arbeitsbereich,
    type Art,
    type AussehenAntwort,
    type Datenort,
    type Ortsart,
  } from "./lib/kern";

  const ORTSARTEN: Record<Ortsart, string> = {
    stick: "Stick-Modus: Die Daten liegen neben der App.",
    gewaehlt: "Selbst gewählter Ordner",
    standard: "Standardordner in deinen Dokumenten",
    vorgabe: "Testordner",
  };
  const ARTEN: { wert: Art; anzeige: string }[] = [
    { wert: "welt", anzeige: "Welt" },
    { wert: "kampagne", anzeige: "Kampagne" },
    { wert: "schreibprojekt", anzeige: "Schreibprojekt" },
  ];
  const artName = (art: Art) => ARTEN.find((a) => a.wert === art)?.anzeige ?? art;

  let info = $state<AppInfo | null>(null);
  let ort = $state<Datenort | null>(null);
  let bereiche = $state<Arbeitsbereich[]>([]);
  let aussehen = $state<AussehenAntwort | null>(null);
  let fehler = $state<string | null>(null);

  let name = $state("");
  let art = $state<Art>("welt");
  let beschaeftigt = $state(false);
  let formularfehler = $state<string | null>(null);

  // Welche Ansicht gerade zu sehen ist. Die richtige Navigation mit
  // Seitenleiste und Tabs folgt in Schritt 4.
  let ansicht = $state<"start" | "einstellungen">("start");

  $effect(() => {
    // Das Aussehen zuerst, damit die App gleich im richtigen Design erscheint.
    ladeAussehen()
      .then((a) => {
        wendeAussehenAn(a.aussehen, hintergrundUrl(a));
        aussehen = a;
      })
      .catch(() => {});
    Promise.all([ladeAppInfo(), ladeDatenort(), ladeArbeitsbereiche()])
      .then(([i, o, b]) => {
        info = i;
        ort = o;
        bereiche = b;
      })
      .catch((e) => (fehler = fehlertext(e)));
  });

  async function anlegen(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    formularfehler = null;
    beschaeftigt = true;
    try {
      await legeArbeitsbereichAn(name, art);
      name = "";
      bereiche = await ladeArbeitsbereiche();
    } catch (e) {
      formularfehler = fehlertext(e);
    } finally {
      beschaeftigt = false;
    }
  }
</script>

<main id="top">
  <header>
    <img src="/logo.png" alt="Kaiserreich-Logo" width="96" height="96" />
    <div>
      <h1>{info?.name ?? "Kaiserreich"}</h1>
      {#if info}
        <p class="leise" data-testid="version">Version {info.version}</p>
      {/if}
    </div>
    {#if info && ort}
      <div class="rechts">
        {#if ansicht === "start"}
          <Knopf onclick={() => (ansicht = "einstellungen")}>Einstellungen</Knopf>
        {:else}
          <Knopf onclick={() => (ansicht = "start")}>Zurück</Knopf>
        {/if}
      </div>
    {/if}
  </header>

  {#if fehler}
    <Hinweis art="fehler">Der Kern antwortet nicht: {fehler}</Hinweis>
  {:else if !info || !ort}
    <p class="leise">Lade …</p>
  {:else if ansicht === "einstellungen"}
    <h2>Einstellungen</h2>
    {#if aussehen}
      <AussehenKarte start={aussehen} bind:stand={aussehen} />
    {/if}
    <Karte titel="Datenordner">
      <p data-testid="datenort"><code>{ort.pfad}</code></p>
      <p class="leise">{ORTSARTEN[ort.art]}</p>
    </Karte>
    <BausteineKarte />
  {:else}
    <Karte titel="Arbeitsbereiche">
      {#if bereiche.length === 0}
        <p class="leise">Noch keiner vorhanden. Lege unten den ersten an.</p>
      {:else}
        <ul>
          {#each bereiche as bereich (bereich.ordner)}
            <li>
              <strong>{bereich.name}</strong>
              {#if bereich.art}<span class="marke">{artName(bereich.art)}</span>{/if}
              <span class="leise klein">Ordner „{bereich.ordner}“</span>
              {#if bereich.problem}
                <div class="voll"><Hinweis art="warnung">{bereich.problem}</Hinweis></div>
              {/if}
            </li>
          {/each}
        </ul>
      {/if}

      <form onsubmit={anlegen}>
        <div class="breit">
          <Textfeld beschriftung="Name" bind:wert={name} placeholder="z. B. World of Empire" maxlength={100} required />
        </div>
        <Auswahl beschriftung="Art" bind:wert={art} moeglichkeiten={ARTEN} />
        <Knopf art="haupt" type="submit" disabled={beschaeftigt || name.trim() === ""}>Arbeitsbereich anlegen</Knopf>
      </form>
      {#if formularfehler}
        <Hinweis art="fehler">{formularfehler}</Hinweis>
      {/if}
    </Karte>
  {/if}
</main>

<style>
  main {
    max-width: var(--lesebreite);
    margin: 0 auto;
    padding: var(--abstand-6) var(--abstand-5);
    display: flex;
    flex-direction: column;
    gap: var(--abstand-5);
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-4);
  }
  .rechts {
    margin-left: auto;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--abstand-2) var(--abstand-3);
    padding: var(--abstand-3) var(--abstand-4);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
  }
  .voll {
    flex-basis: 100%;
  }
  .marke {
    padding: 0 var(--abstand-2);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-3);
    font-size: var(--text-klein);
    white-space: nowrap;
  }
  form {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-3);
  }
  .breit {
    flex: 1 1 14rem;
  }
</style>
