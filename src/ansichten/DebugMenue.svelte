<script lang="ts">
  // Das Debug-Menü: ein Werkzeugkasten nur für den Admin. Es zeigt, was in
  // der App schiefgeht, packt einen Fehlerbericht zum Weitergeben, prüft die
  // Daten eines Wikis und bietet ein paar Werkzeuge. Die Prüfung meldet nur;
  // repariert wird nichts.
  import FehlerberichtKarte from "./FehlerberichtKarte.svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import { holeAnsicht } from "../lib/einstellungsansicht.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import {
    baueSuchindexNeu,
    erneuereVorschaubilder,
    fehlertext,
    ladeBerichtsvorschau,
    ladeBildverwendungen,
    ladeUmzugsnachweis,
    speichereUmzugsnachweis,
    type Umzugsnachweis,
    ladeSicherung,
    probiereSicherung,
    type Bildverwendungen,
    type Probe,
    type Sicherung,
    ladeSystemangaben,
    oeffneAppOrdner,
    pruefeWiki,
    speichereBerichtZip,
    type Berichtsdatei,
    type Fund,
    type Fundart,
    type Pruefbericht,
    type Systemangaben,
  } from "../lib/kern";
  import { artikelseite, stammbaumseite } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();

  const REITER = [
    { id: "fehler", name: "Fehler" },
    { id: "bericht", name: "Fehlerbericht erstellen" },
    { id: "pruefung", name: "Datenprüfung" },
    { id: "werkzeuge", name: "Werkzeuge" },
    { id: "system", name: "System" },
  ] as const;
  type Reiter = (typeof REITER)[number]["id"];
  let reiter = $state<Reiter>("fehler");
  // Bei einer Suche in den Einstellungen zeigen sich alle Reiter zugleich.
  const ansicht = holeAnsicht();
  const zeigt = (r: Reiter) => reiter === r || !!ansicht?.wort;

  let meldung = $state<{ art: "erfolg" | "fehler" | "info"; text: string } | null>(null);
  const zeige = (art: "erfolg" | "fehler" | "info", text: string) => (meldung = { art, text });
  const scheitert = (e: unknown) => zeige("fehler", fehlertext(e));

  function waehle(id: Reiter) {
    reiter = id;
    meldung = null;
  }

  /** Pfeiltasten wandern durch die Reiter. */
  function taste(ereignis: KeyboardEvent) {
    const vor = ereignis.key === "ArrowRight";
    const zurueck = ereignis.key === "ArrowLeft";
    if (!vor && !zurueck) return;
    ereignis.preventDefault();
    const stelle = REITER.findIndex((r) => r.id === reiter);
    waehle(REITER[(stelle + (vor ? 1 : -1) + REITER.length) % REITER.length].id);
    (ereignis.currentTarget as HTMLElement).querySelector<HTMLElement>(`[data-reiter="${reiter}"]`)?.focus();
  }

  // ---------- Arbeitsbereiche für Prüfung und Suchindex ----------

  const wikis = $derived(z.bereiche.filter((b) => b.id && !b.problem).map((b) => ({ wert: b.id as string, anzeige: b.name })));
  let bereich = $state("");
  $effect(() => {
    if (!wikis.some((w) => w.wert === bereich)) bereich = wikis[0]?.wert ?? "";
  });

  // ---------- Fehlerbericht erstellen ----------

  let vorschau = $state<Berichtsdatei[] | null>(null);
  let laedt = $state(false);

  async function zeigeVorschau() {
    meldung = null;
    laedt = true;
    try {
      vorschau = await ladeBerichtsvorschau();
    } catch (e) {
      scheitert(e);
    } finally {
      laedt = false;
    }
  }

  async function speichereZip() {
    meldung = null;
    try {
      const pfad = await speichereBerichtZip();
      if (pfad) zeige("erfolg", `Der Fehlerbericht liegt jetzt hier: ${pfad}`);
    } catch (e) {
      scheitert(e);
    }
  }

  // ---------- Datenprüfung ----------

  let bericht = $state<Pruefbericht | null>(null);
  let prueft = $state(false);
  let geprueftIn = $state("");

  async function pruefe() {
    if (!bereich) return;
    meldung = null;
    prueft = true;
    try {
      bericht = await pruefeWiki(bereich);
      geprueftIn = bereich;
    } catch (e) {
      scheitert(e);
    } finally {
      prueft = false;
    }
  }

  const FUNDARTEN: Record<Fundart, string> = {
    kaputter_verweis: "Verweise ins Leere",
    doppelte_kennung: "Doppelte Kennungen",
    ohne_kategorie: "Ohne gültige Kategorie",
    bild_fehlt: "Fehlende Bilder",
    stammbaum: "Stammbäume",
    unlesbar: "Unlesbare Dateien",
    platzhalter_sichtbar: "Platzhalter, die Spieler sehen",
    leere_ueberschrift: "Überschriften, unter denen Spieler nichts sehen",
  };
  const ergebnis = $derived.by(() => {
    if (!bericht) return "";
    const funde = bericht.funde.length;
    return `${bericht.artikel} Artikel geprüft, ${funde === 0 ? "nichts gefunden." : funde === 1 ? "1 Fund." : `${funde} Funde.`}`;
  });
  const gruppen = $derived.by(() => {
    const aus = new Map<Fundart, Fund[]>();
    for (const f of bericht?.funde ?? []) aus.set(f.art, [...(aus.get(f.art) ?? []), f]);
    return [...aus.entries()];
  });

  /** Ein Klick öffnet den Artikel oder Baum in einem neuen Tab; das Menü bleibt offen. */
  function oeffneFund(f: Fund) {
    if (!f.kennung || !geprueftIn) return;
    z.betrete();
    z.flaeche.oeffne(f.stammbaum ? stammbaumseite(geprueftIn, f.kennung) : artikelseite(geprueftIn, f.kennung));
  }

  // ---------- Werkzeuge ----------

  let arbeitet = $state(false);

  async function suchindexNeu() {
    if (!bereich) return;
    meldung = null;
    arbeitet = true;
    try {
      const anzahl = await baueSuchindexNeu(bereich);
      zeige("erfolg", `Der Suchindex ist neu aufgebaut, mit ${anzahl} Artikeln. Kein Artikel wurde verändert.`);
    } catch (e) {
      scheitert(e);
    } finally {
      arbeitet = false;
    }
  }

  // ---------- Bildverwendungen ----------
  let verwendung = $state<Bildverwendungen | null>(null);
  async function bilderZaehlen() {
    if (!bereich) return;
    meldung = null;
    arbeitet = true;
    try {
      verwendung = await ladeBildverwendungen(bereich);
    } catch (e) {
      scheitert(e);
    } finally {
      arbeitet = false;
    }
  }
  const unbenutztGroesse = $derived(verwendung ? verwendung.unbenutzt.reduce((summe, [, g]) => summe + g, 0) : 0);

  // ---------- Umzugsnachweis (Z-01) ----------
  let umzug = $state<Umzugsnachweis | null>(null);
  let umzugIn = $state("");
  async function umzugPruefen() {
    if (!bereich) return;
    meldung = null;
    arbeitet = true;
    try {
      umzug = await ladeUmzugsnachweis(bereich);
      umzugIn = bereich;
    } catch (e) {
      scheitert(e);
    } finally {
      arbeitet = false;
    }
  }
  async function umzugSpeichern() {
    if (!bereich) return;
    meldung = null;
    try {
      const ziel = await speichereUmzugsnachweis(bereich);
      if (ziel) meldung = { art: "erfolg", text: `Der Umzugsnachweis liegt unter ${ziel}.` };
    } catch (e) {
      scheitert(e);
    }
  }

  // ---------- Probe-Rücksicherung ----------
  let sicherungen = $state<Sicherung[]>([]);
  let probedatei = $state("");
  let probe = $state<Probe | null>(null);
  async function ladeSicherungen() {
    try {
      sicherungen = ((await ladeSicherung())?.sicherungen ?? []).filter((s) => !s.problem && !s.fremder_schutz);
      if (!probedatei && sicherungen[0]) probedatei = sicherungen[0].datei;
    } catch {
      sicherungen = [];
    }
  }
  async function probiere() {
    if (!probedatei) return;
    meldung = null;
    probe = null;
    arbeitet = true;
    try {
      probe = await probiereSicherung(probedatei);
    } catch (e) {
      scheitert(e);
    } finally {
      arbeitet = false;
    }
  }
  $effect(() => {
    if (zeigt("werkzeuge")) void ladeSicherungen();
  });

  async function bilderNeu() {
    meldung = null;
    try {
      const anzahl = await erneuereVorschaubilder();
      zeige("erfolg", anzahl === 1 ? "1 verkleinertes Bild entsteht beim nächsten Ansehen neu." : `${anzahl} verkleinerte Bilder entstehen beim nächsten Ansehen neu.`);
    } catch (e) {
      scheitert(e);
    }
  }

  async function ordner(welcher: "daten" | "sicherungen" | "bericht") {
    meldung = null;
    try {
      await oeffneAppOrdner(welcher);
    } catch (e) {
      scheitert(e);
    }
  }

  // ---------- System ----------

  let system = $state<Systemangaben | null>(null);
  $effect(() => {
    if (!zeigt("system")) return;
    Promise.resolve(ladeSystemangaben())
      .then((s) => (system = s ?? null))
      .catch(scheitert);
  });

  const zahl = new Intl.NumberFormat("de-DE", { maximumFractionDigits: 1 });
  function groesse(bytes: number | null): string {
    if (bytes === null) return "unbekannt";
    const einheiten = ["B", "KB", "MB", "GB", "TB"];
    let wert = bytes;
    let stufe = 0;
    while (wert >= 1024 && stufe < einheiten.length - 1) {
      wert /= 1024;
      stufe++;
    }
    return `${zahl.format(wert)} ${einheiten[stufe]}`;
  }
  const minuten = (sekunden: number) => (sekunden < 60 ? "unter einer Minute" : `${Math.floor(sekunden / 60)} Min.`);
</script>

<!-- In der Liste der Einstellungen steht „Debug“ schon über der Gruppe. -->
{#if !ansicht?.liste && !ansicht?.wort}<h2>Debug</h2>{/if}
<p class="leise">Nur für dich als Admin. Hier siehst du, was in der App schiefgeht, und kannst einen Fehlerbericht zum Weitergeben packen.</p>

<!-- svelte-ignore a11y_interactive_supports_focus -->
<div class="reiter" role="tablist" aria-label="Bereiche des Debug-Menüs" tabindex="-1" onkeydown={taste}>
  {#each REITER as r (r.id)}
    <button type="button" role="tab" data-reiter={r.id} aria-selected={reiter === r.id} tabindex={reiter === r.id ? 0 : -1} onclick={() => waehle(r.id)}>
      {r.name}
    </button>
  {/each}
</div>

{#if meldung}
  <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
{/if}

<div class="feld" role="tabpanel" aria-label={REITER.find((r) => r.id === reiter)?.name}>
  {#if zeigt("fehler")}
    <Karte titel="Hinweise und Protokoll">
      <Schalter beschriftung="Unten rechts auf neue Fehler hinweisen" an={z.fehlerhinweis} onchange={(an) => z.setzeFehlerhinweis(an)} />
      <Schalter beschriftung="Ausführliches Protokoll für diese Sitzung" an={z.protokoll} onchange={(an) => z.setzeProtokoll(an)} />
      <p class="leise klein">
        Das ausführliche Protokoll schreibt langsame und fehlgeschlagene Aufrufe mit, nur mit Namen, Dauer und Fehlermeldung, nie mit deinen
        Texten. Der Schalter gilt nur bis zum nächsten Neustart, dann ist er wieder aus. Was bis dahin mitgeschrieben wurde, bleibt im
        Fehlerbericht stehen.
      </p>
    </Karte>
    <FehlerberichtKarte />
  {/if}{#if zeigt("bericht")}
    <Karte gross titel="Fehlerbericht erstellen">
      <p class="leise">
        Packt eine Zip-Datei mit der Fehlerliste, der Version, der Windows-Version, deinen Einstellungen ohne Geheimnisse und den Größen der
        Ordner. Artikel, Passwörter, Schlüssel und Zwei-Faktor-Codes sind nie dabei. Vor dem Speichern siehst du hier genau, was darin steht.
      </p>
      <div class="reihe">
        <Knopf onclick={zeigeVorschau} disabled={laedt}>{vorschau ? "Vorschau erneuern" : "Inhalt ansehen"}</Knopf>
        <Knopf art="haupt" onclick={speichereZip} disabled={!vorschau}>Als Zip speichern …</Knopf>
      </div>
      {#if !vorschau}
        <p class="leise klein">Speichern geht, sobald du den Inhalt angesehen hast.</p>
      {:else}
        <ul class="dateien" aria-label="Inhalt des Fehlerberichts">
          {#each vorschau as d (d.name)}
            <li>
              <details>
                <summary><strong>{d.name}</strong></summary>
                <pre>{d.inhalt}</pre>
              </details>
            </li>
          {/each}
        </ul>
      {/if}
    </Karte>
  {/if}{#if zeigt("pruefung")}
    <Karte gross titel="Datenprüfung">
      <p class="leise">
        Sucht nach Verweisen ins Leere, doppelten Kennungen, Artikeln ohne gültige Kategorie, fehlenden Bildern, Fehlern in Stammbäumen und
        Überschriften, unter denen alles geheim ist. Sie
        ändert nichts. Ein Klick auf einen Fund öffnet den Artikel oder Baum in einem neuen Tab.
      </p>
      {#if wikis.length === 0}
        <p>Es gibt noch keinen Arbeitsbereich zum Prüfen.</p>
      {:else}
        <div class="reihe unten">
          <Auswahl beschriftung="Arbeitsbereich" bind:wert={bereich} moeglichkeiten={wikis} />
          <Knopf art="haupt" onclick={pruefe} disabled={prueft || !bereich}>{prueft ? "Prüft …" : "Prüfung starten"}</Knopf>
        </div>
      {/if}
      {#if bericht}
        <p data-testid="pruefung-ergebnis">{ergebnis}</p>
        {#each gruppen as [art, funde] (art)}
          <section class="gruppe" aria-label={FUNDARTEN[art]}>
            <h3>{FUNDARTEN[art]} ({funde.length})</h3>
            <ul class="funde">
              {#each funde as f, nr (nr)}
                <li>
                  {#if f.kennung}
                    <button type="button" class="fund" onclick={() => oeffneFund(f)}>
                      <strong>{f.titel}</strong>{f.stammbaum ? " (Stammbaum)" : ""}
                    </button>
                  {:else}
                    <strong>{f.titel}</strong>
                  {/if}
                  <span class="klein">{f.text}</span>
                </li>
              {/each}
            </ul>
          </section>
        {/each}
      {/if}
    </Karte>
  {/if}{#if zeigt("werkzeuge")}
    <Karte gross titel="Suchindex">
      <p class="leise">Liest alle Artikel eines Arbeitsbereichs neu ein und baut den Suchindex neu auf. Kein Artikel wird verändert.</p>
      {#if wikis.length > 0}
        <div class="reihe unten">
          <Auswahl beschriftung="Arbeitsbereich" bind:wert={bereich} moeglichkeiten={wikis} />
          <Knopf onclick={suchindexNeu} disabled={arbeitet || !bereich}>{arbeitet ? "Baut auf …" : "Suchindex neu aufbauen"}</Knopf>
        </div>
      {/if}
    </Karte>
    <Karte gross titel="Verkleinerte Bilder">
      <p class="leise">Vergisst die verkleinerten Bilder für Stammbäume, Kacheln und Listen. Sie entstehen beim nächsten Ansehen neu.</p>
      <div><Knopf onclick={bilderNeu}>Verkleinerte Bilder neu erzeugen</Knopf></div>
    </Karte>
    <Karte gross titel="Bildverwendungen">
      <p class="leise">Zeigt, wo jedes Bild benutzt wird, und welche Bilder nirgends vorkommen. Gelöscht wird nichts.</p>
      {#if wikis.length > 0}
        <div class="reihe unten">
          <Auswahl beschriftung="Arbeitsbereich" bind:wert={bereich} moeglichkeiten={wikis} />
          <Knopf onclick={bilderZaehlen} disabled={arbeitet || !bereich}>Bilder durchsuchen</Knopf>
        </div>
      {/if}
      {#if verwendung}
        <p data-testid="bildverwendung-summe">
          {verwendung.bilder} Bilder, davon {verwendung.benutzt.length} benutzt und {verwendung.unbenutzt.length} unbenutzt ({groesse(unbenutztGroesse)}).
        </p>
        {#if verwendung.unbenutzt.length > 0}
          <details>
            <summary>Unbenutzte Bilder</summary>
            <ul class="klein" aria-label="Unbenutzte Bilder">
              {#each verwendung.unbenutzt as [bild, g] (bild)}<li><code>{bild}</code> <span class="leise">{groesse(g)}</span></li>{/each}
            </ul>
          </details>
        {/if}
        {#if verwendung.benutzt.length > 0}
          <details>
            <summary>Benutzte Bilder und wo</summary>
            <ul class="klein" aria-label="Benutzte Bilder">
              {#each verwendung.benutzt as b (b.bild)}
                <li>
                  <code>{b.bild}</code>:
                  {#each b.stellen as st, nr (nr)}{nr > 0 ? ", " : ""}{#if st.kennung}<button
                        type="button"
                        class="fund"
                        data-seite={artikelseite(bereich, st.kennung ?? "")}
                        onclick={() => z.flaeche.oeffne(artikelseite(bereich, st.kennung ?? ""))}>{st.titel}</button
                      >{:else}{st.titel}{/if}{/each}
                </li>
              {/each}
            </ul>
          </details>
        {/if}
      {/if}
    </Karte>
    <Karte gross titel="Umzugsnachweis aus Kanka">
      <p class="leise">
        Vergleicht den zuletzt eingelesenen Kanka-Export mit der App: Ist jeder Artikel angekommen, mit Titel, Text, Bild, Feldern, Beziehungen und
        Beiträgen? Der Export wird nur gelesen, geändert wird nichts.
      </p>
      {#if wikis.length > 0}
        <div class="reihe unten">
          <Auswahl beschriftung="Arbeitsbereich" bind:wert={bereich} moeglichkeiten={wikis} />
          <Knopf onclick={umzugPruefen} disabled={arbeitet || !bereich}>Umzug prüfen</Knopf>
          <Knopf art="still" onclick={umzugSpeichern} disabled={arbeitet || !bereich}>Als Datei speichern …</Knopf>
        </div>
      {/if}
      {#if umzug && umzugIn === bereich}
        <p data-testid="umzug-summe">
          <strong>{umzug.vollstaendig} von {umzug.eintraege} vollständig.</strong>
          {#if umzug.ohne_regel > 0}<span class="leise">{umzug.ohne_regel} Einträge hat die Zuordnung absichtlich ausgelassen.</span>{/if}
        </p>
        {#if umzug.luecken.length > 0}
          <ul class="klein" aria-label="Lücken im Umzug">
            {#each umzug.luecken as l (l.kennung)}
              <li>
                {#if l.fehlt.includes("der ganze Artikel")}<strong>{l.titel}</strong>{:else}<button type="button" class="fund" data-seite={artikelseite(bereich, l.kennung)} onclick={() => z.flaeche.oeffne(artikelseite(bereich, l.kennung))}>{l.titel}</button>{/if}
                <span class="leise">({l.kategorie}{l.im_papierkorb ? ", im Papierkorb" : ""})</span>: fehlt {l.fehlt.join(", ")}
              </li>
            {/each}
          </ul>
        {/if}
      {/if}
    </Karte>
    <Karte gross titel="Probe-Rücksicherung">
      <p class="leise">Spielt eine Sicherung testweise in einen leeren Ordner und vergleicht alles. Deine Daten bleiben unberührt.</p>
      {#if sicherungen.length > 0}
        <div class="reihe unten">
          <Auswahl beschriftung="Sicherung" bind:wert={probedatei} moeglichkeiten={sicherungen.map((s) => ({ wert: s.datei, anzeige: s.datei }))} />
          <Knopf onclick={probiere} disabled={arbeitet || !probedatei}>{arbeitet ? "Probe läuft …" : "Probe starten"}</Knopf>
        </div>
      {:else}
        <p class="leise">Es gibt noch keine Sicherung.</p>
      {/if}
      {#if probe}
        {#if probe.vollstaendig}
          <Hinweis art="erfolg">Vollständig: {probe.texte} Textdateien und {probe.medien} Bilder und Medien ließen sich einspielen und lesen.</Hinweis>
        {:else}
          <Hinweis art="warnung">
            Abweichungen:
            <ul class="klein">{#each probe.abweichungen as a, nr (nr)}<li>{a}</li>{/each}</ul>
          </Hinweis>
        {/if}
      {/if}
    </Karte>
    <Karte gross titel="Ordner der App">
      <div class="reihe">
        <Knopf onclick={() => ordner("daten")}>Datenordner öffnen</Knopf>
        <Knopf onclick={() => ordner("sicherungen")}>Sicherungsordner öffnen</Knopf>
        <Knopf onclick={() => ordner("bericht")}>Ordner des Fehlerberichts öffnen</Knopf>
      </div>
    </Karte>
  {/if}{#if zeigt("system")}
    <Karte gross titel="System">
      {#if system}
        <dl class="angaben" data-testid="systemangaben">
          <dt>Version</dt>
          <dd>{system.app} {system.version}, Datenformat {system.formatversion}</dd>
          <dt>Betriebssystem</dt>
          <dd>{system.betriebssystem}</dd>
          <dt>Datenordner</dt>
          <dd><code>{system.datenordner}</code> ({system.ortsart})</dd>
          <dt>Freier Speicher</dt>
          <dd>{groesse(system.frei_bytes)}</dd>
          <dt>Diese Sitzung</dt>
          <dd>{minuten(system.sitzung_sekunden)}</dd>
          <dt>Wikis eingelesen</dt>
          <dd data-testid="start-wiki">
            {system.startzeiten?.wiki_ms != null
              ? `in ${(system.startzeiten.wiki_ms / 1000).toLocaleString("de-DE", { maximumFractionDigits: 1 })} s, ${system.startzeiten.wiki_artikel ?? 0} Artikel`
              : "noch nicht"}
          </dd>
          <dt>Sicherung beim Start</dt>
          <dd data-testid="start-sicherung">
            {system.startzeiten?.sicherung_ms != null
              ? `in ${(system.startzeiten.sicherung_ms / 1000).toLocaleString("de-DE", { maximumFractionDigits: 1 })} s`
              : "noch nicht oder aus"}
          </dd>
        </dl>
        <h3>Ordner im Datenordner</h3>
        <ul class="ordner" aria-label="Größen der Ordner">
          {#each system.ordner as o (o.name)}
            <li><span>{o.name}</span><span class="leise">{groesse(o.bytes)}, {o.dateien === 1 ? "1 Datei" : `${o.dateien} Dateien`}</span></li>
          {/each}
        </ul>
      {:else}
        <p class="leise">Lade …</p>
      {/if}
    </Karte>
  {/if}
</div>

<style>
  .reiter {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    margin: var(--abstand-3) 0;
  }
  .reiter button {
    min-height: var(--ziel);
    padding: 0 var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-1);
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  .reiter button:hover {
    border-color: var(--akzent);
  }
  .reiter button[aria-selected="true"] {
    border-color: transparent;
    background: var(--verlauf-akzent);
    color: var(--auf-akzent);
    font-weight: 600;
  }
  .feld {
    display: grid;
    grid-column: 1 / -1;
    grid-template-columns: repeat(auto-fill, var(--quadrat, 100%));
    align-items: start;
    gap: var(--abstand-4);
  }
  :global(.inhalt.liste) .feld {
    grid-template-columns: 100%;
    gap: var(--abstand-2);
  }
  h2,
  h2 + p,
  .reiter {
    grid-column: 1 / -1;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .reihe.unten {
    align-items: flex-end;
  }
  .dateien,
  .funde,
  .ordner {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .dateien li,
  .funde li {
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
  }
  .funde li {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .fund {
    align-self: flex-start;
    padding: 0;
    border: none;
    background: none;
    color: var(--akzent);
    font: inherit;
    text-align: left;
    text-decoration: underline;
    cursor: pointer;
  }
  .gruppe h3 {
    margin: var(--abstand-3) 0 var(--abstand-2);
  }
  pre {
    margin: var(--abstand-2) 0 0;
    max-height: 24rem;
    overflow: auto;
    font-size: var(--text-klein);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  summary {
    cursor: pointer;
  }
  .angaben {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: var(--abstand-1) var(--abstand-4);
    margin: 0;
  }
  .angaben dt {
    color: var(--text-leise);
  }
  .angaben dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .ordner li {
    display: flex;
    justify-content: space-between;
    gap: var(--abstand-3);
  }
</style>
