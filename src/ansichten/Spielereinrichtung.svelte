<script lang="ts">
  // Der Weg eines Spielers beim ersten Start (Schritt 10): Ort wählen, dort
  // entsteht „Kaiserreich-Daten“, dann das Spielerpaket einlesen und mit dem
  // Startkennwort ein eigenes Passwort wählen. Danach bietet der Assistent
  // die Authenticator-App an.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import { fehlertext, lieseSpielerpaketEin, oeffneSpielerpaket, richteSpielerordnerEin, type Paketwahl } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";
  import MeinKontoKarte from "./MeinKontoKarte.svelte";

  let { fertig }: { fertig: () => void } = $props();

  const z = holeZustand();
  const ORDNER = "Kaiserreich-Daten";

  let paket = $state<Paketwahl | null>(null);
  let startkennwort = $state("");
  let neues = $state("");
  let nochmal = $state("");
  let fehler = $state<string | null>(null);
  let beschaeftigt = $state(false);

  // Wo der Spieler steht, folgt aus dem Zustand der App: Ein Datenordner
  // „Kaiserreich-Daten“ ist gewählt, ein Paket liegt darin, er ist angemeldet.
  const ortGewaehlt = $derived(z.ort?.pfad.replace(/[\\/]+$/, "").endsWith(ORDNER) ?? false);
  const eingelesen = $derived(z.schutz?.spielerordner === true);
  const angemeldet = $derived(!!z.schutz?.spieler);
  const passt = $derived(startkennwort !== "" && neues.length >= 8 && neues === nochmal);

  async function tu(arbeit: () => Promise<void>) {
    beschaeftigt = true;
    fehler = null;
    try {
      await arbeit();
    } catch (e) {
      fehler = fehlertext(e);
    } finally {
      beschaeftigt = false;
    }
  }

  const waehleOrt = () =>
    tu(async () => {
      // Der Assistent soll im neuen Ordner nicht von vorn beginnen.
      if (await richteSpielerordnerEin()) await z.wechsleNachSpielerordner();
    });

  const waehlePaket = () =>
    tu(async () => {
      paket = await oeffneSpielerpaket();
    });

  function liesEin(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    if (!paket || !passt) return;
    const p = paket;
    tu(async () => {
      const antwort = await lieseSpielerpaketEin(p.pfad, startkennwort, neues);
      startkennwort = neues = nochmal = "";
      await z.nachAnmeldung({ schutz: antwort.schutz, rueckholcode_benutzt: false });
      // Der Assistent bleibt offen und bietet noch die Authenticator-App an.
      if (!antwort.anmelden) z.einrichtung = true;
      if (antwort.anmelden) fehler = "Das Paket ist eingelesen. Melde dich jetzt mit deinem Passwort an.";
    });
  }
</script>

{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}

{#if !ortGewaehlt && !eingelesen}
  <Karte titel="Wo sollen deine Daten liegen?">
    <p>Wähle einen Ort auf deinem PC, etwa „Dokumente“. Dort legt die App den Ordner „{ORDNER}“ an. Darin liegen später dein Wiki, deine Lese-Ecke und deine Notizen.</p>
    <p class="leise klein">Ein USB-Stick geht auch. Dann nimmst du alles mit, nur die App selbst muss daneben liegen.</p>
    <Knopf art="haupt" onclick={waehleOrt} disabled={beschaeftigt}>Ort wählen …</Knopf>
  </Karte>
{:else if !eingelesen}
  <Karte titel="Dein Spielerpaket">
    <p class="leise klein">Deine Daten liegen in {z.ort?.pfad}.</p>
    {#if !paket}
      <p>Die Spielleitung hat dir eine Datei gegeben, die auf „.kaiserreich-paket“ endet, und ein Startkennwort.</p>
      <Knopf art="haupt" onclick={waehlePaket} disabled={beschaeftigt}>Paket wählen …</Knopf>
    {:else}
      <p>Das Paket gehört <strong>{paket.anzeigename}</strong> (Spielername „{paket.name}“).</p>
      <form onsubmit={liesEin} class="formular">
        <Textfeld beschriftung="Startkennwort" type="password" bind:wert={startkennwort} autocomplete="off" />
        <Textfeld beschriftung="Dein neues Passwort (mindestens 8 Zeichen)" type="password" bind:wert={neues} autocomplete="new-password" />
        <Textfeld beschriftung="Neues Passwort wiederholen" type="password" bind:wert={nochmal} autocomplete="new-password" />
        {#if nochmal !== "" && neues !== nochmal}<p class="klein fehlertext">Die beiden Passwörter sind nicht gleich.</p>{/if}
        <div class="reihe">
          <Knopf art="haupt" type="submit" disabled={beschaeftigt || !passt}>{beschaeftigt ? "Wird eingelesen …" : "Einlesen und anmelden"}</Knopf>
          <Knopf art="still" onclick={() => (paket = null)} disabled={beschaeftigt}>Anderes Paket</Knopf>
        </div>
      </form>
    {/if}
  </Karte>
{:else if angemeldet}
  <Karte titel="Fast fertig">
    <p>Dein Wiki ist eingelesen. Wenn du magst, schützt du dein Konto zusätzlich mit einer Authenticator-App. Das geht auch später unter Einstellungen › Mein Konto.</p>
  </Karte>
  <MeinKontoKarte />
  <div class="reihe"><Knopf art="haupt" onclick={fertig}>Fertig</Knopf></div>
{:else}
  <Karte titel="Dein Wiki ist eingelesen">
    <p>Melde dich jetzt mit deinem Passwort an.</p>
    <Knopf art="haupt" onclick={fertig}>Zur Anmeldung</Knopf>
  </Karte>
{/if}

<style>
  .formular {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
  }
  .fehlertext {
    color: var(--gefahr);
  }
</style>
