<script lang="ts">
  // Mail und Pflicht-Update für die Spielleitung (Schritt 12b). Über den
  // Mailzugang schickt der Server bei „Passwort vergessen“ einen Code. Das
  // Token trägt die Spielleitung selbst ein; die App gibt es nur an den
  // Server weiter und zeigt es danach nie wieder.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import { fehlertext, ladeMailstand, schickeProbemail, setzePflichtUpdate, speichereMail, type Mailstand } from "../lib/kern";

  let { pflicht = true }: { pflicht?: boolean } = $props();

  let mail = $state<Mailstand | null>(null);
  let host = $state("smtp.protonmail.ch");
  let port = $state("587");
  let benutzer = $state("");
  let absender = $state("");
  let token = $state("");
  let probe = $state("");
  let pflichtAn = $state(true);
  /** Was auf dem Server gilt: Dorthin springt der Schalter nach einem Fehler zurück. */
  let pflichtGilt = true;
  let beschaeftigt = $state(false);
  let meldung = $state<{ art: "erfolg" | "fehler"; text: string } | null>(null);

  $effect(() => {
    pflichtAn = pflichtGilt = pflicht;
  });

  $effect(() => {
    ladeMailstand()
      .then((m) => {
        mail = m;
        if (m.eingerichtet) {
          host = m.host;
          port = String(m.port);
          benutzer = m.benutzer;
          absender = m.absender;
        }
      })
      .catch((e) => (meldung = { art: "fehler", text: fehlertext(e) }));
  });

  async function tu(arbeit: () => Promise<void>, erfolg: string) {
    beschaeftigt = true;
    meldung = null;
    try {
      await arbeit();
      meldung = { art: "erfolg", text: erfolg };
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    } finally {
      beschaeftigt = false;
    }
  }

  const portZahl = $derived(Number.parseInt(port, 10));
  const passt = $derived(host.trim() !== "" && portZahl > 0 && portZahl < 65536 && benutzer.trim() !== "" && absender.includes("@") && token.trim() !== "");

  function speichere(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    if (!passt) return;
    tu(async () => {
      mail = await speichereMail(host, portZahl, benutzer, absender, token);
      token = "";
    }, "Der Mailzugang liegt jetzt auf dem Server. Schick am besten gleich eine Probe-Mail.");
  }

  function schickeProbe(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    tu(() => schickeProbemail(probe), `Die Probe-Mail an ${probe.trim()} ist unterwegs.`);
  }

  function schalte(an: boolean) {
    tu(async () => {
      try {
        await setzePflichtUpdate(an);
        pflichtGilt = an;
      } finally {
        pflichtAn = pflichtGilt;
      }
    }, an ? "Spieler müssen wieder auf deine Version nachziehen." : "Spieler dürfen vorerst mit älteren Versionen weiterspielen.");
  }
</script>

<Karte titel="Pflicht-Update für Spieler">
  <p class="leise">
    Ist es an, kommen Spieler nur mit deiner Version der App ins Wiki, höchstens aber mit der neuesten, die veröffentlicht ist. Wer eine ältere hat,
    sieht nur „Aktualisieren“.
  </p>
  <Schalter beschriftung="Spieler müssen nachziehen" bind:an={pflichtAn} onchange={schalte} />
</Karte>

<Karte titel="Mail für „Passwort vergessen“">
  <p class="leise">
    Über diesen Zugang schickt der Server einem Spieler einen Code, wenn er sein Passwort vergessen hat. Bei Proton erzeugst du dafür unter
    Einstellungen › IMAP/SMTP ein SMTP-Token für deine eigene Adresse. Das Token geht nur an den Server und ist danach hier nicht mehr zu sehen.
  </p>
  {#if mail?.eingerichtet}
    <p data-testid="mail-eingerichtet">Eingerichtet: Mails gehen von <strong>{mail.absender}</strong> über {mail.host}.</p>
  {/if}
  <form class="spalte" onsubmit={speichere}>
    <div class="reihe">
      <div class="feld"><Textfeld beschriftung="SMTP-Server" bind:wert={host} autocomplete="off" /></div>
      <div class="klein-feld"><Textfeld beschriftung="Port" bind:wert={port} inputmode="numeric" maxlength={5} /></div>
    </div>
    <Textfeld beschriftung="Benutzername (meist deine Adresse)" bind:wert={benutzer} autocomplete="off" />
    <Textfeld beschriftung="Absender-Adresse" type="email" bind:wert={absender} autocomplete="off" />
    <Textfeld beschriftung={mail?.eingerichtet ? "Neues SMTP-Token (nur zum Ersetzen)" : "SMTP-Token"} type="password" bind:wert={token} autocomplete="off" />
    <div><Knopf type="submit" art="haupt" disabled={beschaeftigt || !passt}>Auf dem Server speichern</Knopf></div>
  </form>
  {#if mail?.eingerichtet}
    <form class="reihe" onsubmit={schickeProbe}>
      <div class="feld"><Textfeld beschriftung="Probe-Mail an" type="email" bind:wert={probe} autocomplete="email" /></div>
      <Knopf type="submit" disabled={beschaeftigt || !probe.includes("@")}>Probe schicken</Knopf>
    </form>
  {/if}
  {#if meldung}
    <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
  {/if}
</Karte>

<style>
  .spalte {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--abstand-2);
  }
  .feld {
    flex: 1;
    min-width: 12rem;
  }
  .klein-feld {
    width: 6rem;
  }
</style>
