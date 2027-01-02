<script lang="ts">
  // Zeigt zu einem Seitennamen die passende Seite. Die Seiten des Wikis
  // bekommen mehr Breite als die übrigen.
  import { setContext, untrack } from "svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import { PATCHNOTES, VERGLEICH, ABARBEITUNG, EINSTELLUNGEN, FEEDBACK, GESICHERTES, GROSSE_LESEECKE, istPenPaper, istRegelseite, SPIELERREGELN, PAPIERKORB, REGELPROBE, CHARAKTERE, leseBogenseite, leseNotizseite, AKTEN, KAMPAGNEN, SPIELER, SPIELTERMINE, leseWeltseite, leseBlogseite, leseKampagnenseite, leseTischseite, REGELVERWALTUNG, REGELWERK, START, TESTANSICHT, UPDATE } from "../lib/seiten";
  import { leseWikiseite, ZEITFILTER_AN } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";
  import Artikelseite from "./Artikelseite.svelte";
  import Patchnotesseite from "./Patchnotesseite.svelte";
  import Spieltermine from "./Spieltermine.svelte";
  import Aufbauseite from "./Aufbauseite.svelte";
  import GrosseLeseecke from "./GrosseLeseecke.svelte";
  import Leseecke from "./Leseecke.svelte";
  import Raetselseite from "./Raetselseite.svelte";
  import Blindseite from "./Blindseite.svelte";
  import Hoeherseite from "./Hoeherseite.svelte";
  import Jahrseite from "./Jahrseite.svelte";
  import Viererseite from "./Viererseite.svelte";
  import Wettlaufseite from "./Wettlaufseite.svelte";
  import Ratenseite from "./Ratenseite.svelte";
  import Spieleseite from "./Spieleseite.svelte";
  import Zeitstrahlseite from "./Zeitstrahlseite.svelte";
  import Statistikseite from "./Statistikseite.svelte";
  import Praesentationen from "./Praesentationen.svelte";
  import Praesentationsseite from "./Praesentationsseite.svelte";
  import Sprecherseite from "./Sprecherseite.svelte";
  import Kiseite from "./Kiseite.svelte";
  import Listenseite from "./Listenseite.svelte";
  import Stammbaumseite from "./Stammbaumseite.svelte";
  import Historikseite from "./Historikseite.svelte";
  import Kalenderseite from "./Kalenderseite.svelte";
  import Kalenderansicht from "./Kalenderansicht.svelte";
  import Verlinkungsseite from "./Verlinkungsseite.svelte";
  import Bearbeitungsseite from "./Bearbeitungsseite.svelte";
  import Bildausschnitt from "./Bildausschnitt.svelte";
  import Kankaabgleich from "./Kankaabgleich.svelte";
  import Dashboard from "./Dashboard.svelte";
  import Doppelseite from "./Doppelseite.svelte";
  import Einstellungen from "./Einstellungen.svelte";
  import Gesichertes from "./Gesichertes.svelte";
  import Postfachseite from "./Postfachseite.svelte";
  import Kategorieseite from "./Kategorieseite.svelte";
  import Papierkorb from "./Papierkorb.svelte";
  import Regelprobe from "./Regelprobe.svelte";
  import Vergleichsseite from "./Vergleichsseite.svelte";
  import Regelseite from "./Regelseite.svelte";
  import Regelverwaltung from "./Regelverwaltung.svelte";
  import Abarbeitungsliste from "./Abarbeitungsliste.svelte";
  import Charaktere from "./Charaktere.svelte";
  import Bogenseite from "./Bogenseite.svelte";
  import Kampagnen from "./Kampagnen.svelte";
  import Kampagnenseite from "./Kampagnenseite.svelte";
  import Blogseite from "./Blogseite.svelte";
  import Akten from "./Akten.svelte";
  import Festseite from "./Festseite.svelte";
  import Friedhofseite from "./Friedhofseite.svelte";
  import Gedenkseite from "./Gedenkseite.svelte";
  import Profilseite from "./Profilseite.svelte";
  import Spielerseite from "./Spielerseite.svelte";
  import Tischseite from "./Tischseite.svelte";
  import Spielerregeln from "./Spielerregeln.svelte";
  import Regelstandhinweis from "../ansichten/bogen/Regelstandhinweis.svelte";
  import Notizseite from "./Notizseite.svelte";
  import Bogenassistent from "./Bogenassistent.svelte";
  import Start from "./Start.svelte";
  import Updateseite from "./Updateseite.svelte";
  import Testansicht from "./Testansicht.svelte";
  import Suchseite from "./Suchseite.svelte";
  import Wikieinstellungen from "./Wikieinstellungen.svelte";
  import Weltjahrleiste from "../ansichten/Weltjahrleiste.svelte";

  let { seite, tab = 0 }: { seite: string; tab?: number } = $props();
  // Seiten, auf denen man schreibt, melden Ungespeichertes für ihren Tab an.
  setContext("tab", untrack(() => tab));
  setContext("seite", untrack(() => seite));
  const z = holeZustand();
  const wiki = $derived(leseWikiseite(seite));
  const bogen = $derived(leseBogenseite(seite));
  const notiz = $derived(leseNotizseite(seite));
  const kampagne = $derived(leseKampagnenseite(seite));
  const weltseite = $derived(leseWeltseite(seite));
  const tisch = $derived(leseTischseite(seite));
  const blog = $derived(leseBlogseite(seite));
  // Das Weltjahr steht über den Seiten, die den Stand der Welt zeigen.
  const zeitbereich = $derived(
    !ZEITFILTER_AN ? null : seite.startsWith("bereich:") ? seite.slice("bereich:".length) : wiki && (wiki.art === "kategorie" || wiki.art === "artikel" || wiki.art === "suche") ? wiki.bereich : null,
  );
  const breite = $derived(bogen?.art === "bogen" || weltseite?.art === "profil" ? "bogen" : seite.startsWith("bereich:") || seite === GROSSE_LESEECKE || seite === EINSTELLUNGEN || seite === FEEDBACK || seite === UPDATE || istPenPaper(seite) || wiki?.art === "raetsel" || wiki?.art === "spiele" || wiki?.art === "wikieinstellungen" ? "breit" : seite === TESTANSICHT || wiki?.art === "artikel" || wiki?.art === "stammbaum" || wiki?.art === "historik" || wiki?.art === "praesentation" || wiki?.art === "sprecher" ? "foliant" : wiki?.art === "kategorie" || wiki?.art === "bearbeiten" || wiki?.art === "aufbau" || wiki?.art === "verlinkung" || wiki?.art === "listen" || wiki?.art === "leseecke" || wiki?.art === "statistik" || wiki?.art === "praesentationen" || wiki?.art === "bildausschnitt" || wiki?.art === "doppel" || wiki?.art === "kankaabgleich" || wiki?.art === "suche" || wiki?.art === "kalender" || wiki?.art === "kalenderansicht" || wiki?.art === "ki" ? "breit" : "");
</script>

<div class="seite {breite}">
  {#if zeitbereich}<Weltjahrleiste bereich={zeitbereich} />{/if}
  {#if seite === START}
    <Start />
  {:else if seite === EINSTELLUNGEN}
    <Einstellungen />
  {:else if seite === GESICHERTES}
    <Gesichertes />
  {:else if seite === PAPIERKORB}
    <Papierkorb />
  {:else if seite === FEEDBACK}
    <Postfachseite />
  {:else if seite === PATCHNOTES}
    <Patchnotesseite />
  {:else if seite === UPDATE}
    <Updateseite />
  {:else if istPenPaper(seite) && z.darfPenPaper && (z.darfRegeln || !istRegelseite(seite))}
    {#if z.darfRegeln}<Regelstandhinweis {seite} />{/if}
    {#if seite === SPIELERREGELN}<Spielerregeln />{:else if seite === REGELWERK}<Regelseite />{:else if seite === REGELPROBE}<Regelprobe />{:else if seite === VERGLEICH}<Vergleichsseite />{:else if seite === REGELVERWALTUNG}<Regelverwaltung />{:else if seite === CHARAKTERE}<Charaktere />{:else if seite === ABARBEITUNG}<Abarbeitungsliste />{:else if seite === KAMPAGNEN}<Kampagnen />{:else if seite === SPIELER}<Spielerseite />{:else if seite === AKTEN}<Akten />{:else if seite === SPIELTERMINE}<Spieltermine />{:else if weltseite}{#key seite}{#if weltseite.art === "profil"}<Profilseite konto={weltseite.id} />{:else if weltseite.art === "friedhof"}<Friedhofseite konto={weltseite.id} />{:else if weltseite.art === "gedenken"}<Gedenkseite konto={weltseite.id} grab={weltseite.fassung} />{:else}<Festseite bogen={weltseite.id} fassung={weltseite.fassung} datei={weltseite.datei} />{/if}{/key}{:else if kampagne}{#key kampagne}<Kampagnenseite id={kampagne} />{/key}{:else if tisch && z.darfRegeln}{#key seite}<Tischseite kampagne={tisch.kampagne} sitzung={tisch.id} />{/key}{:else if blog}{#key seite}<Blogseite kampagne={blog.kampagne} blog={blog.id} />{/key}{:else if notiz}{#key seite}<Notizseite bogen={notiz.bogen} notiz={notiz.notiz} />{/key}{:else if bogen}{#key bogen.id}{#if bogen.art === "bogen"}<Bogenseite id={bogen.id} />{:else}<Bogenassistent id={bogen.id} anfang={bogen.schritt} />{/if}{/key}{/if}
  {:else if seite === TESTANSICHT}
    <Testansicht />
  {:else if seite === GROSSE_LESEECKE}
    <GrosseLeseecke />
  {:else if seite.startsWith("bereich:")}
    <Dashboard {seite} />
  {:else if wiki?.art === "kategorie"}
    <Kategorieseite bereich={wiki.bereich} kategorie={wiki.kategorie} unter={wiki.unter} />
  {:else if wiki?.art === "artikel"}
    <Artikelseite bereich={wiki.bereich} kennung={wiki.kennung} />
  {:else if wiki?.art === "bearbeiten"}
    {#key seite}<Bearbeitungsseite bereich={wiki.bereich} kennung={wiki.kennung} />{/key}
  {:else if wiki?.art === "stammbaum"}
    {#key seite}<Stammbaumseite bereich={wiki.bereich} kennung={wiki.kennung} />{/key}
  {:else if wiki?.art === "historik"}
    {#key seite}<Historikseite bereich={wiki.bereich} kennung={wiki.kennung} />{/key}
  {:else if wiki?.art === "kalender"}
    {#key seite}<Kalenderseite bereich={wiki.bereich} kennung={wiki.kennung} />{/key}
  {:else if wiki?.art === "kalenderansicht"}
    {#key seite}<Kalenderansicht bereich={wiki.bereich} kennung={wiki.kennung} />{/key}
  {:else if wiki?.art === "praesentationen"}
    {#key seite}<Praesentationen bereich={wiki.bereich} />{/key}
  {:else if wiki?.art === "praesentation"}
    {#key seite}<Praesentationsseite bereich={wiki.bereich} kennung={wiki.kennung} />{/key}
  {:else if wiki?.art === "sprecher"}
    {#key seite}<Sprecherseite bereich={wiki.bereich} kennung={wiki.kennung} />{/key}
  {:else if wiki?.art === "leseecke"}
    {#key seite}<Leseecke bereich={wiki.bereich} ordner={wiki.ordner} />{/key}
  {:else if wiki?.art === "statistik"}
    {#key seite}<Statistikseite bereich={wiki.bereich} />{/key}
  {:else if wiki?.art === "raetsel"}
    {#key seite}<Raetselseite bereich={wiki.bereich} />{/key}
  {:else if wiki?.art === "spiele"}
    {#key seite}
      {#if wiki.spiel === "hoeher"}<Hoeherseite bereich={wiki.bereich} />
      {:else if wiki.spiel === "raten"}<Ratenseite bereich={wiki.bereich} />
      {:else if wiki.spiel === "wettlauf"}<Wettlaufseite bereich={wiki.bereich} />
      {:else if wiki.spiel === "jahr"}<Jahrseite bereich={wiki.bereich} />
      {:else if wiki.spiel === "vierer"}<Viererseite bereich={wiki.bereich} />
      {:else if wiki.spiel === "zeitstrahl"}<Zeitstrahlseite bereich={wiki.bereich} />
      {:else if wiki.spiel === "blind"}<Blindseite bereich={wiki.bereich} />
      {:else}<Spieleseite bereich={wiki.bereich} />{/if}
    {/key}
  {:else if wiki?.art === "listen"}
    {#key seite}<Listenseite bereich={wiki.bereich} />{/key}
  {:else if wiki?.art === "verlinkung"}
    {#key seite}<Verlinkungsseite bereich={wiki.bereich} />{/key}
  {:else if wiki?.art === "aufbau"}
    {#key seite}<Aufbauseite bereich={wiki.bereich} />{/key}
  {:else if wiki?.art === "wikieinstellungen"}
    <Wikieinstellungen bereich={wiki.bereich} />
  {:else if wiki?.art === "bildausschnitt"}
    <Bildausschnitt bereich={wiki.bereich} kennung={wiki.kennung} />
  {:else if wiki?.art === "doppel"}
    {#key seite}<Doppelseite bereich={wiki.bereich} kennung={wiki.kennung} />{/key}
  {:else if wiki?.art === "kankaabgleich"}
    <Kankaabgleich bereich={wiki.bereich} />
  {:else if wiki?.art === "ki"}
    {#key seite}<Kiseite bereich={wiki.bereich} unter={wiki.unter} />{/key}
  {:else if wiki?.art === "suche"}
    <Suchseite bereich={wiki.bereich} anfangstext={wiki.text} />
  {:else}
    {#if z.schutz?.ansicht}
      <!-- Bis die Regeln da sind, weiß die App nicht, ob es „Pen & Paper“ dort gibt (0.6.13). -->
      <Hinweis art="info">Diese Seite hat der Spieler nicht, als den du gerade schaust. „Zurück zur Spielleitung“ steht oben.</Hinweis>
    {:else}
      <Hinweis art="warnung">Diese Seite gibt es nicht (mehr).</Hinweis>
    {/if}
  {/if}
</div>

<style>
  .seite {
    max-width: var(--lesebreite);
    margin: 0 auto;
    padding: var(--abstand-6) var(--abstand-5);
    display: flex;
    flex-direction: column;
    gap: var(--abstand-5);
  }
  /* Breite Seiten nehmen das ganze Fenster: Freier Platz zeigt mehr, statt
     als Rand leer zu bleiben (0.6.11). Wie breit Text und Formulare werden,
     regelt jede Seite selbst. */
  .seite.breit {
    max-width: none;
  }
  /* Bogen und Profil füllen das Fenster, damit alles ohne Rollen hineinpasst. */
  .seite.bogen {
    box-sizing: border-box;
    max-width: none;
    min-height: 100%;
    padding: var(--abstand-2);
  }
  @media (min-width: 82rem) and (min-height: 44rem) {
    .seite.bogen {
      height: 100%;
    }
  }
  .seite.foliant {
    max-width: none;
  }
</style>
