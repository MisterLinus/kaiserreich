<script lang="ts">
  // KI: Zugang und Kosten (0.5.0, Schritt 2). Der Schlüssel geht nur in den
  // Kern hinein und kommt nie zurück; hier stehen höchstens seine letzten
  // vier Zeichen. Aus der Welt geht auf dieser Seite nichts hinaus.
  import { onMount } from "svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import {
    entferneKischluessel,
    fehlertext,
    ladeKistand,
    machKiprobelauf,
    pruefeKiverbindung,
    setzeKilimits,
    speichereKischluessel,
    stelleKitestfrage,
    type Kieintrag,
    type Kiprobezeile,
    type Kistand,
  } from "../lib/kern";
  import { ausDollar, inDollar } from "../lib/ki";
  import { zeitpunkt } from "../testversion/texte";

  type Meldung = { art: "erfolg" | "fehler" | "info" | "warnung"; text: string };
  let stand = $state<Kistand | null>(null);
  let ladefehler = $state<string | null>(null);
  let eingabe = $state("");
  let weg = $state(false);
  let modell = $state("");
  let monat = $state("");
  let auftrag = $state("");
  let arbeitet = $state<"" | "pruefen" | "frage" | "probelauf">("");
  let zugang = $state<Meldung | null>(null);
  let versuch = $state<Meldung | null>(null);
  let grenze = $state<Meldung | null>(null);
  let probe = $state<Kiprobezeile[] | null>(null);
  let probefehler = $state<string | null>(null);

  const AUSGANG: Record<Kieintrag["ausgang"], string> = { laeuft: "läuft", fertig: "fertig", abgebrochen: "abgebrochen, Höchstpreis zählt", gescheitert: "nicht ausgeführt" };
  const name = (id: string) => stand?.modelle.find((m) => m.id === id)?.name ?? id;
  const anteil = $derived(stand && stand.kosten.limits.monat > 0 ? Math.min(100, (100 * (stand.kosten.verbraucht + stand.kosten.reserviert)) / stand.kosten.limits.monat) : 100);

  function nimm(neu: Kistand, felder = false) {
    const erstes = !stand;
    stand = neu;
    modell ||= neu.modelle[0]?.id ?? "";
    if (erstes || felder) {
      monat = inDollar(neu.kosten.limits.monat).replace(/\s\$/, "");
      auftrag = inDollar(neu.kosten.limits.auftrag).replace(/\s\$/, "");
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

  onMount(() => void lade());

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
      nimm(await entferneKischluessel());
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
          ? { art: "erfolg", text: `${name(modell)} antwortet: „${a.text}“ ${preis}` }
          : { art: "warnung", text: `${a.ende === "abgelehnt" ? "Claude wollte nicht antworten." : "Die Antwort war zu lang und wurde abgeschnitten."} ${preis}` };
    } catch (f) {
      versuch = { art: "fehler", text: fehlertext(f) };
    } finally {
      arbeitet = "";
      await lade();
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

{#if ladefehler}<Hinweis art="fehler">{ladefehler}</Hinweis>{/if}

{#if stand}
  <Karte titel="Schlüssel zu Claude">
    {#if stand.schluessel}
      <p>Eingetragen, endet auf <strong>{stand.schluessel}</strong>.</p>
    {:else if stand.unlesbar}
      <Hinweis art="warnung" ruhig>Hier liegt ein Schlüssel, aber dieses Windows-Konto kann ihn nicht öffnen. Trage ihn neu ein.</Hinweis>
    {:else}
      <p>Noch keiner eingetragen.</p>
    {/if}
    <form onsubmit={speichere}>
      <Textfeld beschriftung={stand.schluessel ? "Durch einen neuen ersetzen" : "Schlüssel einfügen"} type="password" autocomplete="off" spellcheck={false} bind:wert={eingabe} />
      <Knopf type="submit" art="haupt" disabled={!eingabe.trim()}>Speichern</Knopf>
    </form>
    <p class="leise">Windows verschließt ihn auf diesem PC, außerhalb der Testwelt. Danach sind nur noch die letzten vier Zeichen zu sehen. Beim Kopieren merkt sich Windows ihn womöglich im Verlauf der Zwischenablage: Drücke danach Windows+V und lösche ihn dort.</p>
    {#if stand.schluessel}
      <div class="reihe">
        <Knopf onclick={pruefe} disabled={arbeitet !== ""}>{arbeitet === "pruefen" ? "Wird geprüft …" : "Verbindung prüfen"}</Knopf>
        {#if weg}
          <Knopf art="haupt" onclick={entferne}>Ja, Schlüssel entfernen</Knopf>
          <Knopf art="still" onclick={() => (weg = false)}>Doch nicht</Knopf>
        {:else}
          <Knopf art="still" onclick={() => (weg = true)}>Entfernen</Knopf>
        {/if}
      </div>
      <p class="leise">Das Prüfen kostet nichts.</p>
    {/if}
    {#if zugang}<Hinweis art={zugang.art}>{zugang.text}</Hinweis>{/if}
  </Karte>

  <Karte titel="Testfrage">
    <p>„{stand.testfrage}“</p>
    <p class="leise">Mehr geht nicht hinaus, auch nichts aus deiner Welt. Die Frage kostet höchstens etwa einen Cent.</p>
    <Auswahl beschriftung="Modell" bind:wert={modell} moeglichkeiten={stand.modelle.map((m) => ({ wert: m.id, anzeige: m.name }))} nebenbei />
    <div class="reihe"><Knopf art="haupt" onclick={frage} disabled={!stand.schluessel || arbeitet !== ""}>{arbeitet === "frage" ? "Claude antwortet …" : "Testfrage senden"}</Knopf></div>
    {#if !stand.schluessel}<p class="leise">Trage zuerst einen Schlüssel ein.</p>{/if}
    {#if versuch}<Hinweis art={versuch.art}>{versuch.text}</Hinweis>{/if}
  </Karte>

  <Karte titel="Kosten in diesem Monat">
    <dl>
      <dt>Ausgegeben</dt>
      <dd data-testid="ki-verbraucht">{inDollar(stand.kosten.verbraucht)}</dd>
      <dt>Reserviert</dt>
      <dd>{inDollar(stand.kosten.reserviert)}</dd>
      <dt>Noch frei</dt>
      <dd data-testid="ki-frei">{inDollar(stand.kosten.frei, true)} von {inDollar(stand.kosten.limits.monat)}</dd>
    </dl>
    <progress max="100" value={anteil} aria-label="Belegter Teil des Monatslimits"></progress>
    {#if stand.kosten.hinweis}<Hinweis art="warnung" ruhig>In diesem Monat sind schon mehr als {inDollar(stand.kosten.hinweis)} ausgegeben.</Hinweis>{/if}
    <form onsubmit={setzeGrenzen}>
      <Textfeld beschriftung={`Limit im Monat in $, höchstens ${inDollar(stand.hoechstes_monatslimit)}`} inputmode="decimal" bind:wert={monat} />
      <Textfeld beschriftung={`Limit je Auftrag in $, höchstens ${inDollar(stand.hoechstes_auftragslimit)}`} inputmode="decimal" bind:wert={auftrag} />
      <Knopf type="submit">Limits speichern</Knopf>
    </form>
    {#if grenze}<Hinweis art={grenze.art}>{grenze.text}</Hinweis>{/if}
    <p class="leise">Vor jedem Auftrag wird sein Höchstpreis reserviert. Passt er nicht mehr hinein, startet er nicht. Der Monat beginnt am Ersten um Mitternacht Weltzeit, wie bei Anthropic.</p>
    {#if stand.kosten.eintraege.length}
      <div class="tabelle">
        <table>
          <thead><tr><th>Wann</th><th>Auftrag</th><th>Modell</th><th>Ausgang</th><th class="zahl">Preis</th></tr></thead>
          <tbody>
            {#each stand.kosten.eintraege as e (e.id)}
              <tr><td>{zeitpunkt(e.wann)}</td><td>{e.zweck}</td><td>{name(e.modell)}</td><td>{AUSGANG[e.ausgang]}</td><td class="zahl">{inDollar(e.kosten)}</td></tr>
            {/each}
          </tbody>
        </table>
      </div>
    {:else}
      <p class="leise">In diesem Monat gab es noch keinen Auftrag.</p>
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

  <Karte titel="Probelauf ohne Kosten">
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
