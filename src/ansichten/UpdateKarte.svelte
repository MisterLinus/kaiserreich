<script lang="ts">
  // Updates: nachsehen, ob es eine neuere Version gibt, und sie einspielen.
  // Ein Update betrifft nur das Programm, nie die Daten. Davor wird gesichert.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Patchnotes from "../design/Patchnotes.svelte";
  import Schalter from "../design/Schalter.svelte";
  import { brecheUpdateAb, fehlertext, hoere, ladeUpdate, pruefeUpdate, spieleUpdateEin, stelleUpdateEin, type Updatelauf } from "../lib/kern";
  import { ungespeichert } from "../lib/ungespeichert.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();

  let lauf = $state<Updatelauf | null>(null);
  let meldung = $state<{ art: "erfolg" | "fehler" | "info"; text: string } | null>(null);
  let beschaeftigt = $state(false);

  const stand = $derived(z.update);
  const angebot = $derived(stand?.angebot ?? null);

  $effect(() => {
    if (!z.update) {
      ladeUpdate()
        .then((s) => (z.update = s ?? null))
        .catch((e) => (meldung = { art: "fehler", text: fehlertext(e) }));
    }
  });

  $effect(() => {
    let ab: (() => void) | undefined;
    let vorbei = false;
    hoere<Updatelauf>("updatelauf", (n) => nimm(n.inhalt))
      ?.then((loese) => (vorbei ? loese() : (ab = loese)))
      .catch(() => {});
    return () => {
      vorbei = true;
      ab?.();
    };
  });

  function nimm(l: Updatelauf) {
    if (l.laeuft) {
      lauf = l;
      return;
    }
    lauf = null;
    // Die App bleibt offen: Was für das Update verworfen werden durfte, gilt wieder.
    ungespeichert.behalteAlles();
    if (l.fehler) meldung = { art: "fehler", text: l.fehler };
    else if (l.abgebrochen) meldung = { art: "info", text: "Das Update wurde abgebrochen. Es wurde nichts verändert." };
  }

  async function suche() {
    beschaeftigt = true;
    meldung = null;
    try {
      const neu = await pruefeUpdate();
      if (neu) z.update = neu;
      if (neu?.fehler) meldung = { art: "fehler", text: neu.fehler };
      else if (neu && !neu.angebot) meldung = { art: "erfolg", text: "Du hast die neueste Version." };
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    } finally {
      beschaeftigt = false;
    }
  }

  async function spieleEin() {
    if (!(await z.darfVerlassen())) return;
    meldung = null;
    lauf = { phase: "sicherung", fertig: 0, gesamt: 0, laeuft: true, fehler: null, abgebrochen: false };
    try {
      await spieleUpdateEin();
    } catch (e) {
      ungespeichert.behalteAlles();
      lauf = null;
      meldung = { art: "fehler", text: fehlertext(e) };
    }
  }

  async function schalte(an: boolean) {
    try {
      const neu = await stelleUpdateEin(an);
      if (neu) z.update = neu;
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    }
  }

  const zeit = new Intl.DateTimeFormat("de-DE", { dateStyle: "medium", timeStyle: "short" });
  const tag = new Intl.DateTimeFormat("de-DE", { dateStyle: "long" });
  const wann = (text: string | null | undefined, form = zeit) => {
    const datum = text ? new Date(text) : null;
    return datum && !Number.isNaN(datum.getTime()) ? form.format(datum) : null;
  };
  const groesse = (byte: number) => `${(byte / 1024 / 1024).toFixed(1).replace(".", ",")} MB`;
  const prozent = $derived(lauf && lauf.gesamt > 0 ? Math.min(100, Math.floor((lauf.fertig / lauf.gesamt) * 100)) : 0);
  const schritt = $derived(
    !lauf
      ? ""
      : lauf.phase === "sicherung"
        ? "Schritt 1 von 3: Deine Daten werden gesichert."
        : lauf.phase === "laden"
          ? `Schritt 2 von 3: Die neue Version wird geladen und geprüft (${prozent} %).`
          : "Schritt 3 von 3: Die App wird ausgetauscht und startet gleich neu.",
  );
</script>

<Karte titel="Updates">
  {#if stand}
    <p data-testid="update-version">Du nutzt Version {stand.version}.</p>
    {#if angebot}
      <div class="angebot" data-testid="update-angebot">
        <p>
          <strong>Version {angebot.version} ist da.</strong>
          {#if wann(angebot.veroeffentlicht, tag)}Veröffentlicht am {wann(angebot.veroeffentlicht, tag)}.{/if}
          Größe: {groesse(angebot.groesse)}.
        </p>
        {#if angebot.notizen}
          <p class="klein leise">Was sich ändert:</p>
          <Patchnotes text={angebot.notizen} />
        {/if}
        {#if angebot.seite}
          <p class="klein leise">Mehr dazu: <code>{angebot.seite}</code></p>
        {/if}
      </div>
      {#if lauf}
        <div class="lauf" data-testid="update-lauf">
          <progress max="100" value={lauf.phase === "laden" ? prozent : lauf.phase === "austausch" ? 100 : undefined} aria-label="Fortschritt des Updates"></progress>
          <span class="klein">{schritt}</span>
        </div>
        {#if lauf.phase !== "austausch"}
          <div><Knopf art="still" onclick={() => brecheUpdateAb().catch(() => {})}>Update abbrechen</Knopf></div>
        {/if}
      {:else if stand.moeglich}
        <div class="reihe">
          <Knopf art="haupt" onclick={spieleEin} disabled={beschaeftigt || !z.hauptfenster}>Jetzt aktualisieren</Knopf>
          <Knopf onclick={suche} disabled={beschaeftigt || stand.prueft}>Erneut nachsehen</Knopf>
        </div>
        {#if !z.hauptfenster}
          <p class="leise klein">Ein Update startest du im Hauptfenster.</p>
        {/if}
        <p class="leise klein">
          Die App sichert zuerst deine Daten, lädt dann die neue Version, prüft sie und startet neu. Deine Welten, Bilder und Einstellungen
          bleiben, wie sie sind. Offene Tabs kommen nach dem Neustart wieder.
        </p>
      {:else}
        <Hinweis art="info" ruhig>Diese Fassung der App tauscht sich nicht selbst aus. Lade die neue .exe von GitHub und ersetze die alte von Hand.</Hinweis>
      {/if}
    {:else}
      <p class="klein" data-testid="update-geprueft">
        {#if stand.prueft}
          Sehe gerade nach …
        {:else if wann(stand.geprueft)}
          Zuletzt nachgesehen: {wann(stand.geprueft)}.{stand.fehler ? "" : " Es gibt keine neuere Version."}
        {:else}
          Seit dem Start der App wurde noch nicht nachgesehen.
        {/if}
      </p>
      <div><Knopf onclick={suche} disabled={beschaeftigt || stand.prueft}>{beschaeftigt || stand.prueft ? "Sehe nach …" : "Jetzt nach Updates suchen"}</Knopf></div>
    {/if}
    {#if stand.neuigkeiten && !angebot}
      <details class="neu" open={stand.eingespielt} data-testid="update-neuigkeiten">
        <summary>Neu in Version {stand.neuigkeiten.version}{stand.neuigkeiten.name && stand.neuigkeiten.name !== stand.neuigkeiten.version ? ": " + stand.neuigkeiten.name : ""}</summary>
        <Patchnotes text={stand.neuigkeiten.notizen} />
      </details>
    {/if}
    {#if stand.fehler && !meldung && !angebot}
      <Hinweis art="info" ruhig>Das letzte Nachsehen hat nicht geklappt: {stand.fehler}</Hinweis>
    {/if}
    <Schalter beschriftung="Beim Start nach Updates suchen" an={stand.beim_start} onchange={schalte} />
    <p class="leise klein">
      Zum Nachsehen fragt die App bei GitHub an, wo die Versionen von Kaiserreich liegen. Dabei wird nichts über dich oder deine Welten
      übertragen. Ohne Internet läuft die App wie gewohnt weiter.
    </p>
  {/if}
  {#if meldung}
    <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
  {/if}
</Karte>

<style>
  .angebot {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3) var(--abstand-4);
    border: var(--rahmen) solid var(--akzent);
    border-radius: var(--ecke-1);
  }
  .neu {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .neu summary {
    cursor: pointer;
    font-weight: 600;
    margin-bottom: var(--abstand-2);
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
