<script lang="ts">
  // Beim Spieler (Schritt 12c): Der Wiki-Stand kommt vom Server. Die App
  // schaut nach der Anmeldung und dann alle fünf Minuten nach; ohne Netz
  // bleibt der letzte Stand lesbar.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { fehlertext, gleicheWikiAb, hoere, ladeArchivlage, type Archivlage } from "../lib/kern";

  let lage = $state<Archivlage | null>(null);
  let meldung = $state<{ art: "erfolg" | "fehler" | "info"; text: string } | null>(null);
  let beschaeftigt = $state(false);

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

  const datum = (sek: number) => new Date(sek * 1000).toLocaleString("de-DE", { dateStyle: "medium", timeStyle: "short" });

  async function abgleichen() {
    beschaeftigt = true;
    meldung = null;
    try {
      const e = await gleicheWikiAb();
      if (!e) meldung = { art: "info", text: "Du hast schon den neuesten Stand." };
      else {
        const teile = [e.neu ? `${e.neu} neu` : "", e.geaendert ? `${e.geaendert} geändert` : "", e.entfernt ? `${e.entfernt} entfernt` : ""].filter(Boolean);
        meldung = { art: "erfolg", text: teile.length ? `Neuer Stand geladen: ${teile.join(", ")}.` : "Neuer Stand geladen." };
      }
    } catch (f) {
      meldung = { art: "fehler", text: fehlertext(f) };
    } finally {
      beschaeftigt = false;
    }
  }
</script>

<Karte titel="Wiki vom Server">
  <p class="leise">Deine App holt neue Inhalte selbst vom Server. Ohne Verbindung kannst du alles lesen, was schon da ist.</p>
  {#if meldung}
    <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
  {:else if lage?.problem}
    <Hinweis art="warnung">{lage.problem}</Hinweis>
  {/if}
  {#if lage?.laeuft === "laden" && lage.gesamt > 0}
    <p data-testid="laden-fortschritt">Lade: {lage.fertig.toLocaleString("de-DE")} von {lage.gesamt.toLocaleString("de-DE")} Teilen</p>
  {/if}
  <div class="reihe">
    <Knopf onclick={abgleichen} disabled={beschaeftigt || !!lage?.laeuft}>{beschaeftigt ? "Schaue nach …" : "Jetzt nachsehen"}</Knopf>
    {#if lage?.zuletzt}
      <span class="leise klein">Zuletzt nachgesehen: {datum(lage.zuletzt)}</span>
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
