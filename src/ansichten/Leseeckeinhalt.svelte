<script lang="ts">
  // Der Inhalt der Lese-Ecke eines Arbeitsbereichs: Favoriten, eigene
  // Ordner, Notizen, Spitznamen und der Platz für Pinnwände. Dient für die
  // Lese-Ecke eines Arbeitsbereichs und für die große Lese-Ecke.
  import Leerbild from "../design/Leerbild.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Artikelwahl from "./Artikelwahl.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { fehlertext, type Kurz, type LeseEcke, type Leseordner } from "../lib/kern";
  import { aendereLeseecke, ladeLeseecke, leseecken, setzeLeseecke } from "../lib/leseecke.svelte";
  import { artikelseite, praesentationsseite } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich, stufe = 3, zielordner }: { bereich: string; stufe?: 2 | 3; zielordner?: string } = $props();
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
  const gruppe = (n: { artikel: string; praesentation?: string }) => (n.praesentation ? PRAES + n.praesentation : n.artikel);
  /** Die Notizen nach Artikel oder Präsentation, das zuletzt Bedachte zuerst. */
  const notizgruppen = $derived.by(() => {
    const gruppen = new Map<string, typeof notizen>();
    for (const n of notizen) gruppen.set(gruppe(n), [...(gruppen.get(gruppe(n)) ?? []), n]);
    return [...gruppen.entries()];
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
  /** Welche Notiz gerade offen ist: "neu", eine Kennung oder keine. */
  let offen = $state<string | null>(null);
  let notizText = $state("");
  let notizArtikel = $state<Kurz | null>(null);
  let fuerAdmin = $state(false);

  function oeffneNotiz(id: string) {
    const n = notizen.find((x) => x.id === id);
    offen = id;
    notizText = n?.text ?? "";
    notizArtikel = n?.artikel ? (artikel(n.artikel) ?? null) : null;
    fuerAdmin = n?.fuer_admin ?? false;
  }

  function speichereNotiz(ev: SubmitEvent) {
    ev.preventDefault();
    const id = offen === "neu" ? "" : (offen ?? "");
    offen = null;
    if (!notizText.trim()) return;
    const neu = { id, artikel: notizArtikel?.kennung ?? "", text: notizText, fuer_admin: fuerAdmin, geaendert: new Date().toISOString() };
    void aendere(id ? "Notiz geändert" : "Notiz angelegt", (e) => {
      const alle = e.notiz ?? [];
      return { ...e, notiz: id ? alle.map((n) => (n.id === id ? { ...n, ...neu, geaendert: n.geaendert } : n)) : [...alle, neu] };
    });
  }
  let neuerOrdner = $state("");
  let vorlaeufig = $state(false);

  function gehe(k: string, e: MouseEvent) {
    e.preventDefault();
    const s = artikelseite(bereich, k);
    if (e.ctrlKey || e.button === 1) z.flaeche.oeffne(s);
    else z.flaeche.zeige(s);
  }

  async function aendere(name: string, aendern: (e: LeseEcke) => LeseEcke, meldung?: string) {
    try {
      const vorher = await aendereLeseecke(bereich, aendern);
      z.verlauf.merke({ name, zurueck: () => setzeLeseecke(bereich, vorher), wieder: () => aendereLeseecke(bereich, aendern).then(() => {}) });
      if (meldung) z.melde(meldung);
    } catch (f) {
      z.melde(`Die Lese-Ecke ließ sich nicht speichern: ${fehlertext(f)}`);
    }
  }

  const ohneFavorit = (k: string) => aendere("Nicht mehr gemerkt", (e) => ({ ...e, favoriten: (e.favoriten ?? []).filter((x) => x !== k) }));
  const ausOrdner = (o: Leseordner, k: string) =>
    aendere(`Aus Ordner „${o.name}“ entfernt`, (e) => ({ ...e, ordner: (e.ordner ?? []).map((x) => (x.name === o.name ? { ...x, artikel: x.artikel.filter((a) => a !== k) } : x)) }));
  const loeseAuf = (o: Leseordner) =>
    aendere(`Ordner „${o.name}“ aufgelöst`, (e) => ({ ...e, ordner: (e.ordner ?? []).filter((x) => x.name !== o.name) }), `Der Ordner „${o.name}“ ist aufgelöst. Strg+Z holt ihn zurück.`);
  const schalteVorlaeufig = (o: Leseordner) =>
    aendere("Ordner geändert", (e) => ({ ...e, ordner: (e.ordner ?? []).map((x) => (x.name === o.name ? { ...x, voruebergehend: !x.voruebergehend } : x)) }));
  const ohneNotiz = (id: string) => aendere("Notiz gelöscht", (e) => ({ ...e, notiz: (e.notiz ?? []).filter((n) => n.id !== id) }));
  const ohneSpitznamen = (k: string) =>
    aendere("Spitznamen entfernt", (e) => {
      const s = { ...(e.spitznamen ?? {}) };
      delete s[k];
      return { ...e, spitznamen: s };
    });

  /** 0.4.2: Artikel direkt im Ordner suchen und hineinlegen. */
  const inOrdner = (o: Leseordner, a: Kurz) =>
    aendere(`In Ordner „${o.name}“ gelegt`, (e) => ({ ...e, ordner: (e.ordner ?? []).map((x) => (x.name === o.name ? { ...x, artikel: [...x.artikel.filter((k) => k !== a.kennung), a.kennung] } : x)) }));

  function legeAn(e: SubmitEvent) {
    e.preventDefault();
    const name = neuerOrdner.trim();
    if (!name) return;
    const v = vorlaeufig;
    neuerOrdner = "";
    void aendere(`Ordner „${name}“ angelegt`, (x) => ({ ...x, ordner: [...(x.ordner ?? []), { name, voruebergehend: v, artikel: [] }] }));
  }
</script>

{#snippet verweis(k: string)}
  {@const a = artikel(k)}
  {#if a}
    <a href="#{artikelseite(bereich, k)}" onclick={(e) => gehe(k, e)} onauxclick={(e) => e.button === 1 && gehe(k, e)}>{a.titel}</a>
  {:else}
    <span class="fehlt" title="Diesen Artikel gibt es nicht mehr">gelöschter Artikel</span>
  {/if}
{/snippet}

{#snippet weg(beschriftung: string, aktion: () => void)}
  <button type="button" class="weg" aria-label={beschriftung} title={beschriftung} onclick={aktion}>×</button>
{/snippet}

{#if !ecke}
  <p class="leise">Lädt …</p>
{:else}
  <div class="ecke">
    <section data-ordner=":favoriten" tabindex="-1">
      <svelte:element this={`h${stufe}`}><Zeichen name="stern" /> Favoriten <span class="zahl">· {favoriten.length}</span></svelte:element>
      {#if favoriten.length === 0}<p class="leise klein">Mit „Merken“ oben in einem Artikel landet er hier.</p>{/if}
      <ul class="liste">
        {#each favoriten as k (k)}<li>{@render verweis(k)} {@render weg(`${artikel(k)?.titel ?? "Artikel"} nicht mehr merken`, () => ohneFavorit(k))}</li>{/each}
      </ul>
    </section>

    <section>
      <svelte:element this={`h${stufe}`}><Zeichen name="buch" /> Ordner <span class="zahl">· {ordner.length}</span></svelte:element>
      {#if ordner.length === 0}<p class="leise klein">Noch keine. Leg unten einen an; Artikel suchst du dann direkt im Ordner oder legst sie mit „Merken“ hinein.</p>{/if}
      {#each ordner as o (o.name)}
        <details class="ordner" open data-ordner={o.name} class:ziel={o.name === zielordner} tabindex="-1">
          <summary>
            <strong>{o.name}</strong>
            <span class="leise klein">{o.artikel.length === 1 ? "1 Artikel" : `${o.artikel.length} Artikel`}{o.voruebergehend ? " · vorübergehend" : ""}</span>
          </summary>
          <div class="hinein"><Artikelwahl {bereich} beschriftung={`Artikel in Ordner „${o.name}“ legen`} platzhalter="Artikel suchen und hineinlegen …" ohne={o.artikel} ohneText="liegt schon darin" onwahl={(a) => inOrdner(o, a)} /></div>
          {#if o.artikel.length === 0}
            <Leerbild bild="ordner"><p class="leise klein">Dieser Ordner ist noch leer. Such oben einen Artikel und leg ihn hinein.</p></Leerbild>
          {/if}
          <ul class="liste">
            {#each o.artikel as k (k)}<li>{@render verweis(k)} {@render weg(`${artikel(k)?.titel ?? "Artikel"} aus Ordner „${o.name}“ entfernen`, () => ausOrdner(o, k))}</li>{/each}
          </ul>
          <div class="knoepfe">
            <Knopf art="still" onclick={() => schalteVorlaeufig(o)}>{o.voruebergehend ? "Dauerhaft behalten" : "Als vorübergehend markieren"}</Knopf>
            <Knopf art="still" onclick={() => loeseAuf(o)}>Ordner auflösen</Knopf>
          </div>
        </details>
      {/each}
      <form class="neu" onsubmit={legeAn}>
        <input bind:value={neuerOrdner} aria-label="Name des neuen Ordners" placeholder="Neuer Ordner" />
        <label class="haken klein"><input type="checkbox" bind:checked={vorlaeufig} /> vorübergehend</label>
        <Knopf art="neben" type="submit" disabled={!neuerOrdner.trim()}><Zeichen name="plus" /> Anlegen</Knopf>
      </form>
    </section>

    <section data-ordner=":notizen" tabindex="-1">
      <svelte:element this={`h${stufe}`}><Zeichen name="stift" /> Notizen <span class="zahl">· {notizen.length}</span></svelte:element>
      {#if notizen.length === 0 && offen !== "neu"}<p class="leise klein">Schreib hier eine Notiz, frei oder zu einem Artikel. Unten in jedem Artikel geht es auch.</p>{/if}
      {#snippet notizfeld()}
        <form class="notizform" onsubmit={speichereNotiz}>
          <textarea bind:value={notizText} rows="4" aria-label="Text der Notiz" placeholder="Deine Notiz …"></textarea>
          <div class="notizartikel">
            {#if notizArtikel}
              <span class="klein">Zu <strong>{notizArtikel.titel}</strong></span>
              <Knopf art="still" onclick={() => (notizArtikel = null)}>Ohne Artikel</Knopf>
            {:else}
              <Artikelwahl {bereich} beschriftung="Zu welchem Artikel (freiwillig)" platzhalter="Artikel wählen (freiwillig) …" onwahl={(a) => (notizArtikel = a)} />
            {/if}
          </div>
          {#if z.schutz?.spieler}<label class="haken klein"><input type="checkbox" checked={!fuerAdmin} onchange={(e) => (fuerAdmin = !e.currentTarget.checked)} /> Nur für mich</label>{/if}
          <div class="knoepfe">
            <Knopf art="haupt" type="submit" disabled={!notizText.trim()}>Speichern</Knopf>
            <Knopf art="still" onclick={() => (offen = null)}>Abbrechen</Knopf>
          </div>
        </form>
      {/snippet}
      {#if offen === "neu"}
        {@render notizfeld()}
      {:else}
        <div class="knoepfe"><Knopf art="neben" onclick={() => ((notizArtikel = null), oeffneNotiz("neu"))}><Zeichen name="plus" /> Neue Notiz</Knopf></div>
      {/if}
      <ul class="notizen">
        {#each notizgruppen as [k, liste] (k)}
          <li>
            <div class="notizkopf">
              <strong>
                {#if k.startsWith(PRAES)}
                  {@const id = k.slice(PRAES.length)}
                  {#if praesentationsname(id)}
                    Präsentation <a href="#{praesentationsseite(bereich, id)}" onclick={(e) => geheZuPraesentation(id, e)} onauxclick={(e) => e.button === 1 && geheZuPraesentation(id, e)}>{praesentationsname(id)}</a>
                  {:else}<span class="fehlt" title="Diese Präsentation gibt es nicht mehr oder sie ist nicht mehr für dich freigegeben">Präsentation, die fehlt</span>{/if}
                {:else if k}{@render verweis(k)}{:else}Freie Notizen{/if}
              </strong>
              <span class="leise klein">· {liste.length}</span>
            </div>
            <ul class="gruppe">
              {#each liste as n (n.id)}
                <li>
                  {#if offen === n.id}
                    {@render notizfeld()}
                  {:else}
                  <p class="notiztext">{#if n.praesentation && n.folie != null}<span class="folie leise klein">Folie {n.folie + 1}:</span> {/if}{n.text}</p>
                  {/if}
                  <div class="notizkopf leise klein">
                    {new Date(n.geaendert).toLocaleDateString("de-DE")}{n.fuer_admin ? " · für den Admin einsehbar" : ""}
                    {#if offen !== n.id}<button type="button" class="bearbeiten" onclick={() => oeffneNotiz(n.id)}>Bearbeiten</button>{/if}
                    {@render weg(k.startsWith(PRAES) ? `Notiz zur Präsentation ${praesentationsname(k.slice(PRAES.length)) ?? ""} löschen` : k ? `Notiz zu ${artikel(k)?.titel ?? "Artikel"} löschen` : "Freie Notiz löschen", () => ohneNotiz(n.id))}
                  </div>
                </li>
              {/each}
            </ul>
          </li>
        {/each}
      </ul>
    </section>

    <section>
      <svelte:element this={`h${stufe}`}>Spitznamen <span class="zahl">· {spitznamen.length}</span></svelte:element>
      {#if spitznamen.length === 0}<p class="leise klein">Eigene Spitznamen findet die Suche wie Titel. In Texten werden sie nicht verlinkt.</p>{/if}
      <ul class="liste">
        {#each spitznamen as [k, namen] (k)}<li>{namen.join(", ")} <span class="leise" aria-hidden="true">→</span> {@render verweis(k)} {@render weg(`Spitznamen für ${artikel(k)?.titel ?? "Artikel"} entfernen`, () => ohneSpitznamen(k))}</li>{/each}
      </ul>
    </section>

    <section class="pinnwaende">
      <svelte:element this={`h${stufe}`}>Pinnwände</svelte:element>
      <p class="leise klein">Hier entstehen später deine Pinnwände.</p>
    </section>
  </div>
{/if}

<style>
  .ecke {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(18rem, 1fr));
    gap: var(--abstand-5);
    align-items: start;
  }
  section {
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
  .ordner.ziel {
    border-color: var(--akzent);
    box-shadow: 0 0 0 1px var(--akzent);
  }
  .hinein {
    margin: var(--abstand-2) 0;
  }
  .ordner summary {
    display: flex;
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
  .pinnwaende {
    padding: var(--abstand-3);
    border: var(--rahmen) dashed var(--rand);
    border-radius: var(--ecke-2);
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
