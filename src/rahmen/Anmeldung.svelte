<script lang="ts">
  // Die Anmeldung. Sie erscheint, solange ein Admin-Schutz eingerichtet und
  // niemand angemeldet ist. Bis dahin gibt der Kern nichts aus den Welten heraus.
  // Oben stehen Spielername und Passwort, klein darunter „Als Admin anmelden“
  // (Schritt 8). Die App merkt sich, welche Anmeldung zuletzt benutzt wurde.
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import {
    fehlertext,
    hoere,
    meldeAn,
    meldeSpielerAn,
    setzePasswortZurueck,
    setzeSpielerpasswortZurueck,
    type KernFehler,
    type Umstellung,
  } from "../lib/kern";
  import { oeffneTor, tor } from "../lib/tor.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();

  const ZULETZT = "kaiserreich.anmeldung";
  function zuletzt(): "spieler" | "admin" {
    try {
      const wert = localStorage.getItem(ZULETZT);
      if (wert === "spieler" || wert === "admin") return wert;
    } catch {
      // Ohne Speicher gilt die Voreinstellung.
    }
    return z.schutz?.spielerkonten ? "spieler" : "admin";
  }
  /** Wer sich anmeldet: ein Spieler oder der Admin. */
  let wer = $state<"spieler" | "admin">(zuletzt());
  /** Ob der Spieler einen zweiten Faktor braucht; das zeigt erst der Kern. */
  let spielerCode = $state(false);
  const zweifaktor = $derived(wer === "admin" ? z.schutz?.zweifaktor === true : spielerCode);

  /** „erstes“: Mit dem Startkennwort wählt der Spieler ein eigenes Passwort. */
  let weg = $state<"passwort" | "vergessen" | "erstes">("passwort");
  let spielername = $state("");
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
    (wer === "admin" || spielername.trim() !== "") &&
      (weg === "passwort" ? passwort !== "" : weg === "erstes" ? passwort !== "" && neuesPasst : notfallcode.trim() !== "" && neuesPasst),
  );

  function merke(art: "spieler" | "admin") {
    try {
      localStorage.setItem(ZULETZT, art);
    } catch {
      // Dann eben beim nächsten Mal die Voreinstellung.
    }
  }

  async function sende(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    if (!bereit || beschaeftigt) return;
    beschaeftigt = true;
    fehler = null;
    try {
      const zweiter = code.trim() === "" ? null : code.trim();
      const bleiben = merken && z.schutz?.merken_moeglich === true;
      const name = spielername.trim();
      const antwort =
        wer === "admin"
          ? weg === "passwort"
            ? await meldeAn(passwort, zweiter, bleiben)
            : await setzePasswortZurueck(notfallcode.trim(), zweiter, neues)
          : weg === "vergessen"
            ? await setzeSpielerpasswortZurueck(name, notfallcode.trim(), zweiter, neues)
            : await meldeSpielerAn(name, passwort, zweiter, weg === "erstes" ? neues : null, bleiben);
      merke(wer);
      // Steht die Szene dahinter, öffnet sich jetzt das Tor; die App lädt
      // derweil und erscheint, wenn es offen ist.
      oeffneTor();
      await z.nachAnmeldung(antwort);
    } catch (e) {
      const art = (e as KernFehler)?.art;
      if (art === "neues_passwort_noetig") {
        // Das Startkennwort stimmt: Jetzt wählt der Spieler sein eigenes Passwort.
        weg = "erstes";
        fehler = null;
        return;
      }
      if (art === "code_noetig") {
        spielerCode = true;
        fehler = "Gib zusätzlich den Code aus deiner Authenticator-App ein.";
      } else fehler = fehlertext(e);
      if (weg === "passwort") passwort = "";
    } finally {
      beschaeftigt = false;
      umstellung = null;
    }
  }

  function wechsle(neu: typeof weg) {
    weg = neu;
    fehler = null;
    if (neu === "passwort") neues = nochmal = "";
  }

  function wechsleWer() {
    wer = wer === "admin" ? "spieler" : "admin";
    weg = "passwort";
    fehler = null;
    passwort = code = notfallcode = neues = nochmal = "";
  }

  const titel = $derived(
    weg === "erstes" ? "Eigenes Passwort wählen" : weg === "vergessen" ? "Passwort vergessen" : wer === "admin" ? "Kaiserreich ist gesperrt" : "Anmelden",
  );
</script>

<main class="anmeldung" class:buehne={tor.bereit}>
  <form class="fenster" onsubmit={sende} aria-labelledby="anmeldung-titel">
    <img src="/logo.png" alt="" width="72" height="72" />
    <h1 id="anmeldung-titel">{titel}</h1>

    {#if z.schutz?.problem}
      <Hinweis art="fehler">{z.schutz.problem}</Hinweis>
    {/if}

    {#if wer === "spieler" && weg !== "erstes"}
      <!-- svelte-ignore a11y_autofocus -->
      <Textfeld beschriftung="Spieler" bind:wert={spielername} autocomplete="username" maxlength={40} autofocus />
    {/if}
    {#if weg === "erstes"}
      <p class="leise">
        Willkommen, {spielername.trim()}! Dein Startkennwort stimmt. Wähle jetzt ein eigenes Passwort. Das Startkennwort gilt danach nicht mehr.
      </p>
      <!-- svelte-ignore a11y_autofocus -->
      <Textfeld beschriftung="Neues Passwort (mindestens 8 Zeichen)" type="password" bind:wert={neues} autocomplete="new-password" autofocus />
      <Textfeld beschriftung="Neues Passwort wiederholen" type="password" bind:wert={nochmal} autocomplete="new-password" />
      {#if ungleich}
        <p class="klein" role="status">Die beiden Passwörter stimmen noch nicht überein.</p>
      {/if}
    {:else if weg === "passwort" && wer === "spieler"}
      <Textfeld beschriftung="Passwort" type="password" bind:wert={passwort} autocomplete="current-password" />
      <p class="leise klein">Zum ersten Mal hier? Gib das Startkennwort ein, das du von der Spielleitung bekommen hast.</p>
      {#if zweifaktor}
        <Textfeld beschriftung="Code aus der Authenticator-App" bind:wert={code} inputmode="numeric" autocomplete="one-time-code" maxlength={40} placeholder="6 Ziffern" />
        <p class="leise klein">Kein Zugriff auf die App? Trage hier stattdessen einen deiner Rückhol-Codes ein.</p>
      {/if}
      {#if z.schutz?.merken_moeglich}
        <Schalter beschriftung="Auf diesem Gerät 30 Tage angemeldet bleiben" bind:an={merken} />
      {/if}
    {:else if weg === "vergessen" && wer === "spieler"}
      <p class="leise">
        Mit einem deiner Rückhol-Codes vergibst du ein neues Passwort. Hast du keinen mehr, kann die Spielleitung dein Passwort zurücksetzen.
      </p>
      <Textfeld beschriftung="Rückhol-Code" bind:wert={notfallcode} autocomplete="off" placeholder="XXXX-XXXX-XXXX-XXXX" maxlength={40} />
      <Textfeld beschriftung="Code aus der Authenticator-App (falls eingerichtet)" bind:wert={code} autocomplete="one-time-code" maxlength={20} />
      <Textfeld beschriftung="Neues Passwort (mindestens 8 Zeichen)" type="password" bind:wert={neues} autocomplete="new-password" />
      <Textfeld beschriftung="Neues Passwort wiederholen" type="password" bind:wert={nochmal} autocomplete="new-password" />
      {#if ungleich}
        <p class="klein" role="status">Die beiden Passwörter stimmen noch nicht überein.</p>
      {/if}
    {:else if weg === "passwort"}
      <p class="leise">Melde dich mit deinem Admin-Passwort an.</p>
      <!-- svelte-ignore a11y_autofocus -->
      <Textfeld beschriftung="Admin-Passwort" type="password" bind:wert={passwort} autocomplete="current-password" autofocus />
      {#if zweifaktor}
        <Textfeld beschriftung="Code aus der Authenticator-App" bind:wert={code} inputmode="numeric" autocomplete="one-time-code" maxlength={20} placeholder="6 Ziffern" />
        <p class="leise klein">Kein Zugriff auf die App? Trage hier stattdessen einen deiner Notfall-Codes ein.</p>
      {/if}
      {#if z.schutz?.merken_moeglich}
        <Schalter beschriftung="Auf diesem Gerät 30 Tage angemeldet bleiben" bind:an={merken} />
        {#if merken}
          <p class="leise klein" data-testid="merken-hinweis">
            In dieser Zeit öffnet sich die App auf diesem PC ohne Passwort{zweifaktor ? " und ohne Code" : ""}, für jeden, der an deinem
            entsperrten Windows-Konto sitzt. Der Schlüssel dafür liegt bei deinem Windows-Konto, nicht auf dem Stick. Sperrst du die App von
            Hand, endet das. Dafür bleibt ein geschützter Merkzettel in deinem Windows-Konto auf diesem PC zurück. Willst du keine Spur auf
            einem fremden PC, lass den Schalter aus.
          </p>
        {/if}
      {/if}
    {:else}
      <p class="leise">
        Mit einem Notfall-Code vergibst du ein neues Passwort. Der Code ist danach verbraucht. Ohne Passwort und ohne Notfall-Code gibt es
        keinen Weg hinein, auch nicht für die App selbst.
      </p>
      <!-- svelte-ignore a11y_autofocus -->
      <Textfeld beschriftung="Notfall-Code" bind:wert={notfallcode} autocomplete="off" placeholder="XXXX-XXXX-XXXX-XXXX" maxlength={40} autofocus />
      {#if zweifaktor}
        <Textfeld beschriftung="Code aus der Authenticator-App oder ein zweiter Notfall-Code" bind:wert={code} autocomplete="one-time-code" maxlength={40} />
      {/if}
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

    <div class="reihe">
      <Knopf art="haupt" type="submit" disabled={!bereit || beschaeftigt}>
        {beschaeftigt ? "Prüfe …" : weg === "passwort" ? "Anmelden" : weg === "erstes" ? "Passwort setzen und anmelden" : "Neues Passwort setzen"}
      </Knopf>
      {#if weg === "passwort"}
        <Knopf art="still" onclick={() => wechsle("vergessen")} disabled={beschaeftigt}>Passwort vergessen</Knopf>
      {:else}
        <Knopf art="still" onclick={() => wechsle("passwort")} disabled={beschaeftigt}>Zurück zur Anmeldung</Knopf>
      {/if}
    </div>
    {#if weg === "passwort"}
      <button type="button" class="wechsel klein" onclick={wechsleWer} disabled={beschaeftigt}>
        {wer === "spieler" ? "Als Admin anmelden" : "Als Spieler anmelden"}
      </button>
    {/if}
  </form>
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
  .wechsel {
    align-self: center;
    background: none;
    border: none;
    color: var(--text-leise);
    text-decoration: underline;
    cursor: pointer;
    padding: var(--abstand-1);
  }
  .wechsel:hover,
  .wechsel:focus-visible {
    color: var(--text);
  }
  progress {
    width: 100%;
    accent-color: var(--akzent);
  }
</style>
