<script lang="ts">
  // Der Weg eines Spielers beim ersten Start (Schritt 10): Ort wählen, dort
  // entsteht „Kaiserreich-Daten“, dann das Spielerpaket einlesen und mit dem
  // Startkennwort ein eigenes Passwort wählen. Danach bietet der Assistent
  // die Authenticator-App an.
  //
  // Seit Schritt 12b geht es auch mit einer Einladung: Code oder Link
  // eingeben, eigenes Passwort wählen, und ab dann prüft der Server die
  // Anmeldung. Das Paket mit dem Wiki kommt danach unter „Mein Konto“.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import { fehlertext, lieseSpielerpaketEin, nimmEinladungAn, oeffneSpielerpaket, pruefeEinladung, richteSpielerordnerEin, type Paketwahl } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";
  import MeinKontoKarte from "./MeinKontoKarte.svelte";

  let { fertig }: { fertig: () => void } = $props();

  const z = holeZustand();
  const ORDNER = "Kaiserreich-Daten";

  let paket = $state<Paketwahl | null>(null);
  let weg = $state<"einladung" | "paket">("einladung");
  let einladung = $state("");
  let eingeladen = $state<{ name: string; anzeigename: string } | null>(null);
  let startkennwort = $state("");
  let neues = $state("");
  let nochmal = $state("");
  let fehler = $state<string | null>(null);
  let beschaeftigt = $state(false);

  // Wo der Spieler steht, folgt aus dem Zustand der App: Ein Datenordner
  // „Kaiserreich-Daten“ ist gewählt, ein Paket liegt darin, er ist angemeldet.
  // In der Testversion liegt der Ordner fest, dort gibt es nichts zu wählen (0.6.5).
  const fest = $derived(z.ort?.art === "vorgabe");
  const ortGewaehlt = $derived(fest ? z.spielerort : (z.ort?.pfad.replace(/[\\/]+$/, "").endsWith(ORDNER) ?? false));
  const eingelesen = $derived(z.schutz?.spielerordner === true);
  const angemeldet = $derived(!!z.schutz?.spieler);
  const passt = $derived(startkennwort !== "" && neues.length >= 8 && neues === nochmal);
  const passtNeu = $derived(neues.length >= 8 && neues === nochmal);

  function pruefe(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    if (einladung.trim() === "") return;
    tu(async () => {
      eingeladen = await pruefeEinladung(einladung);
    });
  }

  function nimmAn(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    if (!passtNeu) return;
    tu(async () => {
      const antwort = await nimmEinladungAn(neues);
      neues = nochmal = einladung = "";
      await z.nachAnmeldung(antwort);
      z.einrichtung = true;
    });
  }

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
      if (fest || (await richteSpielerordnerEin())) await z.wechsleNachSpielerordner();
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
    {#if fest}
    <p>In dieser Version liegt alles in ihrem eigenen Ordner. Hier gibt es nichts zu wählen.</p>
    <Knopf art="haupt" onclick={waehleOrt} disabled={beschaeftigt}>Weiter</Knopf>
    {:else}
    <p>Wähle einen Ort auf deinem PC, etwa „Dokumente“. Dort legt die App den Ordner „{ORDNER}“ an. Darin liegen später dein Wiki, deine Lese-Ecke und deine Notizen.</p>
    <p class="leise klein">Ein USB-Stick geht auch. Dann nimmst du alles mit, nur die App selbst muss daneben liegen.</p>
    <Knopf art="haupt" onclick={waehleOrt} disabled={beschaeftigt}>Ort wählen …</Knopf>
    {/if}
  </Karte>
{:else if !eingelesen && weg === "einladung"}
  <Karte titel="Deine Einladung">
    <p class="leise klein">Deine Daten liegen in {z.ort?.pfad}.</p>
    {#if !eingeladen}
      <p>Die Spielleitung hat dir einen Einladungslink geschickt. Auf der Seite dazu steht ein Code. Füge hier den Code oder den ganzen Link ein.</p>
      <form onsubmit={pruefe} class="formular">
        <Textfeld beschriftung="Code oder Link" bind:wert={einladung} autocomplete="off" />
        <div class="reihe">
          <Knopf art="haupt" type="submit" disabled={beschaeftigt || einladung.trim() === ""}>{beschaeftigt ? "Wird geprüft …" : "Weiter"}</Knopf>
          <Knopf art="still" onclick={() => (weg = "paket")} disabled={beschaeftigt}>Ich habe stattdessen ein Spielerpaket</Knopf>
        </div>
      </form>
    {:else}
      <p>Die Einladung gehört <strong>{eingeladen.anzeigename}</strong> (Spielername „{eingeladen.name}“). Wähle jetzt dein eigenes Passwort.</p>
      <form onsubmit={nimmAn} class="formular">
        <Textfeld beschriftung="Dein Passwort (mindestens 8 Zeichen)" type="password" bind:wert={neues} autocomplete="new-password" />
        <Textfeld beschriftung="Passwort wiederholen" type="password" bind:wert={nochmal} autocomplete="new-password" />
        {#if nochmal !== "" && neues !== nochmal}<p class="klein fehlertext">Die beiden Passwörter sind nicht gleich.</p>{/if}
        <div class="reihe">
          <Knopf art="haupt" type="submit" disabled={beschaeftigt || !passtNeu}>{beschaeftigt ? "Wird eingerichtet …" : "Konto einrichten"}</Knopf>
          <Knopf art="still" onclick={() => (eingeladen = null)} disabled={beschaeftigt}>Anderer Code</Knopf>
        </div>
      </form>
    {/if}
  </Karte>
{:else if !eingelesen}
  <Karte titel="Dein Spielerpaket">
    <p class="leise klein">Deine Daten liegen in {z.ort?.pfad}.</p>
    {#if !paket}
      <p>Die Spielleitung hat dir eine Datei gegeben, die auf „.kaiserreich-paket“ endet, und ein Startkennwort.</p>
      <div class="reihe">
        <Knopf art="haupt" onclick={waehlePaket} disabled={beschaeftigt}>Paket wählen …</Knopf>
        <Knopf art="still" onclick={() => (weg = "einladung")} disabled={beschaeftigt}>Ich habe eine Einladung</Knopf>
      </div>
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
    <p>Dein Konto ist eingerichtet. Wenn du magst, schützt du es zusätzlich mit einer Authenticator-App. Das geht auch später unter Einstellungen › Mein Konto.</p>
    <p class="leise klein">Hast du ein Spielerpaket mit dem Wiki bekommen, liest du es unten unter „Mein Konto“ ein.</p>
  </Karte>
  <MeinKontoKarte />
  <!-- Danach geht es mit der Stufenwahl des Spieler-Assistenten weiter (Schritt 15). -->
  <div class="reihe unten"><Knopf art="haupt" onclick={fertig}>Weiter</Knopf></div>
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
  /* Bleibt am unteren Rand, auch wenn darüber noch viel steht (0.6.6). */
  .unten {
    position: sticky;
    z-index: 1;
    bottom: calc(-1 * var(--abstand-5));
    padding: var(--abstand-3) 0;
    border-top: var(--rahmen) solid var(--rand);
    background: var(--flaeche-1);
  }
  .fehlertext {
    color: var(--gefahr);
  }
</style>
