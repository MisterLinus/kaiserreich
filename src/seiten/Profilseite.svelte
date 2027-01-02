<script lang="ts">
  // Das Profil eines Spielers (0.6.13), seit 0.6.27 alles auf einem Blick und
  // auch für die Spielleitung. Jeder richtet seins selbst ein, mit Bildern, die
  // ihm die Spielleitung freigibt. Andere sehen nur, was der Kern schickt.
  import { untrack } from "svelte";
  import Artikelwahl from "../ansichten/Artikelwahl.svelte";
  import Schreibfeld from "../ansichten/bogen/Schreibfeld.svelte";
  import Fenster from "../ansichten/bogen/Fenster.svelte";
  import Figur from "../ansichten/welt/Figur.svelte";
  import Siegel from "../ansichten/welt/Siegel.svelte";
  import Siegelwahl from "../ansichten/welt/Siegelwahl.svelte";
  import Profilbild from "../ansichten/welt/Profilbild.svelte";
  import Ausschnittfenster from "../ansichten/welt/Ausschnittfenster.svelte";
  import Freigabebild from "../ansichten/welt/Freigabebild.svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { bogenliste } from "../lib/bogenliste.svelte";
  import { fehlertext, ladeVerborgen, setzeProfil, type Bildmitte, type Profilkampagne } from "../lib/kern";
  import { alsAngabe, bildkennung } from "../lib/profilbild";
  import { nachSets } from "../lib/profilfreigaben";
  import { sucheFiguren, type Figurtreffer } from "../lib/figurensuche";
  import { seitenblick } from "../lib/seitenblick.svelte";
  import { friedhofseite, SPIELER } from "../lib/seiten";
  import { alsBloecke, BESONDERS, besondersName, bloeckeVon, LAENGSTE_KATEGORIE, LEITUNG, spielerwelt as welt } from "../lib/spielerwelt.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { konto }: { konto: string } = $props();
  const z = holeZustand();
  $effect(() => welt.oeffne());
  const s = $derived(welt.von(konto));
  const p = $derived(s?.profil);
  const bloecke = $derived(bloeckeVon(p?.bloecke ?? []));
  let richtet = $state(false);
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  const monat = (ms: number) => new Date(ms).toLocaleDateString("de-DE", { month: "long", year: "numeric" });
  /** Was niemand weiß, steht nicht da. */
  const zeitraum = (k: Profilkampagne) => (k.laeuft ? (k.von ? `läuft, seit ${monat(k.von)}` : "läuft") : k.von && k.bis ? (monat(k.von) === monat(k.bis) ? monat(k.von) : `${monat(k.von)} bis ${monat(k.bis)}`) : k.bis ? `bis ${monat(k.bis)}` : "");
  /** Die Spielleitung hat keinen Friedhof, keinen Spielertyp und keine Kampagnen: Das verriete geheime Figuren. */
  const leitung = $derived(konto === LEITUNG);
  $effect(() => (leitung && s?.mein ? bogenliste.oeffne(false) : undefined));
  let schneidet = $state(false);
  /** Ein Block, der ganz in einem eigenen Fenster steht. */
  let ganz = $state<"kampagnen" | "notiz" | null>(null);
  const zahlen = $derived(s ? `${s.lebende.length === 1 ? "Ein lebender Charakter" : `${s.lebende.length} lebende Charaktere`}, ${s.graeber.length === 1 ? "ein Grab" : `${s.graeber.length} Gräber`}` : "");
  // Die Notiz ist auf wenige Zeilen gekürzt. Ob etwas fehlt, zeigt erst die fertige Fläche.
  let notizfeld = $state<HTMLElement | null>(null);
  let notizbreite = $state(0);
  let gekuerzt = $state(false);
  $effect(() => {
    void [notizbreite, p?.notiz];
    gekuerzt = !!notizfeld && notizfeld.scrollHeight > notizfeld.clientHeight + 1;
  });
  const bereich = $derived(z.bereiche?.find((b) => b.art === "welt" && b.id)?.id ?? "");
  $effect(() => {
    for (const b of [p?.bilddatei, p?.banner, p?.seitenbild]) if (b) untrack(() => welt.holeBild(b === p?.bilddatei ? (p?.bildwer ?? "") : "", b));
    for (const a of [p?.bild, p?.hintergrund, ...(p?.angepinnt ?? []), ...(richtet ? (s?.bilderliste ?? []) : [])]) if (a) untrack(() => welt.holeArtikel(a));
  });
  const bildVon = (ziel: string | undefined) => (ziel ? (welt.artikel[ziel]?.bild ?? null) : null);
  /** Bis 0.6.14 kam das Bild oben aus einem Artikel. Wer so eins hat, behält es. */
  const banner = $derived(p?.banner ? welt.bild("", p.banner) : bildVon(p?.hintergrund));
  const seitenbild = $derived(welt.bild("", p?.seitenbild ?? ""));
  const auswahl = (art: string) => (s?.auswahl ?? []).filter((x) => x.art === art);
  const da = (id: string) => bloecke.some((b) => b.id === id && !b.aus);
  const besondere = $derived(da("besondere") ? (p?.besondere ?? []) : []);
  const pins = $derived(da("angepinnt") ? (p?.angepinnt ?? []) : []);
  /** Was wirklich etwas zeigt, in der gewählten Reihenfolge. Leeres hinterlässt keinen Kasten. */
  const voll = $derived(bloecke.filter((b) => !b.aus && ((b.id === "aktuell" && p?.aktuell) || (b.id === "typ" && s?.typ) || (b.id === "kampagnen" && s?.kampagnen?.length) || (b.id === "notiz" && p?.notiz))).map((b) => b.id));
  /** Ohne angepinnte Artikel rückt der Notizblock nach links. */
  const notizLinks = $derived(!pins.length && voll.includes("notiz"));
  const rechts = $derived(voll.filter((id) => id !== "notiz" || !notizLinks));
  const links = $derived(!!(besondere.length || pins.length || notizLinks));
  /** Wer selbst Anführungszeichen tippt, bekommt sie nicht doppelt. */
  const zitat = $derived((p?.zitat ?? "").trim().replace(/^[„“”"»«]+|[„“”"»«]+$/g, ""));
  let reihe: Promise<unknown> = Promise.resolve();
  /**
   * Eins nach dem anderen. Ein Textfeld speichert `still`, sobald man es
   * verlässt: Sonst sperrte es die Knöpfe mitten im Klick, und der ginge
   * verloren.
   */
  function setze(angaben: Record<string, string> | (() => Record<string, string>), still = false, danach?: () => void): Promise<boolean> {
    if (!still) laeuft = true;
    const dran = reihe.then(async () => {
      fehler = null;
      try {
        await setzeProfil(Object.entries(typeof angaben === "function" ? angaben() : angaben).map(([id, wert]) => ({ id, wert })));
        danach?.();
        await welt.lade();
        return true;
      } catch (e) {
        fehler = fehlertext(e);
        return false;
      } finally {
        if (!still) laeuft = false;
      }
    });
    reihe = dran;
    return dran;
  }
  /** Diese beiden stehen links immer an derselben Stelle. */
  const VORNE = ["angepinnt", "besondere"];
  /** Bei der Spielleitung bleibt vom Übrigen nur der Notizblock. */
  const stellbar = $derived(bloecke.filter((b) => !VORNE.includes(b.id) && (!leitung || b.id === "notiz")));
  function schiebe(id: string, um: number) {
    const hinten = bloecke.filter((x) => !VORNE.includes(x.id)).map((x) => ({ ...x }));
    const i = hinten.findIndex((x) => x.id === id);
    [hinten[i], hinten[i + um]] = [hinten[i + um], hinten[i]];
    void setze({ bloecke: alsBloecke([...bloecke.filter((x) => VORNE.includes(x.id)), ...hinten]) });
  }
  const schalte = (id: string) => setze({ bloecke: alsBloecke(bloecke.map((x) => (x.id === id ? { ...x, aus: !x.aus } : x))) });
  /** Alle, die er auswählen kann: Lebende, und Gefallene unter ihrem Bogen oder ihrer Akte. */
  const figuren = $derived(leitung ? [] : [
    ...(s?.lebende ?? []).map((l) => ({ wert: l.person.bogen, anzeige: l.person.name })),
    ...(s?.graeber ?? []).map((g) => ({ wert: g.bogen || g.id, anzeige: `${g.name} †` })),
  ]);
  const setzePins = (pins: string[]) => setze({ pin1: pins[0] ?? "", pin2: pins[1] ?? "", pin3: pins[2] ?? "" });

  // Drei feste Plätze, solange das Fenster offen ist (0.6.27). `p.besondere`
  // kennt nur die belegten: Wer Platz 1 leer ließ, verlor sonst Platz 2.
  type Platz = { art: string; wer: string; titel: string; /** Nur bei der Spielleitung: wie er heißt. */ name?: string };
  let gespeichert = $state.raw<Platz[]>([]);
  let entwurf = $state.raw<Platz[]>([]);
  function richteEin() {
    gespeichert = [0, 1, 2].map((i) => ({ art: p?.besondere[i]?.art ?? "", wer: p?.besondere[i]?.person.bogen ?? "", titel: p?.besondere[i]?.titel ?? "", name: p?.besondere[i]?.person.name }));
    entwurf = gespeichert;
    fehler = null;
    richtet = true;
  }
  /** Was die Spielleitung seit dem Öffnen gewählt hat, auch an einem noch halben Platz (0.6.29). */
  let gesucht = $state.raw<Record<string, Figurtreffer>>({});
  const mit = (l: Platz[], i: number, x: Platz) => l.map((y, j) => (j === i ? x : y));
  async function waehle(i: number, neu: Partial<Platz>, t?: Figurtreffer) {
    const x = { ...entwurf[i], ...neu };
    x.titel = x.titel.trim();
    entwurf = mit(entwurf, i, x);
    // Ein halb ausgefüllter Platz wird nicht gespeichert, und eine eigene
    // Kategorie ohne Namen auch nicht. Die anderen Plätze bleiben, wie sie sind.
    if ((x.art === "eigen" && !x.titel) || !!x.art !== !!x.wer) return;
    const speichere = async () => {
      const liste = () => mit(gespeichert, i, x);
      const angaben = () => Object.fromEntries(liste().flatMap((y, j) => [[`besonders${j + 1}`, y.art], [`besonderer${j + 1}`, y.wer], [`besondername${j + 1}`, y.art === "eigen" ? y.titel : ""]]));
      if (!(await setze(angaben, "titel" in neu && !("art" in neu), () => (gespeichert = liste())))) entwurf = mit(entwurf, i, gespeichert[i]);
    };
    if (t) gesucht = { ...gesucht, [t.kennung]: t };
    if (!leitung || !x.wer || x.wer === gespeichert[i].wer) return void (await speichere());
    const wahl = gesucht[x.wer];
    const name = `„${x.name || "Ohne Namen"}“`;
    await frageVorher(wahl?.ziel ?? "", (wem) => (wem ? `${name} ist für manche noch geheim: ${wem} ${wem.includes(",") ? "sehen" : "sieht"} den Artikel dazu nicht. Name und Bild der Figur sehen danach trotzdem alle Spieler.` : `Zu ${name} gibt es keinen Artikel, deshalb kann die App nicht prüfen, ob die Figur geheim ist. Name und Bild sehen danach alle Spieler.`), speichere, () => (entwurf = mit(entwurf, i, gespeichert[i])), !!wahl?.ungewiss, "Trotzdem zeigen");
  }

  /** Vor dem Speichern nennt die App, was Spieler noch nicht kennen (0.6.27). */
  let warnung = $state.raw<{ text: string; tu: () => unknown; lass?: () => void; ja: string } | null>(null);
  function antworte(ja: boolean) {
    const w = warnung;
    warnung = null;
    if (ja) void w?.tu();
    else w?.lass?.();
  }
  async function frageVorher(artikel: string, satz: (wem: string) => string, tu: () => unknown, lass?: () => void, auchOhne = false, ja = "Trotzdem nehmen") {
    fehler = null;
    try {
      const wem = artikel ? ((await ladeVerborgen(artikel)) ?? []).join(", ") : "";
      if (wem || (!artikel && auchOhne)) warnung = { text: satz(wem), tu, lass, ja };
      else await tu();
    } catch (e) {
      lass?.();
      fehler = fehlertext(e);
    }
  }
  const nimmArtikel = (artikel: string, tu: () => unknown, folge: string) => (leitung ? frageVorher(artikel, (wem) => `Diesen Artikel ${wem.includes(",") ? "sehen" : "sieht"} nicht: ${wem}. ${folge}`, tu) : tu());
  const nimmBild = (bild: string) => setze({ bild, ausschnitt: "" });
  async function schneide(m: Bildmitte | null) {
    if (await setze({ ausschnitt: m && p ? alsAngabe(bildkennung(p), m) : "" })) schneidet = false;
  }
</script>

<div class="profil" class:mitgrund={!!seitenbild} style:background-image={seitenbild ? `url("${seitenbild}")` : null}>
  {#if welt.fehler ?? (richtet ? null : fehler)}<Hinweis art="fehler">{welt.fehler ?? fehler}</Hinweis>{/if}
  {#if !welt.stand}
    <p class="leise">Das Profil wird geladen …</p>
  {:else if !s || !p}
    <Hinweis art="warnung">Dieses Profil gibt es nicht (mehr).</Hinweis>
  {:else}
    <section class="kopf" class:mitbild={!!banner} style:background-image={banner ? `url("${banner}")` : null}>
      <div class="knoepfe">
        {#if s.mein}<Knopf onclick={richteEin}>Profil einrichten</Knopf>{/if}
        {#if !leitung && (da("charaktere") || s.mein)}<Knopf title={zahlen} onclick={() => z.flaeche.zeige(friedhofseite(konto))}>Friedhof</Knopf>{/if}
        <Knopf onclick={() => z.flaeche.zeige(SPIELER)}>Alle Spieler</Knopf>
      </div>
      <div class="fuss">
        <!-- Orden und Erfolge kommen später unter dieses Bild. Bis dahin steht dort nichts. -->
        <Profilbild {s} groesse={128} ring />
        <div class="wer">
          <h1>{s.name}{#if leitung && s.name !== "Spielleitung"} <small class="zusatz">Spielleitung</small>{/if} {#if da("siegel")}<Siegel wert={p.siegel ?? ""} gross />{/if}</h1>
          {#if zitat}<blockquote>{zitat}{#if p.aktuell}<cite>{p.aktuell.person.name}</cite>{/if}</blockquote>{/if}
        </div>
      </div>
    </section>

    {#snippet notiz()}
      <section class="block" aria-label="Notizblock">
        <h2>Notizblock{#if gekuerzt}<button type="button" class="mehr" onclick={() => (ganz = "notiz")}>Ganz lesen</button>{/if}</h2>
        <p class="notiz kurz" bind:this={notizfeld} bind:clientWidth={notizbreite}>{p.notiz}</p>
      </section>
    {/snippet}
    <div class="raster" class:eine={!links || !rechts.length}>
      {#if links}
        <div class="spalte">
          {#if besondere.length}
            <section class="block haupt" aria-label="Besondere Charaktere">
              <h2>Besondere Charaktere</h2>
              <div class="figuren" class:ohnepins={!pins.length}>
                {#each besondere as x, i (i)}
                  {#snippet karte()}<span class="quad"><Figur wer={x.person.bogen} name={x.person.name} bild={x.person.bild} artikel={x.artikel} /></span><strong>{x.person.name}</strong><span class="leise">{besondersName(x.art, x.titel)}</span>{/snippet}
                  {#if x.artikel}<button type="button" class="karte" onclick={() => seitenblick.zeige(x.artikel)}>{@render karte()}</button>{:else}<div class="karte">{@render karte()}</div>{/if}
                {/each}
              </div>
            </section>
          {/if}
          {#if pins.length}
            <section class="block" aria-label="Angepinnte Artikel">
              <h2>Angepinnte Artikel</h2>
              <div class="pins">
                {#each pins as a (a)}<button type="button" class="pin" onclick={() => seitenblick.zeige(a)}><span class="pinbild"><Figur wer="" name={welt.artikel[a]?.titel ?? ""} artikel={a} /></span><strong>{welt.artikel[a]?.titel ?? "Artikel"}</strong></button>{/each}
              </div>
            </section>
          {/if}
          {#if notizLinks}{@render notiz()}{/if}
        </div>
      {/if}
      {#if rechts.length}
        <div class="spalte">
          {#each rechts as id (id)}
            {#if id === "aktuell" && p.aktuell}
              {@const l = p.aktuell}
              {#snippet jetzt()}<span class="klein96"><Figur wer={l.person.bogen} name={l.person.name} bild={l.person.bild} artikel={l.artikel} /></span><span class="text"><span class="leise">Spielt gerade</span><strong>{l.person.name}</strong><span>{[l.person.volk, l.person.klasse, l.person.level ? `Level ${l.person.level}` : ""].filter(Boolean).join(", ")}</span></span>{/snippet}
              <section class="block" aria-label="Aktueller Charakter">
                {#if l.artikel}<button type="button" class="jetzt" title="Artikel ansehen" onclick={() => seitenblick.zeige(l.artikel)}>{@render jetzt()}</button>{:else}<div class="jetzt">{@render jetzt()}</div>{/if}
              </section>
            {:else if id === "typ" && s.typ}
              <section class="block" aria-label="Spielertyp">
                <h2>Spielertyp</h2>
                <dl>
                  {#if s.typ.voelker?.length}<div><dt>Meistgespieltes Volk</dt><dd>{s.typ.voelker.join(" und ")}</dd></div>{/if}
                  {#if s.typ.klassen?.length}<div><dt>Lieblingsklasse</dt><dd>{s.typ.klassen.join(" und ")}</dd></div>{/if}
                  {#if s.typ.level}<div><dt>Höchstes Level</dt><dd>{s.typ.level}</dd></div>{/if}
                  <div><dt>Tode</dt><dd>{s.typ.tode ?? 0}</dd></div>
                </dl>
              </section>
            {:else if id === "kampagnen" && s.kampagnen}
              <section class="block" aria-label="Kampagnen">
                <h2>Kampagnen<button type="button" class="mehr" onclick={() => (ganz = "kampagnen")}>{s.kampagnen.length > 3 ? `Alle ${s.kampagnen.length}` : "Genauer"}</button></h2>
                <ul class="zeilen">{#each s.kampagnen.slice(0, 3) as k, i (i)}<li><span>{k.name || "Ohne Namen"}</span><span class="leise">{k.laeuft ? "läuft" : "beendet"}</span></li>{/each}</ul>
              </section>
            {:else if id === "notiz"}{@render notiz()}{/if}
          {/each}
        </div>
      {/if}
      {#if !links && !rechts.length}
        <p class="block">{s.mein ? "Hier stehen deine besonderen Charaktere, angepinnte Artikel und dein Notizblock. Das alles suchst du unter „Profil einrichten“ aus." : `${s.name} hat hier noch nichts ausgesucht.`}</p>
      {/if}
    </div>
  {/if}
</div>

{#if s && p}
  <!-- Die Fenster stehen außerhalb: In der Seite säßen sie in deren Fläche statt im ganzen Programmfenster. -->
    {#if ganz}
      <Fenster titel={ganz === "notiz" ? "Notizblock" : "Kampagnen"} onschliessen={() => (ganz = null)}>
        {#if ganz === "notiz"}<p class="notiz">{p.notiz}</p>{:else}
          <ul class="kampagnen">
            {#each s.kampagnen ?? [] as k, i (i)}
              <li><strong>{k.name || "Ohne Namen"}</strong>{#if zeitraum(k)}{" "}<span class="leise">{zeitraum(k)}</span>{/if}{#if k.charaktere.length}<br />als {k.charaktere.join(", ")}{/if}</li>
            {/each}
          </ul>
        {/if}
        {#snippet fuss()}<Knopf onclick={() => (ganz = null)}>Schließen</Knopf>{/snippet}
      </Fenster>
    {/if}
    {#if richtet && s.mein}
      <Fenster titel="Profil einrichten" breit onschliessen={() => (richtet = false)}>
        {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
        {#if leitung}<p class="leise">Alle Spieler deiner Welt können dein Profil besuchen. Darin steht nur, was du hier aussuchst. Deine übrigen Figuren kommen nirgends vor.</p>{:else}<p class="leise">Alle Spieler deiner Welt können dein Profil besuchen. Bögen, Notizen und deine Lesezeiten stehen nicht darin. Was du an Bögen, im Buch, im Blog und hier änderst, sieht die Spielleitung auf ihrer Seite „Spieler“ mit Zeitpunkt, dazu deine Lesezeit in Zahlen, aber nicht, welche Artikel du liest.</p>{/if}
        <h2>Bilder</h2>
        <fieldset disabled={laeuft}>
          <legend>Profilbild</legend>
          <div class="bilder">
            <button type="button" class="wahl klein" aria-pressed={!p.bild && !p.bilddatei} onclick={() => nimmBild("")}>Keins</button>
            {#each s.bilderliste as a (a)}
              <button type="button" class="wahl klein" aria-pressed={p.bild === a} aria-label={`Profilbild: ${welt.artikel[a]?.titel ?? "Artikel"}`} onclick={() => nimmArtikel(a, () => nimmBild(a), "Dort steht an deinem Namen stattdessen der Anfangsbuchstabe.")}><Freigabebild art="profilbild" artikel={a} /></button>
            {/each}
            {#each auswahl("profilbild") as x (x.id)}
              <button type="button" class="wahl klein" aria-pressed={p.bilddatei === x.bild} aria-label={`Profilbild: ${x.name || "Ohne Namen"}`} title={x.name} onclick={() => nimmBild(x.id)}><Freigabebild art="profilbild" bild={x.bild} /></button>
            {/each}
          </div>
          {#if p.bild || p.bilddatei}<div><Knopf onclick={() => (schneidet = true)}>Ausschnitt ändern</Knopf></div>{/if}
          <p class="leise">{leitung ? "Hier stehen alle Profilbilder aus den Freigaben, auch die noch für niemanden freien." : "Hier stehen die Bilder deiner eigenen Charaktere von Tafel und Friedhof und alles, was dir die Spielleitung freigibt."}</p>
        </fieldset>
        {#if auswahl("rahmen").length}
          <fieldset disabled={laeuft}>
            <legend>Rahmen</legend>
            <div class="bilder"><button type="button" class="wahl klein" aria-pressed={!p.rahmen} onclick={() => setze({ rahmen: "" })}>Keiner</button></div>
            {#each nachSets(auswahl("rahmen")) as [set, darin] (set)}
              <h3>{set}</h3>
              <div class="bilder">
                {#each darin as x (x.id)}<button type="button" class="wahl gerahmt" aria-pressed={p.rahmen === x.bild} aria-label={`Rahmen: ${x.name || "Ohne Namen"}`} title={x.name} onclick={() => setze({ rahmen: x.id })}><Profilbild {s} groesse={72} rahmen={x} /></button>{/each}
              </div>
            {/each}
          </fieldset>
        {/if}
        {#each [["hintergrund", "Banner", "banner", p.banner], ["seitenbild", "Hintergrund der Seite", "hintergrund", p.seitenbild]] as const as [id, titel, art, wahl] (id)}
          <fieldset disabled={laeuft}>
            <legend>{titel}</legend>
            <div class="bilder">
              <button type="button" class="wahl" aria-pressed={!wahl && !(art === "banner" && p.hintergrund)} onclick={() => setze({ [id]: "" })}>Keins</button>
              {#if art === "banner" && p.hintergrund}<button type="button" class="wahl" aria-pressed="true" aria-label={`Banner: ${welt.artikel[p.hintergrund]?.titel ?? "Artikel"}`}><Freigabebild {art} artikel={p.hintergrund} /></button>{/if}
              {#each auswahl(art) as x (x.id)}
                <button type="button" class="wahl" aria-pressed={wahl === x.bild} aria-label={`${titel}: ${x.name || "Ohne Namen"}`} title={x.name} onclick={() => setze({ [id]: x.id })}><Freigabebild {art} bild={x.bild} /></button>
              {/each}
            </div>
            {#if art === "banner" && p.hintergrund}<p class="leise">Dein jetziges Banner stammt noch aus einem Artikel. Wählst du ein anderes, steht es hier nicht mehr zur Wahl.</p>{/if}
            {#if !auswahl(art).length}<p class="leise">{leitung ? "Unter „Spieler“, „Freigaben“ legst du Bilder dazu." : "Die Spielleitung hat hierfür noch nichts für dich freigegeben."}</p>{/if}
          </fieldset>
        {/each}
        {#if leitung}
        <h2>Zitat</h2>
        {:else}
        <h2>Siegel</h2>
        <p class="leise">Es steht klein neben deinem Namen: in der Spielerliste, in den Ranglisten, an deinem Blog und in euren Kampagnen.</p>
        <Siegelwahl wert={p.siegel ?? ""} vergeben={s.siegelvergeben ?? []} streit={!!p.siegelstreit} {laeuft} onwahl={(siegel) => void setze({ siegel })} />
        <h2>Aktueller Charakter und Zitat</h2>
        <Auswahl beschriftung="Diesen Charakter spielst du gerade" bind:wert={() => p.aktuell?.person.bogen ?? "", (v) => void setze({ aktuell: v })} moeglichkeiten={[{ wert: "", anzeige: "Keiner" }, ...s.lebende.map((l) => ({ wert: l.person.bogen, anzeige: l.person.name }))]} />
        {/if}
        <Schreibfeld einzeilig beschriftung={leitung ? "Steht unter deinem Namen" : "Zitat von ihm"} text={p.zitat} onfertig={(t: string) => setze({ zitat: t.trim() }, true)} />
        <h2>Besondere Charaktere</h2>
        <p class="leise">Such dir bis zu drei aus. Gezeigt wird nur das Bild mit dem Namen.{leitung ? " Zur Wahl stehen alle Figuren aus dem Wiki und alle Bögen, auch geheime." : ""}</p>
        {#each [0, 1, 2] as i (i)}
          <div class="paar">
            <Auswahl beschriftung={`Platz ${i + 1}`} bind:wert={() => entwurf[i].art, (v) => void waehle(i, v ? { art: v } : { art: "", wer: "", titel: "", name: "" })} moeglichkeiten={[{ wert: "", anzeige: "Leer" }, ...BESONDERS.map(([wert, anzeige]) => ({ wert, anzeige }))]} />
            {#if entwurf[i].art && leitung}
              <div class="figurwahl">
                {#if entwurf[i].wer}<p class="zeile"><strong>{entwurf[i].name || "Ohne Namen"}</strong></p>{/if}
                <Artikelwahl {bereich} beschriftung={`Charakter für Platz ${i + 1}`} platzhalter={entwurf[i].wer ? "Anderen Charakter suchen …" : "Charakter suchen …"} suche={(t) => sucheFiguren(t, bereich, bogenliste.karten ?? [], welt.stand?.spieler ?? [], LEITUNG)} onwahl={(a) => void waehle(i, { wer: a.kennung, name: a.titel }, a as Figurtreffer)} />
              </div>
            {:else if entwurf[i].art}<Auswahl beschriftung="Charakter" bind:wert={() => entwurf[i].wer, (v) => void waehle(i, { wer: v })} moeglichkeiten={[{ wert: "", anzeige: "Bitte wählen" }, ...figuren]} />{/if}
            {#if entwurf[i].art === "eigen"}
              <label class="kategorie">Name der Kategorie
                <input type="text" maxlength={LAENGSTE_KATEGORIE} value={entwurf[i].titel} disabled={laeuft} placeholder="Zum Beispiel: Größter Verräter" onchange={(e) => waehle(i, { titel: e.currentTarget.value })} />
                {#if !entwurf[i].titel}<span>Ohne Namen wird dieser Platz nicht gespeichert.</span>{/if}
              </label>
            {/if}
          </div>
        {/each}
        <h2>Angepinnte Artikel</h2>
        {#each p.angepinnt as a (a)}<p class="zeile"><span>{welt.artikel[a]?.titel ?? "Artikel"}</span><Knopf art="still" onclick={() => setzePins(p.angepinnt.filter((x) => x !== a))}>Lösen</Knopf></p>{/each}
        {#if p.angepinnt.length < 3 && bereich}<Artikelwahl {bereich} beschriftung="Artikel anpinnen" ohne={p.angepinnt.map((a) => a.split("/")[1])} onwahl={(a) => void nimmArtikel(`${bereich}/${a.kennung}`, () => setzePins([...p.angepinnt, `${bereich}/${a.kennung}`]), "Dort bleibt er weg, auch sein Name.")} />{/if}
        <h2>Notizblock</h2>
        <Schreibfeld beschriftung="Was andere hier lesen sollen" text={p.notiz} onfertig={(t: string) => setze({ notiz: t.trim() }, true)} />
        <h2>Blöcke</h2>
        <p class="leise">Ausblenden geht bei jedem. Die Reihenfolge gilt für die rechte Spalte. Ohne angepinnte Artikel steht der Notizblock links, und „Charaktere und Friedhof“ ist der Knopf „Friedhof“ oben.</p>
        {#each stellbar as b, i (b.id)}
          <p class="zeile">
            <span class:aus={b.aus}>{b.name}{b.aus ? " (ausgeblendet)" : ""}</span>
            {#if !leitung}
            <Knopf art="still" disabled={laeuft || i === 0} aria-label={`${b.name} nach oben`} onclick={() => schiebe(b.id, -1)}>↑</Knopf>
            <Knopf art="still" disabled={laeuft || i === stellbar.length - 1} aria-label={`${b.name} nach unten`} onclick={() => schiebe(b.id, 1)}>↓</Knopf>
            {/if}
            <Knopf art="still" disabled={laeuft} onclick={() => schalte(b.id)}>{b.aus ? "Einblenden" : "Ausblenden"}</Knopf>
          </p>
        {/each}
        {#each bloecke.filter((b) => VORNE.includes(b.id)) as b (b.id)}
          <p class="zeile"><span class:aus={b.aus}>{b.name}{b.aus ? " (ausgeblendet)" : ""}</span><Knopf art="still" disabled={laeuft} onclick={() => schalte(b.id)}>{b.aus ? "Einblenden" : "Ausblenden"}</Knopf></p>
        {/each}
        {#snippet fuss()}<Knopf art="haupt" onclick={() => (richtet = false)}>Fertig</Knopf>{/snippet}
      </Fenster>
      {#if schneidet}<Ausschnittfenster {s} {laeuft} onfertig={schneide} onschliessen={() => (schneidet = false)} />{/if}
    {/if}
    {#if warnung}
      <Fenster titel="Das kennen noch nicht alle" onschliessen={() => antworte(false)}>
        <p>{warnung.text}</p>
        {#snippet fuss()}<Knopf onclick={() => antworte(false)}>Nicht nehmen</Knopf><Knopf art="gefahr" onclick={() => antworte(true)}>{warnung?.ja}</Knopf>{/snippet}
      </Fenster>
    {/if}
{/if}

<style>
  .kampagnen {
    display: grid;
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .profil {
    container-type: inline-size;
    box-sizing: border-box;
    width: 100%;
    min-width: 0;
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-2);
    border-radius: var(--ecke-1);
    background: center / cover no-repeat;
  }
  /* Oben Name und Zitat. Bei weniger Platz wird zuerst das Banner niedriger. */
  .kopf {
    position: relative;
    min-height: clamp(12rem, 25vh, 17.5rem);
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    box-sizing: border-box;
    border-radius: var(--ecke-1);
    overflow: hidden;
    background: var(--flaeche-1) center / cover;
  }
  /* Ohne Banner rückt die Zeile mit Bild und Name hinauf bis neben die Knöpfe.
     Ohne eigene Ebene läge sie darüber und nähme ihnen die Klicks (0.6.27). */
  .kopf .knoepfe {
    position: relative;
    z-index: 1;
    align-self: flex-end;
    justify-content: flex-end;
    padding: var(--abstand-2);
  }
  .fuss {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-4) calc(1rem + 2.2cqw);
    padding: 0 calc(1rem + 1.6cqw) 1.6rem;
  }
  /* Über einem Bild liegt immer dieselbe dunkle Schicht, damit der Text in jedem Stil lesbar bleibt. */
  .mitbild .fuss {
    background: linear-gradient(transparent, var(--rolle-schatten) 45%, var(--stern-schatten));
    color: var(--urkunde-papier);
  }
  .mitbild h1 {
    color: var(--urkunde-papier);
  }
  .wer {
    flex: 1;
    min-width: 12rem;
  }
  h1,
  h2 {
    margin: 0;
  }
  .block h2 {
    font-size: 1.2rem;
  }
  blockquote {
    margin: var(--abstand-1) 0 0;
    font-style: italic;
    overflow-wrap: anywhere;
  }
  blockquote::before {
    content: "„";
  }
  /* Das Schlusszeichen gehört hinter den Satz, nicht hinter den Namen. */
  blockquote:not(:has(cite))::after,
  cite::before {
    content: "“";
  }
  cite::before {
    margin-right: var(--abstand-2);
    font-style: italic;
  }
  cite {
    font-size: var(--text-klein);
    font-style: normal;
  }
  /* Links das Große, rechts die Spalte. Schmal steht sie darunter. */
  .raster {
    display: grid;
    flex: 1;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--abstand-2);
  }
  .spalte {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    min-width: 0;
  }
  .haupt {
    flex: 1;
    grid-template-rows: auto 1fr;
  }
  p.block {
    align-self: start;
  }
  /* Immer quadratisch: Die Breite bestimmt die Höhe, nie umgekehrt. */
  .figuren {
    --q: min(20.6rem, 35vh);
    display: flex;
    align-items: center;
    justify-content: center;
    gap: clamp(0.9rem, 2.4cqw, 2.5rem);
  }
  .figuren.ohnepins {
    --q: min(25rem, 40vh);
  }
  .karte {
    display: grid;
    flex: 0 1 var(--q);
    justify-items: center;
    gap: 2px;
    min-width: 0;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: center;
  }
  .karte strong {
    max-width: 100%;
    font-size: var(--text-gross);
    overflow-wrap: anywhere;
  }
  .karte .leise {
    max-width: 100%;
    overflow-wrap: anywhere;
  }
  .quad {
    position: relative;
    box-sizing: border-box;
    width: 100%;
    aspect-ratio: 1;
    margin-bottom: 6px;
    overflow: hidden;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    box-shadow: var(--schatten-1);
    font-size: 2rem;
  }
  .quad > :global(.figur) {
    position: absolute;
    inset: 0;
  }
  button.karte,
  .pin,
  button.jetzt,
  .mehr {
    cursor: pointer;
  }
  .pins {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--abstand-3);
  }
  .pin {
    display: flex;
    align-items: center;
    gap: var(--abstand-3);
    min-width: 0;
    padding: 0 var(--abstand-2) 0 0;
    overflow: hidden;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
    color: inherit;
    font: inherit;
    text-align: left;
  }
  .pin strong {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .pinbild {
    flex: none;
    width: 42%;
    height: 5.25rem;
  }
  .jetzt {
    display: flex;
    align-items: center;
    gap: var(--abstand-4);
    width: 100%;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
  }
  .klein96 {
    flex: none;
    width: 6rem;
    height: 6rem;
  }
  .text {
    display: grid;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .text strong {
    font-size: var(--text-gross);
  }
  dl {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--abstand-1) var(--abstand-4);
    margin: 0;
  }
  dt {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  dd {
    margin: 0;
    font-size: 1.1rem;
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  .zeilen {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .zeilen li {
    display: flex;
    justify-content: space-between;
    gap: var(--abstand-2);
    padding: 5px 0;
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .zeilen span:first-child {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .mehr {
    float: right;
    min-height: 1.75rem;
    padding: 0;
    border: 0;
    background: none;
    color: var(--akzent-text);
    font: inherit;
    font-size: var(--text-klein);
    font-weight: 400;
    text-decoration: underline;
  }
  .zusatz {
    display: inline-block;
    padding: 2px var(--abstand-2);
    border: var(--rahmen) solid currentColor;
    border-radius: 999px;
    font-size: var(--text-klein);
    font-weight: 400;
    vertical-align: middle;
  }
  @container (min-width: 62rem) {
    .raster:not(.eine) {
      grid-template-columns: minmax(0, 1fr) clamp(20.5rem, 27cqw, 27.5rem);
    }
  }
  @container (max-width: 40rem) {
    .figuren {
      align-items: start;
      gap: 0.6rem;
    }
    .karte strong {
      font-size: var(--text-normal);
    }
    .pins {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  .knoepfe,
  .figurwahl {
    flex: 1 1 14rem;
  }
  .paar,
  .bilder,
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  .zeile {
    margin: 0;
  }
  .zeile > span:first-child {
    flex: 1;
    min-width: 10rem;
  }
  .kategorie {
    display: grid;
    gap: var(--abstand-1);
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .kategorie input {
    min-height: var(--ziel);
    min-width: 16rem;
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
  }
  .aus {
    color: var(--text-leise);
  }
  .block {
    display: grid;
    gap: var(--abstand-2);
    margin: 0;
    padding: var(--abstand-2) var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
  }
  /* Der Hintergrund bleibt zu ahnen, der Text steht trotzdem ruhig. */
  .mitgrund .block {
    background: color-mix(in oklab, var(--flaeche-1) 88%, transparent);
  }
  .wahl {
    width: 13rem;
    min-height: 4.5rem;
    padding: 2px;
    border: 3px solid var(--rand);
    border-radius: var(--ecke-1);
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .wahl.klein {
    width: 5.5rem;
    height: 5.5rem;
  }
  /* Der Rahmen steht über das Bild hinaus. */
  .wahl.gerahmt {
    display: grid;
    place-items: center;
    width: 7.5rem;
    height: 7.5rem;
  }
  h3 {
    margin: var(--abstand-2) 0 0;
    font-size: var(--text-normal);
  }
  .wahl[aria-pressed="true"] {
    border-color: var(--akzent-text);
  }
  fieldset {
    margin: 0;
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .notiz {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .kurz {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    line-clamp: 3;
  }
  .block p {
    margin: 0;
  }
  .leise {
    margin: 0;
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
