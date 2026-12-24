<script lang="ts">
  // Der Ordner „Wiki-Texte“ (0.5.5): jeder Artikel als Markdown-Datei neben
  // dem Datenordner, nur zum Lesen. Nur für die Spielleitung, ab Werk aus,
  // und nur auf diesem PC. Weil auch Geheimes offen darin liegt, fragt das
  // Einschalten nach dem Passwort und das Ausschalten noch einmal nach.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import { fehlertext, hoere, ladeTextstand, schalteWikitexteAus, schalteWikitexteEin, type Textstand } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  let knoepfe = $state<HTMLElement>();
  let stand = $state<Textstand | null>(null);
  let frage = $state<"ein" | "aus" | null>(null);
  let passwort = $state("");
  let laeuft = $state(false);
  let meldung = $state<{ art: "erfolg" | "warnung" | "fehler"; text: string } | null>(null);
  const geschuetzt = $derived(z.schutz?.eingerichtet === true);

  function lade() {
    ladeTextstand()
      .then((s) => (stand = s ?? null))
      .catch((f) => (meldung = { art: "fehler", text: fehlertext(f) }));
  }
  $effect(() => {
    lade();
    let ab: (() => void) | null = null;
    let vorbei = false;
    hoere("wikitexte", lade)
      ?.then((loese) => (vorbei ? loese() : (ab = loese)))
      .catch(() => {});
    return () => {
      vorbei = true;
      ab?.();
    };
  });

  function frageNach(was: "ein" | "aus" | null) {
    frage = was;
    passwort = "";
    meldung = null;
  }
  // Aufgeklappt sitzt die Karte woanders: Die Knöpfe bleiben im Blick.
  $effect(() => {
    const ziel = knoepfe;
    if (!ziel) return;
    const spaeter = setTimeout(() => ziel.scrollIntoView?.({ block: "nearest" }), 60);
    return () => clearTimeout(spaeter);
  });
  async function tue(was: () => Promise<void>) {
    laeuft = true;
    meldung = null;
    try {
      await was();
      frage = null;
    } catch (f) {
      meldung = { art: "fehler", text: fehlertext(f) };
    }
    laeuft = false;
  }
  const schalteEin = () =>
    tue(async () => {
      const p = passwort;
      passwort = "";
      stand = await schalteWikitexteEin(p || null);
    });
  const schalteAus = () =>
    tue(async () => {
      const ordner = stand?.ordner;
      const e = await schalteWikitexteAus();
      stand = e.stand;
      meldung = e.eigene_dateien
        ? { art: "warnung", text: `Die Texte der App sind entfernt. Eigene Dateien von dir liegen noch in ${ordner}.` }
        : { art: "erfolg", text: "Der Ordner ist entfernt." };
    });
</script>

<Karte titel="Wiki-Texte" meldung={frage ?? meldung ?? stand?.problem}>
  <p class="leise">
    Legt jeden Artikel zusätzlich als Markdown-Datei ab, damit zum Beispiel Claude den aktuellen Stand lesen kann. Der Ordner ist nur eine
    Kopie: Änderungen darin kommen nie ins Wiki.
  </p>
  {#if stand}
    <p>
      {#if stand.an}
        <strong>Eingeschaltet{stand.artikel === null ? "." : `: ${stand.artikel.toLocaleString("de-DE")} Artikel.`}</strong>
      {:else}
        <strong>Ausgeschaltet.</strong>
      {/if}
      <span class="leise">{stand.an ? "Ordner:" : "Er läge hier:"}</span> <code>{stand.ordner}</code>
    </p>
    {#if stand.an}
      <p class="leise klein">Der Ordner folgt dem Wiki in wenigen Sekunden, solange die App offen und die Spielleitung angemeldet ist.</p>
    {/if}
    {#if stand.problem}<Hinweis art="fehler">{stand.problem}</Hinweis>{/if}
    {#if stand.cloud}
      <Hinweis art="warnung">Dieser Ort sieht nach einem Ordner aus, der sich von selbst ins Internet hochlädt. Dann lägen auch deine Geheimnisse dort.</Hinweis>
    {/if}
    {#each stand.verwaist as ort (ort)}
      <Hinweis art="warnung">Von einem früheren Datenordner liegen noch Wiki-Texte in {ort}. Lösche den Ordner, wenn du ihn nicht mehr brauchst.</Hinweis>
    {/each}

    {#if frage === "ein"}
      <Hinweis art="warnung" ruhig>
        Die Texte liegen danach unverschlüsselt auf diesem PC, auch alles Geheime. Wer an den PC kommt, kann sie lesen. Geheimes ist darin
        deutlich markiert. An Server, Spieler, andere PCs und Sicherungen geht nichts davon.
      </Hinweis>
      {#if geschuetzt}
        <Textfeld beschriftung="Admin-Passwort zur Bestätigung" type="password" bind:wert={passwort} autocomplete="current-password" />
      {/if}
      <div class="reihe" bind:this={knoepfe}>
        <Knopf onclick={schalteEin} disabled={laeuft || (geschuetzt && !passwort)}>{laeuft ? "Schreibt die Texte …" : "Einschalten"}</Knopf>
        <Knopf art="still" onclick={() => frageNach(null)} disabled={laeuft}>Abbrechen</Knopf>
      </div>
    {:else if frage === "aus"}
      <Hinweis art="warnung" ruhig>Der Ordner wird entfernt. Am Wiki ändert sich nichts, und eigene Dateien von dir bleiben liegen.</Hinweis>
      <div class="reihe" bind:this={knoepfe}>
        <Knopf onclick={schalteAus} disabled={laeuft}>Ausschalten und entfernen</Knopf>
        <Knopf art="still" onclick={() => frageNach(null)} disabled={laeuft}>Abbrechen</Knopf>
      </div>
    {:else}
      <div>
        <Knopf onclick={() => frageNach(stand?.an ? "aus" : "ein")}>{stand.an ? "Ausschalten …" : "Einschalten …"}</Knopf>
      </div>
    {/if}
  {/if}
  {#if meldung}<Hinweis art={meldung.art}>{meldung.text}</Hinweis>{/if}
</Karte>

<style>
  p {
    margin: 0;
  }
  code {
    overflow-wrap: anywhere;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-3);
  }
</style>
