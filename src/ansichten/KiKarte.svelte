<script lang="ts">
  // KI: Zugang und Kosten (0.5.0, Schritt 2). Der Schlüssel geht nur in den
  // Kern hinein und kommt nie zurück; hier stehen höchstens seine letzten
  // vier Zeichen. Aus der Welt geht auf dieser Seite nichts hinaus.
  // In der gewöhnlichen App steht hier zuerst der Schalter dieses Geräts
  // (Schritt 8). Messung und Probelauf gibt es nur in der Testversion.
  import { untrack } from "svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import {
    entferneKischluessel,
    fehlertext,
    ladeKistand,
    ladeKizaehler,
    machKiprobelauf,
    pruefeKiverbindung,
    schalteKi,
    setzeGemeinsamesLimit,
    setzeKilimits,
    speichereKischluessel,
    stelleKitestfrage,
    type Kieintrag,
    type Kischalter,
    type Kiprobezeile,
    type Kistand,
    type Kitestantwort,
    type Kizaehler,
  } from "../lib/kern";
  import { ausDollar, inDollar } from "../lib/ki";
  import { zeitpunkt } from "../testversion/texte";
  import Messung from "./ki/Messung.svelte";
  import ReaktionenKarte from "./ki/ReaktionenKarte.svelte";
  import { modellname, zweckname } from "./ki/texte";

  /** `schalter` fehlt in der Testversion, dort ist die KI immer an. */
  let { schalter = null, onschalter }: { schalter?: Kischalter | null; onschalter?: (stand: Kischalter) => void } = $props();
  const an = $derived(!schalter || schalter.an);
  /** Ohne Server oder Admin-Schutz bleibt nur, den Schlüssel zu entfernen. */
  const nurEntfernen = $derived(!!schalter && !schalter.sichtbar);

  type Meldung = { art: "erfolg" | "fehler" | "info" | "warnung"; text: string };
  let stand = $state<Kistand | null>(null);
  let ladefehler = $state<string | null>(null);
  let eingabe = $state("");
  let weg = $state(false);
  let entfernt = $state(false);
  let schaltet = false;
  let haken = $state(false);
  let schaltmeldung = $state<Meldung | null>(null);
  let modell = $state("");
  let monat = $state("");
  let auftrag = $state("");
  let arbeitet = $state<"" | "pruefen" | "frage" | "probelauf">("");
  let zugang = $state<Meldung | null>(null);
  let versuch = $state<Meldung | null>(null);
  let grenze = $state<Meldung | null>(null);
  /** Was alle PCs zusammen ausgeben, sagt in der gewöhnlichen App der Server. */
  let zaehler = $state<Kizaehler | null>(null);
  /** Ohne den Zähler des Servers ginge ohnehin nichts hinaus. */
  const ohneServer = $derived(!!schalter && !!zaehler && !zaehler.stand);
  let fragt = $state(false);
  let fragerunde = 0;
  let speichert = $state(false);
  let probe = $state<Kiprobezeile[] | null>(null);
  let probefehler = $state<string | null>(null);

  const AUSGANG: Record<Kieintrag["ausgang"], string> = { laeuft: "läuft", fertig: "fertig", abgebrochen: "abgebrochen, Höchstpreis zählt", gescheitert: "nicht ausgeführt" };
  const ENDE: Record<Exclude<Kitestantwort["ende"], "fertig">, string> = {
    abgelehnt: "Claude wollte nicht antworten.",
    abgeschnitten: "Die Antwort war zu lang und wurde abgeschnitten.",
    form_verfehlt: "Die Antwort ist nicht zu gebrauchen.",
    unerwartet: "Die Antwort ist nicht zu gebrauchen.",
  };
  const name = (id: string) => stand?.modelle.find((m) => m.id === id)?.name ?? modellname(id);
  /** In der gewöhnlichen App alle PCs zusammen, sonst dieses Buch. */
  const summe = $derived(schalter ? zaehler?.stand : stand && { ...stand.kosten, limit: stand.kosten.limits.monat });
  const stufe = $derived(schalter ? zaehler?.hinweis : stand?.kosten.hinweis);
  const anteil = $derived(summe && summe.limit > 0 ? Math.min(100, (100 * (summe.verbraucht + summe.reserviert)) / summe.limit) : 100);
  const betrag = (b: number) => inDollar(b).replace(/\s\$/, "");

  function nimm(neu: Kistand, felder = false) {
    const erstes = !stand;
    stand = neu;
    modell ||= neu.modelle[0]?.id ?? "";
    if (erstes || felder) {
      if (!schalter) monat = betrag(neu.kosten.limits.monat);
      auftrag = betrag(neu.kosten.limits.auftrag);
    }
  }

  function nimmZaehler(neu: Kizaehler, felder = false) {
    // Was jemand gerade eintippt, bleibt stehen.
    if (neu.stand && (felder || !zaehler?.stand)) monat = betrag(neu.stand.limit);
    zaehler = neu;
  }

  /** Der Server darf trödeln: Alles andere auf der Seite geht solange weiter. */
  async function frageServer() {
    const runde = ++fragerunde;
    fragt = true;
    try {
      const neu = await ladeKizaehler();
      if (runde === fragerunde) nimmZaehler(neu);
    } catch (e) {
      if (runde === fragerunde) nimmZaehler({ stand: null, hier: 0, anderswo: 0, hinweis: null, problem: fehlertext(e) });
    } finally {
      if (runde === fragerunde) fragt = false;
    }
  }

  async function lade() {
    try {
      nimm(await ladeKistand());
      ladefehler = null;
    } catch (e) {
      ladefehler = fehlertext(e);
    }
  }

  // Auch wenn ein anderes Fenster die KI ein- oder ausschaltet.
  $effect(() => {
    if (an)
      untrack(() => {
        void lade();
        if (schalter) void frageServer();
      });
    else {
      stand = ladefehler = zaehler = null;
      // Eine Antwort von vorher gilt nicht mehr.
      fragerunde++;
    }
  });

  $effect(() => {
    haken = an;
  });

  async function schalte(neu: boolean) {
    if (schaltet) return;
    schaltet = true;
    schaltmeldung = null;
    try {
      const danach = await schalteKi(neu);
      onschalter?.(danach);
      weg = false;
      zugang = null;
    } catch (f) {
      schaltmeldung = { art: "fehler", text: fehlertext(f) };
    } finally {
      schaltet = false;
      // Lehnt der Kern ab, springt der Haken zurück.
      haken = an;
    }
  }

  async function speichere(e: SubmitEvent) {
    e.preventDefault();
    const neu = eingabe;
    // Das Feld ist leer, bevor irgendetwas anderes geschieht.
    eingabe = "";
    try {
      nimm(await speichereKischluessel(neu));
      zugang = { art: "erfolg", text: "Der Schlüssel ist gespeichert. Prüfe jetzt die Verbindung." };
    } catch (f) {
      zugang = { art: "fehler", text: fehlertext(f) };
    }
  }

  async function entferne() {
    weg = false;
    try {
      const neu = await entferneKischluessel();
      if (an && neu) nimm(neu);
      entfernt = true;
      // Sonst verschwände die Karte, bevor jemand die Meldung liest.
      if (schalter && !nurEntfernen) onschalter?.({ ...schalter, schluessel: false });
      zugang = { art: "info", text: "Der Schlüssel ist von diesem PC gelöscht. In der Claude Console gibt es ihn noch, lösche ihn dort auch." };
    } catch (f) {
      zugang = { art: "fehler", text: fehlertext(f) };
    }
  }

  async function pruefe() {
    arbeitet = "pruefen";
    zugang = null;
    try {
      const v = await pruefeKiverbindung();
      zugang = v.fehlen.length
        ? { art: "warnung", text: `Der Schlüssel gilt, aber nicht für jedes Modell. Nutzbar: ${v.modelle.join(", ") || "keines"}. Es fehlt: ${v.fehlen.join(", ")}.` }
        : { art: "erfolg", text: `Der Schlüssel gilt. Nutzbar sind ${v.modelle.join(", ")}.` };
    } catch (f) {
      zugang = { art: "fehler", text: fehlertext(f) };
    } finally {
      arbeitet = "";
    }
  }

  async function frage() {
    arbeitet = "frage";
    versuch = null;
    try {
      const a = await stelleKitestfrage(modell);
      const preis = `Gekostet hat das ${inDollar(a.kosten)}, reserviert waren ${inDollar(a.hoechstens)}.`;
      versuch =
        a.ende === "fertig"
          ? { art: "erfolg", text: `${name(a.modell)} antwortet: „${a.text}“ ${preis}` }
          : { art: "warnung", text: `${ENDE[a.ende]} ${preis}` };
    } catch (f) {
      versuch = { art: "fehler", text: fehlertext(f) };
    } finally {
      arbeitet = "";
      if (schalter) void frageServer();
      await lade();
    }
  }

  /** Das Limit im Monat gilt für alle PCs, das je Auftrag für diesen. */
  async function setzeBeideGrenzen(e: SubmitEvent) {
    e.preventDefault();
    if (!stand) return;
    const neu = { monat: ausDollar(monat), auftrag: ausDollar(auftrag) };
    if ((zaehler?.stand && neu.monat === null) || neu.auftrag === null) {
      grenze = { art: "fehler", text: "Schreibe Beträge wie 5 oder 0,01." };
      return;
    }
    speichert = true;
    grenze = null;
    try {
      nimm(await setzeKilimits({ monat: stand.hoechstes_monatslimit, auftrag: neu.auftrag }));
      auftrag = betrag(stand.kosten.limits.auftrag);
      if (zaehler?.stand && neu.monat !== null && neu.monat !== zaehler.stand.limit) {
        // Eine Antwort von vorher zeigte noch das alte Limit.
        fragerunde++;
        fragt = false;
        try {
          nimmZaehler(await setzeGemeinsamesLimit(neu.monat), true);
        } catch (f) {
          grenze = { art: "fehler", text: `Das Limit im Monat ist nicht geändert. ${fehlertext(f)}` };
          return;
        }
      }
      grenze = { art: "erfolg", text: "Die Limits gelten ab sofort." };
    } catch (f) {
      grenze = { art: "fehler", text: fehlertext(f) };
    } finally {
      speichert = false;
    }
  }

  async function setzeGrenzen(e: SubmitEvent) {
    e.preventDefault();
    const neu = { monat: ausDollar(monat), auftrag: ausDollar(auftrag) };
    if (neu.monat === null || neu.auftrag === null) {
      grenze = { art: "fehler", text: "Schreibe Beträge wie 5 oder 0,01." };
      return;
    }
    try {
      nimm(await setzeKilimits({ monat: neu.monat, auftrag: neu.auftrag }), true);
      grenze = { art: "erfolg", text: "Die Limits gelten ab sofort." };
    } catch (f) {
      grenze = { art: "fehler", text: fehlertext(f) };
    }
  }

  async function probelauf() {
    arbeitet = "probelauf";
    probe = null;
    probefehler = null;
    try {
      probe = await machKiprobelauf();
    } catch (f) {
      probefehler = fehlertext(f);
    } finally {
      arbeitet = "";
    }
  }
</script>

{#snippet entfernen()}
  {#if weg}
    <Knopf art="haupt" onclick={entferne}>Ja, Schlüssel entfernen</Knopf>
    <Knopf art="still" onclick={() => (weg = false)}>Doch nicht</Knopf>
  {:else}
    <Knopf art="still" onclick={() => (weg = true)}>{schalter ? "Schlüssel von diesem PC entfernen" : "Entfernen"}</Knopf>
  {/if}
{/snippet}

{#if nurEntfernen}
  <Karte titel="Schlüssel zu Claude" meldung={zugang}>
    {#if !entfernt}
      <p>Auf diesem PC liegt noch ein Schlüssel zu Claude. Die KI gibt es hier nicht mehr: Dafür braucht deine Welt den Admin-Schutz und einen Server.</p>
      <div class="reihe">{@render entfernen()}</div>
    {/if}
    {#if zugang}<Hinweis art={zugang.art}>{zugang.text}</Hinweis>{/if}
  </Karte>
{:else if schalter}
  <Karte titel="KI auf diesem Gerät" meldung={schaltmeldung ?? (an ? null : zugang) ?? schalter.hindernis}>
    <Schalter beschriftung="KI benutzen" bind:an={haken} disabled={!!schalter.hindernis} onchange={(neu) => void schalte(neu)} />
    <p class="leise">Claude prüft Artikel und schlägt Texte vor. Nichts davon geschieht von selbst: Du startest jeden Auftrag und nimmst jeden Vorschlag einzeln an. Jeder Auftrag kostet Geld, das Anthropic über dein eigenes Konto abrechnet.</p>
    <p class="leise">Der Schalter gilt nur für dein Windows-Konto auf diesem PC. Ausgeschaltet ist von der KI nur diese Karte zu sehen. Spieler sehen nie etwas davon.</p>
    {#if schalter.hindernis}<Hinweis art="warnung" ruhig>{schalter.hindernis}</Hinweis>{/if}
    {#if schaltmeldung}<Hinweis art={schaltmeldung.art}>{schaltmeldung.text}</Hinweis>{/if}
    {#if !an}
      {#if schalter.schluessel}
        <p>Auf diesem PC liegt noch ein Schlüssel zu Claude.</p>
        <div class="reihe">{@render entfernen()}</div>
      {/if}
      {#if zugang}<Hinweis art={zugang.art}>{zugang.text}</Hinweis>{/if}
    {/if}
  </Karte>
{/if}

{#if ladefehler}<Hinweis art="fehler">{ladefehler}</Hinweis>{/if}

{#if !schalter}
  <!-- Ganz oben, damit der Messknopf leicht zu finden ist. -->
  <div class="abschnitt" data-abschnitt="messung"><Messung schluessel={stand && !!stand.schluessel} onfertig={() => void lade()} /></div>
{/if}

{#if an && stand}
  {#if stand.gesperrt}<Hinweis art="warnung" ruhig>{stand.gesperrt}</Hinweis>{/if}
  <Karte titel="Schlüssel zu Claude" meldung={zugang}>
    {#if stand.schluessel}
      <p>Eingetragen, endet auf <strong>{stand.schluessel}</strong>.</p>
      <div class="reihe">
        <Knopf onclick={pruefe} disabled={arbeitet !== ""}>{arbeitet === "pruefen" ? "Wird geprüft …" : "Verbindung prüfen"}</Knopf>
        <span class="leise">Das Prüfen kostet nichts.</span>
      </div>
      {#if zugang}<Hinweis art={zugang.art}>{zugang.text}</Hinweis>{/if}
    {:else if stand.unlesbar}
      <Hinweis art="warnung" ruhig>Hier liegt ein Schlüssel, aber dieses Windows-Konto kann ihn nicht öffnen. Trage ihn neu ein.</Hinweis>
      {#if schalter}<div class="reihe">{@render entfernen()}</div>{/if}
    {:else}
      <p>Noch keiner eingetragen.</p>
    {/if}
    <form onsubmit={speichere}>
      <Textfeld beschriftung={stand.schluessel ? "Durch einen neuen ersetzen" : "Schlüssel einfügen"} type="password" autocomplete="off" spellcheck={false} bind:wert={eingabe} />
      <Knopf type="submit" art="haupt" disabled={!eingabe.trim()}>Speichern</Knopf>
    </form>
    {#if schalter}<p class="leise">Lege ihn in der Claude Console im Bereich „Kaiserreich“ an.</p>{/if}
    <p class="leise">Windows verschließt ihn auf diesem PC, {schalter ? "außerhalb deines Datenordners. Er kommt in keine Sicherung und auf keinen anderen PC." : "außerhalb der Testwelt."} Danach sind nur noch die letzten vier Zeichen zu sehen. Beim Kopieren merkt sich Windows ihn womöglich im Verlauf der Zwischenablage: Drücke danach Windows+V und lösche ihn dort.</p>
    {#if stand.schluessel}
      <div class="reihe">{@render entfernen()}</div>
    {/if}
    {#if zugang && !stand.schluessel}<Hinweis art={zugang.art}>{zugang.text}</Hinweis>{/if}
  </Karte>

  <Karte titel="Testfrage" meldung={versuch}>
    <p>„{stand.testfrage}“</p>
    <p class="leise">Mehr geht nicht hinaus, auch nichts aus deiner Welt. Die Frage kostet höchstens einen Cent.</p>
    <Auswahl beschriftung="Modell" bind:wert={modell} moeglichkeiten={stand.modelle.map((m) => ({ wert: m.id, anzeige: m.name }))} nebenbei />
    <div class="reihe"><Knopf art="haupt" onclick={frage} disabled={!stand.schluessel || !!stand.gesperrt || ohneServer || arbeitet !== ""}>{arbeitet === "frage" ? "Claude antwortet …" : "Testfrage senden"}</Knopf></div>
    {#if !stand.schluessel}<p class="leise">Trage zuerst einen Schlüssel ein.</p>
    {:else if ohneServer}<p class="leise">Der Server antwortet gerade nicht. Ohne ihn startet kein Auftrag, weil er die Kosten aller PCs zählt.</p>{/if}
    {#if versuch}<Hinweis art={versuch.art}>{versuch.text}</Hinweis>{/if}
  </Karte>

  <Karte titel="Kosten in diesem Monat" meldung={grenze}>
    {#if summe}
      <dl>
        <dt>{schalter ? "Ausgegeben, alle PCs" : "Ausgegeben"}</dt>
        <dd data-testid="ki-verbraucht">{inDollar(summe.verbraucht)}</dd>
        {#if schalter && zaehler}
          <dt>Davon auf diesem PC</dt>
          <dd data-testid="ki-hier">{inDollar(zaehler.hier)}</dd>
          <dt>Davon auf anderen PCs</dt>
          <dd data-testid="ki-anderswo">{inDollar(zaehler.anderswo)}</dd>
        {/if}
        <dt>Reserviert</dt>
        <dd>{inDollar(summe.reserviert)}</dd>
        <dt>Noch frei</dt>
        <dd data-testid="ki-frei">{inDollar(summe.frei, true)} von {inDollar(summe.limit)}</dd>
      </dl>
      <progress max="100" value={anteil} aria-label="Belegter Teil des Monatslimits"></progress>
    {:else if zaehler}
      <dl>
        <dt>Auf diesem PC ausgegeben</dt>
        <dd data-testid="ki-hier">{inDollar(stand.kosten.verbraucht)}</dd>
      </dl>
    {/if}
    {#if stufe}<Hinweis art="warnung" ruhig>In diesem Monat sind schon mehr als {inDollar(stufe)} ausgegeben.</Hinweis>{/if}
    {#if schalter}
      {#if zaehler?.problem}<Hinweis art="warnung" ruhig>{zaehler.problem}</Hinweis>{/if}
      <div class="reihe" aria-live="polite">
        <Knopf art="still" onclick={() => void frageServer()} disabled={fragt}>{fragt ? "Der Server wird gefragt …" : "Aktualisieren"}</Knopf>
      </div>
      <form onsubmit={setzeBeideGrenzen}>
        <Textfeld beschriftung={`Limit im Monat für alle PCs in $, höchstens ${inDollar(stand.hoechstes_monatslimit)}`} inputmode="decimal" disabled={!zaehler?.stand} placeholder={zaehler?.stand ? undefined : "Steht auf dem Server"} bind:wert={monat} />
        <Textfeld beschriftung={`Limit je Auftrag auf diesem PC in $, höchstens ${inDollar(stand.hoechstes_auftragslimit)}`} inputmode="decimal" bind:wert={auftrag} />
        <Knopf type="submit" disabled={speichert}>Limits speichern</Knopf>
      </form>
    {:else}
      <form onsubmit={setzeGrenzen}>
        <Textfeld beschriftung={`Limit im Monat in $, höchstens ${inDollar(stand.hoechstes_monatslimit)}`} inputmode="decimal" bind:wert={monat} />
        <Textfeld beschriftung={`Limit je Auftrag in $, höchstens ${inDollar(stand.hoechstes_auftragslimit)}`} inputmode="decimal" bind:wert={auftrag} />
        <Knopf type="submit">Limits speichern</Knopf>
      </form>
    {/if}
    {#if grenze}<Hinweis art={grenze.art}>{grenze.text}</Hinweis>{/if}
    {#if schalter}<p class="leise">Dein Server zählt alle deine PCs zusammen. Vor jedem Auftrag fragt die App ihn. Antwortet er nicht, startet keiner. Er erfährt dabei nur Beträge und Zeiten, nichts aus deiner Welt.</p>{/if}
    <p class="leise">Vor jedem Auftrag wird sein Höchstpreis reserviert. Passt er nicht mehr hinein, startet er nicht. Der Monat beginnt am Ersten um Mitternacht Weltzeit, wie bei Anthropic.</p>
    {#if stand.kosten.eintraege.length}
      <div class="tabelle">
        <table>
          {#if schalter}<caption>Aufträge auf diesem PC</caption>{/if}
          <thead><tr><th>Wann</th><th>Auftrag</th><th>Modell</th><th>Ausgang</th><th class="zahl">Preis</th></tr></thead>
          <tbody>
            {#each stand.kosten.eintraege as e (e.id)}
              <tr><td>{zeitpunkt(e.wann)}</td><td>{zweckname(e.zweck, stand.profile)}</td><td>{name(e.modell)}</td><td>{AUSGANG[e.ausgang]}</td><td class="zahl">{inDollar(e.kosten)}</td></tr>
            {/each}
          </tbody>
        </table>
      </div>
    {:else}
      <p class="leise">In diesem Monat gab es {schalter ? "auf diesem PC " : ""}noch keinen Auftrag.</p>
    {/if}
    <div class="tabelle">
      <table>
        <caption>Preise je Million Token, Stand {stand.preisstand.split("-").reverse().join(".")}</caption>
        <thead><tr><th>Modell</th><th class="zahl">Eingabe</th><th class="zahl">Antwort</th></tr></thead>
        <tbody>
          {#each stand.modelle as m (m.id)}<tr><td>{m.name}</td><td class="zahl">{m.eingabe}</td><td class="zahl">{m.ausgabe}</td></tr>{/each}
        </tbody>
      </table>
    </div>
  </Karte>

  <ReaktionenKarte />

  {#if !schalter}
  <Karte titel="Probelauf ohne Kosten" meldung={probe ?? probefehler}>
    <p>Ein nachgestellter Anbieter spielt eine Antwort, jeden Fehler, die Limits und zwei gleichzeitige Aufträge durch. Dafür braucht es weder Schlüssel noch Internet.</p>
    <div class="reihe"><Knopf onclick={probelauf} disabled={arbeitet !== ""}>{arbeitet === "probelauf" ? "Läuft …" : "Probelauf starten"}</Knopf></div>
    {#if probefehler}<Hinweis art="fehler">{probefehler}</Hinweis>{/if}
    {#if probe}
      <Hinweis art={probe.every((p) => p.gut) ? "erfolg" : "fehler"}>{probe.filter((p) => p.gut).length} von {probe.length} Fällen verliefen wie erwartet.</Hinweis>
      <ul>
        {#each probe as p (p.was)}
          <li><strong>{p.was}:</strong> {p.gut ? "wie erwartet" : "nicht wie erwartet"}. <span class="leise">{p.meldung}</span></li>
        {/each}
      </ul>
    {/if}
  </Karte>
  {/if}
{/if}

<style>
  form {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-3);
  }
  form :global(.feld) {
    flex: 1 1 14rem;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: var(--abstand-1) var(--abstand-4);
    margin: 0;
  }
  dt {
    color: var(--text-leise);
  }
  dd {
    margin: 0;
    font-variant-numeric: tabular-nums;
  }
  progress {
    width: 100%;
    accent-color: var(--akzent);
  }
  .tabelle {
    overflow-x: auto;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-klein);
    /* Wörter bleiben ganz. Was zu breit ist, rollt in der Hülle. */
    overflow-wrap: normal;
  }
  caption {
    padding-bottom: var(--abstand-1);
    color: var(--text-leise);
    text-align: left;
  }
  th,
  td {
    padding: var(--abstand-1) var(--abstand-2);
    border-bottom: var(--rahmen) solid var(--rand);
    text-align: left;
  }
  /* In der schmalen Karte zählt jeder Platz, sonst ist der Preis abgeschnitten. */
  :is(th, td):first-child {
    padding-left: 0;
  }
  :is(th, td):last-child {
    padding-right: 0;
  }
  .zahl {
    text-align: right;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  ul {
    margin: 0;
    padding-left: var(--abstand-4);
  }
</style>
