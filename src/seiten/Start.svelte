<script lang="ts">
  // Die Übersicht: alle Arbeitsbereiche und das Anlegen neuer.
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import { fehlertext, type Art } from "../lib/kern";
  import { bereichsseite } from "../lib/seiten";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const ARTEN: { wert: Art; anzeige: string }[] = [
    { wert: "welt", anzeige: "Welt" },
    { wert: "kampagne", anzeige: "Kampagne" },
    { wert: "schreibprojekt", anzeige: "Schreibprojekt" },
  ];
  const artName = (art: Art) => ARTEN.find((a) => a.wert === art)?.anzeige ?? art;

  let name = $state("");
  let art = $state<Art>("welt");
  let beschaeftigt = $state(false);
  let formularfehler = $state<string | null>(null);

  async function anlegen(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    formularfehler = null;
    beschaeftigt = true;
    try {
      await z.legeBereichAn(name, art);
      name = "";
    } catch (e) {
      formularfehler = fehlertext(e);
    } finally {
      beschaeftigt = false;
    }
  }
</script>

<h2>Übersicht</h2>

<Karte titel="Arbeitsbereiche">
  {#if z.bereiche.length === 0}
    <p class="leise">Noch keiner vorhanden. Lege unten den ersten an.</p>
  {:else}
    <ul>
      {#each z.bereiche as bereich (bereich.ordner)}
        {@const seite = bereichsseite(bereich)}
        <li>
          <strong>{bereich.name}</strong>
          {#if bereich.art}<span class="marke">{artName(bereich.art)}</span>{/if}
          <span class="leise klein">Ordner „{bereich.ordner}“</span>
          {#if seite}
            <span class="rechts"><Knopf art="still" data-seite={seite} onclick={() => z.flaeche.zeige(seite)}>Öffnen</Knopf></span>
          {/if}
          {#if bereich.problem}
            <div class="voll"><Hinweis art="warnung">{bereich.problem}</Hinweis></div>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}

  {#if z.darfPenPaper}
    <div class="penpaper">
      <strong>Pen &amp; Paper</strong>
      <span class="leise klein">Charaktere und Regeln, eine eigene Oberfläche ohne das Wiki</span>
      <span class="rechts"><Knopf art="still" aria-label="Pen &amp; Paper aufschlagen" onclick={() => z.oeffnePenPaper()}>Öffnen</Knopf></span>
    </div>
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

<style>
  .penpaper {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
    padding: var(--abstand-2) var(--abstand-4);
    border: var(--rahmen) solid var(--akzent);
    border-radius: var(--ecke-1);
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
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
    padding: var(--abstand-2) var(--abstand-4);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
  }
  .rechts {
    margin-left: auto;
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
