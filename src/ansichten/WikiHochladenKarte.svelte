<script lang="ts">
  // „Wiki für Spieler hochladen“ (Schritt 12c). Die App zerlegt, was jeder
  // Spieler sehen darf, in verschlossene Teile und lädt nur hoch, was der
  // Server noch nicht hat. Seit 12d geschieht das von selbst etwa 30 Sekunden
  // nach dem letzten Speichern, außer „Erst nach Klick auf Senden“ ist an.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import {
    fehlerart,
    fehlertext,
    hoere,
    ladeArchivlage,
    ladeLivestand,
    ladeWikiHoch,
    stelleLiveEin,
    type Archivlage,
    type Hochgeladen,
    type Livestand,
  } from "../lib/kern";

  let lage = $state<Archivlage | null>(null);
  let ergebnis = $state<Hochgeladen | null>(null);
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  /** Rückfrage: senden, obwohl dieser PC nicht abgeglichen ist? */
  let trotzdemFrage = $state(false);
  let live = $state<Livestand | null>(null);
  let erstAufKlick = $state(false);

  $effect(() => {
    ladeArchivlage()
      .then((l) => (lage = l))
      .catch(() => {});
    ladeLivestand()
      .then(nimmLive)
      .catch(() => {});
    const ab: (() => void)[] = [];
    let vorbei = false;
    const merke = (p: Promise<() => void> | undefined) => p?.then((loese) => (vorbei ? loese() : ab.push(loese))).catch(() => {});
    merke(hoere<Archivlage>("spielerarchiv", (n) => (lage = n.inhalt)));
    merke(hoere<Livestand>("livestand", (n) => nimmLive(n.inhalt)));
    return () => {
      vorbei = true;
      ab.forEach((f) => f());
    };
  });

  const groesse = (b: number) =>
    b < 1024 * 1024 ? `${Math.max(1, Math.round(b / 1024)).toLocaleString("de-DE")} KB` : `${(b / 1024 / 1024).toLocaleString("de-DE", { maximumFractionDigits: 1 })} MB`;
  const datum = (sek: number) => new Date(sek * 1000).toLocaleString("de-DE", { dateStyle: "medium", timeStyle: "short" });

  function nimmLive(s: Livestand) {
    live = s;
    erstAufKlick = s.erst_auf_klick;
  }

  async function schalte(an: boolean) {
    fehler = null;
    try {
      nimmLive(await stelleLiveEin(an));
    } catch (e) {
      erstAufKlick = !an;
      fehler = fehlertext(e);
    }
  }

  async function hochladen(trotzdem = false) {
    laeuft = true;
    fehler = null;
    ergebnis = null;
    trotzdemFrage = false;
    try {
      ergebnis = await (trotzdem ? ladeWikiHoch(true) : ladeWikiHoch());
    } catch (e) {
      if (!trotzdem && fehlerart(e) === "geraete_zuerst") trotzdemFrage = true;
      else fehler = fehlertext(e);
    } finally {
      laeuft = false;
    }
  }

  const knopftext = $derived(
    erstAufKlick && live?.offen != null && live.offen > 0 ? `Änderungen senden (${live.offen})` : erstAufKlick ? "Änderungen senden" : "Wiki für Spieler hochladen",
  );

  function zusammenfassung(h: Hochgeladen): string {
    if (h.konten === 0 && h.unveraendert === 0)
      return h.ohne_schluessel.length > 0
        ? "Es gab nichts hochzuladen: Kein Spielerkonto kann schon etwas bekommen (siehe unten)."
        : "Es gab nichts hochzuladen, weil es noch kein Spielerkonto gibt. Lege unter Spielerkonten eines an, dann lädt dieser Knopf das Wiki für es hoch.";
    if (h.konten === 0 && h.neue_teile === 0) return "Auf dem Server war schon alles aktuell.";
    const teile = [
      h.konten === 1 ? "1 Spieler bekommt einen neuen Stand" : `${h.konten} Spieler bekommen einen neuen Stand`,
      h.neue_teile === 1 ? "1 neuer Teil" : `${h.neue_teile} neue Teile`,
      h.bytes > 0 ? groesse(h.bytes) : "",
      h.entfernte_teile > 0 ? `${h.entfernte_teile} nicht mehr gebrauchte Teile entfernt` : "",
    ].filter(Boolean);
    return `Hochgeladen: ${teile.join(", ")}. Die Apps der Spieler holen ihn sich beim nächsten Abgleich.`;
  }
</script>

<Karte titel="Wiki auf dem Server">
  <p class="leise">
    Jeder Spieler bekommt vom Server nur, was er sehen darf. Alles liegt dort verschlossen; lesen kann es nur seine App. Beim ersten Start lädt
    sie alles, danach nur Geändertes. Noch nicht freigegebene Bilder reisen verschlossen mit, damit sie bei einer Freigabe sofort da sind.
  </p>
  {#if fehler}
    <Hinweis art="fehler">{fehler}</Hinweis>
  {:else if ergebnis}
    <Hinweis art="erfolg">{zusammenfassung(ergebnis)}</Hinweis>
  {/if}
  {#if ergebnis && ergebnis.zu_gross.length > 0}
    <Hinweis art="warnung">Über 4 GB und darum nicht hochgeladen: {ergebnis.zu_gross.join(", ")}</Hinweis>
  {/if}
  {#if ergebnis && ergebnis.ohne_schluessel.length > 0}
    <Hinweis art="warnung">
      {ergebnis.ohne_schluessel.length === 1 ? "Ein Konto stammt" : `${ergebnis.ohne_schluessel.length} Konten stammen`} von vor Schritt 10 und
      bekommt noch nichts. Bitte dort einmal „Passwort zurücksetzen“.
    </Hinweis>
  {/if}
  <Schalter beschriftung="Erst nach Klick auf Senden" bind:an={erstAufKlick} onchange={schalte} />
  <p class="leise klein" data-testid="live-erklaerung">
    {#if erstAufKlick}
      Änderungen bleiben bei dir, bis du auf „Änderungen senden“ klickst.
    {:else}
      Gespeicherte Änderungen gehen etwa 30 Sekunden nach dem letzten Speichern von selbst an die Spieler, solange diese App läuft.
    {/if}
  </p>
  {#if trotzdemFrage}
    <div class="frage" role="alertdialog" aria-label="Rückfrage vor dem Senden">
      <Hinweis art="warnung">
        Dieser PC ist noch nicht mit deinen anderen Geräten abgeglichen. Sendest du trotzdem, bekommen die Spieler den Stand dieses PCs. Fehlt
        hier eine neuere Änderung, können sie Artikel wieder sehen, die inzwischen geheim sind. Lass die App danach offen, bis der Abgleich fertig ist: Bis dahin wissen deine
        anderen Geräte nichts von deinen Änderungen. Spielerkonten gehen erst nach dem Abgleich mit.
      </Hinweis>
      <div class="reihe">
        <Knopf art="haupt" onclick={() => (trotzdemFrage = false)}>Auf den Abgleich warten</Knopf>
        <Knopf art="still" onclick={() => hochladen(true)}>Trotzdem senden</Knopf>
      </div>
    </div>
  {:else if live?.wartet_auf_geraete}
    <p class="leise klein" data-testid="live-geraete">
      Dieser PC ist noch nicht mit deinen anderen Geräten abgeglichen. Bis dahin schickt er den Spielern von selbst nichts, danach geht es von selbst weiter.
    </p>
  {/if}
  {#if live?.problem}
    <Hinweis art="warnung">Das automatische Senden hat nicht geklappt ({live.problem}). Die App versucht es in zwei Minuten noch einmal.</Hinweis>
  {/if}
  {#if lage?.laeuft === "hochladen" && lage.gesamt > 0}
    <p data-testid="hochladen-fortschritt">Lade hoch: {lage.fertig.toLocaleString("de-DE")} von {lage.gesamt.toLocaleString("de-DE")}</p>
  {/if}
  <div class="reihe">
    <Knopf art="haupt" onclick={() => hochladen()} disabled={laeuft || live?.sendet}>{laeuft || live?.sendet ? "Lädt hoch …" : knopftext}</Knopf>
    {#if !erstAufKlick && live?.wartet && !live.sendet}
      <span class="leise klein" data-testid="live-wartet">Eine Änderung wird gleich gesendet.</span>
    {:else if erstAufKlick && live?.offen === 0}
      <span class="leise klein">Nichts zu senden.</span>
    {/if}
    {#if lage?.zuletzt && !laeuft}
      <span class="leise klein">Zuletzt hochgeladen: {datum(lage.zuletzt)}</span>
    {/if}
  </div>
</Karte>

<style>
  .frage {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .reihe {
    display: flex;
    align-items: center;
    gap: 0.8rem;
    flex-wrap: wrap;
  }
</style>
