<script lang="ts">
  // Der Inhalt der Lese-Ecke eines Arbeitsbereichs: Favoriten, eigene
  // Ordner, Notizen, Spitznamen und mehr, als Bausteine, die jeder selbst
  // anordnet (0.5.7). Dient auch für die große Lese-Ecke und die Startseite
  // des Wikis (`ort`).
  import Geheimtruhe from "./Geheimtruhe.svelte";
  import Reihenknoepfe from "./Reihenknoepfe.svelte";
  import { alsBaum, beginneZiehen, FAVORITEN, findeOrdner, kinder, legeArtikel, loeseOrdnerAuf, mitNeuemOrdner, nimmArtikel, reiheOrdner, ueberZiel } from "../lib/leseordner";
  import Knopf from "../design/Knopf.svelte";
  import Artikelwahl from "./Artikelwahl.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { dateiUrl, type Baustein, type Kurz, type LeseEcke, type Leseordner } from "../lib/kern";
  import { anordnung, ANZAHLEN, ARTEN, aufStandard, begrenzt, bekannt, fehlende, HOECHSTENS, istEigene, mitAnordnung, neuerBaustein, ohneBaustein, reiheBaustein, setzeBaustein, ziehe, type Bausteinart, type Ort } from "../lib/bausteine";
  import { lesbar } from "../lib/notiztext";
  import Auswahl from "../design/Auswahl.svelte";
  import Schalter from "../design/Schalter.svelte";
  import Artikelsammlung from "./Artikelsammlung.svelte";
  import Kachelraster from "./Kachelraster.svelte";
  import NeuFuerDich from "./NeuFuerDich.svelte";
  import Notiztext from "./Notiztext.svelte";
  import { geteilteSeite, hatNeues } from "../lib/teilen";
  import Ordnerzeichen from "./Ordnerzeichen.svelte";
  import Textverweis from "./Textverweis.svelte";
  import { ladeLeseecke, legeAb, leseecken, lesefolge, merkeAenderung, mitNotiz } from "../lib/leseecke.svelte";
  import { Notizfeld } from "../lib/notizfeld.svelte";
  import { artikelseite, leseeckenseite, praesentationsseite } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich, stufe = 3, zielordner, ort = "leseecke" }: { bereich: string; stufe?: 2 | 3; zielordner?: string; ort?: Ort } = $props();
  const z = holeZustand();
  // Aus der Seitenleiste: zum gewählten Ordner springen und ihn hervorheben.
  $effect(() => {
    if (!zielordner || !ecke) return;
    const el = document.querySelector(`[data-ordner="${CSS.escape(zielordner)}"]`);
    if (el instanceof HTMLElement) { el.scrollIntoView?.({ block: "start" }); el.focus?.(); }
  });

  $effect(() => {
    if (!leseecken[bereich]) ladeLeseecke(bereich).catch(() => {});
  });

  const ecke = $derived(leseecken[bereich]);
  const artikel = (k: string): Kurz | null => ecke?.artikel[k] ?? null;
  const favoriten = $derived(ecke?.favoriten ?? []);
  const ordner = $derived(ecke?.ordner ?? []);
  const notizen = $derived([...(ecke?.notiz ?? [])].sort((a, b) => b.geaendert.localeCompare(a.geaendert)));
  /** Notizen zu Folien stehen bei ihrer Präsentation (Schritt 11). */
  const PRAES = "praesentation:";
  /** Angeheftete Notizen stehen zusammen ganz oben (0.5.7). */
  const OBEN = ":oben";
  let notizsuche = $state("");
  const gruppe = (n: { artikel?: string; praesentation?: string }) => (n.praesentation ? PRAES + n.praesentation : (n.artikel ?? ""));
  /** Die Notizen nach Artikel oder Präsentation, das zuletzt Bedachte zuerst. */
  const notizgruppen = $derived.by(() => {
    const gruppen = new Map<string, typeof notizen>();
    const sucht = notizsuche.trim().toLocaleLowerCase("de");
    const passt = (n: (typeof notizen)[number]) => !sucht || [lesbar(n.text), artikel(n.artikel ?? "")?.titel ?? "", praesentationsname(n.praesentation ?? "") ?? ""].some((t) => t.toLocaleLowerCase("de").includes(sucht));
    for (const n of notizen.filter(passt)) {
      const g = n.oben ? OBEN : gruppe(n);
      gruppen.set(g, [...(gruppen.get(g) ?? []), n]);
    }
    return [...gruppen.entries()].sort((a, b) => Number(b[0] === OBEN) - Number(a[0] === OBEN));
  });
  const praesentationsname = (id: string) => ecke?.praesentationen?.[id] ?? null;
  function geheZuPraesentation(id: string, e: MouseEvent) {
    e.preventDefault();
    const seite = praesentationsseite(bereich, id);
    if (e.ctrlKey || e.button === 1) z.flaeche.oeffne(seite);
    else z.flaeche.zeige(seite);
  }
  const spitznamen = $derived(Object.entries(ecke?.spitznamen ?? {}));

  // ---------- Notizen direkt hier schreiben ----------
  const feld = new Notizfeld("Deine Notiz in der Lese-Ecke");

  function oeffneNotiz(id: string) {
    const n = notizen.find((x) => x.id === id);
    // Gespeichert wird vielleicht erst, wenn hier schon die nächste Seite steht.
    const welt = bereich;
    void feld.oeffne(id, { text: n?.text, fuerAdmin: n?.fuer_admin, artikel: n?.artikel ? artikel(n.artikel) : null }, (id) => {
      const neu = { id, artikel: feld.artikel?.kennung ?? "", text: feld.text, fuer_admin: feld.fuerAdmin, geaendert: new Date().toISOString() };
      return aendere(id ? "Notiz geändert" : "Notiz angelegt", (e) => mitNotiz(e, neu), undefined, welt);
    });
  }
  let neuerOrdner = $state("");
  let vorlaeufig = $state(false);

  const gehe = (k: string, e: MouseEvent, wo?: string) => {
    if (wo && wo !== FAVORITEN) lesefolge.ordner = { bereich, name: wo };
    zeige(artikelseite(bereich, k), e);
  };
  function zeige(s: string, e: MouseEvent) {
    e.preventDefault();
    if (e.ctrlKey || e.button === 1) z.flaeche.oeffne(s);
    else z.flaeche.zeige(s);
  }

  /** Liefert, ob das Speichern geklappt hat. */
  const aendere = (name: string, aendern: (e: LeseEcke) => LeseEcke, meldung?: string, welt = bereich) => merkeAenderung(z, welt, name, aendern, meldung);

  const loeseAuf = (o: Leseordner) =>
    aendere(`Ordner „${o.name}“ aufgelöst`, (e) => loeseOrdnerAuf(e, o.name), `Der Ordner „${o.name}“ ist aufgelöst.${o.in ? ` Was darin lag, liegt jetzt in „${o.in}“.` : ""} Strg+Z holt ihn zurück.`);
  const ohneNotiz = (id: string) => aendere("Notiz gelöscht", (e) => ({ ...e, notiz: (e.notiz ?? []).filter((n) => n.id !== id) }));
  const ohneSpitznamen = (k: string) =>
    aendere("Spitznamen entfernt", (e) => {
      const s = { ...(e.spitznamen ?? {}) };
      delete s[k];
      return { ...e, spitznamen: s };
    });

  const hefteAn = (id: string, oben: boolean) => aendere(oben ? "Notiz angeheftet" : "Notiz gelöst", (e) => ({ ...e, notiz: (e.notiz ?? []).map((n) => (n.id === id ? { ...n, oben } : n)) }));

  // ---------- Bausteine (0.5.7) ----------
  let richtet = $state(false);
  const eigene = $derived(istEigene(ecke, ort));
  const spieler = $derived(!!z.schutz?.spieler);
  // „Neu für dich“ gibt es nur für Spieler; die Spielleitung sieht den Baustein nicht.
  const bausteine = $derived(anordnung(ecke, ort).filter((b) => b.art !== "neu" || spieler));
  const ids = $derived(bausteine.map((b) => b.id));
  const freieOrdner = $derived(ordner.filter((o) => !bausteine.some((b) => b.art === "ordnerinhalt" && b.ordner === o.name)));
  const moeglich = $derived(fehlende(bausteine, spieler).filter((a) => a !== "ordnerinhalt" || freieOrdner.length > 0));
  const bausteinname = (b: Baustein) => b.titel || (b.art === "ordnerinhalt" ? (b.ordner ?? "Ordner") : bekannt(b.art) ? ARTEN[b.art].name : "Unbekannter Baustein");
  const ZAHLEN: Partial<Record<string, () => number>> = { favoriten: () => favoriten.length, ordner: () => ordner.length, notizen: () => notizen.length, spitznamen: () => spitznamen.length };
  const zahlVon = (b: Baustein) => ZAHLEN[b.art]?.() ?? (b.art === "ordnerinhalt" ? (findeOrdner(ordner, b.ordner ?? "")?.artikel.length ?? null) : null);
  const wertVon = (e: Event) => (e.currentTarget as HTMLSelectElement).value;
  const richte = (was: string, aendern: (b: Baustein[]) => Baustein[], meldung?: string) => void aendere(was, (e) => mitAnordnung(e, ort, aendern), meldung);
  const stelle = (b: Baustein, aenderung: Partial<Baustein>) => richte("Baustein geändert", setzeBaustein(b.id, aenderung));
  let dazu = $state("");
  function fuegeHinzu() {
    const [art, ...rest] = dazu.split(":");
    dazu = "";
    if (bekannt(art)) richte("Baustein hinzugefügt", (b) => [...b, neuerBaustein(art as Bausteinart, rest.join(":"))]);
  }
  let gezogen = $state<string | null>(null);
  function beginneBaustein(e: DragEvent, id: string) {
    gezogen = id;
    e.dataTransfer?.setData("text/plain", "");
    if (e.dataTransfer) e.dataTransfer.effectAllowed = "move";
  }
  function legeBaustein(e: DragEvent, auf: string) {
    if (!gezogen) return;
    e.preventDefault();
    richte("Baustein verschoben", ziehe(gezogen, auf));
    gezogen = null;
  }
  /** So viele Notizen, wie der Baustein zeigen soll, über alle Gruppen. */
  function begrenzteGruppen(gruppen: [string, typeof notizen][], b: Baustein): [string, typeof notizen][] {
    if (!b.anzahl || notizsuche.trim()) return gruppen;
    let rest = b.anzahl;
    return gruppen.flatMap(([k, l]): [string, typeof notizen][] => {
      const teil = l.slice(0, rest);
      rest -= teil.length;
      return teil.length ? [[k, teil]] : [];
    });
  }
  const titelbild = (o: Leseordner) => {
    const bild = o.titelbild && artikel(o.titelbild)?.bild;
    return bild ? dateiUrl(bild, 96) : null;
  };

  // ---------- Freier Text ----------
  const textfeld = new Notizfeld("Dein freier Text in der Lese-Ecke");
  let textkasten = $state<HTMLTextAreaElement | null>(null);
  let notizkasten = $state<HTMLTextAreaElement | null>(null);
  function schreibeText(b: Baustein) {
    const [welt, wo] = [bereich, ort];
    void textfeld.oeffne(b.id, { text: b.text }, (id) => aendere("Text geändert", (e) => mitAnordnung(e, wo, setzeBaustein(id, { text: textfeld.text })), undefined, welt));
  }

  function legeAn(e: SubmitEvent) {
    e.preventDefault();
    const name = neuerOrdner.trim();
    if (!name) return;
    if (findeOrdner(ordner, name)) return z.melde(`Einen Ordner „${name}“ gibt es schon. Jeder Name geht nur einmal.`);
    const v = vorlaeufig;
    neuerOrdner = "";
    void aendere(`Ordner „${name}“ angelegt`, (x) => mitNeuemOrdner(x, name, null, [], v));
  }
</script>

{#snippet verweis(k: string, wo?: string)}
  {@const a = artikel(k)}
  {#if a}
    <a href="#{artikelseite(bereich, k)}" onclick={(e) => gehe(k, e, wo)} onauxclick={(e) => e.button === 1 && gehe(k, e, wo)}>{a.titel}</a><Geheimtruhe artikel={a} />
  {:else}
    <span class="fehlt" title="Diesen Artikel gibt es nicht mehr">gelöschter Artikel</span>
  {/if}
{/snippet}

{#snippet zeichen(b: Baustein)}
  {@const o = b.art === "ordnerinhalt" ? findeOrdner(ordner, b.ordner ?? "") : null}
  {#if o}<Ordnerzeichen ordner={o} />{:else if bekannt(b.art)}<Zeichen name={ARTEN[b.art].zeichen} />{/if}
{/snippet}

{#snippet weg(beschriftung: string, aktion: () => void)}
  <button type="button" class="weg" aria-label={beschriftung} title={beschriftung} onclick={aktion}>×</button>
{/snippet}

{#snippet artikelliste(liste: string[], wo: string)}
  {@const fav = wo === FAVORITEN}
  <ul class="liste geordnet">
    {#each liste as k (k)}
      {@const titel = artikel(k)?.titel ?? "Artikel"}
      <li draggable="true" ondragstart={(e) => beginneZiehen(e, { bereich, artikel: k, von: wo })} ondragover={ueberZiel} ondrop={(e) => legeAb(z, bereich, e, wo, k)}>
        <span class="wer">{@render verweis(k, wo)}</span>
        {#if liste.length > 1}<span class="erst"><Reihenknoepfe {liste} eintrag={k} name={titel} onvor={(vor) => aendere("Reihenfolge geändert", (e) => legeArtikel(e, k, wo, wo, vor))} /></span>{/if}
        {@render weg(fav ? `${titel} nicht mehr merken` : `${titel} aus Ordner „${wo}“ entfernen`, () => aendere(fav ? "Nicht mehr gemerkt" : `Aus Ordner „${wo}“ entfernt`, (e) => nimmArtikel(e, k, wo)))}
      </li>
    {/each}
  </ul>
{/snippet}

{#snippet ordnerblock(o: Leseordner, tiefe: number)}
  {@const ziel = leseeckenseite(bereich, o.name)}
  {@const reihe = kinder(ordner, o.in ?? null).map((x) => x.name)}
  {@const darunter = alsBaum(ordner, o.name).length}
  <details class="ordner" open={tiefe === 0} draggable="true" ondragstart={(e) => beginneZiehen(e, { bereich, ordner: o.name })} ondragover={ueberZiel} ondrop={(e) => legeAb(z, bereich, e, o.name)}>
    <summary>
      <span class="winkel" aria-hidden="true">▸</span>
      {#if titelbild(o)}<img class="titelbild" src={titelbild(o)} alt="" loading="lazy" />{/if}
      <Ordnerzeichen ordner={o} />
      <a class="ordnername" href="#{ziel}" draggable="false" onclick={(e) => zeige(ziel, e)} onauxclick={(e) => e.button === 1 && zeige(ziel, e)}>{o.name}</a>
      <span class="leise klein">{o.artikel.length === 1 ? "1 Artikel" : `${o.artikel.length} Artikel`}{darunter ? ` · ${darunter === 1 ? "1 Unterordner" : `${darunter} Unterordner`}` : ""}{o.voruebergehend ? " · vorübergehend" : ""}</span>
      {#if reihe.length > 1}<span class="erst"><Reihenknoepfe liste={reihe} eintrag={o.name} name={`Ordner ${o.name}`} onvor={(vor) => aendere("Reihenfolge geändert", (e) => reiheOrdner(e, o.name, vor))} /></span>{/if}
    </summary>
    {#if o.beschreibung}<p class="leise klein">{o.beschreibung}</p>{/if}
    {@render artikelliste(o.artikel, o.name)}
    {#each kinder(ordner, o.name) as u (u.name)}{@render ordnerblock(u, tiefe + 1)}{/each}
    <div class="knoepfe">
      <Knopf art="still" onclick={(e: MouseEvent) => zeige(ziel, e)}>Ordner öffnen</Knopf>
      <Knopf art="still" onclick={() => loeseAuf(o)}>Ordner auflösen</Knopf>
    </div>
  </details>
{/snippet}

{#snippet gemerkt(liste: string[], wo: string, b: Baustein)}
  {@const teil = begrenzt(liste, b)}
  {#if b.darstellung === "klein" || b.darstellung === "gross"}
    <Kachelraster {bereich} artikel={begrenzt(liste.flatMap((k) => artikel(k) ?? []), b)} gross={b.darstellung === "gross"} />
  {:else}
    {@render artikelliste(teil, wo)}
  {/if}
  {#if teil.length < liste.length}<p class="leise klein">{liste.length - teil.length} weitere{#if wo !== FAVORITEN}, <a href="#{leseeckenseite(bereich, wo)}" onclick={(e) => zeige(leseeckenseite(bereich, wo), e)}>Ordner öffnen</a>{/if}</p>{/if}
{/snippet}

{#snippet inhalt(b: Baustein)}
  {#if b.art === "favoriten"}
      {#if favoriten.length === 0}<p class="leise klein">Mit „Merken“ oben in einem Artikel landet er hier.</p>{/if}
      {@render gemerkt(favoriten, FAVORITEN, b)}
  {:else if b.art === "ordner"}
      {#if ordner.length === 0}<p class="leise klein">Noch keine. Leg unten einen an; Artikel kommen auf seiner Seite hinein, mit „Merken“ oder über die drei Punkte einer Kachel.</p>{/if}
      {#each kinder(ordner) as o (o.name)}{@render ordnerblock(o, 0)}{/each}
      <form class="neu" onsubmit={legeAn}>
        <input bind:value={neuerOrdner} aria-label="Name des neuen Ordners" placeholder="Neuer Ordner" />
        <label class="haken klein"><input type="checkbox" bind:checked={vorlaeufig} /> vorübergehend</label>
        <Knopf art="neben" type="submit" disabled={!neuerOrdner.trim()}><Zeichen name="plus" /> Anlegen</Knopf>
      </form>
  {:else if b.art === "ordnerinhalt"}
    {@const o = findeOrdner(ordner, b.ordner ?? "")}
    {#if !o}
      <p class="leise klein">Den Ordner „{b.ordner}“ gibt es nicht mehr. Unter „Einrichten“ kannst du den Baustein entfernen.</p>
    {:else}
      {#if o.beschreibung}<p class="leise klein">{o.beschreibung}</p>{/if}
      {#if o.artikel.length === 0}<p class="leise klein">Hier liegt noch kein Artikel.</p>{/if}
      {@render gemerkt(o.artikel, o.name, b)}
    {/if}
  {:else if b.art === "notizen"}
      {#if notizen.length === 0 && feld.offen !== "neu"}<p class="leise klein">Schreib hier eine Notiz, frei oder zu einem Artikel. Unten in jedem Artikel geht es auch.</p>{/if}
      {#snippet notizfeld()}
        <form class="notizform" onsubmit={(ev) => (ev.preventDefault(), void feld.speichere())}>
          <textarea bind:value={feld.text} bind:this={notizkasten} readonly={feld.speichert} rows="4" aria-label="Text der Notiz" placeholder="Deine Notiz …"></textarea>
          <Textverweis {bereich} feld={notizkasten} text={feld.text} ontext={(t) => (feld.text = t)} />
          <div class="notizartikel">
            {#if feld.artikel}
              <span class="klein">Zu <strong>{feld.artikel.titel}</strong></span>
              <Knopf art="still" onclick={() => (feld.artikel = null)}>Ohne Artikel</Knopf>
            {:else}
              <Artikelwahl {bereich} beschriftung="Zu welchem Artikel (freiwillig)" platzhalter="Artikel wählen (freiwillig) …" onwahl={(a) => (feld.artikel = a)} />
            {/if}
          </div>
          {#if z.schutz?.spieler}<label class="haken klein"><input type="checkbox" checked={!feld.fuerAdmin} onchange={(e) => (feld.fuerAdmin = !e.currentTarget.checked)} /> Nur für mich</label>{/if}
          <div class="knoepfe">
            <Knopf art="haupt" type="submit" disabled={!feld.text.trim() || feld.speichert}>Speichern</Knopf>
            <Knopf art="still" onclick={() => feld.schliesse()}>Abbrechen</Knopf>
          </div>
        </form>
      {/snippet}
      {#if feld.offen === "neu"}
        {@render notizfeld()}
      {:else}
        <div class="knoepfe"><Knopf art="neben" onclick={() => oeffneNotiz("neu")}><Zeichen name="plus" /> Neue Notiz</Knopf></div>
      {/if}
      {#if notizen.length > 3}<input type="search" bind:value={notizsuche} aria-label="Notizen durchsuchen" placeholder="Notizen durchsuchen …" />{/if}
      {#if notizsuche.trim() && notizgruppen.length === 0}<p class="leise klein">Keine Notiz enthält „{notizsuche.trim()}“.</p>{/if}
      <ul class="notizen">
        {#each begrenzteGruppen(notizgruppen, b) as [k, liste] (k)}
          <li>
            <div class="notizkopf">
              <strong>
                {#if k.startsWith(PRAES)}
                  {@const id = k.slice(PRAES.length)}
                  {#if praesentationsname(id)}
                    Präsentation <a href="#{praesentationsseite(bereich, id)}" onclick={(e) => geheZuPraesentation(id, e)} onauxclick={(e) => e.button === 1 && geheZuPraesentation(id, e)}>{praesentationsname(id)}</a>
                  {:else}<span class="fehlt" title="Diese Präsentation gibt es nicht mehr oder sie ist nicht mehr für dich freigegeben">Präsentation, die fehlt</span>{/if}
                {:else if k === OBEN}Angeheftet{:else if k}{@render verweis(k)}{:else}Freie Notizen{/if}
              </strong>
              <span class="leise klein">· {liste.length}</span>
            </div>
            <ul class="gruppe">
              {#each liste as n (n.id)}
                <li>
                  {#if feld.offen === n.id}
                    {@render notizfeld()}
                  {:else}
                  <p class="notiztext">{#if n.praesentation && n.folie != null}<span class="folie leise klein">Folie {n.folie + 1}:</span> {/if}<Notiztext {bereich} text={n.text} artikel={ecke?.artikel} /></p>
                  {/if}
                  <div class="notizkopf leise klein">
                    {#if k === OBEN && n.artikel}{@render verweis(n.artikel)}{:else if k === OBEN && n.praesentation}{praesentationsname(n.praesentation) ?? "Präsentation, die fehlt"}{/if}
                    {new Date(n.geaendert).toLocaleDateString("de-DE")}{n.fuer_admin ? " · für den Admin einsehbar" : ""}
                    {#if feld.offen !== n.id}<button type="button" class="bearbeiten" onclick={() => oeffneNotiz(n.id)}>Bearbeiten</button>
                    <button type="button" class="bearbeiten" aria-pressed={!!n.oben} onclick={() => hefteAn(n.id, !n.oben)}>{n.oben ? "Lösen" : "Anheften"}</button>{/if}
                    {@render weg(n.praesentation ? `Notiz zur Präsentation ${praesentationsname(n.praesentation) ?? ""} löschen` : n.artikel ? `Notiz zu ${artikel(n.artikel)?.titel ?? "Artikel"} löschen` : "Freie Notiz löschen", () => ohneNotiz(n.id))}
                  </div>
                </li>
              {/each}
            </ul>
          </li>
        {/each}
      </ul>
  {:else if b.art === "spitznamen"}
      {#if spitznamen.length === 0}<p class="leise klein">Eigene Spitznamen findet die Suche wie Titel. In Texten werden sie nicht verlinkt.</p>{/if}
      <ul class="liste">
        {#each begrenzt(spitznamen, b) as [k, namen] (k)}<li>{namen.join(", ")} <span class="leise" aria-hidden="true">→</span> {@render verweis(k)} {@render weg(`Spitznamen für ${artikel(k)?.titel ?? "Artikel"} entfernen`, () => ohneSpitznamen(k))}</li>{/each}
      </ul>
  {:else if b.art === "zuletzt" || b.art === "oft"}
    <Artikelsammlung {bereich} baustein={b} />
  {:else if b.art === "neu"}
    <NeuFuerDich {bereich} />
  {:else if b.art === "text"}
    {#if textfeld.offen === b.id}
      <form class="notizform" onsubmit={(ev) => (ev.preventDefault(), void textfeld.speichere())}>
        <textarea bind:value={textfeld.text} bind:this={textkasten} readonly={textfeld.speichert} rows="6" maxlength="4000" aria-label="Freier Text" placeholder="Dein Text …"></textarea>
        <Textverweis {bereich} feld={textkasten} text={textfeld.text} ontext={(t) => (textfeld.text = t)} />
        <div class="knoepfe">
          <Knopf art="haupt" type="submit" disabled={!textfeld.text.trim() || textfeld.speichert}>Speichern</Knopf>
          <Knopf art="still" onclick={() => textfeld.schliesse()}>Abbrechen</Knopf>
        </div>
      </form>
    {:else}
      {#if b.text}<p class="notiztext"><Notiztext {bereich} text={b.text} artikel={ecke?.artikel} /></p>{/if}
      <div class="knoepfe"><Knopf art="still" onclick={() => schreibeText(b)}><Zeichen name="stift" /> {b.text ? "Text bearbeiten" : "Text schreiben"}</Knopf></div>
    {/if}
  {:else}
    <p class="leise klein">Diesen Baustein kennt diese Version der App noch nicht. Er bleibt erhalten.</p>
  {/if}
{/snippet}

{#snippet einstellen(b: Baustein, name: string)}
  {@const a = bekannt(b.art) ? ARTEN[b.art] : null}
  <div class="einstellen">
    <span class="reihe">
      <Reihenknoepfe liste={ids} eintrag={b.id} {name} onvor={(vor) => richte("Baustein verschoben", reiheBaustein(b.id, vor))} />
      <Auswahl beschriftung="Breite" nebenbei wert={b.breite === "ganz" ? "ganz" : ""} onchange={(e) => stelle(b, { breite: wertVon(e) })} moeglichkeiten={[{ wert: "", anzeige: "Halb" }, { wert: "ganz", anzeige: "Ganz" }]} aria-label={`Breite von ${name}`} />
      {#if a?.kacheln}<Auswahl beschriftung="Ansicht" nebenbei wert={b.darstellung ?? ""} onchange={(e) => stelle(b, { darstellung: wertVon(e) })} moeglichkeiten={[{ wert: "", anzeige: "Liste" }, { wert: "klein", anzeige: "Kleine Kacheln" }, { wert: "gross", anzeige: "Große Kacheln" }]} aria-label={`Ansicht von ${name}`} />{/if}
      {#if a?.anzahl}<Auswahl beschriftung="Einträge" nebenbei wert={String(b.anzahl ?? 0)} onchange={(e) => stelle(b, { anzahl: Number(wertVon(e)) })} moeglichkeiten={ANZAHLEN.map((n) => ({ wert: String(n), anzeige: n ? String(n) : "Alle" }))} aria-label={`Einträge in ${name}`} />{/if}
    </span>
    <span class="reihe">
      <input class="titelfeld" value={b.titel ?? ""} maxlength="80" aria-label={`Eigene Überschrift für ${name}`} placeholder="Eigene Überschrift" onchange={(e) => stelle(b, { titel: e.currentTarget.value })} />
      <Knopf art="still" aria-label={`${name} ausblenden`} onclick={() => richte("Baustein ausgeblendet", ohneBaustein(b.id), "Der Baustein ist ausgeblendet. Sein Inhalt bleibt, und du kannst ihn oben wieder hinzufügen.")}>Ausblenden</Knopf>
    </span>
    {#if b.art === "neu" && z.menue?.einstellung}
      <Schalter beschriftung="Im Hauptmenü ausblenden" an={!!z.menue.einstellung.neu_nur_leseecke} onchange={(an) => z.menue && z.speichereMenue({ ...z.menue.einstellung, neu_nur_leseecke: an })} />
    {/if}
  </div>
{/snippet}

{#if !ecke}
  {#if ort === "leseecke"}<p class="leise">Lädt …</p>{/if}
{:else}
  <div class="leiste">
    {#if richtet}
      {#if moeglich.length}
        <Auswahl
          beschriftung="Baustein hinzufügen"
          bind:wert={dazu}
          onchange={fuegeHinzu}
          moeglichkeiten={[{ wert: "", anzeige: "Bitte wählen …" }, ...moeglich.flatMap((a) => (a === "ordnerinhalt" ? freieOrdner.map((o) => ({ wert: `ordnerinhalt:${o.name}`, anzeige: `Ordner „${o.name}“` })) : [{ wert: a, anzeige: ARTEN[a].name }]))]}
        />
      {:else}<p class="leise klein">Mehr als {HOECHSTENS} Bausteine gehen nicht.</p>{/if}
      <Knopf art="still" disabled={!eigene} onclick={() => aendere("Anordnung auf Standard gesetzt", (e) => aufStandard(e, ort), "Die Anordnung ist wieder die übliche. Notizen, Ordner und Favoriten sind unverändert. Strg+Z nimmt es zurück.")}>Auf Standard setzen</Knopf>
      <Knopf art="haupt" onclick={() => (richtet = false)}>Fertig</Knopf>
      <p class="leise klein ganz">Zieh Bausteine an ihren Platz oder nimm die Pfeile. Jede Änderung gilt sofort.</p>
    {:else}
      <Knopf art="still" onclick={() => (richtet = true)}><Zeichen name="raster" /> {ort === "start" ? (bausteine.length ? "Bausteine einrichten" : "Eigene Bausteine hinzufügen") : "Einrichten"}</Knopf>
    {/if}
  </div>
  {#if ort === "leseecke" && ecke?.geteilt?.length}
    <section class="geteilt" aria-label="Von der Spielleitung">
      <h3>Von der Spielleitung</h3>
      <ul>
        {#each ecke.geteilt as g (g.name)}
          {@const ziel = leseeckenseite(bereich, geteilteSeite(g.name))}
          <li><Ordnerzeichen ordner={g} /> <a href="#{ziel}" onclick={(e) => zeige(ziel, e)} onauxclick={(e) => e.button === 1 && zeige(ziel, e)}>{g.name}</a> <span class="leise klein">{g.artikel.length === 1 ? "1 Artikel" : `${g.artikel.length} Artikel`}{hatNeues(bereich, g) ? " · Neu" : ""}</span></li>
        {/each}
      </ul>
    </section>
  {/if}
  <div class="behaelter">
  <div class="ecke" class:eigene={eigene || richtet}>
    {#each bausteine as b (b.id)}
      {@const name = bausteinname(b)}
      {@const wo = b.art === "favoriten" ? ":favoriten" : b.art === "notizen" ? ":notizen" : undefined}
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
      <section
        class:ganz={b.breite === "ganz"}
        class:richtet
        class:gezogen={gezogen === b.id}
        data-ordner={wo}
        data-baustein={b.art}
        aria-label={name}
        tabindex="-1"
        draggable={richtet}
        ondragstart={(e) => richtet && beginneBaustein(e, b.id)}
        ondragend={() => (gezogen = null)}
        ondragover={(e) => gezogen && gezogen !== b.id && e.preventDefault()}
        ondrop={(e) => legeBaustein(e, b.id)}
      >
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div class="kopf" ondragover={(e) => b.art === "ordner" && !richtet && ueberZiel(e)} ondrop={(e) => b.art === "ordner" && !richtet && legeAb(z, bereich, e, null)}>
          <svelte:element this={`h${stufe}`}>{@render zeichen(b)} {#if b.art === "ordnerinhalt" && !b.titel && !richtet}<a href="#{leseeckenseite(bereich, b.ordner)}" onclick={(e) => zeige(leseeckenseite(bereich, b.ordner), e)}>{name}</a>{:else}{name}{/if} {#if zahlVon(b) !== null}<span class="zahl">· {zahlVon(b)}</span>{/if}</svelte:element>
          {#if eigene && !richtet}<button type="button" class="weg klappe" aria-expanded={!b.zu} aria-label={`${name} ${b.zu ? "aufklappen" : "einklappen"}`} title={b.zu ? "Aufklappen" : "Einklappen"} onclick={() => stelle(b, { zu: !b.zu })}><span class="winkel" class:offen={!b.zu} aria-hidden="true">▸</span></button>{/if}
        </div>
        {#if richtet}
          {@render einstellen(b, name)}
          <div class="vorschau" inert>{@render inhalt(b)}</div>
        {:else if !b.zu}
          {@render inhalt(b)}
        {/if}
      </section>
    {/each}
  </div>
  </div>
{/if}

<style>
  .geteilt {
    margin-bottom: var(--abstand-4);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
  }
  .geteilt h3 {
    margin: 0 0 var(--abstand-2);
  }
  .geteilt ul {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .geteilt li {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
  }
  .ecke {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(18rem, 1fr));
    gap: var(--abstand-5);
    align-items: start;
  }
  .behaelter {
    container: leseecke / inline-size;
  }
  /* Eine eigene Anordnung steht in zwei festen Spalten, im schmalen Fenster in einer. */
  .ecke.eigene {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  .eigene > .ganz {
    grid-column: 1 / -1;
  }
  @container leseecke (max-width: 40rem) {
    .ecke.eigene {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  .leiste,
  .einstellen,
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-3);
    align-items: center;
  }
  .leiste {
    justify-content: flex-end;
  }
  .leiste .ganz {
    flex-basis: 100%;
  }
  .kopf {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-2);
  }
  .klappe .winkel {
    display: inline-block;
  }
  .klappe .offen {
    transform: rotate(90deg);
  }
  section.richtet {
    padding: var(--abstand-3);
    border: var(--rahmen) dashed var(--rand);
    border-radius: var(--ecke-2);
    cursor: grab;
  }
  section.gezogen {
    opacity: 0.5;
  }
  .vorschau {
    max-height: 9rem;
    overflow: hidden;
    opacity: 0.6;
    mask-image: linear-gradient(black 60%, transparent);
  }
  .titelfeld {
    flex: 1;
    min-width: 10rem;
  }
  .titelbild {
    width: 2.2rem;
    height: 2.2rem;
    object-fit: cover;
    border-radius: var(--ecke-1);
  }
  section {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  h2,
  h3 {
    display: flex;
    gap: var(--abstand-2);
    align-items: center;
    margin: 0;
    font-family: var(--schrift-titel);
  }
  .zahl {
    font-family: var(--schrift-text);
    font-size: var(--text-normal);
    font-weight: 400;
    color: var(--text-leise);
  }
  p {
    margin: 0;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .liste li,
  .notizkopf {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: center;
  }
  .notizen {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  .gruppe {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin-top: var(--abstand-1);
    padding-left: var(--abstand-3);
    border-left: var(--rahmen) solid var(--rand);
  }
  .notizform {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin-bottom: var(--abstand-2);
  }
  .notizform textarea {
    width: 100%;
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    resize: vertical;
  }
  .notizartikel {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  .notizartikel :global(.wahl) {
    flex: 1;
  }
  .bearbeiten {
    padding: 0 var(--abstand-1);
    border: 0;
    background: none;
    color: var(--akzent-text);
    font: inherit;
    text-decoration: underline;
    cursor: pointer;
  }
  .notiztext {
    white-space: pre-wrap;
    color: var(--text);
  }
  .ordner {
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .ordner .ordner {
    margin-top: var(--abstand-2);
  }
  .ordnername {
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  summary .leise {
    white-space: nowrap;
  }
  summary .erst {
    margin-left: auto;
  }
  .winkel {
    flex: none;
    transition: transform var(--tempo);
  }
  .ordner[open] > summary .winkel {
    transform: rotate(90deg);
  }
  .geordnet li {
    flex-wrap: nowrap;
  }
  .wer {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  /* Die Pfeile zum Umordnen stehen erst da, wenn man sie braucht. */
  .erst {
    opacity: 0;
  }
  li:hover > .erst,
  summary:hover > .erst,
  .erst:focus-within {
    opacity: 1;
  }
  .ordner summary {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: baseline;
    cursor: pointer;
  }
  .knoepfe,
  .neu {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: center;
    margin-top: var(--abstand-2);
  }
  .weg {
    min-width: 1.6rem;
    min-height: 1.6rem;
    border: 0;
    border-radius: var(--ecke-rund);
    background: none;
    color: var(--text-leise);
    cursor: pointer;
  }
  .weg:hover {
    background: var(--flaeche-2);
  }
  input:not([type="checkbox"]) {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .haken {
    display: inline-flex;
    gap: var(--abstand-1);
    align-items: center;
  }
  .fehlt {
    color: var(--text-leise);
    font-style: italic;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
