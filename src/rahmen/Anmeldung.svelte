<script lang="ts">
  // Die Anmeldung. Sie erscheint bei jedem Start, auch mit „Angemeldet
  // bleiben“ (Schritt 9), und solange ein Admin-Schutz eingerichtet und
  // niemand angemeldet ist. Bis dahin gibt der Kern nichts aus den Welten
  // heraus. Ein Formular für alle: Spielername und Passwort. Der Name der
  // Spielleitung (oder ein leerer Name) meldet die Spielleitung an.
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import UpdateKarte from "../ansichten/UpdateKarte.svelte";
  import {
    fehlertext,
    fordereResetmailAn,
    hoere,
    ladePflichtversion,
    ladeSpielerserver,
    istSpielleitung,
    meldeAn,
    meldeGemerktAn,
    meldeSpielerAn,
    nimmEinladungAn,
    pruefeEinladung,
    setzePasswortZurueck,
    setzeMitMailcodeZurueck,
    setzeSpielerpasswortZurueck,
    type KernFehler,
    type Umstellung,
  } from "../lib/kern";
  import { oeffneTor, tor } from "../lib/tor.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();

  /** Der zuletzt benutzte Name. Er ist kein Geheimnis und füllt das Feld vor. */
  const ZULETZT = "kaiserreich.anmeldung.name";
  function zuletzt(): string {
    try {
      return localStorage.getItem(ZULETZT) ?? "";
    } catch {
      return "";
    }
  }
  function merke(name: string) {
    try {
      localStorage.setItem(ZULETZT, name);
    } catch {
      // Dann eben beim nächsten Mal ohne Vorschlag.
    }
  }

  /** Liegt eine gemerkte Anmeldung bereit, genügt ein Klick auf „Anmelden“. */
  const gemerkt = $derived(z.schutz?.gemerkt ?? null);
  let anders = $state(false);
  const nurKlick = $derived(gemerkt !== null && !anders);

  /** Ob ein zweiter Faktor nötig ist; das zeigt erst der Kern. */
  // Hat die Spielleitung einen zweiten Faktor, steht das Feld gleich da; Spieler lassen es leer.
  let mitCode = $state(z.schutz?.zweifaktor === true);
  /** Für „Passwort vergessen“: ob der Name zur Spielleitung gehört (Notfall-Code) oder zu einem Spieler (Rückhol-Code). */
  let istLeitung = $state<boolean | null>(null);

  /** Gehört dieser Datenordner zu einem Server, geht „Passwort vergessen“ auch per Mail (Schritt 12b). */
  let server = $state<{ adresse: string; name: string } | null>(null);
  ladeSpielerserver()
    .then((s) => (server = s))
    .catch(() => {});
  /** Verlangt der Server eine neuere App, geht es nur noch über „Aktualisieren“ (Schritt 12b). */
  let pflicht = $state<string | null>(null);
  ladePflichtversion()
    .then((v) => (pflicht = v))
    .catch(() => {});

  /** Wahr, sobald ein Code per Mail unterwegs ist: Dann gilt das Feld für ihn. */
  let perMail = $state(false);
  let mailHinweis = $state<string | null>(null);

  async function schickeMail() {
    const name = spielername.trim();
    if (name === "" || beschaeftigt) return;
    beschaeftigt = true;
    fehler = null;
    try {
      await fordereResetmailAn(name);
      perMail = true;
      mailHinweis =
        "Ist für dieses Konto eine E-Mail-Adresse hinterlegt, kommt gleich eine Mail mit einem Code. Er gilt eine Stunde und nur einmal. Schau auch im Spam-Ordner nach.";
    } catch (e) {
      fehler = fehlertext(e);
    } finally {
      beschaeftigt = false;
    }
  }

  /** „erstes“: Mit dem Startkennwort wählt der Spieler ein eigenes Passwort.
      „einladung“: Nach einem Zwangs-Reset führt nur eine neue Einladung hinein (0.4.9). */
  let weg = $state<"passwort" | "vergessen" | "erstes" | "einladung">("passwort");
  /** Einladungen nimmt nur der eigene Datenordner eines Spielers an. */
  const mitEinladung = $derived(z.schutz?.spielerordner === true);
  let einladung = $state("");
  let eingeladen = $state<{ name: string; anzeigename: string } | null>(null);
  let altes = $state("");
  let spielername = $state(zuletzt());
  let passwort = $state("");
  let code = $state("");
  let notfallcode = $state("");
  let neues = $state("");
  let nochmal = $state("");
  /** Ob dieses Gerät danach 30 Tage angemeldet bleibt. Ab Werk aus. */
  let merken = $state(false);
  let fehler = $state<string | null>(null);
  let beschaeftigt = $state(false);
  /** Fortschritt, falls beim Anmelden eine unterbrochene Umstellung zu Ende geführt wird. */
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

  const ungleich = $derived(nochmal !== "" && neues !== nochmal);
  const neuesPasst = $derived(neues.length >= 8 && neues === nochmal);
  const bereit = $derived(
    weg === "einladung"
      ? eingeladen
        ? neuesPasst
        : einladung.trim() !== ""
      : nurKlick || (weg === "passwort" ? passwort !== "" : weg === "erstes" ? passwort !== "" && neuesPasst : notfallcode.trim() !== "" && neuesPasst),
  );

  async function sende(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    if (!bereit || beschaeftigt) return;
    beschaeftigt = true;
    fehler = null;
    try {
      let antwort;
      if (weg === "einladung") {
        if (!eingeladen) {
          eingeladen = await pruefeEinladung(einladung.trim());
          return;
        }
        antwort = await nimmEinladungAn(neues, altes === "" ? null : altes);
        merke(eingeladen.name);
        neues = nochmal = altes = einladung = "";
      } else if (nurKlick) {
        antwort = await meldeGemerktAn();
        merke(gemerkt ?? "");
      } else {
        const zweiter = code.trim() === "" ? null : code.trim();
        const bleiben = merken && z.schutz?.merken_moeglich === true;
        const name = spielername.trim();
        const leitung = await istSpielleitung(name);
        istLeitung = leitung;
        antwort = leitung
          ? weg === "vergessen"
            ? await setzePasswortZurueck(notfallcode.trim(), zweiter, neues)
            : await meldeAn(passwort, zweiter, bleiben)
          : weg === "vergessen"
            ? perMail
              ? await setzeMitMailcodeZurueck(name, notfallcode.trim(), zweiter, neues)
              : await setzeSpielerpasswortZurueck(name, notfallcode.trim(), zweiter, neues)
            : await meldeSpielerAn(name, passwort, zweiter, weg === "erstes" ? neues : null, bleiben);
        merke(name);
      }
      // Steht die Szene dahinter, öffnet sich jetzt das Tor; die App lädt
      // derweil und erscheint, wenn es offen ist.
      oeffneTor();
      await z.nachAnmeldung(antwort);
    } catch (e) {
      const art = (e as KernFehler)?.art;
      if (weg === "einladung") {
        fehler =
          art === "code_benutzt"
            ? "Diese Einladung wurde schon benutzt. Hast du dein neues Passwort schon gewählt, melde dich damit an. Sonst frag deine Spielleitung nach einer neuen."
            : art === "spieler_oder_passwort"
              ? "Diese Einladung kennt der Server nicht. Prüfe den Code oder frag deine Spielleitung nach einer neuen."
              : fehlertext(e);
        if (art === "update_noetig") pflicht = (await ladePflichtversion().catch(() => null)) ?? "neuer";
        if (art === "altes_passwort_falsch") altes = "";
        return;
      }
      if (nurKlick) {
        // Die gemerkte Anmeldung gilt nicht mehr: Dann eben mit Passwort.
        anders = true;
        fehler = "Die gemerkte Anmeldung gilt nicht mehr. Melde dich mit deinem Passwort an.";
        return;
      }
      if (art === "neues_passwort_noetig") {
        // Das Startkennwort stimmt: Jetzt wählt der Spieler sein eigenes Passwort.
        weg = "erstes";
        fehler = null;
        return;
      }
      if (art === "update_noetig") {
        pflicht = (await ladePflichtversion().catch(() => null)) ?? "neuer";
        fehler = null;
        return;
      }
      if (art === "schutz_fehlt" && spielername.trim() === "") {
        // Bei einem Spieler liegt hier keine Spielleitung, für die der leere Name stünde.
        fehler = "Gib deinen Spielernamen ein.";
      } else if (art === "code_noetig") {
        mitCode = true;
        fehler = "Gib zusätzlich den Code aus deiner Authenticator-App ein.";
      } else if (art === "falsches_passwort") {
        // Wie bei Spielern: Die Meldung verrät nicht, welcher Name der Spielleitung gehört.
        fehler = "Spielername oder Passwort stimmen nicht.";
      } else fehler = fehlertext(e);
      if (weg === "passwort") passwort = "";
    } finally {
      beschaeftigt = false;
      umstellung = null;
    }
  }

  async function wechsle(neu: typeof weg) {
    weg = neu;
    fehler = null;
    if (neu === "passwort") {
      neues = nochmal = altes = einladung = "";
      eingeladen = null;
      perMail = false;
      mailHinweis = null;
    }
    if (neu === "vergessen") istLeitung = await istSpielleitung(spielername.trim()).catch(() => null);
  }

  const titel = $derived(
    weg === "einladung" ? "Neue Einladung" : weg === "erstes" ? "Eigenes Passwort wählen" : weg === "vergessen" ? "Passwort vergessen" : nurKlick ? `Willkommen zurück, ${gemerkt}` : "Anmelden",
  );
</script>

<main class="anmeldung" class:buehne={tor.bereit}>
  <form class="fenster" onsubmit={sende} aria-labelledby="anmeldung-titel">
    <img src="/logo.png" alt="" width="72" height="72" />
    <h1 id="anmeldung-titel" class="titelschrift">{titel}</h1>

    {#if z.schutz?.problem}
      <Hinweis art="fehler">{z.schutz.problem}</Hinweis>
    {/if}

    {#if weg === "einladung" && !eingeladen}
      <p class="leise">
        Hat die Spielleitung dein Konto zurückgesetzt, bekommst du von ihr einen neuen Einladungslink. Füge hier den Code oder den ganzen Link ein.
      </p>
      <!-- svelte-ignore a11y_autofocus -->
      <Textfeld beschriftung="Code oder Link" bind:wert={einladung} autocomplete="off" autofocus />
    {:else if weg === "einladung" && eingeladen}
      <p class="leise">Die Einladung gehört {eingeladen.anzeigename} (Spielername „{eingeladen.name}“). Wähle jetzt ein neues Passwort.</p>
      <Textfeld beschriftung="Neues Passwort (mindestens 8 Zeichen)" type="password" bind:wert={neues} autocomplete="new-password" />
      <Textfeld beschriftung="Neues Passwort wiederholen" type="password" bind:wert={nochmal} autocomplete="new-password" />
      {#if ungleich}
        <p class="klein" role="status">Die beiden Passwörter stimmen noch nicht überein.</p>
      {/if}
      <Textfeld beschriftung="Dein altes Passwort (falls du es noch weißt)" type="password" bind:wert={altes} autocomplete="off" />
      <p class="leise klein" data-testid="altes-hinweis">
        Mit dem alten Passwort bleiben deine Notizen und Favoriten auf diesem PC lesbar. Ohne es kommst du trotzdem hinein; sie bleiben dann
        verschlossen liegen, bis es dir wieder einfällt.
      </p>
    {:else if nurKlick}
      <p class="leise" data-testid="gemerkt">Dieses Gerät ist angemeldet. Ein Klick genügt.</p>
    {:else if weg === "erstes"}
      <p class="leise">
        Willkommen, {spielername.trim()}! Dein Startkennwort stimmt. Wähle jetzt ein eigenes Passwort. Das Startkennwort gilt danach nicht mehr.
      </p>
      <!-- svelte-ignore a11y_autofocus -->
      <Textfeld beschriftung="Neues Passwort (mindestens 8 Zeichen)" type="password" bind:wert={neues} autocomplete="new-password" autofocus />
      <Textfeld beschriftung="Neues Passwort wiederholen" type="password" bind:wert={nochmal} autocomplete="new-password" />
      {#if ungleich}
        <p class="klein" role="status">Die beiden Passwörter stimmen noch nicht überein.</p>
      {/if}
    {:else if weg === "passwort"}
      <!-- svelte-ignore a11y_autofocus -->
      <Textfeld beschriftung="Spieler" bind:wert={spielername} autocomplete="username" maxlength={40} autofocus={spielername === ""} />
      <!-- svelte-ignore a11y_autofocus -->
      <Textfeld beschriftung="Passwort" type="password" bind:wert={passwort} autocomplete="current-password" autofocus={spielername !== ""} />
      <p class="leise klein">Zum ersten Mal hier? Gib das Startkennwort ein, das du von der Spielleitung bekommen hast.</p>
      {#if mitCode}
        <Textfeld beschriftung="Code aus der Authenticator-App" bind:wert={code} inputmode="numeric" autocomplete="one-time-code" maxlength={40} placeholder="6 Ziffern" />
        <p class="leise klein">Kein Zugriff auf die App? Trage hier stattdessen einen deiner Rückhol- oder Notfall-Codes ein.</p>
      {/if}
      {#if z.schutz?.merken_moeglich}
        <Schalter beschriftung="Auf diesem Gerät 30 Tage angemeldet bleiben" bind:an={merken} />
        {#if merken}
          <p class="leise klein" data-testid="merken-hinweis">
            In dieser Zeit füllt die App die Anmeldung auf diesem PC vor, und ein Klick auf „Anmelden“ genügt, ohne Passwort und ohne Code, für jeden,
            der an deinem entsperrten Windows-Konto sitzt. Der Schlüssel dafür liegt bei deinem Windows-Konto, nicht auf dem Stick. Sperrst du die App
            von Hand, endet das. Dafür bleibt ein geschützter Merkzettel in deinem Windows-Konto auf diesem PC zurück. Willst du keine Spur auf einem
            fremden PC, lass den Schalter aus.
          </p>
        {/if}
      {/if}
    {:else}
      <Textfeld beschriftung="Spieler" bind:wert={spielername} autocomplete="username" maxlength={40} onchange={() => wechsle("vergessen")} />
      {#if istLeitung}
        <p class="leise">
          Mit einem Notfall-Code vergibst du ein neues Passwort. Der Code ist danach verbraucht. Ohne Passwort und ohne Notfall-Code gibt es
          keinen Weg hinein, auch nicht für die App selbst.
        </p>
      {:else if perMail}
        <p class="leise" data-testid="mail-hinweis">{mailHinweis}</p>
      {:else}
        <p class="leise">
          Mit einem deiner Rückhol-Codes vergibst du ein neues Passwort. Hast du keinen mehr, kann die Spielleitung dein Passwort zurücksetzen.
          Dann bekommst du von ihr eine neue Einladung.
        </p>
        {#if server && istLeitung === false}
          <div class="reihe">
            <Knopf art="still" onclick={schickeMail} disabled={beschaeftigt || spielername.trim() === ""}>Stattdessen Code per Mail schicken</Knopf>
          </div>
        {/if}
      {/if}
      <!-- svelte-ignore a11y_autofocus -->
      <Textfeld beschriftung={istLeitung ? "Notfall-Code" : perMail ? "Code aus der Mail" : "Rückhol-Code"} bind:wert={notfallcode} autocomplete="off" placeholder="XXXX-XXXX-XXXX-XXXX" maxlength={40} autofocus />
      <Textfeld beschriftung="Code aus der Authenticator-App (falls eingerichtet)" bind:wert={code} autocomplete="one-time-code" maxlength={40} />
      <Textfeld beschriftung="Neues Passwort (mindestens 8 Zeichen)" type="password" bind:wert={neues} autocomplete="new-password" />
      <Textfeld beschriftung="Neues Passwort wiederholen" type="password" bind:wert={nochmal} autocomplete="new-password" />
      {#if ungleich}
        <p class="klein" role="status">Die beiden Passwörter stimmen noch nicht überein.</p>
      {/if}
    {/if}

    {#if fehler}
      <Hinweis art="fehler">{fehler}</Hinweis>
    {/if}
    {#if beschaeftigt && umstellung && umstellung.gesamt > 0}
      <div class="lauf">
        <p class="klein">Die unterbrochene Umstellung der Verschlüsselung wird zu Ende geführt.</p>
        <progress max={umstellung.gesamt} value={umstellung.fertig} aria-label="Fortschritt der Umstellung"></progress>
      </div>
    {/if}

    {#if z.abmeldegrund && !pflicht}
      <Hinweis art="warnung">{z.abmeldegrund}</Hinweis>
    {/if}
    {#if pflicht}
      <Hinweis art="warnung">
        {#if z.abmeldegrund}Du wurdest gerade abgemeldet.{/if}
        Deine Spielleitung verlangt eine neuere Version der App (mindestens {pflicht}). Aktualisiere sie unten, danach kannst du dich wieder anmelden.
      </Hinweis>
    {/if}

    <div class="reihe">
      <Knopf art="holz" type="submit" disabled={!bereit || beschaeftigt || !!pflicht}>
        {beschaeftigt ? "Prüfe …" : weg === "einladung" ? (eingeladen ? "Passwort setzen und anmelden" : "Weiter") : weg === "passwort" ? "Anmelden" : weg === "erstes" ? "Passwort setzen und anmelden" : "Neues Passwort setzen"}
      </Knopf>
      {#if nurKlick && weg !== "einladung"}
        <Knopf art="still" onclick={() => (anders = true)} disabled={beschaeftigt}>Anders anmelden</Knopf>
      {:else if weg === "passwort"}
        <Knopf art="still" onclick={() => wechsle("vergessen")} disabled={beschaeftigt}>Passwort vergessen</Knopf>
        {#if mitEinladung}
          <Knopf art="still" onclick={() => wechsle("einladung")} disabled={beschaeftigt}>Ich habe eine neue Einladung</Knopf>
        {/if}
      {:else}
        <Knopf art="still" onclick={() => wechsle("passwort")} disabled={beschaeftigt}>Zurück zur Anmeldung</Knopf>
      {/if}
    </div>
  </form>
  {#if pflicht}
    <div class="pflicht" data-testid="pflicht-update"><UpdateKarte /></div>
  {/if}
</main>

<style>
  .anmeldung {
    flex: 1;
    display: grid;
    place-items: center;
    padding: var(--abstand-5);
    overflow-y: auto;
  }
  /* Vor dem Tor: unten links im dunklen Teil des Bildes, Wachen und Arvid bleiben frei. */
  .anmeldung.buehne {
    position: absolute;
    left: calc(var(--buehne-x) + var(--buehne-w) * 0.021);
    bottom: calc(var(--buehne-y) + var(--buehne-h) * 0.06);
    width: clamp(18rem, calc(var(--buehne-w) * 0.24), 26rem);
    max-height: calc(100cqh - 1.5rem);
    padding: 0;
    display: block;
  }
  .buehne .fenster {
    width: 100%;
    padding: var(--abstand-4);
    background: color-mix(in srgb, var(--flaeche-1) 84%, transparent);
    backdrop-filter: blur(6px);
  }
  .buehne img {
    width: 48px;
    height: 48px;
  }
  .pflicht {
    width: min(36rem, 100%);
    margin-top: var(--abstand-4);
  }
  .fenster {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    width: min(28rem, 100%);
    padding: var(--abstand-5);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--verlauf-flaeche);
    box-shadow: var(--schatten-2);
  }
  img {
    align-self: center;
  }
  h1 {
    font-size: var(--text-titel);
    text-align: center;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-3);
    margin-top: var(--abstand-2);
  }
  .lauf {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  progress {
    width: 100%;
    accent-color: var(--akzent);
  }
</style>
