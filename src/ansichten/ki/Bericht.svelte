<script lang="ts">
  // Der Bericht zu einem Auftrag (0.5.0, Schritt 3): Modell, Preis, was
  // mitging und was gefunden wurde. Seit Schritt 6 auch Angaben zu Bildern und
  // der Bauauftrag zum Kopieren, seit Schritt 7 die Figur des Profils. Sie sagt
  // nur Sätze dazu, die sachlichen Angaben stehen immer daneben.
  import { tick, untrack } from "svelte";
  import Emblem from "../../design/Emblem.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import {
    dateiUrl, fehlertext, ladeKiakte, ladeKiartikelbilder, ladeKibildangaben, ladeKiprofile, nimmKibildAn, setzeKibescheid,
    type Kiaktenansicht, type Kibescheid, type Kibildangabenzeile, type Kibildvorschlag, type Kilage, type Kiprofilanzeige, type Kipunkt,
  } from "../../lib/kern";
  import { inDollar } from "../../lib/ki";
  import { berichtslage, berichtsspruch, figurname, mimik, mitVorrat, reaktion, WARTEZEIT, type Reaktion } from "../../lib/kifigur";
  import { artikelseite, kiseite } from "../../lib/wiki.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import { zeitpunkt } from "../../testversion/texte";
  import Rueckfrage from "../Rueckfrage.svelte";
  import Auftragsdialog from "./Auftragsdialog.svelte";
  import { gemerkt } from "./entwurf.svelte";
  import Fund from "./Fund.svelte";
  import Mitgeschickt from "./Mitgeschickt.svelte";
  import { anderswosatz, ARTEN, auszug, dateiname, geheZu, lausche, mehrzahl, mitgeschickttitel, modellname, ohneZiele, RANG, unterbrochensatz } from "./texte";
  import { beimZurueckkommen } from "./zurueck.svelte";

  let { bereich, id }: { bereich: string; id: string } = $props();
  const z = holeZustand();

  let ansicht = $state.raw<Kiaktenansicht | null>(null);
  let fehler = $state<string | null>(null);
  let nochmal = $state(false);
  let runde = 0;
  /** Was hier zuletzt entschieden wurde. Darauf antwortet die Figur, gleich
      auf welchem Weg der neue Stand hereinkommt. */
  let entschieden = $state.raw<Kipunkt | null>(null);
  const antwort = $derived(ansicht && entschieden ? reaktion(ansicht, entschieden) : null);

  async function lade(b: string, akte: string) {
    const meine = ++runde;
    try {
      const neu = await ladeKiakte(b, akte);
      if (meine !== runde) return;
      [ansicht, fehler] = [neu, null];
    } catch (f) {
      if (meine === runde) fehler = fehlertext(f);
    }
  }
  $effect(() => {
    const [b, akte] = [bereich, id];
    untrack(() => {
      [ansicht, entschieden, neins] = [null, null, []];
      void lade(b, akte);
    });
    return lausche((n) => {
      if (n.id === akte) void lade(b, akte);
    });
  });
  // Wer aus dem Editor in diesen Tab zurückkommt, sieht, was sich annehmen lässt.
  beimZurueckkommen(() => {
    // Inzwischen kann es anderswo wieder zurückgenommen sein.
    entschieden = null;
    void lade(bereich, id);
    void ladeProfile();
  });
  function uebernimm(neu: Kiaktenansicht, punkt: Kipunkt) {
    // Inzwischen kann hier ein anderer Bericht stehen.
    if (punkt.akte !== id) return;
    // Eine ältere Antwort, die noch unterwegs ist, zählt nicht mehr.
    runde++;
    [ansicht, entschieden] = [neu, punkt];
  }
  function ongeaendert(punkt: Kipunkt) {
    if (punkt.akte !== id) return;
    entschieden = punkt;
    void lade(bereich, id);
  }

  const akte = $derived(ansicht?.akte);
  const bericht = $derived(akte?.bericht);
  const funde = $derived([...(bericht?.funde ?? [])].sort((a, b) => RANG[a.stufe] - RANG[b.stufe] || a.nr - b.nr));
  /** Vorschläge ohne Fund stehen am Ende für sich. */
  const lose = $derived((bericht?.vorschlaege ?? []).filter((v) => !funde.some((f) => f.nr === v.fund)));
  const titel = $derived(akte?.wunsch.artikel ? (akte.artikel.find((a) => a.kennung === akte.wunsch.artikel) ?? akte.artikel[0])?.titel : undefined);
  const art = $derived(akte?.wunsch.art);
  /** Ohne Artikel unterscheidet ihn nur sein Text. */
  const worum = $derived(titel ? ` zu „${titel}“` : !akte?.wunsch.artikel && akte?.wunsch.text?.trim() ? `: ${auszug(akte.wunsch.text)}` : "");

  // ---------- Bilder ----------
  const bilder = $derived(bericht?.bilder ?? []);
  /** Mitgeschickt, aber ohne brauchbare Beschreibung. */
  const ohneAngaben = $derived(bilder.length ? (akte?.wunsch.bilder ?? []).filter((pfad) => !bilder.some((b) => b.pfad === pfad)) : []);
  /** Wo die Bilder liegen, nach ihrem Pfad ab dem Medienordner. */
  let dateien = $state.raw<Record<string, string>>({});
  let angaben = $state.raw<Kibildangabenzeile[] | null>(null);
  let bildfehler = $state.raw<{ nr: number; text: string } | null>(null);
  let angabenfehler = $state<string | null>(null);
  let bildLaeuft = $state(false);
  let warum = $state<number | null>(null);
  let bildliste = $state<HTMLElement>();
  let bildrunde = 0;
  $effect(() => {
    // Jeder neue Stand der Akte kann eine Annahme enthalten.
    const [a, b] = [akte, bereich];
    if (!a?.bericht?.bilder.length) return;
    const meine = ++bildrunde;
    untrack(() => {
      ladeKibildangaben(b)
        .then((l) => meine === bildrunde && ([angaben, angabenfehler] = [l, null]))
        .catch((f) => meine === bildrunde && (angabenfehler = fehlertext(f)));
      // Ohne Vorschau bleibt der Name des Bildes.
      if (a.wunsch.artikel)
        ladeKiartikelbilder(b, a.wunsch.artikel)
          .then((l) => meine === bildrunde && (dateien = Object.fromEntries(l.filter((x) => x.lesbar).map((x) => [x.pfad, x.datei]))))
          .catch(() => {});
    });
  });
  type Bildentwurf = { beschreibung: string; schlagworte: string; artikel: string[] };
  const bildschluessel = (nr: number) => `${bereich}:bild:${id}:${nr}`;
  /** Angefangenes übersteht den Wechsel der Seite. */
  const bildentwurf = (nr: number) => {
    const da = gemerkt.get(bildschluessel(nr));
    return da ? (JSON.parse(da) as Bildentwurf) : null;
  };
  const merke = (nr: number, e: Bildentwurf) => gemerkt.set(bildschluessel(nr), JSON.stringify(e));
  /** Was aus diesem Bericht angenommen ist. Das Neueste zu einem Bild kann aus einem anderen stammen. */
  const angenommen = (b: Kibildvorschlag) => angaben?.find((x) => x.pfad === b.pfad && x.akte === id);
  const andere = (b: Kibildvorschlag) => angaben?.find((x) => x.pfad === b.pfad && x.akte !== id);
  /** Angenommen heißt bei Bildern „entschieden“. Danach lässt sich die Angabe entfernen. */
  const weg = (b: Kibildvorschlag) => b.bescheid === "entschieden" && angaben !== null && !angenommen(b);
  const BILDGRUENDE: [Kibescheid, string][] = [["falsch_verstanden", "Falsch verstanden"], ["aendere_selbst", "Ändere ich selbst"], ["nicht_wichtig", "Nicht wichtig"]];
  const abgelehnt = (b: Kibildvorschlag) => BILDGRUENDE.find(([g]) => g === b.bescheid)?.[1];
  const artikelname = (k: string) => akte?.artikel.find((a) => a.kennung === k)?.titel ?? k;
  const worte = (t: string) => [...new Set(t.split(",").map((w) => w.trim()).filter(Boolean))];

  /** Der gedrückte Knopf ist gleich weg. Der Fokus bleibt beim Bild. */
  async function bildfokus(nr: number, was = "") {
    await tick();
    bildliste?.querySelector<HTMLElement>(`[data-bild="${nr}"] ${was}`)?.focus();
  }
  /** Womit das Bearbeiten beginnt. */
  function vorlage(b: Kibildvorschlag): Bildentwurf {
    const da = angenommen(b);
    return { beschreibung: da?.beschreibung ?? b.beschreibung, schlagworte: (da?.schlagworte ?? b.schlagworte).join(", "), artikel: da ? da.artikel.map((a) => a.kennung) : b.artikel };
  }
  function bearbeite(b: Kibildvorschlag) {
    merke(b.nr, vorlage(b));
    void bildfokus(b.nr, "textarea");
  }
  /** Das Bild, dessen bearbeitete Angaben vielleicht wegsollen. */
  let verwerfen = $state.raw<Kibildvorschlag | null>(null);
  function verwirf(b: Kibildvorschlag) {
    verwerfen = null;
    gemerkt.delete(bildschluessel(b.nr));
    void bildfokus(b.nr);
  }
  const fragVerwerfen = (b: Kibildvorschlag, e: Bildentwurf) => (JSON.stringify(e) === JSON.stringify(vorlage(b)) ? verwirf(b) : (verwerfen = b));
  async function amBild(nr: number, tu: () => Promise<Kiaktenansicht>) {
    if (bildLaeuft) return;
    bildLaeuft = true;
    bildfehler = null;
    const hier = `${bereich}:${id}`;
    try {
      const neu = await tu();
      // Inzwischen kann hier ein anderer Bericht stehen.
      if (hier !== `${bereich}:${id}`) return;
      uebernimm(neu, { akte: id, was: "bild", nr });
      warum = null;
      void bildfokus(nr);
    } catch (f) {
      bildfehler = { nr, text: fehlertext(f) };
    } finally {
      bildLaeuft = false;
    }
  }
  const nimmBildAn = (b: Kibildvorschlag) =>
    amBild(b.nr, async () => {
      const [k, e] = [bildschluessel(b.nr), bildentwurf(b.nr)];
      const neu = await nimmKibildAn(bereich, id, b.nr, (e?.beschreibung ?? b.beschreibung).trim(), e ? worte(e.schlagworte) : b.schlagworte, e?.artikel ?? b.artikel);
      gemerkt.delete(k);
      // Gleich mitladen, sonst stünde hier kurz, sie seien wieder entfernt.
      angaben = await ladeKibildangaben(bereich).catch(() => null);
      z.melde("Die Angaben zum Bild sind angenommen.", { text: "Ansehen", tu: () => z.oeffneSeite(kiseite(bereich, "bildangaben")) });
      return neu;
    });
  const setzeBild = (b: Kibildvorschlag, bescheid: Kibescheid) => amBild(b.nr, () => setzeKibescheid(bereich, { akte: id, was: "bild", nr: b.nr }, bescheid));

  async function kopiere(text: string) {
    try {
      await navigator.clipboard.writeText(text);
      z.melde("Der Bauauftrag liegt in der Zwischenablage.");
    } catch (f) {
      z.melde(`Das Kopieren hat nicht geklappt: ${fehlertext(f)}`, undefined, "fehler");
    }
  }
  /** Was dasteht, wenn nichts Einzelnes herauskam. Bei einem eigenen Auftrag ist die Antwort die Zusammenfassung. */
  const leer = $derived(
    funde.length || lose.length || bilder.length || bericht?.bauauftrag ? null
    : art === "kreativ" ? "Claude hat keine Fassung geliefert, die sich verwenden lässt."
    : art === "bildbeschreibung" ? "Claude hat zu keinem Bild etwas geliefert."
    : art === "eigener" && bericht?.zusammenfassung ? null
    : "Claude hat nichts gefunden. Das heißt nicht, dass alles stimmt.",
  );

  // ---------- Figur ----------
  let profile = $state.raw<Kiprofilanzeige[]>([]);
  let bildfehlt = $state.raw<string[]>([]);
  async function ladeProfile() {
    try {
      profile = (await ladeKiprofile()).profile;
      bildfehlt = [];
    } catch {
      // Der Bericht braucht keine Figur.
    }
  }
  untrack(() => void ladeProfile());
  /** Zu einem gelöschten Profil gibt es keine. */
  const figur = $derived(akte ? profile.find((p) => p.profil.id === akte.wunsch.profil) : undefined);
  const da = (pfad: string | null | undefined) => (pfad && !bildfehlt.includes(pfad) ? pfad : null);
  const hintergrund = $derived(da(figur?.hintergrund_pfad));
  /** Der Bericht, bei dem das Warten auf den Satz von Claude vorbei ist. */
  let genugGewartet = $state<string | null>(null);
  $effect(() => {
    if (!ansicht?.reagiert) return;
    const { id: hier, beendet } = ansicht.akte;
    const rest = WARTEZEIT - (Date.now() - Date.parse(beendet ?? ""));
    const uhr = setTimeout(() => (genugGewartet = hier), Math.min(Math.max(rest || 0, 0), WARTEZEIT));
    return () => clearTimeout(uhr);
  });
  function sage(lage: Kilage | null, wo: "bericht" | Pick<Reaktion, "was" | "nr">): string | null {
    if (!figur || !lage || !ansicht) return null;
    const anzahl = funde.length + lose.length + bilder.length;
    return berichtsspruch(mitVorrat(figur), ansicht, lage, wo, {
      artikel: titel,
      // Eine Null stünde neben einer Antwort, die nur aus Text besteht.
      anzahl: anzahl || lage === "nichts_gefunden" ? anzahl : undefined,
      kosten: akte?.kosten != null ? inDollar(akte.kosten) : undefined,
    }, genugGewartet !== id);
  }
  /** Prüft die Figur einen Artikel über sich selbst? */
  const eigener = $derived(!!figur && !!titel && titel.trim().toLowerCase() === figurname(figur.profil).toLowerCase());
  const lage = $derived(ansicht ? berichtslage(ansicht, !!leer, eigener) : null);
  const zumBericht = $derived(sage(lage, "bericht"));
  const portraet = $derived(figur ? mimik(figur, lage, bildfehlt) : null);
  /** Wie oft hier zuletzt hintereinander abgelehnt wurde. */
  let neins = $state.raw<string[]>([]);
  $effect(() => {
    if (!antwort) return;
    const hier = `${antwort.was}${antwort.nr}`;
    const nein = antwort.ereignis === "abgelehnt";
    untrack(() => {
      if (!nein) neins = [];
      else if (!neins.includes(hier)) neins = [...neins, hier];
    });
  });
  const antwortlage = $derived(antwort?.lage === "abgelehnt" && neins.length && neins.length % 3 === 0 ? "dritte_ablehnung" : (antwort?.lage ?? null));
  const weggelassen = $derived(bericht ? bericht.verworfen.stellen + bericht.verworfen.funde : 0);
</script>

{#snippet antwortet(was: Reaktion["was"], nr: number)}
  {@const text = antwort?.was === was && antwort.nr === nr ? sage(antwortlage, { was, nr }) : null}
  {#if text && figur}
    {@const bild = mimik(figur, antwortlage, bildfehlt)}
    <p class="antwort" style:--profilfarbe={figur.profil.figur.farbe}>{#if bild}<img src={dateiUrl(bild, 160)} alt="" onerror={() => (bildfehlt = [...bildfehlt, bild])} />{/if}<span><strong>{figurname(figur.profil)}:</strong> {text}</span></p>
  {/if}
{/snippet}

<div class="kopf">
  <h1>{akte && !bericht ? "Auftrag" : "Bericht"}{worum}</h1>
  <Knopf art="still" data-seite={kiseite(bereich, "auftraege")} onclick={() => z.flaeche.zeige(kiseite(bereich, "auftraege"))}>Alle Aufträge</Knopf>
</div>

{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
{#if ansicht && akte}
  {#if figur}
    <div class="figur" style:--profilfarbe={figur.profil.figur.farbe}>
      {#if hintergrund}<img class="hintergrund" src={dateiUrl(hintergrund, 960)} alt="" onerror={() => (bildfehlt = [...bildfehlt, hintergrund])} />{/if}
      {#if portraet}<img class="portraet" src={dateiUrl(portraet, 480)} alt="" onerror={() => (bildfehlt = [...bildfehlt, portraet])} />{:else}<Emblem name={figur.profil.figur.emblem} farbe={figur.profil.figur.farbe} />{/if}
      <p><strong>{figurname(figur.profil)}</strong>{#if zumBericht}<span class="satz">{zumBericht}</span>{/if}</p>
    </div>
  {/if}
  <p>
    {#if bericht}Von {modellname(bericht.modell)} am {zeitpunkt(akte.beendet ?? akte.begonnen)}{akte.kosten !== null ? ` für ${inDollar(akte.kosten)}` : ""}.{:else}Begonnen am {zeitpunkt(akte.begonnen)} mit {modellname(akte.modell)}.{akte.kosten !== null ? ` Kosten: ${inDollar(akte.kosten)}.` : ""}{/if}
    {ARTEN[akte.wunsch.art]}, {akte.profil_name}.
  </p>
  {#if ansicht.unterbrochen}
    <Hinweis art="warnung" ruhig>{unterbrochensatz(akte.geraet, ansicht.hoechstpreis)}</Hinweis>
  {:else if ansicht.anderswo}
    <Hinweis art="info" ruhig>{anderswosatz(akte.geraet)}</Hinweis>
  {:else if akte.stand === "begonnen"}
    <p role="status">Der Auftrag läuft noch. Der Bericht erscheint hier von selbst.</p>
  {:else if akte.stand === "abgebrochen"}
    <Hinweis art="info" ruhig>{akte.meldung ?? "Der Auftrag wurde abgebrochen."}</Hinweis>
  {:else if akte.stand === "gescheitert"}
    <Hinweis art="fehler" ruhig>{akte.meldung ?? "Der Auftrag ist gescheitert."}</Hinweis>
  {:else if akte.meldung}
    <Hinweis art="info" ruhig>{akte.meldung}</Hinweis>
  {/if}

  {#if akte.artikel.length}
    <Mitgeschickt
      titel={mitgeschickttitel(akte.artikel, akte.uebertragen ?? (bericht ? "gesendet" : null))}
      artikel={akte.artikel}
      ausgelassen={akte.ausgelassen}
      entscheidungen={akte.entscheidungen.length}
      {bereich}
    />
  {/if}

  {#if bericht}
    {#if bericht.zusammenfassung && !bericht.bauauftrag}<p class="text">{ohneZiele(bericht.zusammenfassung)}</p>{/if}
    {#if leer}<p>{leer}</p>{/if}
    {#if bericht.bauauftrag}
      {@const text = bericht.bauauftrag}
      <section aria-labelledby="kibauauftrag">
        <h2 id="kibauauftrag">Bauauftrag</h2>
        <div><Knopf art="haupt" onclick={() => kopiere(text)}>Kopieren</Knopf></div>
        <p class="text bauauftrag">{text}</p>
      </section>
    {/if}
    {#if bilder.length}
      <section aria-labelledby="kibilder" bind:this={bildliste}>
        <h2 id="kibilder">{mehrzahl(bilder.length, "Bild", "Bilder")}</h2>
        <p class="leise">Die Angaben siehst nur du. Spieler bekommen sie nie, auch nicht zu Bildern in offenen Artikeln.</p>
        {#if angabenfehler}<Hinweis art="fehler">Was schon angenommen ist, lässt sich nicht laden. {angabenfehler}</Hinweis>{/if}
        {#each bilder as b (b.nr)}
          {@const name = dateiname(b.pfad)}
          {@const da = angenommen(b)}
          {@const e = bildentwurf(b.nr)}
          {@const nein = abgelehnt(b)}
          <article data-bild={b.nr} data-welt={bereich} tabindex="-1" aria-label={`Bild ${name}`}>
            {#if dateien[b.pfad]}<img src={dateiUrl(dateien[b.pfad], 480)} alt="" loading="lazy" />{/if}
            <div class="angaben">
              <h3>{name}</h3>
              {#if e}
                <label class="feld">
                  <span>Beschreibung</span>
                  <textarea rows="4" value={e.beschreibung} readonly={bildLaeuft} oninput={(x) => merke(b.nr, { ...e, beschreibung: x.currentTarget.value })}></textarea>
                </label>
                <Textfeld beschriftung="Schlagworte, mit Komma getrennt" bind:wert={() => e.schlagworte, (t) => merke(b.nr, { ...e, schlagworte: t })} disabled={bildLaeuft} />
                {#each [...new Set([...b.artikel, ...e.artikel])] as k (k)}
                  <label class="haken"><input type="checkbox" disabled={bildLaeuft} checked={e.artikel.includes(k)} onchange={(x) => merke(b.nr, { ...e, artikel: x.currentTarget.checked ? [...e.artikel, k] : e.artikel.filter((y) => y !== k) })} /> Zeigt „{artikelname(k)}“</label>
                {/each}
              {:else}
                {@const worte = da?.schlagworte ?? b.schlagworte}
                {@const zeigt = da?.artikel ?? b.artikel.map((kennung) => ({ kennung, titel: artikelname(kennung) }))}
                <p class="text">{ohneZiele(da?.beschreibung ?? b.beschreibung)}</p>
                {#if worte.length}<p>Schlagworte: {worte.join(", ")}</p>{/if}
                {#if zeigt.length}<p>Zeigt: {#each zeigt as x, i (x.kennung)}{i ? ", " : ""}<a href="#{artikelseite(bereich, x.kennung)}" data-artikel={x.kennung} onclick={(ev) => geheZu(z, bereich, x.kennung, ev)}>{x.titel}</a>{/each}</p>{/if}
              {/if}
              {#if weg(b)}<Hinweis art="info" ruhig>Das war schon angenommen und ist inzwischen {andere(b) ? "durch andere Angaben ersetzt" : "entfernt"}.</Hinweis>{:else if !da && andere(b) && !nein}<Hinweis art="info" ruhig>Zu diesem Bild gibt es schon Angaben. Nimmst du an, ersetzt das sie.</Hinweis>{/if}
              {#if bildfehler?.nr === b.nr}<Hinweis art="fehler">{bildfehler.text}</Hinweis>{/if}
              <div class="reihe" role="group" aria-label={`Angaben zu ${name}`}>
                {#if e}
                  <Knopf art="haupt" disabled={bildLaeuft || !e.beschreibung.trim()} onclick={() => nimmBildAn(b)}>{da ? "Speichern" : "Annehmen"}</Knopf>
                  <Knopf art="still" disabled={bildLaeuft} onclick={() => fragVerwerfen(b, e)}>Bearbeitung verwerfen</Knopf>
                {:else if da}
                  <span>Angenommen</span>
                  <Knopf art="still" disabled={bildLaeuft} onclick={() => bearbeite(b)}>Bearbeiten</Knopf>
                  <Knopf art="still" data-seite={kiseite(bereich, "bildangaben")} onclick={() => z.flaeche.zeige(kiseite(bereich, "bildangaben"))}>Alle Bildangaben</Knopf>
                {:else if b.bescheid === "entschieden" && !weg(b)}
                  <span>Angenommen</span>
                {:else if nein}
                  <span>Abgelehnt: {nein}</span>
                  <Knopf art="still" disabled={bildLaeuft} onclick={() => setzeBild(b, "offen")}>Wieder öffnen</Knopf>
                {:else if warum === b.nr}
                  <span>Warum?</span>
                  {#each BILDGRUENDE as [grund, wort] (grund)}<Knopf disabled={bildLaeuft} onclick={(x) => x.detail < 2 && setzeBild(b, grund)}>{wort}</Knopf>{/each}
                  <Knopf art="still" disabled={bildLaeuft} onclick={() => ((warum = null), void bildfokus(b.nr))}>Abbrechen</Knopf>
                {:else}
                  <Knopf art="haupt" disabled={bildLaeuft} onclick={() => nimmBildAn(b)}>Annehmen</Knopf>
                  <Knopf disabled={bildLaeuft} onclick={() => bearbeite(b)}>Bearbeiten</Knopf>
                  <div class="reihe">
                    <Knopf art="still" disabled={bildLaeuft} onclick={() => ((warum = b.nr), void bildfokus(b.nr))}>Ablehnen</Knopf>
                    {#if b.bescheid === "zurueckgestellt"}
                      <span class="leise">Zurückgestellt</span>
                      <Knopf art="still" disabled={bildLaeuft} onclick={() => setzeBild(b, "offen")}>Wieder öffnen</Knopf>
                    {:else}
                      <Knopf art="still" disabled={bildLaeuft} onclick={() => setzeBild(b, "zurueckgestellt")}>Später</Knopf>
                    {/if}
                  </div>
                {/if}
              </div>
              {@render antwortet("bild", b.nr)}
            </div>
          </article>
        {/each}
        {#if ohneAngaben.length}<p>Dazu hat Claude nichts Brauchbares geliefert: {ohneAngaben.map(dateiname).join(", ")}</p>{/if}
      </section>
    {/if}
    {#if funde.length}
      <section aria-labelledby="kifunde">
        <h2 id="kifunde">{mehrzahl(funde.length, "Fund", "Funde")}</h2>
        {#each funde as fund (fund.nr)}<Fund klappbar {bereich} {akte} {fund} vorschlaege={bericht.vorschlaege.filter((v) => v.fund === fund.nr)} lagen={ansicht.lagen} neuschreiber={ansicht.neuschreiber} onansicht={uebernimm} {ongeaendert} />{@render antwortet("fund", fund.nr)}{/each}
      </section>
    {/if}
    {#if lose.length}
      <section aria-labelledby="kivorschlaege">
        <h2 id="kivorschlaege">{art === "kreativ" ? (lose.length === 1 ? "Eine Fassung" : `${lose.length} Fassungen zum Vergleichen`) : funde.length ? "Weitere Vorschläge" : mehrzahl(lose.length, "Vorschlag", "Vorschläge")}</h2>
        <Fund {bereich} {akte} vorschlaege={lose} lagen={ansicht.lagen} neuschreiber={ansicht.neuschreiber} onansicht={uebernimm} {ongeaendert}>
          {#snippet nachher(nr)}{@render antwortet("lose", nr)}{/snippet}
        </Fund>
      </section>
    {/if}
    {#if weggelassen}
      <p class="leise">{weggelassen === 1 ? "Eine Angabe" : `${weggelassen} Angaben`} hat die App weggelassen, weil die Fundstelle nicht im Artikel steht.</p>
    {/if}
    {#if bericht.verworfen.vorschlaege}
      <p class="leise">{bericht.verworfen.vorschlaege === 1 ? "Einen Vorschlag hat die App weggelassen, weil er sich nicht prüfen ließ." : `${bericht.verworfen.vorschlaege} Vorschläge hat die App weggelassen, weil sie sich nicht prüfen ließen.`}</p>
    {/if}
    {#if bericht.verworfen.doppelt}
      <p class="leise">{bericht.verworfen.doppelt === 1 ? "Eine Angabe" : `${bericht.verworfen.doppelt} Angaben`} hat die App weggelassen, weil dasselbe schon dasteht.</p>
    {/if}
  {/if}
  {#if akte.stand !== "begonnen" || ansicht.unterbrochen || ansicht.anderswo}
    <div><Knopf onclick={() => (nochmal = true)}>{art === "widerspruch" ? "Noch einmal prüfen" : "Auftrag noch einmal geben"}</Knopf></div>
  {/if}
{:else if !fehler}
  <p role="status">Der Bericht wird geladen …</p>
{/if}

{#if verwerfen}{@const b = verwerfen}<Rueckfrage titel="Deine Angaben verwerfen?" text="Danach steht wieder da, was vorher galt. Dein Text ist dann weg." knopf="Verwerfen" gefahr onja={() => verwirf(b)} onnein={() => (verwerfen = null)} />{/if}
{#if nochmal && akte}<Auftragsdialog {bereich} wunsch={akte.wunsch} artikeltitel={titel} onschliessen={() => (nochmal = false)} />{/if}

<style>
  .figur {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--profilfarbe, var(--rand));
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
  }
  .figur p {
    flex: 1 1 12rem;
    min-width: 0;
    margin: 0;
    overflow-wrap: anywhere;
  }
  .satz {
    display: block;
  }
  /* Der Text steht nie auf dem Bild, sonst wäre er nicht immer lesbar. */
  .figur .hintergrund {
    flex: 1 0 100%;
    width: 100%;
    max-height: 9rem;
    border-radius: var(--ecke-1);
    object-fit: cover;
  }
  .figur .portraet {
    flex: none;
    width: clamp(7rem, 28%, 12.5rem);
    aspect-ratio: 1;
    border-radius: var(--ecke-1);
    /* Ganz, damit keine Geste abgeschnitten wird. */
    object-fit: contain;
  }
  .antwort {
    display: flex;
    align-items: center;
    gap: var(--abstand-3);
    margin: 0;
    padding-left: var(--abstand-3);
    border-left: var(--rahmen) solid var(--profilfarbe, var(--rand));
    overflow-wrap: anywhere;
  }
  .antwort span {
    min-width: 0;
  }
  .antwort img {
    flex: none;
    width: 4.5rem;
    height: 4.5rem;
    object-fit: contain;
  }
  .kopf {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-2) var(--abstand-3);
  }
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  .text {
    white-space: pre-line;
    overflow-wrap: anywhere;
  }
  article {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3) var(--abstand-4);
    padding: var(--abstand-3) var(--abstand-4);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
  }
  img {
    width: 16rem;
    max-width: 100%;
    max-height: 16rem;
    object-fit: contain;
    object-position: left;
  }
  .angaben {
    flex: 1 1 18rem;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    min-width: 0;
  }
  .angaben h3,
  .angaben p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  .haken input {
    accent-color: var(--akzent);
  }
  .haken {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
  }
  .feld {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  textarea {
    width: 100%;
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
    resize: vertical;
  }
  .bauauftrag {
    margin: 0;
    padding: var(--abstand-3) var(--abstand-4);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
    white-space: pre-wrap;
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
