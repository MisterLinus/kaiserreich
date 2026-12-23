<script lang="ts">
  // Server-Übersicht (Schritt 12a): ob der Vermittlungsdienst läuft, wie viel
  // Speicher belegt ist und wann seine Daten zuletzt auf diesen PC kamen.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import ServerMailKarte from "./ServerMailKarte.svelte";
  import {
    entferneDienst,
    fehlertext,
    hoere,
    ladeDienststand,
    richteDienstEin,
    sichereDienstZurueck,
    spieleDienstZurueck,
    type Dienststand,
  } from "../lib/kern";

  let stand = $state<Dienststand | null>(null);
  let adresse = $state("");
  let laedt = $state(false);
  let arbeitet = $state<"" | "sichern" | "zurueck">("");
  let frage = $state<"" | "ersetzen" | "entfernen" | string>("");
  let meldung = $state<{ art: "erfolg" | "fehler" | "info"; text: string } | null>(null);
  let kopiert = $state(false);

  function nimm(s: Dienststand) {
    stand = s;
    if (!adresse) adresse = s.adresse;
  }

  async function frageAn() {
    laedt = true;
    try {
      nimm(await ladeDienststand());
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    } finally {
      laedt = false;
    }
  }

  $effect(() => {
    frageAn();
    let ab: (() => void) | undefined;
    let vorbei = false;
    hoere<Dienststand>("dienst", (n) => nimm(n.inhalt))
      ?.then((loese) => (vorbei ? loese() : (ab = loese)))
      .catch(() => {});
    return () => {
      vorbei = true;
      ab?.();
    };
  });

  async function richteEin(ersetzen: boolean) {
    frage = "";
    meldung = null;
    try {
      nimm(await richteDienstEin(adresse, ersetzen));
      if (ersetzen || !stand?.uebersicht) meldung = { art: "info", text: "Gib den Fingerabdruck unten an Claude weiter. Erst wenn er auf dem Server steht, erkennt der Dienst diese App." };
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    }
  }

  async function entferne() {
    frage = "";
    try {
      nimm(await entferneDienst());
      meldung = { art: "info", text: "Der Zugang ist entfernt. Die Stände auf diesem PC bleiben liegen." };
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    }
  }

  async function sichere() {
    arbeitet = "sichern";
    meldung = null;
    try {
      nimm(await sichereDienstZurueck());
      meldung = { art: "erfolg", text: "Die Daten des Servers liegen jetzt verschlüsselt auf diesem PC." };
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    } finally {
      arbeitet = "";
    }
  }

  async function spieleZurueck(datei: string, ersetzen: boolean) {
    frage = "";
    arbeitet = "zurueck";
    meldung = null;
    try {
      nimm(await spieleDienstZurueck(datei, ersetzen));
      meldung = {
        art: "erfolg",
        text: "Der Stand ist zurück auf dem Server." + (ersetzen ? " Was dort vorher lag, bleibt 30 Tage beiseitegelegt." : ""),
      };
    } catch (e) {
      // Vielleicht liegt dort inzwischen etwas anderes als beim Fragen.
      await frageAn();
      meldung = { art: "fehler", text: fehlertext(e) };
    } finally {
      arbeitet = "";
    }
  }

  async function kopiere() {
    if (!stand?.fingerabdruck) return;
    try {
      await navigator.clipboard.writeText(stand.fingerabdruck);
      kopiert = true;
      setTimeout(() => (kopiert = false), 2000);
    } catch {
      kopiert = false;
    }
  }

  const zeit = new Intl.DateTimeFormat("de-DE", { dateStyle: "medium", timeStyle: "short" });
  const wann = (sekunden: number | null | undefined) => (sekunden ? zeit.format(new Date(sekunden * 1000)) : null);
  const gb = (byte: number) => `${(byte / 1024 ** 3).toFixed(1).replace(".", ",")} GB`;
  const mb = (byte: number) => (byte < 1024 ** 3 ? `${(byte / 1024 ** 2).toFixed(1).replace(".", ",")} MB` : gb(byte));
  const u = $derived(stand?.uebersicht ?? null);
  const belegtAnteil = $derived(u && u.speicher_gesamt && u.speicher_frei !== null ? Math.round(((u.speicher_gesamt - u.speicher_frei) / u.speicher_gesamt) * 100) : null);
</script>

<Karte titel="Server">
  {#if !stand}
    <p class="leise">{laedt ? "Frage den Server …" : ""}</p>
  {:else}
    <div class="zustand" data-testid="dienst-zustand">
      {#if !stand.eingerichtet}
        <span class="punkt aus"></span> Noch nicht verbunden.
      {:else if u}
        <span class="punkt an"></span> Der Dienst läuft (Version {u.version}, seit {wann(u.gestartet)}).
      {:else}
        <span class="punkt aus"></span> Der Dienst antwortet nicht.
      {/if}
    </div>

    {#if stand.problem}
      <Hinweis art="info" ruhig>{stand.problem}</Hinweis>
    {/if}

    {#if u}
      <dl class="zahlen" data-testid="dienst-speicher">
        {#if u.speicher_gesamt !== null && u.speicher_frei !== null}
          <dt>Speicher</dt>
          <dd>
            {gb(u.speicher_gesamt - u.speicher_frei)} belegt, {gb(u.speicher_frei)} frei von {gb(u.speicher_gesamt)}
            <progress max="100" value={belegtAnteil} aria-label="Belegter Speicher"></progress>
          </dd>
        {/if}
        <dt>Davon Kaiserreich</dt>
        <dd>{mb(u.belegt)} in {u.dateien} {u.dateien === 1 ? "Datei" : "Dateien"}</dd>
        <dt>Letzte Rück-Sicherung</dt>
        <dd data-testid="dienst-letzte">{wann(u.letzte_rueck_sicherung) ?? "noch keine"}</dd>
      </dl>
    {/if}

    <form
      class="reihe"
      onsubmit={(e) => {
        e.preventDefault();
        richteEin(false);
      }}
    >
      <label>
        Adresse
        <input bind:value={adresse} spellcheck="false" autocomplete="off" />
      </label>
      <Knopf art="haupt" type="submit">{stand.eingerichtet ? "Adresse speichern" : "Verbinden"}</Knopf>
      {#if stand.eingerichtet}
        <Knopf art="still" onclick={() => frageAn()} disabled={laedt}>{laedt ? "Frage nach …" : "Neu abfragen"}</Knopf>
      {/if}
    </form>

    {#if stand.fingerabdruck}
      <details class="schluessel" open={!u}>
        <summary>Fingerabdruck für den Server</summary>
        <p class="leise klein">
          Damit erkennt der Server diese App. Er ist kein Passwort: Wer ihn kennt, kann sich damit nicht anmelden. Der eigentliche Schlüssel
          bleibt verschlüsselt in deinem Datenordner.
        </p>
        <code data-testid="dienst-fingerabdruck">{stand.fingerabdruck}</code>
        <div class="reihe">
          <Knopf art="still" onclick={kopiere}>{kopiert ? "Kopiert" : "Kopieren"}</Knopf>
          {#if frage === "ersetzen"}
            <span class="klein">Der Server erkennt die App danach erst wieder, wenn der neue Fingerabdruck dort steht.</span>
            <Knopf onclick={() => richteEin(true)}>Ja, neuen Schlüssel</Knopf>
            <Knopf art="still" onclick={() => (frage = "")}>Abbrechen</Knopf>
          {:else if frage === "entfernen"}
            <span class="klein">Die App verbindet sich danach nicht mehr mit dem Server.</span>
            <Knopf art="gefahr" onclick={entferne}>Ja, entfernen</Knopf>
            <Knopf art="still" onclick={() => (frage = "")}>Abbrechen</Knopf>
          {:else}
            <Knopf art="still" onclick={() => (frage = "ersetzen")}>Neuen Schlüssel erzeugen</Knopf>
            <Knopf art="still" onclick={() => (frage = "entfernen")}>Zugang entfernen</Knopf>
          {/if}
        </div>
      </details>
    {/if}

    {#if stand.eingerichtet}
      <h3>Rück-Sicherungen auf diesem PC</h3>
      <p class="leise klein">
        Einmal am Tag, solange die App läuft, und beim Start, wenn der letzte Stand älter als ein Tag ist, holt die App die Daten des Servers
        verschlüsselt hierher. Es bleiben die 14 neuesten Stände.
      </p>
      {#if stand.ruecksicherung_problem}
        <Hinweis art="fehler" ruhig>Die letzte Rück-Sicherung hat nicht geklappt: {stand.ruecksicherung_problem}</Hinweis>
      {/if}
      <div><Knopf onclick={sichere} disabled={arbeitet !== ""}>{arbeitet === "sichern" ? "Sichere …" : "Jetzt sichern"}</Knopf></div>
      {#if stand.ruecksicherungen.length}
        <ul class="staende" data-testid="dienst-staende">
          {#each stand.ruecksicherungen as r (r.datei)}
            <li>
              <span>{wann(r.zeit)}</span>
              <span class="leise klein">{mb(r.groesse)}</span>
              {#if frage === r.datei}
                {#if !u?.dateien}
                  <span class="klein">Etwa nach dem Neuaufsetzen des Servers.</span>
                  <Knopf onclick={() => spieleZurueck(r.datei, false)} disabled={arbeitet !== ""}>Ja, zurückspielen</Knopf>
                {:else if u.kann_ersetzen}
                  <span class="klein">
                    Auf dem Server liegen schon Daten. Sie werden dort beiseitegelegt und bleiben 30 Tage erhalten. Danach gilt für alle der
                    Stand vom {wann(r.zeit)}; neuere Notizen und Einstellungen in der Cloud bleiben. Solange die Übertragung läuft, erreichen
                    die Spieler den Server nicht.
                  </span>
                  <Knopf art="gefahr" onclick={() => spieleZurueck(r.datei, true)} disabled={arbeitet !== ""}>Ja, beiseitelegen und zurückspielen</Knopf>
                {:else}
                  <span class="klein">
                    Auf dem Server liegen schon Daten, und seine Version {u.version} kann sie noch nicht beiseitelegen. Bitte erst den Dienst
                    aktualisieren.
                  </span>
                {/if}
                <Knopf art="still" onclick={() => (frage = "")}>Abbrechen</Knopf>
              {:else}
                <Knopf art="still" onclick={() => (frage = r.datei)} disabled={arbeitet !== ""}>Auf den Server zurückspielen</Knopf>
              {/if}
            </li>
          {/each}
        </ul>
        {#if stand.ordner}<p class="leise klein">Ordner: <code>{stand.ordner}</code></p>{/if}
      {:else}
        <p class="leise klein">Noch kein Stand auf diesem PC.</p>
      {/if}
    {/if}
  {/if}
  {#if meldung}
    <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
  {/if}
</Karte>

{#if stand?.eingerichtet && stand.uebersicht}
  <ServerMailKarte pflicht={stand.pflicht} />
{/if}

<style>
  .zustand {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
  }
  .punkt {
    width: 0.7em;
    height: 0.7em;
    border-radius: 50%;
    flex: none;
  }
  .punkt.an {
    background: var(--erfolg);
  }
  .punkt.aus {
    background: var(--text-leise);
  }
  .zahlen {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: var(--abstand-1) var(--abstand-3);
    margin: 0;
  }
  .zahlen dd {
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .zahlen progress {
    max-width: 20rem;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2) var(--abstand-3);
  }
  label {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    min-width: 18rem;
  }
  .schluessel {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .schluessel summary {
    cursor: pointer;
    font-weight: 600;
    margin-bottom: var(--abstand-2);
  }
  code {
    word-break: break-all;
  }
  h3 {
    margin: var(--abstand-3) 0 0;
    font-size: 1rem;
  }
  .staende {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .staende li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
</style>
