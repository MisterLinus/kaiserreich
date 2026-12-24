<script lang="ts">
  // Ein Auftrag an die KI (0.5.0, Schritt 3): erst die Vorschau, dann der
  // Start. Gesendet wird nichts, bevor jemand „Starten“ drückt. Seit Schritt 6
  // mit Wahl von Profil, Stelle, Bildern und eigenem Text.
  import { onDestroy, onMount, tick, untrack } from "svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import { dialogfokus } from "../../design/dialogfokus";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Regler from "../../design/Regler.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import {
    dateiUrl, fehlertext, ladeEntwurf, ladeKiartikelbilder, ladeKiprofile, ladeKistand, ladeKivorlagen, ladeKivorschau, speichereKivorlage, starteKiauftrag,
    type Absatzeingabe, type Entwurf, type Kiart, type Kibildwahl, type Kiprofil, type Kivorlage, type Kivorschau, type Kiwunsch,
  } from "../../lib/kern";
  import { inDollar } from "../../lib/ki";
  import { kiseite } from "../../lib/wiki.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import { zeitpunkt } from "../../testversion/texte";
  import { gemerkt } from "./entwurf.svelte";
  import Mitgeschickt from "./Mitgeschickt.svelte";
  import { ARTEN, auszug, dateiname, meldeEnde, mehrzahl, modellname, ohneZiele } from "./texte";

  let { bereich, wunsch, artikeltitel = "", onschliessen, ongestartet }: {
    bereich: string;
    /** Was schon feststeht, etwa der Artikel. Mit `art` steht auch das Profil fest. */
    wunsch: Partial<Kiwunsch>;
    /** Der Titel des Artikels, solange ihn noch keine Vorschau nennt. */
    artikeltitel?: string;
    onschliessen: () => void;
    ongestartet?: () => void;
  } = $props();
  const z = holeZustand();

  /** So viele nehmen die mitgelieferten Profile von sich aus. */
  const VERWANDTE = 15;
  const BILDER = 10;
  // Der Dialog gehört zu einem Wunsch. Ändert der sich, geht ein neuer auf.
  const anfang = untrack(() => wunsch);
  const fest = anfang.art !== undefined;
  /** Angefangenes übersteht Esc und einen Blick in den Artikel. Jede Vorlage und
      jede Wiederholung hat ihren eigenen Platz, sonst überschriebe sie den Text
      des gewöhnlichen Dialogs. */
  const eigenerPlatz = fest || !!anfang.text;
  const platz = untrack(() => `${bereich}:auftrag:${JSON.stringify(eigenerPlatz ? anfang : (anfang.artikel ?? anfang.profil ?? ""))}`);
  const merkname = `${platz}:text`;
  type Wahl = { art: Kiart; profil: string; absatz: string | null; bilder: string[] };
  const wahlname = `${platz}:wahl`;
  const gewaehlt: Partial<Wahl> = untrack(() => JSON.parse((!eigenerPlatz && gemerkt.get(wahlname)) || "{}"));

  let art = $state<Kiart>(anfang.art ?? gewaehlt.art ?? (anfang.artikel ? "widerspruch" : "eigener"));
  let profilId = $state(anfang.profil ?? gewaehlt.profil ?? "wiki-lektor");
  let verwandte = $state(anfang.verwandte ?? undefined);
  let absatz = $state(anfang.absatz ?? gewaehlt.absatz ?? null);
  let bilder = $state.raw(anfang.bilder ?? gewaehlt.bilder ?? []);
  let text = $state(untrack(() => gemerkt.get(merkname)) ?? anfang.text ?? "");
  /** Merkt sich nur, was jemand hier selbst gewählt hat. */
  function merkeWahl() {
    if (!eigenerPlatz) gemerkt.set(wahlname, JSON.stringify({ art, profil: profilId, absatz, bilder } satisfies Wahl));
  }

  // ---------- Profil und Auftrag ----------
  let profile = $state.raw<Kiprofil[]>([]);
  let profilfehler = $state<string | null>(null);
  /** Was sich hier wählen lässt. Neu geschrieben wird eine Stelle nur aus einem Bericht heraus. */
  const kann = (p: Kiprofil) => p.funktionen.filter((a) => (fest ? a === anfang.art : anfang.artikel ? a !== "korrektur" && a !== "bauauftrag" : a === "bauauftrag" || a === "eigener"));
  const profil = $derived(profile.find((p) => p.id === profilId));
  const waehlbare = $derived(profile.filter((p) => kann(p).length && (fest || !anfang.profil || p.id === anfang.profil)));
  /** Das Profil einer Wiederholung ist weg oder kann das nicht mehr. */
  let ersatz = $state(false);
  function waehleProfil(id: string) {
    const p = profile.find((x) => x.id === id);
    if (!p) return;
    profilId = id;
    if (!kann(p).includes(art)) art = kann(p)[0];
    // Die Stelle galt dem Auftrag des vorigen Profils.
    absatz = fest ? absatz : null;
    merkeWahl();
  }
  const waehleArt = (a: Kiart) => ((art = a), merkeWahl());
  const waehleStelle = (id: string | null) => ((absatz = id), merkeWahl());
  onMount(() => {
    ladeKiprofile()
      .then((l) => {
        profile = l.profile.map((p) => p.profil);
        if (fest && waehlbare.some((x) => x.id === profilId)) return;
        ersatz = fest;
        const p = waehlbare.find((x) => x.id === profilId) ?? waehlbare[0];
        if (!p) {
          profilfehler = fest ? "Kein Profil kann diesen Auftrag noch übernehmen." : "Dieses Profil hat keinen Auftrag, der hier geht.";
          return;
        }
        profilId = p.id;
        // Eine Vorlage ist immer ein eigener Auftrag.
        if (!kann(p).includes(art) || (!anfang.text && !anfang.artikel && !gewaehlt.art)) art = kann(p)[0];
      })
      .catch((f) => (profilfehler = `Die Profile lassen sich nicht laden. ${fehlertext(f)}`));
  });

  // ---------- Stelle, Bilder, Text ----------
  const mitStelle = $derived(!!anfang.artikel && (art === "kreativ" || art === "eigener"));
  const mitBildern = $derived(!!anfang.artikel && (art === "bildbeschreibung" || (art === "eigener" && !absatz)));
  const mitText = $derived(art === "kreativ" || art === "eigener" || art === "bauauftrag");
  let entwurf = $state.raw<Entwurf | null>(null);
  let stellenfehler = $state<string | null>(null);
  let bildwahl = $state.raw<Kibildwahl[] | null>(null);
  let bildfehler = $state<string | null>(null);

  /** Leere Absätze und eingebettete Listen lassen sich nicht ändern. */
  const stellen = $derived((entwurf?.absaetze ?? []).filter((a) => a.text.trim() && !/^\s*```liste\s*(\n|$)/.test(a.text)));
  const sieht = (x: Pick<Absatzeingabe, "nur_spielleitung" | "freigabe">) => !x.nur_spielleitung || !!(x.freigabe?.spieler.length || x.freigabe?.gruppen.length);
  const offen = (a: Absatzeingabe) => !!entwurf && sieht(entwurf) && sieht(a);
  const anfangstext = (t: string) => auszug(ohneZiele(t), 140);
  let holtStellen = false;
  let holtBilder = false;
  $effect(() => {
    const [k, stelle, bild] = [anfang.artikel, mitStelle, mitBildern];
    if (!k) return;
    untrack(() => {
      if (stelle && !holtStellen) {
        holtStellen = true;
        ladeEntwurf(bereich, k)
          .then((e) => {
            entwurf = e;
            // Eine Stelle, die es nicht mehr gibt, ließe sich sonst nicht abwählen.
            if (absatz && !stellen.some((a) => a.id === absatz)) absatz = null;
          })
          .catch((f) => (stellenfehler = fehlertext(f)));
      }
      if (bild && !holtBilder) {
        holtBilder = true;
        ladeKiartikelbilder(bereich, k)
          .then((l) => {
            bildwahl = l;
            bilder = bilder.filter((pfad) => l.some((b) => b.pfad === pfad && b.lesbar));
          })
          .catch((f) => (bildfehler = fehlertext(f)));
      }
    });
  });
  const nimmBild = (pfad: string, an: boolean) => ((bilder = an ? [...bilder, pfad] : bilder.filter((p) => p !== pfad)), merkeWahl());
  function schreibe(neu: string) {
    text = neu;
    if (neu.trim() && neu !== anfang.text) gemerkt.set(merkname, neu);
    else gemerkt.delete(merkname);
  }

  // ---------- Vorlagen ----------
  let vorlagen = $state.raw<Kivorlage[]>([]);
  let vorlagenfehler = $state<string | null>(null);
  /** Der Name einer neuen Vorlage, solange danach gefragt wird. */
  let vorlagenname = $state<string | null>(null);
  let sichert = $state(false);
  let holtVorlagen = false;
  $effect(() => {
    if (art !== "eigener" || holtVorlagen) return;
    holtVorlagen = true;
    ladeKivorlagen()
      .then((l) => {
        vorlagen = l.vorlagen;
        if (l.unlesbar.length) vorlagenfehler = `Diese Vorlagen lassen sich nicht lesen: ${l.unlesbar.join(", ")}`;
      })
      .catch((f) => (vorlagenfehler = `Die Vorlagen lassen sich nicht laden. ${fehlertext(f)}`));
  });
  const passende = $derived(vorlagen.filter((v) => v.profil === profilId));
  const vorlage = $derived(passende.find((v) => v.text.trim() === text.trim()));
  async function sichereVorlage() {
    const name = vorlagenname?.trim();
    if (!name || sichert) return;
    sichert = true;
    vorlagenfehler = null;
    try {
      vorlagen = (await speichereKivorlage({ name, profil: profilId, text: text.trim() })).vorlagen;
      vorlagenname = null;
      z.melde("Die Vorlage ist gespeichert.");
    } catch (f) {
      vorlagenfehler = fehlertext(f);
    } finally {
      sichert = false;
    }
    void fokus(vorlagenname === null ? ".vorlage select" : ".vorlagenname input");
  }
  let fenster = $state<HTMLElement>();
  /** Der gedrückte Knopf ist gleich weg. */
  async function fokus(ziel: string) {
    await tick();
    const feld = fenster?.querySelector<HTMLElement>(ziel);
    feld?.focus();
    // Wer den Fokus schon hat, käme sonst nicht unter dem Fuß hervor.
    feld?.scrollIntoView?.({ block: "nearest" });
  }
  function frageNachName(an: boolean) {
    vorlagenname = an ? "" : null;
    void fokus(an ? ".vorlagenname input" : ".alsvorlage button");
  }

  // ---------- Vorschau ----------
  const auftrag = $derived.by<Kiwunsch>(() => {
    const zahl = verwandte === undefined ? {} : { verwandte };
    const { absatz: _a, bilder: _b, text: _t, ...rest } = anfang;
    // Aus einem Bericht kommt der Wunsch fertig.
    if (art === "korrektur" || art === "widerspruch") return { ...anfang, ...zahl, art, profil: profilId, bereich };
    return {
      ...rest,
      ...zahl,
      art,
      profil: profilId,
      ...(mitStelle && absatz ? { absatz } : {}),
      ...(mitBildern && bilder.length ? { bilder } : {}),
      ...(text.trim() && mitText ? { text: text.trim() } : {}),
      bereich,
    };
  });
  const fehlt = $derived(
    art === "kreativ" && !absatz ? "Wähle zuerst die Stelle, an der Claude arbeiten soll."
    : art === "bildbeschreibung" && !bilder.length ? "Wähle zuerst mindestens ein Bild."
    : art === "eigener" && !text.trim() ? "Schreibe zuerst, was Claude tun soll."
    : art === "bauauftrag" && !text.trim() ? "Schreibe zuerst, was dir aufgefallen ist."
    : null,
  );
  /** Ändert sich nur, wenn sich am Wunsch wirklich etwas ändert. */
  const gefragt = $derived(fehlt ? "" : JSON.stringify(auftrag));
  /** Text und Bilder der letzten Anfrage. */
  let zuletzt: string | null = null;

  let vorschau = $state.raw<Kivorschau | null>(null);
  let laedt = $state(true);
  let ladefehler = $state<string | null>(null);
  let startfehler = $state<string | null>(null);
  let startet = $state(false);
  let ohneSchluessel = $state(false);
  let runde = 0;

  // Scheitert schon das, sagt es der Start.
  onMount(() => void ladeKistand().then((s) => (ohneSchluessel = !!s && !s.schluessel)).catch(() => {}));

  async function lade(w: Kiwunsch) {
    // Nur die letzte Antwort zählt, eine ältere passt nicht mehr zum Regler.
    // Bis sie da ist, bleibt die alte Vorschau blass stehen.
    const meine = ++runde;
    laedt = true;
    ladefehler = null;
    try {
      const v = await ladeKivorschau(w);
      if (meine === runde) vorschau = v ?? null;
    } catch (f) {
      if (meine === runde) [vorschau, ladefehler] = [null, fehlertext(f)];
    } finally {
      if (meine === runde) laedt = false;
    }
  }
  $effect(() => {
    const g = gefragt;
    return untrack(() => {
      startfehler = null;
      if (!g) {
        runde++;
        [vorschau, ladefehler, laedt] = [null, null, false];
        zuletzt = "[]";
        return;
      }
      const w = JSON.parse(g) as Kiwunsch;
      const dies = JSON.stringify([w.text, w.bilder].filter(Boolean));
      const gleich = zuletzt === null || dies === zuletzt;
      zuletzt = dies;
      if (gleich) return void lade(w);
      // Beim Tippen und Anhaken erst, wenn die Finger ruhen: Die Vorschau liest
      // viele Artikel und öffnet jedes Bild.
      runde++;
      laedt = true;
      const warten = setTimeout(() => void lade(w), 500);
      return () => clearTimeout(warten);
    });
  });

  const titel = $derived(vorschau?.artikel.find((a) => a.kennung === auftrag.artikel)?.titel ?? (entwurf?.titel || artikeltitel || ""));

  let weg = false;
  onDestroy(() => (weg = true));
  /** Solange er startet, lässt er sich nicht aufhalten. Zu wäre dann nur das Fenster. */
  function schliesse() {
    if (!startet) onschliessen();
  }

  async function starte() {
    if (!vorschau || laedt || startet || fehlt) return;
    const [w, v, name] = [auftrag, vorschau, titel];
    startet = true;
    startfehler = null;
    const ende = meldeEnde(z, bereich, () => name);
    try {
      const id = await starteKiauftrag(w, v.abdruck);
      z.melde("Der Auftrag läuft. Du kannst weiterarbeiten.", { text: "Aufträge ansehen", tu: () => z.oeffneSeite(kiseite(bereich, "auftraege")) });
      ende.fuer(id);
      // Nur, was wirklich mitging. Neben einer Vorlage kann noch ein eigener Text liegen.
      if (w.text && gemerkt.get(merkname)?.trim() === w.text) gemerkt.delete(merkname);
      gemerkt.delete(wahlname);
      ongestartet?.();
      onschliessen();
    } catch (f) {
      ende.doch_nicht();
      startfehler = fehlertext(f);
      // Die Seite darunter kann inzwischen fort sein und der Dialog mit ihr.
      if (weg) z.melde(startfehler, undefined, "fehler");
      else void lade(w);
    } finally {
      startet = false;
    }
    if (startfehler) void fokus("[data-zuerst] button");
  }

  function zuDenAuftraegen() {
    onschliessen();
    z.oeffneSeite(kiseite(bereich, "auftraege"));
  }
  function zumSchluessel() {
    onschliessen();
    z.oeffneEinstellungen("ki");
  }
</script>

<div class="hintergrund" use:dialogfokus={schliesse}>
  <div class="fenster" class:gesperrt={!!vorschau?.hindernis} role="dialog" aria-modal="true" aria-labelledby="kiauftrag-titel" bind:this={fenster}>
    <h2 id="kiauftrag-titel">KI-Auftrag</h2>
    <p><strong>{ARTEN[auftrag.art]}</strong>{titel ? ` in „${titel}“` : ""}</p>
    {#if ersatz && waehlbare.length}<Hinweis art="warnung" ruhig>Das Profil dieses Auftrags gibt es nicht mehr, oder es kann ihn nicht mehr. Du kannst ihn einem anderen geben.</Hinweis>{/if}
    {#if (!fest || ersatz) && waehlbare.length}
      {#if waehlbare.length > 1 || ersatz}<Auswahl beschriftung="Profil" bind:wert={() => profilId, waehleProfil} moeglichkeiten={waehlbare.map((p) => ({ wert: p.id, anzeige: p.name }))} nebenbei />{/if}
      {#if profil && kann(profil).length > 1}<Auswahl beschriftung="Auftrag" bind:wert={() => art, waehleArt} moeglichkeiten={kann(profil).map((a) => ({ wert: a, anzeige: ARTEN[a] }))} nebenbei />{/if}
    {/if}
    {#if profilfehler}<Hinweis art="warnung">{profilfehler}</Hinweis>{/if}

    {#if mitStelle}
      {#if entwurf}
        <fieldset>
          <legend>Stelle im Artikel</legend>
          <div class="liste">
            {#if art === "eigener"}<label><input type="radio" name="kistelle" checked={!absatz} onchange={() => waehleStelle(null)} /> <span>Ganzer Artikel</span></label>{/if}
            {#each stellen as a, i (a.id ?? `ohne-${i}`)}
              <label class:aus={!a.id}>
                <input type="radio" name="kistelle" checked={!!a.id && a.id === absatz} disabled={!a.id} onchange={() => waehleStelle(a.id)} />
                <span>{anfangstext(a.text)} <span class="marke">{!a.id ? "Ohne Kennung" : offen(a) ? "offen" : "geheim"}</span></span>
              </label>
            {/each}
          </div>
          {#if stellen.some((a) => !a.id)}<p class="leise">Speichere den Artikel einmal im Editor, dann lassen sich auch Stellen ohne Kennung wählen.</p>{/if}
          {#if !stellen.length}<p>In diesem Artikel gibt es keine Stelle zum Bearbeiten.</p>{/if}
        </fieldset>
      {:else if stellenfehler}
        <Hinweis art="fehler">{stellenfehler}</Hinweis>
      {:else}
        <p role="status">Die Stellen werden geladen …</p>
      {/if}
    {/if}

    {#if mitBildern}
      {#if bildwahl?.length}
        <fieldset>
          <legend>{art === "eigener" ? "Bilder dazu" : "Bilder"} ({bilder.length} von höchstens {BILDER})</legend>
          <div class="liste bilder">
            {#each bildwahl as b (b.pfad)}
              {@const an = bilder.includes(b.pfad)}
              <label class:aus={!b.lesbar}>
                <input type="checkbox" checked={an} disabled={!b.lesbar || (!an && bilder.length >= BILDER)} onchange={(e) => nimmBild(b.pfad, e.currentTarget.checked)} />
                {#if b.lesbar}<img src={dateiUrl(b.datei, 240)} alt="" loading="lazy" />{/if}
                <span>{dateiname(b.pfad)}
                  {#if !b.lesbar}<span class="leise">Dieses Format kann die App nicht öffnen</span>{:else if b.beschrieben}<span class="marke">schon beschrieben</span>{/if}</span>
              </label>
            {/each}
          </div>
        </fieldset>
      {:else if bildfehler}
        <Hinweis art={art === "eigener" ? "warnung" : "fehler"}>Die Bilder lassen sich nicht laden. {bildfehler}</Hinweis>
      {:else if art === "bildbeschreibung"}
        <p role="status">{bildwahl ? "In diesem Artikel steht kein Bild." : "Die Bilder werden geladen …"}</p>
      {/if}
    {/if}

    {#if art === "eigener" && absatz && bilder.length}<p>Bilder gehen nur mit, wenn du den ganzen Artikel wählst.</p>{/if}

    {#if mitText}
      {#if art === "eigener" && passende.length && (!text.trim() || vorlage)}
        <div class="vorlage"><Auswahl beschriftung="Vorlage" bind:wert={() => vorlage?.id ?? "", (id) => schreibe(passende.find((v) => v.id === id)?.text ?? "")} moeglichkeiten={[{ wert: "", anzeige: "Keine" }, ...passende.map((v) => ({ wert: v.id, anzeige: v.name }))]} nebenbei /></div>
      {/if}
      <label class="feld">
        <span>{art === "bauauftrag" ? "Was ist dir an der App aufgefallen?" : art === "kreativ" ? "Dein Wunsch dazu, wenn du einen hast" : "Was soll Claude tun?"}</span>
        <textarea rows="4" value={text} readonly={startet} oninput={(e) => schreibe(e.currentTarget.value)}></textarea>
      </label>
      {#if art === "eigener" && vorlagenfehler}<Hinweis art="warnung">{vorlagenfehler}</Hinweis>{/if}
      {#if art === "eigener" && text.trim() && !vorlage}
        {#if vorlagenname === null}
          <div class="alsvorlage"><Knopf art="still" onclick={() => frageNachName(true)}>Als Vorlage speichern</Knopf></div>
        {:else}
          <form class="vorlagenname" onsubmit={(e) => (e.preventDefault(), void sichereVorlage())}>
            <Textfeld beschriftung="Name der Vorlage" bind:wert={vorlagenname} disabled={sichert} />
            <Knopf type="submit" disabled={sichert || !vorlagenname.trim()}>Vorlage speichern</Knopf>
            <Knopf art="still" disabled={sichert} onclick={() => frageNachName(false)}>Keine Vorlage</Knopf>
          </form>
        {/if}
      {/if}
    {/if}

    {#if anfang.artikel && art !== "korrektur"}
      <Regler beschriftung="Verwandte Artikel, höchstens" wert={verwandte ?? profil?.verwandte ?? VERWANDTE} min={0} max={VERWANDTE} onchange={(n) => (verwandte = n)} />
    {/if}
    {#if startfehler}<Hinweis art="fehler">{startfehler}</Hinweis>{/if}
    {#if ladefehler}<Hinweis art="fehler">{ladefehler}</Hinweis>{/if}
    {#if ohneSchluessel}
      <Hinweis art="warnung">Trage zuerst einen Schlüssel ein.</Hinweis>
      <div><Knopf onclick={zumSchluessel}>Zu Schlüssel und Kosten</Knopf></div>
    {/if}
    {#if vorschau}
      {@const v = vorschau}
      <div class="vorschau" class:alt={laedt} aria-busy={laedt}>
      {#if v.blick === "nur_offenes"}
        <p>Dieser Auftrag bekommt nur, was auch Spieler sehen dürfen.</p>
      {:else if auftrag.art === "eigener"}
        <p>Dieser Auftrag darf Geheimes sehen. {anfang.artikel ? "An offenen Stellen kann er deshalb nichts ändern. Wähle dafür eine offene Stelle als Ziel." : "Soll etwas in einem Artikel geändert werden, gib den Auftrag auf dessen Seite."}</p>
      {/if}
      {#if v.artikel.length || v.ausgelassen.length || v.entscheidungen}<Mitgeschickt titel="Diese Artikel gehen mit" artikel={v.artikel} ausgelassen={v.ausgelassen} entscheidungen={v.entscheidungen} />{/if}
      {#if v.zurueckgehalten.length}<Hinweis art="info" ruhig>{v.zurueckgehalten.length === 1 ? "Diese Entscheidung geht" : "Diese Entscheidungen gehen"} nicht mit, weil {v.beschaedigt || v.doppelt ? "die App nicht prüfen kann, ob etwas darin geheim ist" : "etwas darin nur in Geheimem steht"}: {v.zurueckgehalten.map((t) => `„${t}“`).join(", ")}</Hinweis>{/if}
      {#if v.unlesbar}<Hinweis art="warnung" ruhig>{mehrzahl(v.unlesbar, "Entscheidung in deinem Archiv lässt", "Entscheidungen in deinem Archiv lassen")} sich nicht lesen und {v.unlesbar === 1 ? "geht" : "gehen"} nicht mit. Nennt dein Text etwas Geheimes daraus, merkt die App es nicht.</Hinweis>{/if}
      {#if v.beschaedigt}<Hinweis art="warnung" ruhig>Mindestens {mehrzahl(v.beschaedigt, "Artikel deiner Welt lässt", "Artikel deiner Welt lassen")} sich nicht lesen. Nennt dein Text etwas Geheimes daraus, merkt die App es nicht.</Hinweis>{/if}
      {#if v.doppelt}<Hinweis art="warnung" ruhig>{mehrzahl(v.doppelt, "Datei deiner Welt hat", "Dateien deiner Welt haben")} dieselbe Kennung wie eine andere, etwa als Kopie. Die App zeigt davon immer nur eine. Nennt dein Text etwas Geheimes aus der anderen, merkt sie es nicht.</Hinweis>{/if}
      </div>
      <p class="leise" role="status">{laedt ? "Die Vorschau wird neu zusammengestellt …" : "Claude ändert keinen Artikel. Du bekommst einen Bericht."}</p>
    {/if}
    <div class="fuss">
      {#if fehlt}<p role="status">{fehlt}</p>{/if}
      {#if laedt && !vorschau}<p role="status">Die Vorschau wird zusammengestellt …</p>{/if}
      {#if vorschau}
        {@const v = vorschau}
        {#if v.laeuft_anderswo?.length}{@const a = v.laeuft_anderswo[0]}<div class="vorschau" class:alt={laedt}><Hinweis art="warnung">Derselbe Auftrag läuft schon auf einem anderen PC{a.geraet ? `: ${a.geraet}` : ""}. Er begann am {zeitpunkt(a.begonnen)}. Startest du ihn hier noch einmal, kostet er auch noch einmal.</Hinweis></div>{/if}
        {#if v.hindernis}<div class="vorschau" class:alt={laedt}><Hinweis art="warnung">{v.hindernis}</Hinweis></div>{/if}
        <p class="vorschau" class:alt={laedt} data-testid="kivorschau">
          Geht an {v.anbieter} ({modellname(v.modell)}): {v.artikel.length ? `${v.artikel.length} Artikel, davon ${v.mit_geheimem || "keiner"} mit Geheimem` : "kein Artikel"}{v.bilder ? `${v.artikel.length ? "," : ""} und ${mehrzahl(v.bilder, "Bild", "Bilder")}` : ""}, höchstens {inDollar(v.hoechstens)}{v.reaktion ? `, dazu höchstens ${inDollar(v.reaktion)} für die Reaktionen der Figur` : ""}.
        </p>
      {/if}
      <div class="knoepfe">
        <span class="links"><Knopf art="still" disabled={startet} onclick={zuDenAuftraegen}>Frühere Aufträge</Knopf></span>
        <span data-zuerst><Knopf art="still" disabled={startet} onclick={schliesse}>Abbrechen</Knopf></span>
        <Knopf art="haupt" onclick={starte} disabled={!vorschau || laedt || ohneSchluessel || !!vorschau.hindernis || startet}>{startet ? "Wird gestartet …" : "Starten"}</Knopf>
      </div>
    </div>
  </div>
</div>

<style>
  .hintergrund {
    position: fixed;
    inset: var(--testband) 0 0 0;
    z-index: 60;
    display: grid;
    place-items: center;
    padding: var(--abstand-4);
    background: color-mix(in srgb, var(--flaeche-0) 60%, transparent);
  }
  .fenster {
    width: min(40rem, 100%);
    max-height: 100%;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    padding: var(--abstand-5) var(--abstand-5) 0;
    /* Was Tab erreicht, soll nicht unter dem Fuß liegen. */
    scroll-padding-bottom: 9rem;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  /* Dann steht auch der Grund im Fuß. */
  .fenster.gesperrt {
    scroll-padding-bottom: 14rem;
  }
  /* Preis und „Starten“ bleiben stehen, auch wenn der Rest rollt. */
  .fuss {
    position: sticky;
    z-index: 1;
    bottom: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: 0 calc(-1 * var(--abstand-5));
    padding: var(--abstand-3) var(--abstand-5) var(--abstand-5);
    border-top: var(--rahmen) solid var(--rand);
    background: var(--flaeche-1);
  }
  .vorschau {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  .vorschau.alt {
    opacity: 0.5;
  }
  h2,
  p,
  fieldset {
    margin: 0;
  }
  h2 {
    font-family: var(--schrift-titel);
  }
  fieldset {
    min-width: 0;
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .liste {
    display: flex;
    flex-direction: column;
    max-height: 16rem;
    padding-right: var(--abstand-2);
    overflow: auto;
  }
  .liste label {
    display: flex;
    /* Sonst staucht die begrenzte Höhe die Zeilen, und der Text läuft ineinander. */
    flex: none;
    padding-block: var(--abstand-1);
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
    overflow-wrap: anywhere;
    cursor: pointer;
  }
  .liste input {
    flex: none;
    accent-color: var(--akzent);
  }
  .bilder {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(16rem, 100%), 1fr));
    gap: var(--abstand-2);
  }
  img {
    flex: none;
    width: 5rem;
    height: 5rem;
    object-fit: contain;
  }
  .liste .aus {
    color: var(--text-leise);
    cursor: default;
  }
  .marke {
    padding: 0 var(--abstand-2);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-3);
    font-size: var(--text-klein);
    white-space: nowrap;
  }
  form {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2);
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
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    justify-content: flex-end;
  }
  .links {
    margin-right: auto;
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
