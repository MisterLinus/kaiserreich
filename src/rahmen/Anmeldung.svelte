<script lang="ts">
  // Die Anmeldung. Sie erscheint, solange ein Admin-Schutz eingerichtet und
  // niemand angemeldet ist. Bis dahin gibt der Kern nichts aus den Welten heraus.
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import { fehlertext, hoere, meldeAn, setzePasswortZurueck, type KernFehler, type Umstellung } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const zweifaktor = $derived(z.schutz?.zweifaktor === true);

  let weg = $state<"passwort" | "vergessen">("passwort");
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
  const bereit = $derived(
    weg === "passwort" ? passwort !== "" : notfallcode.trim() !== "" && neues.length >= 8 && neues === nochmal,
  );

  async function sende(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    if (!bereit || beschaeftigt) return;
    beschaeftigt = true;
    fehler = null;
    try {
      const zweiter = code.trim() === "" ? null : code.trim();
      const antwort = weg === "passwort" ? await meldeAn(passwort, zweiter, merken && z.schutz?.merken_moeglich === true) : await setzePasswortZurueck(notfallcode.trim(), zweiter, neues);
      await z.nachAnmeldung(antwort);
    } catch (e) {
      fehler = (e as KernFehler)?.art === "code_noetig" ? "Gib zusätzlich den Code aus deiner Authenticator-App ein." : fehlertext(e);
      if (weg === "passwort") passwort = "";
    } finally {
      beschaeftigt = false;
      umstellung = null;
    }
  }

  function wechsle(neu: typeof weg) {
    weg = neu;
    fehler = null;
  }
</script>

<main class="anmeldung">
  <form class="fenster" onsubmit={sende} aria-labelledby="anmeldung-titel">
    <img src="/logo.png" alt="" width="72" height="72" />
    <h1 id="anmeldung-titel">{weg === "passwort" ? "Kaiserreich ist gesperrt" : "Passwort vergessen"}</h1>

    {#if z.schutz?.problem}
      <Hinweis art="fehler">{z.schutz.problem}</Hinweis>
    {/if}

    {#if weg === "passwort"}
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
        {beschaeftigt ? "Prüfe …" : weg === "passwort" ? "Anmelden" : "Neues Passwort setzen"}
      </Knopf>
      {#if weg === "passwort"}
        <Knopf art="still" onclick={() => wechsle("vergessen")} disabled={beschaeftigt}>Passwort vergessen</Knopf>
      {:else}
        <Knopf art="still" onclick={() => wechsle("passwort")} disabled={beschaeftigt}>Zurück zur Anmeldung</Knopf>
      {/if}
    </div>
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
