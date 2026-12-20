<script lang="ts">
  // „Wiki für Spieler hochladen“ (Schritt 12c). Die App zerlegt, was jeder
  // Spieler sehen darf, in verschlossene Teile und lädt nur hoch, was der
  // Server noch nicht hat. Automatisch nach jedem Speichern kommt mit 12d.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { fehlertext, hoere, ladeArchivlage, ladeWikiHoch, type Archivlage, type Hochgeladen } from "../lib/kern";

  let lage = $state<Archivlage | null>(null);
  let ergebnis = $state<Hochgeladen | null>(null);
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);

  $effect(() => {
    ladeArchivlage()
      .then((l) => (lage = l))
      .catch(() => {});
    let ab: (() => void) | undefined;
    let vorbei = false;
    hoere<Archivlage>("spielerarchiv", (n) => (lage = n.inhalt))
      ?.then((loese) => (vorbei ? loese() : (ab = loese)))
      .catch(() => {});
    return () => {
      vorbei = true;
      ab?.();
    };
  });

  const groesse = (b: number) =>
    b < 1024 * 1024 ? `${Math.max(1, Math.round(b / 1024)).toLocaleString("de-DE")} KB` : `${(b / 1024 / 1024).toLocaleString("de-DE", { maximumFractionDigits: 1 })} MB`;
  const datum = (sek: number) => new Date(sek * 1000).toLocaleString("de-DE", { dateStyle: "medium", timeStyle: "short" });

  async function hochladen() {
    laeuft = true;
    fehler = null;
    ergebnis = null;
    try {
      ergebnis = await ladeWikiHoch();
    } catch (e) {
      fehler = fehlertext(e);
    } finally {
      laeuft = false;
    }
  }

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
    <Hinweis art="warnung">Über 200 MB und darum nicht hochgeladen: {ergebnis.zu_gross.join(", ")}</Hinweis>
  {/if}
  {#if ergebnis && ergebnis.ohne_schluessel.length > 0}
    <Hinweis art="warnung">
      {ergebnis.ohne_schluessel.length === 1 ? "Ein Konto stammt" : `${ergebnis.ohne_schluessel.length} Konten stammen`} von vor Schritt 10 und
      bekommt noch nichts. Bitte dort einmal „Passwort zurücksetzen“.
    </Hinweis>
  {/if}
  {#if lage?.laeuft === "hochladen" && lage.gesamt > 0}
    <p data-testid="hochladen-fortschritt">Lade hoch: {lage.fertig.toLocaleString("de-DE")} von {lage.gesamt.toLocaleString("de-DE")}</p>
  {/if}
  <div class="reihe">
    <Knopf art="haupt" onclick={hochladen} disabled={laeuft}>{laeuft ? "Lädt hoch …" : "Wiki für Spieler hochladen"}</Knopf>
    {#if lage?.zuletzt && !laeuft}
      <span class="leise klein">Zuletzt hochgeladen: {datum(lage.zuletzt)}</span>
    {/if}
  </div>
</Karte>

<style>
  .reihe {
    display: flex;
    align-items: center;
    gap: 0.8rem;
    flex-wrap: wrap;
  }
</style>
