<script lang="ts">
  // Der Admin-Schutz: Passwort, Authenticator-App, Notfall-Codes und
  // Verschlüsselung. Mit "kurz" zeigt die Karte nur das Einrichten des
  // Passworts, so steht sie im Einrichtungsassistenten.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import {
    aenderePasswort,
    beendeAngemeldetBleiben,
    beginneZweifaktor,
    bestaetigeZweifaktor,
    entferneSchutz,
    entferneZweifaktor,
    erneuereNotfallcodes,
    fehlertext,
    hoere,
    richteSchutzEin,
    setzeVerschluesselung,
    type Schutz,
    type Umstellung,
    type Zweifaktorentwurf,
  } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  let { kurz = false }: { kurz?: boolean } = $props();
  const z = holeZustand();
  const schutz = $derived(z.schutz);

  type Frage = "zweifaktor" | "codes" | "verschluesselung" | "entfernen";
  let meldung = $state<{ art: "erfolg" | "fehler"; text: string } | null>(null);
  let beschaeftigt = $state(false);
  /** Die Handlung, für die gerade das Passwort verlangt wird. */
  let frage = $state<Frage | null>(null);
  let bestaetigung = $state("");
  let passwort = $state("");
  let nochmal = $state("");
  let altes = $state("");
  /** Frisch erzeugte Notfall-Codes. Sie sind nur dieses eine Mal zu sehen. */
  let codes = $state<string[] | null>(null);
  let kopiert = $state(false);
  let entwurf = $state<Zweifaktorentwurf | null>(null);
  let code = $state("");
  let umstellung = $state<Umstellung | null>(null);

  $effect(() => {
    let ab: (() => void) | undefined;
    let vorbei = false;
    hoere<Umstellung>("verschluesselung", (n) => (umstellung = n.inhalt))
      ?.then((loese) => (vorbei ? loese() : (ab = loese)))
      .catch(() => {});
    return () => {
      vorbei = true;
      ab?.();
    };
  });

  const passt = $derived(passwort.length >= 8 && passwort === nochmal);
  const ungleich = $derived(nochmal !== "" && passwort !== nochmal);

  /** Der QR-Code als ein einziger Linienzug, mit hellem Rand ringsum. */
  const RAND = 4;
  const qrPfad = $derived.by(() => {
    if (!entwurf) return "";
    let pfad = "";
    entwurf.qr.forEach((dunkel, i) => {
      if (dunkel) pfad += `M${(i % entwurf!.qr_breite) + RAND} ${Math.floor(i / entwurf!.qr_breite) + RAND}h1v1h-1z`;
    });
    return pfad;
  });

  const tagform = new Intl.DateTimeFormat("de-DE", { dateStyle: "long" });
  /** Aus Sekunden seit 1970 wird ein Datum. */
  const bis = (sekunden: number) => tagform.format(new Date(sekunden * 1000));

  async function tue(tat: () => Promise<Schutz | void>, erfolg: string) {
    beschaeftigt = true;
    meldung = null;
    try {
      const neu = await tat();
      if (neu) z.schutz = neu;
      if (erfolg) meldung = { art: "erfolg", text: erfolg };
      frage = null;
      bestaetigung = "";
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    } finally {
      beschaeftigt = false;
      umstellung = null;
    }
  }

  function richteEin(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    if (!passt) return;
    tue(async () => {
      const antwort = await richteSchutzEin(passwort);
      codes = antwort.codes;
      kopiert = false;
      passwort = nochmal = "";
      return antwort.schutz;
    }, "Das Admin-Passwort ist eingerichtet.");
  }

  function aendere(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    if (!passt || altes === "") return;
    tue(async () => {
      await aenderePasswort(altes, passwort);
      altes = passwort = nochmal = "";
    }, "Das Passwort ist geändert.");
  }

  function beginne() {
    tue(async () => {
      entwurf = await beginneZweifaktor();
      code = "";
    }, "");
  }

  function bestaetige(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    tue(async () => {
      const neu = await bestaetigeZweifaktor(code.trim());
      entwurf = null;
      code = "";
      return neu;
    }, "Die Authenticator-App ist eingerichtet. Ab jetzt fragt die Anmeldung nach einem Code.");
  }

  /** Führt aus, wofür gerade das Passwort verlangt wird. */
  function fuehreAus(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    const p = bestaetigung;
    if (frage === "zweifaktor") tue(() => entferneZweifaktor(p), "Die Authenticator-App ist entfernt.");
    else if (frage === "codes")
      tue(async () => {
        codes = await erneuereNotfallcodes(p);
        kopiert = false;
        if (z.schutz) z.schutz = { ...z.schutz, notfallcodes: codes.length };
      }, "Es gibt zehn neue Notfall-Codes. Die alten gelten nicht mehr.");
    else if (frage === "verschluesselung") {
      const an = !schutz?.verschluesselung;
      tue(() => setzeVerschluesselung(an, p), an ? "Deine Daten sind jetzt verschlüsselt." : "Deine Daten sind wieder unverschlüsselt.");
    } else if (frage === "entfernen")
      tue(async () => {
        const neu = await entferneSchutz(p);
        codes = null;
        entwurf = null;
        return neu;
      }, "Der Admin-Schutz ist entfernt.");
  }

  function frageNach(was: Frage) {
    frage = frage === was ? null : was;
    bestaetigung = "";
    meldung = null;
  }

  async function kopiere() {
    try {
      await navigator.clipboard.writeText((codes ?? []).join("\n"));
      kopiert = true;
    } catch {
      meldung = { art: "fehler", text: "Das Kopieren hat nicht geklappt. Schreibe die Codes bitte ab." };
    }
  }

  const prozent = $derived(umstellung && umstellung.gesamt > 0 ? Math.floor((umstellung.fertig / umstellung.gesamt) * 100) : 0);
</script>

{#snippet passwortfrage(was: Frage, knopf: string, gefahr: boolean)}
  {#if frage === was}
    <form class="reihe" onsubmit={fuehreAus}>
      <div class="feld">
        <Textfeld beschriftung="Zur Bestätigung dein Admin-Passwort" type="password" bind:wert={bestaetigung} autocomplete="current-password" />
      </div>
      <Knopf type="submit" art={gefahr ? "gefahr" : "haupt"} disabled={beschaeftigt || bestaetigung === ""}>{knopf}</Knopf>
      <Knopf art="still" onclick={() => frageNach(was)} disabled={beschaeftigt}>Abbrechen</Knopf>
    </form>
  {/if}
{/snippet}

{#snippet notfallcodes()}
  {#if codes}
    <div class="codes" data-testid="notfallcodes">
      <Hinweis art="warnung" ruhig>
        Das sind deine zehn Notfall-Codes. Sie sind nur jetzt zu sehen. Schreibe sie ab oder drucke sie aus und bewahre sie getrennt vom
        Rechner auf. Jeder Code gilt einmal: als Ersatz für die Authenticator-App oder, wenn du das Passwort vergessen hast.
      </Hinweis>
      <ol>
        {#each codes as c (c)}
          <li><code>{c}</code></li>
        {/each}
      </ol>
      <div class="reihe">
        <Knopf onclick={kopiere}>{kopiert ? "Kopiert" : "In die Zwischenablage kopieren"}</Knopf>
        <Knopf art="still" onclick={() => (codes = null)}>Ich habe sie notiert</Knopf>
      </div>
    </div>
  {/if}
{/snippet}

{#if !schutz}
  <Karte titel="Admin-Schutz"><p class="leise">Lade …</p></Karte>
{:else if !z.hauptfenster}
  <Karte titel="Admin-Schutz"><p class="leise">Den Admin-Schutz stellst du im Hauptfenster ein.</p></Karte>
{:else if !schutz.eingerichtet}
  <Karte titel="Admin-Passwort">
    <p class="leise">
      Mit einem Admin-Passwort öffnet sich Kaiserreich erst nach der Anmeldung. Ohne Anmeldung gibt die App nichts aus deinen Welten heraus.
      {kurz ? "Du kannst das auch später unter Einstellungen › Sicherheit nachholen." : ""}
    </p>
    {#if schutz.problem}
      <Hinweis art="fehler">{schutz.problem}</Hinweis>
    {/if}
    <form class="spalte" onsubmit={richteEin}>
      <Textfeld beschriftung="Admin-Passwort (mindestens 8 Zeichen)" type="password" bind:wert={passwort} autocomplete="new-password" />
      <Textfeld beschriftung="Passwort wiederholen" type="password" bind:wert={nochmal} autocomplete="new-password" />
      {#if ungleich}
        <p class="klein" role="status">Die beiden Passwörter stimmen noch nicht überein.</p>
      {/if}
      <div><Knopf type="submit" art="haupt" disabled={beschaeftigt || !passt}>Admin-Passwort einrichten</Knopf></div>
    </form>
    <p class="leise klein">
      Wichtig: Das Passwort lässt sich nicht nachschlagen. Wer es vergisst, kommt nur mit einem Notfall-Code wieder hinein. Die Codes
      bekommst du gleich nach dem Einrichten.
    </p>
    {#if meldung}
      <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
    {/if}
  </Karte>
{:else if kurz}
  <Karte titel="Admin-Passwort">
    <p data-testid="schutz-stand">Das Admin-Passwort ist eingerichtet.</p>
    {@render notfallcodes()}
    <p class="leise klein">
      Authenticator-App, Verschlüsselung und alles Weitere findest du unter Einstellungen › Sicherheit. Mit Strg+L oder dem Schloss in der
      Fensterleiste sperrst du die App.
    </p>
    {#if meldung}
      <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
    {/if}
  </Karte>
{:else}
  <Karte titel="Admin-Schutz">
    <p data-testid="schutz-stand">
      Der Admin-Schutz ist eingerichtet. Die App öffnet sich erst nach der Anmeldung{schutz.zweifaktor ? " mit Passwort und Code aus der Authenticator-App" : " mit dem Passwort"}.
    </p>
    <div><Knopf onclick={() => z.sperre()}>Jetzt sperren</Knopf></div>
    <p class="leise klein">
      Sperren geht auch mit Strg+L oder dem Schloss in der Fensterleiste. Nach dem Schließen der App ist sie gesperrt, außer dieses Gerät
      bleibt angemeldet.
    </p>
    {@render notfallcodes()}
    {#if meldung}
      <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
    {/if}
  </Karte>

  <Karte titel="Angemeldet bleiben">
    {#if schutz.merken_bis}
      <p data-testid="merken-stand">Dieses Gerät bleibt bis zum {bis(schutz.merken_bis)} angemeldet. Solange öffnet sich die App hier ohne Passwort.</p>
      <div><Knopf onclick={() => tue(beendeAngemeldetBleiben, "„Angemeldet bleiben“ ist beendet. Beim nächsten Start fragt die App wieder nach dem Passwort.")} disabled={beschaeftigt}>Angemeldet bleiben beenden</Knopf></div>
    {:else}
      <p data-testid="merken-stand">Dieses Gerät bleibt nicht angemeldet. Die App fragt bei jedem Start nach dem Passwort.</p>
    {/if}
    <p class="leise klein">
      {#if schutz.merken_moeglich}
        Einschalten kannst du das bei der Anmeldung, mit dem Schalter „Auf diesem Gerät 30 Tage angemeldet bleiben“. Es gilt nur für diesen PC
        und dein Windows-Konto. Steckst du den Stick an einen anderen PC, fragt die App dort nach dem Passwort. Sperren von Hand, ein neues
        Passwort oder eine neue Authenticator-App beenden es. Der Knopf oben beendet es nur für dieses Gerät, nicht für deine anderen PCs mit eigenem Datenordner.
      {:else}
        Auf diesem Gerät lässt sich „Angemeldet bleiben“ nicht einrichten.
      {/if}
    </p>
  </Karte>

  <Karte titel="Passwort ändern">
    <form class="spalte" onsubmit={aendere}>
      <Textfeld beschriftung="Jetziges Passwort" type="password" bind:wert={altes} autocomplete="current-password" />
      <Textfeld beschriftung="Neues Passwort (mindestens 8 Zeichen)" type="password" bind:wert={passwort} autocomplete="new-password" />
      <Textfeld beschriftung="Neues Passwort wiederholen" type="password" bind:wert={nochmal} autocomplete="new-password" />
      {#if ungleich}
        <p class="klein" role="status">Die beiden Passwörter stimmen noch nicht überein.</p>
      {/if}
      <div><Knopf type="submit" disabled={beschaeftigt || !passt || altes === ""}>Passwort ändern</Knopf></div>
    </form>
  </Karte>

  <Karte titel="Zweiter Faktor: Authenticator-App">
    {#if schutz.zweifaktor}
      <p>Eingerichtet. Die Anmeldung verlangt zusätzlich einen Code aus deiner Authenticator-App.</p>
      <div><Knopf art="still" onclick={() => frageNach("zweifaktor")} disabled={beschaeftigt}>Authenticator-App entfernen</Knopf></div>
      {@render passwortfrage("zweifaktor", "Entfernen", true)}
    {:else if entwurf}
      <p>
        Öffne deine Authenticator-App, etwa Google Authenticator, Microsoft Authenticator oder Aegis, und scanne diesen QR-Code. Gib danach
        den sechsstelligen Code ein, den die App zeigt.
      </p>
      <svg class="qr" viewBox="0 0 {entwurf.qr_breite + 2 * RAND} {entwurf.qr_breite + 2 * RAND}" role="img" aria-label="QR-Code für die Authenticator-App">
        <rect width="100%" height="100%" />
        <path d={qrPfad} />
      </svg>
      <p class="klein">Ohne Kamera: Trage dieses Geheimnis von Hand in die App ein: <code data-testid="geheimnis">{entwurf.geheimnis}</code></p>
      <form class="reihe" onsubmit={bestaetige}>
        <div class="feld">
          <Textfeld beschriftung="Code aus der App" bind:wert={code} inputmode="numeric" autocomplete="one-time-code" maxlength={10} placeholder="6 Ziffern" />
        </div>
        <Knopf type="submit" art="haupt" disabled={beschaeftigt || code.trim().length < 6}>Bestätigen</Knopf>
        <Knopf art="still" onclick={() => (entwurf = null)} disabled={beschaeftigt}>Abbrechen</Knopf>
      </form>
    {:else}
      <p class="leise">
        Mit einer Authenticator-App auf dem Handy verlangt die Anmeldung neben dem Passwort einen Code, der alle 30 Sekunden wechselt. Das
        geht ohne Internet.
      </p>
      <div><Knopf onclick={beginne} disabled={beschaeftigt}>Authenticator-App einrichten</Knopf></div>
    {/if}
  </Karte>

  <Karte titel="Notfall-Codes">
    <p data-testid="notfallcodes-stand">
      {schutz.notfallcodes === 1 ? "Noch 1 Notfall-Code ist gültig." : `Noch ${schutz.notfallcodes} Notfall-Codes sind gültig.`}
    </p>
    <p class="leise klein">
      Ein Notfall-Code ersetzt einmal die Authenticator-App oder setzt ein vergessenes Passwort neu. Aus Sicherheitsgründen lassen sich
      bestehende Codes nicht noch einmal anzeigen, nur neue erzeugen.
    </p>
    <div><Knopf onclick={() => frageNach("codes")} disabled={beschaeftigt}>Neue Notfall-Codes erzeugen</Knopf></div>
    {@render passwortfrage("codes", "Neue erzeugen", false)}
  </Karte>

  <Karte titel="Verschlüsselung">
    <p data-testid="verschluesselung-stand">
      {schutz.verschluesselung ? "Die Verschlüsselung ist an." : "Die Verschlüsselung ist aus."}
      {schutz.umstellung ? " Eine Umstellung ist noch nicht abgeschlossen. Sie wird bei der nächsten Anmeldung zu Ende geführt." : ""}
    </p>
    <p class="leise klein">
      Eingeschaltet liegen Texte, Bilder, Musik, Videos und Sicherungen verschlüsselt auf der Platte oder dem Stick. Wer den Ordner ohne
      dein Passwort öffnet, sieht nur Datei- und Ordnernamen, aber keinen Inhalt. Die Einstellungen der App bleiben lesbar. Das Umstellen
      kann bei vielen Videos einige Minuten dauern. Wird es unterbrochen, führt die App es bei der nächsten Anmeldung zu Ende. Ältere
      Sicherungen bleiben, wie sie sind, bis neue sie ablösen.
    </p>
    {#if beschaeftigt && frage === "verschluesselung"}
      <div class="lauf">
        <progress max="100" value={prozent} aria-label="Fortschritt der Umstellung"></progress>
        <span class="klein">{prozent} %</span>
      </div>
    {/if}
    <div>
      <Knopf onclick={() => frageNach("verschluesselung")} disabled={beschaeftigt}>
        {schutz.verschluesselung ? "Verschlüsselung ausschalten" : "Verschlüsselung einschalten"}
      </Knopf>
    </div>
    {@render passwortfrage("verschluesselung", schutz.verschluesselung ? "Ausschalten" : "Einschalten", false)}
  </Karte>

  <Karte titel="Admin-Schutz entfernen">
    <p class="leise klein">
      Entfernt Passwort, Authenticator-App und Notfall-Codes. Die App öffnet sich dann wieder ohne Anmeldung.
      {schutz.verschluesselung ? "Schalte dafür zuerst die Verschlüsselung aus." : ""}
    </p>
    <Hinweis art="warnung" ruhig>
      Sicherungen und Exporte, die verschlüsselt entstanden sind, gehören zu diesem Admin-Schutz. Richtest du später einen neuen ein, lassen
      sie sich mit dem neuen Passwort nicht öffnen. Zurückspielen kannst du sie dann nur, solange kein neuer Schutz eingerichtet ist, und mit
      dem Passwort von jetzt. Am sichersten legst du nach dem Entfernen gleich eine neue Sicherung an.
    </Hinweis>
    <div>
      <Knopf art="still" onclick={() => frageNach("entfernen")} disabled={beschaeftigt || schutz.verschluesselung}>Admin-Schutz entfernen</Knopf>
    </div>
    {@render passwortfrage("entfernen", "Wirklich entfernen", true)}
  </Karte>
{/if}

<style>
  .spalte {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    max-width: 26rem;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .feld {
    flex: 1 1 14rem;
    max-width: 26rem;
  }
  .codes {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  ol {
    margin: 0;
    padding-left: var(--abstand-5);
    columns: 2 14rem;
  }
  code {
    font-size: var(--text-normal);
    letter-spacing: 0.05em;
    user-select: all;
    -webkit-user-select: all;
  }
  .qr {
    width: 14rem;
    height: 14rem;
    border-radius: var(--ecke-1);
  }
  .qr rect {
    fill: var(--qr-hell);
  }
  .qr path {
    fill: var(--qr-dunkel);
  }
  .lauf {
    display: flex;
    align-items: center;
    gap: var(--abstand-3);
  }
  progress {
    flex: 1;
    accent-color: var(--akzent);
  }
</style>
