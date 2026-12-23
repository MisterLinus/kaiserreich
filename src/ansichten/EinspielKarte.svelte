<script lang="ts">
  // Einen Komplett-Export oder eine Sicherung aus einer Datei einspielen,
  // etwa auf einem neuen Gerät. Erst wird gezeigt, was in der Datei steckt.
  // Geändert wird erst nach einer ausdrücklichen Bestätigung.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { brecheEinspielenAb, fehlertext, hoere, starteEinspielen, waehleEinspieldatei, type Einspielfortschritt, type Einspielvorschau } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  /** Im Einrichtungsassistenten steht ein anderer Einleitungstext. */
  let { neu = false }: { neu?: boolean } = $props();
  const z = holeZustand();

  let vorschau = $state<Einspielvorschau | null>(null);
  let lauf = $state<Einspielfortschritt | null>(null);
  let meldung = $state<{ art: "erfolg" | "fehler" | "info"; text: string } | null>(null);
  let beschaeftigt = $state(false);
  let fragt = $state(false);

  $effect(() => {
    let ab: (() => void) | undefined;
    let vorbei = false;
    hoere<Einspielfortschritt>("einspielen", (n) => nimm(n.inhalt))
      ?.then((loese) => (vorbei ? loese() : (ab = loese)))
      .catch(() => {});
    return () => {
      vorbei = true;
      ab?.();
    };
  });

  function nimm(f: Einspielfortschritt) {
    if (f.laeuft) {
      lauf = f;
      return;
    }
    lauf = null;
    if (f.fehler) meldung = { art: "fehler", text: f.fehler };
    else if (f.abgebrochen) meldung = { art: "info", text: "Das Einspielen wurde abgebrochen. Es wurde nichts verändert." };
    // Hat es geklappt, beginnt die App gleich frisch und meldet das Ergebnis selbst.
  }

  async function waehle() {
    beschaeftigt = true;
    meldung = null;
    fragt = false;
    try {
      const neue = await waehleEinspieldatei();
      if (neue) vorschau = neue;
    } catch (e) {
      vorschau = null;
      meldung = { art: "fehler", text: fehlertext(e) };
    } finally {
      beschaeftigt = false;
    }
  }

  async function starte() {
    // Liegen hier schon Daten, braucht es ein zweites Ja.
    if (vorschau?.ersetzt_daten && !fragt) {
      fragt = true;
      return;
    }
    fragt = false;
    meldung = null;
    lauf = { phase: "pruefen", fertig: 0, gesamt: vorschau?.umfang ?? 0, laeuft: true, fehler: null, abgebrochen: false };
    try {
      await starteEinspielen(vorschau?.fingerabdruck);
    } catch (e) {
      lauf = null;
      meldung = { art: "fehler", text: fehlertext(e) };
    }
  }

  const zeit = new Intl.DateTimeFormat("de-DE", { dateStyle: "medium", timeStyle: "short" });
  const wann = (text: string | null) => {
    const datum = text ? new Date(text) : null;
    return datum && !Number.isNaN(datum.getTime()) ? zeit.format(datum) : null;
  };
  function groesse(byte: number): string {
    if (byte >= 1024 ** 3) return `${(byte / 1024 ** 3).toFixed(1).replace(".", ",")} GB`;
    if (byte >= 1024 ** 2) return `${(byte / 1024 ** 2).toFixed(1).replace(".", ",")} MB`;
    return `${Math.max(1, Math.round(byte / 1024))} KB`;
  }
  const prozent = $derived(lauf && lauf.gesamt > 0 ? Math.min(100, Math.floor((lauf.fertig / lauf.gesamt) * 100)) : 0);
  const schritt = $derived(
    !lauf
      ? ""
      : lauf.phase === "pruefen"
        ? `Schritt 1 von 3: Die Datei wird ganz gelesen und geprüft (${prozent} %).`
        : lauf.phase === "sichern"
          ? "Schritt 2 von 3: Der jetzige Stand wird gesichert."
          : `Schritt 3 von 3: Die Daten werden eingespielt (${prozent} %).`,
  );
</script>

<Karte titel={neu ? "Daten von einem anderen Gerät mitbringen" : "Aus Datei einspielen"}>
  {#if !z.hauptfenster}
    <p class="leise">Einspielen kannst du im Hauptfenster.</p>
  {:else}
    <p class="leise">
      {#if neu}
        Hast du Kaiserreich schon woanders benutzt? Dann kannst du hier einen Komplett-Export oder eine Sicherung von dort einspielen. Wenn
        nicht, geh einfach weiter.
      {:else}
        Spielt einen Komplett-Export oder eine Sicherung aus einer .zip-Datei ein, etwa von einem anderen Gerät. Die Datei wird vorher ganz
        geprüft, und der jetzige Stand wird gesichert.
      {/if}
    </p>
    {#if lauf}
      <div class="lauf" data-testid="einspiel-lauf">
        <progress max="100" value={lauf.phase === "sichern" ? undefined : prozent} aria-label="Fortschritt des Einspielens"></progress>
        <span class="klein">{schritt}</span>
      </div>
      {#if lauf.phase === "pruefen"}
        <div><Knopf art="still" onclick={() => brecheEinspielenAb().catch(() => {})}>Einspielen abbrechen</Knopf></div>
      {:else}
        <p class="leise klein">Bitte die App jetzt nicht schließen.</p>
      {/if}
    {:else}
      {#if vorschau}
        <div class="vorschau" data-testid="einspiel-vorschau">
          <p>
            <strong>{vorschau.art === "export" ? "Komplett-Export" : "Sicherung"}</strong>{wann(vorschau.erstellt) ? ` vom ${wann(vorschau.erstellt)}` : ""}:
            {vorschau.dateien === 1 ? "1 Datei" : `${vorschau.dateien} Dateien`}, {groesse(vorschau.umfang)}{vorschau.verschluesselt ? ", verschlüsselt" : ""}.
          </p>
          <p class="klein leise">Datei: <code>{vorschau.datei}</code></p>
          {#if vorschau.art === "sicherung"}
            <p class="klein">
              {#if vorschau.medien === 0}
                Zu dieser Sicherung gehören keine Bilder, Musikstücke oder Videos.
              {:else if vorschau.medien_fehlen === 0}
                Die {vorschau.medien === 1 ? "eine Mediendatei" : `${vorschau.medien} Bilder, Musikstücke und Videos`} dazu liegen im Ordner „medien“ daneben und kommen mit.
              {/if}
            </p>
            {#if vorschau.medien_fehlen > 0}
              <Hinweis art="warnung" ruhig>
                Zu dieser Sicherung gehören {vorschau.medien} Bilder, Musikstücke und Videos. {vorschau.medien_fehlen} davon liegen nicht neben der Datei
                und fehlen danach. Eine Sicherung hält sie im Ordner „medien“ neben der .zip-Datei. Nimm am besten den ganzen Ordner „daten-…“ mit,
                oder nutze einen Komplett-Export: Der enthält alles in einer Datei.
              </Hinweis>
            {/if}
          {/if}
          {#if vorschau.fremder_schutz}
            <Hinweis art="warnung" ruhig>
              Diese Datei wurde mit einem anderen Admin-Schutz verschlüsselt als dem, der hier eingerichtet ist. Um sie einzuspielen, schalte hier
              zuerst die Verschlüsselung aus und entferne den Admin-Schutz. Danach gilt das Passwort der Datei.
            </Hinweis>
          {:else}
            {#if vorschau.bringt_schutz}
              <Hinweis art="info" ruhig>
                Die Datei bringt ihren Admin-Schutz mit. Nach dem Einspielen meldest du dich mit dem Passwort an, das dort galt. War dort eine Authenticator-App eingerichtet, brauchst du auch ihren Code.
              </Hinweis>
            {/if}
            {#if vorschau.ersetzt_daten}
              <Hinweis art="warnung" ruhig>
                Alle Texte und Einstellungen in diesem Datenordner werden durch den Stand der Datei ersetzt. Davor sichert die App den jetzigen Stand,
                damit du zurück kannst. Sicherungsordner, Exportordner und die Maße des Fensters bleiben, wie sie hier sind.{z.mitKi ? " Was die Datei an Berichten und Profilen der KI nicht kennt, bleibt ebenfalls." : ""}
              </Hinweis>
            {/if}
          {/if}
        </div>
      {/if}
      <div class="reihe">
        {#if vorschau && !vorschau.fremder_schutz}
          <Knopf art={fragt ? "gefahr" : "haupt"} onclick={starte} disabled={beschaeftigt}>{fragt ? "Wirklich einspielen" : "Jetzt einspielen"}</Knopf>
        {/if}
        <Knopf onclick={waehle} disabled={beschaeftigt}>{vorschau ? "Andere Datei wählen …" : "Datei wählen …"}</Knopf>
        {#if fragt}
          <Knopf art="still" onclick={() => (fragt = false)}>Abbrechen</Knopf>
        {/if}
      </div>
    {/if}
    {#if meldung}
      <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
    {/if}
  {/if}
</Karte>

<style>
  .vorschau {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3) var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-3);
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
  code {
    overflow-wrap: anywhere;
  }
</style>
