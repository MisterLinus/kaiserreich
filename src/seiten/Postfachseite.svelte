<script lang="ts">
  // Das Postfach (0.5.3), nur für die Spielleitung: Feedback, freigegebene
  // Notizen und Kommentare der Spieler an einem Ort. Die App holt alles von
  // selbst; „Jetzt abholen“ schaut sofort. Jeder Eintrag ist neu, gelesen
  // oder erledigt; wer ihn aufklappt, hat ihn gelesen. Ein Kommentar ist
  // erledigt, sobald über ihn entschieden ist.
  import { onDestroy, tick } from "svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Leerbild from "../design/Leerbild.svelte";
  import { dialogfokus } from "../design/dialogfokus";
  import Knopf from "../design/Knopf.svelte";
  import Rueckfrage from "../ansichten/Rueckfrage.svelte";
  import {
    bogenpunktPasst,
    entscheideKommentar,
    fehlerart,
    fehlertext,
    holePostAb,
    hoere,
    ladeFeedbackbild,
    ladePostfach,
    loescheFeedback,
    setzeBogenpost,
    setzeFeedbackstatus,
    setzeNotizstatus,
    type Feedbackeingang,
    type Feedbackstatus,
    type Kommentarpost,
    type Kommentarschritt,
  } from "../lib/kern";
  import { alsListe, type Post, type Postart } from "../lib/postfach";
  import { bogenseite } from "../lib/seiten";
  import { artikelseite } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const ARTEN: Record<string, string> = { fehler: "Fehler", wunsch: "Wunsch", sonstiges: "Sonstiges" };
  const STATUS: Record<Feedbackstatus, string> = { neu: "Neu", gelesen: "Gelesen", erledigt: "Erledigt" };
  const SORTEN: [Postart | "alles", string][] = [
    ["alles", "Alles"],
    ["feedback", "Feedback"],
    ["notiz", "Notizen"],
    ["kommentar", "Kommentare"],
    ["bogen", "Charakterbögen"],
  ];
  type Filter = "offen" | "alle" | Feedbackstatus;

  let liste = $state<Post[]>([]);
  let filter = $state<Filter>("offen");
  let sorte = $state<Postart | "alles">("alles");
  let offen = $state<string | null>(null);
  /** Aufgeklappt und gerade erst gelesen oder erledigt: bleibt stehen, bis man es zuklappt. */
  let bleibt = $state<string | null>(null);
  let fehler = $state<string | null>(null);
  let holt = $state(false);
  /** Das letzte Abholen kam nicht durch: Ist die Liste leer, sagt das die ganze Seite. */
  let ohneServer = $state(false);
  let geladen = $state(false);
  let loeschen = $state<Post | null>(null);
  /** Blob-Adressen der Bilder je Feedback, solange die Seite steht. */
  let bilder = $state<Record<string, string[]>>({});
  let gross = $state<string | null>(null);

  const passt = (e: Post) => filter === "alle" || (filter === "offen" ? e.status !== "erledigt" : e.status === filter);
  const gewaehlt = $derived(liste.filter((e) => sorte === "alles" || e.art === sorte));
  const sichtbar = $derived(gewaehlt.filter((e) => passt(e) || e.schluessel === bleibt));
  const zahl = (s: Feedbackstatus) => gewaehlt.filter((e) => e.status === s).length;

  /** Läuft ein Laden noch, wenn schon das nächste beginnt, gilt nur das letzte. */
  let runde = 0;
  async function lade() {
    const meine = ++runde;
    try {
      const p = await ladePostfach();
      if (meine !== runde) return;
      liste = alsListe(p);
      z.postNeu = liste.filter((e) => e.status === "neu").length;
    } catch (f) {
      if (meine === runde) fehler = fehlertext(f);
    } finally {
      geladen = true;
    }
  }

  async function abholen() {
    holt = true;
    try {
      const p = await holePostAb();
      runde++;
      liste = alsListe(p);
      z.postNeu = liste.filter((e) => e.status === "neu").length;
      fehler = null;
      ohneServer = false;
    } catch (f) {
      fehler = `Abholen ging gerade nicht: ${fehlertext(f)}`;
      ohneServer = fehlerart(f) !== "geraete_zuerst";
    } finally {
      holt = false;
    }
  }

  $effect(() => {
    void lade();
    let vorbei = false;
    const loese: (() => void)[] = [];
    // Auch ein geänderter Bogen oder neue Regeln ändern die Hinweise (0.6.4).
    for (const ereignis of ["feedback", "boegen", "regelwerk"] as const)
      Promise.resolve(hoere(ereignis, () => void lade()))
        .then((f) => (vorbei ? f?.() : f && loese.push(f)))
        .catch(() => {});
    return () => {
      vorbei = true;
      loese.forEach((f) => f());
    };
  });
  onDestroy(() => {
    for (const l of Object.values(bilder)) for (const u of l) URL.revokeObjectURL(u);
  });

  /** Führt etwas aus und liest danach den gespeicherten Stand neu. */
  async function tu(was: () => Promise<unknown>) {
    try {
      await was();
      fehler = null;
    } catch (f) {
      fehler = fehlertext(f);
    }
    const gut = !fehler;
    await lade();
    return gut;
  }

  /** Erledigt einen Eintrag und klappt den nächsten offenen auf (0.5.3). */
  async function undWeiter(e: Post, was: () => Promise<boolean>) {
    const reihe = sichtbar.map((x) => x.schluessel);
    const stelle = reihe.indexOf(e.schluessel);
    if (!(await was()) || filter === "erledigt" || offen !== e.schluessel) return;
    const naechster = [...reihe.slice(stelle + 1), ...reihe.slice(0, stelle)].map((s) => liste.find((x) => x.schluessel === s)).find((x) => x && x.status !== "erledigt" && passt(x));
    if (!naechster) return;
    await klappe(naechster);
    await tick();
    document.getElementById(`post-${naechster.schluessel}`)?.focus();
  }

  async function schreibe(e: Post, status: Feedbackstatus) {
    if (e.art === "feedback") await setzeFeedbackstatus(e.feedback.id, status);
    else if (e.art === "notiz") await setzeNotizstatus(e.notiz.konto, e.notiz.notiz.id, e.notiz.notiz.geaendert, status);
    else if (e.art === "bogen") await setzeBogenpost(e.bogen.id, status);
    else await entscheideKommentar(e.kommentar.bereich, e.kommentar.id, e.kommentar.fassung, "gelesen");
  }
  const setze = (e: Post, status: Feedbackstatus) => tu(() => schreibe(e, status));

  /** Alles Neue der gewählten Sorte. Freigegeben wird dabei nichts. */
  async function allesGelesen() {
    holt = true;
    await tu(async () => {
      for (const e of gewaehlt.filter((x) => x.status === "neu")) await schreibe(e, "gelesen");
    });
    holt = false;
  }
  const entscheide = (k: Kommentarpost, schritt: Kommentarschritt) => tu(() => entscheideKommentar(k.bereich, k.id, k.fassung, schritt));

  async function klappe(e: Post) {
    offen = offen === e.schluessel ? null : e.schluessel;
    bleibt = offen;
    if (offen !== e.schluessel) return;
    if (e.status === "neu") await setze(e, "gelesen");
    if (e.art === "feedback" && e.feedback.bilder > 0 && !bilder[e.feedback.id]) await ladeBilder(e.feedback);
  }

  async function ladeBilder(e: Feedbackeingang) {
    try {
      const urls: string[] = [];
      for (let nr = 1; nr <= e.bilder; nr++) urls.push(await ladeFeedbackbild(e.id, nr));
      bilder = { ...bilder, [e.id]: urls };
    } catch (f) {
      fehler = `Die Bilder ließen sich nicht laden: ${fehlertext(f)}`;
    }
  }

  async function loesche(e: Post) {
    loeschen = null;
    if (e.art === "kommentar") return entscheide(e.kommentar, "loeschen");
    if (e.art !== "feedback") return;
    await tu(() => loescheFeedback(e.feedback.id));
    for (const u of bilder[e.feedback.id] ?? []) URL.revokeObjectURL(u);
  }

  const datum = (s: number) => new Date(s * 1000).toLocaleString("de-DE", { dateStyle: "medium", timeStyle: "short" });
  const marke = (e: Post) => (e.art === "feedback" ? (ARTEN[e.feedback.art] ?? "Sonstiges") : e.art === "notiz" ? "Notiz" : e.art === "bogen" ? "Bogen" : "Kommentar");
  const farbe = (e: Post) => (e.art === "feedback" ? e.feedback.art : e.art);
  /** Der Artikel, zu dem ein Eintrag gehört. */
  function ziel(e: Post): { seite: string; titel: string } | null {
    if (e.art === "notiz" && e.notiz.titel && e.notiz.notiz.artikel) return { seite: artikelseite(e.notiz.bereich, e.notiz.notiz.artikel), titel: e.notiz.titel };
    if (e.art === "kommentar" && e.kommentar.titel) return { seite: artikelseite(e.kommentar.bereich, e.kommentar.artikel), titel: e.kommentar.titel };
    return null;
  }
  const stand = (e: Post) => (e.art !== "kommentar" || e.kommentar.stand === "wartet" ? STATUS[e.status] : e.kommentar.stand === "freigegeben" ? "Freigegeben" : "Verdeckt");
</script>

<section class="feedback" aria-labelledby="postfach-ueberschrift">
  <header class="kopf">
    <h1 id="postfach-ueberschrift">Postfach</h1>
    <div class="knoepfe">
      {#if zahl("neu") > 0}<Knopf art="still" onclick={allesGelesen} disabled={holt}>Alle als gelesen</Knopf>{/if}
      <Knopf onclick={abholen} disabled={holt}>{holt ? "Holt ab …" : "Jetzt abholen"}</Knopf>
    </div>
  </header>
  <p class="leise">Feedback, Notizen für dich, Kommentare und Hinweise zu den Charakterbögen deiner Spieler. Die App holt sie von selbst, spätestens nach einer Minute. Notizen „Nur für mich“ kommen nie hierher.</p>

  <div class="filter" role="group" aria-label="Was">
    {#each SORTEN as [wert, name] (wert)}
      <button type="button" aria-pressed={sorte === wert} onclick={() => ((sorte = wert), (bleibt = null))}>{name}</button>
    {/each}
  </div>
  <div class="filter" role="group" aria-label="Zeigen">
    {#each [["offen", `Offen (${zahl("neu") + zahl("gelesen")})`], ["neu", `Neu (${zahl("neu")})`], ["erledigt", `Erledigt (${zahl("erledigt")})`], ["alle", `Alle (${gewaehlt.length})`]] as [wert, name] (wert)}
      <button type="button" aria-pressed={filter === wert} onclick={() => ((filter = wert as Filter), (bleibt = null))}>{name}</button>
    {/each}
  </div>

  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}

  {#if geladen && liste.length === 0 && ohneServer}
    <Leerbild bild="server"><p class="leise">Der Server ist gerade nicht erreichbar. Die App versucht es weiter. Sobald er antwortet, erscheint hier Neues.</p></Leerbild>
  {:else if geladen && sichtbar.length === 0}
    <p class="leise" data-testid="feedback-leer">{liste.length === 0 ? "Noch keine Post." : "Hier ist gerade nichts."}</p>
  {/if}

  <ul class="liste">
    {#each sichtbar as e (e.schluessel)}
      {@const artikel = ziel(e)}
      <li class="eintrag" class:neu={e.status === "neu"} data-testid="feedback-eintrag">
        <button type="button" class="zeile" id={`post-${e.schluessel}`} aria-expanded={offen === e.schluessel} onclick={() => klappe(e)}>
          <span class="marke {farbe(e)}">{marke(e)}</span>
          <span class="name">{e.name}</span>
          <span class="vorschau">{e.text.split("\n")[0]}</span>
          {#if artikel}<span class="leise klein">{artikel.titel}</span>{/if}
          {#if e.art === "feedback" && e.feedback.bilder}<span class="leise klein">{e.feedback.bilder} {e.feedback.bilder === 1 ? "Bild" : "Bilder"}</span>{/if}
          <span class="leise klein">{datum(e.zeit)}</span>
          <span class="status {e.status}">{stand(e)}</span>
        </button>
        {#if offen === e.schluessel}
          <div class="inhalt">
            {#if e.art === "bogen"}
              {@const h = e.bogen}
              <p>Charakter „{h.charakter || "Ohne Namen"}“ von {h.name}.</p>
              {#each [["Passt nicht zu den Regeln", h.punkte.filter((p) => !p.bewusst && !p.passt)], ["Von dir abgehakt", h.punkte.filter((p) => p.passt)], ["Bewusst abweichend", h.punkte.filter((p) => p.bewusst)]] as const as [titel, punkte] (titel)}
                {#if punkte.length}
                  <h2 class="punktkopf">{titel}</h2>
                  <ul class="punkte" aria-label={titel}>
                    {#each punkte as p (p.schluessel)}
                      <li><span>{p.text}</span>{#if !p.bewusst}<Knopf art="still" onclick={() => tu(() => bogenpunktPasst(h.id, p.schluessel, !p.passt))}>{p.passt ? "Doch nicht" : "Passt so"}</Knopf>{/if}</li>
                    {/each}
                  </ul>
                {/if}
              {/each}
              <p class="leise klein">„Passt so“ schweigt, bis sich der Wert ändert. Woran es liegen kann, sagt „Prüfen“ am Bogen.</p>
              {#if z.darfPenPaper}<div><Knopf onclick={() => z.flaeche.zeige(bogenseite(h.id))}>Bogen öffnen</Knopf></div>{/if}
            {:else}
              <p class="volltext">{e.text || "(ohne Text)"}</p>
            {/if}
            {#if e.art === "feedback"}
              {@const f = e.feedback}
              <p class="leise klein">Version {f.version || "?"} · Seite „{f.seite || "?"}“</p>
              {#if bilder[f.id]?.length}
                <ul class="bilder" aria-label="Bilder">
                  {#each bilder[f.id] as url, i (url)}
                    <li>
                      <button type="button" class="bildknopf" aria-label={`Bild ${i + 1} groß zeigen`} onclick={() => (gross = url)}>
                        <img src={url} alt={`Bild ${i + 1} von ${f.name}`} />
                      </button>
                    </li>
                  {/each}
                </ul>
              {/if}
              {#if f.bericht}
                <details>
                  <summary>Fehlerbericht des Geräts</summary>
                  <pre>{f.bericht}</pre>
                </details>
              {/if}
            {:else if artikel}
              <p class="klein">Zu <button type="button" class="verweisknopf" data-seite={artikel.seite} onclick={() => z.flaeche.zeige(artikel.seite)}>{artikel.titel}</button></p>
            {:else if e.art === "kommentar" || (e.art === "notiz" && e.notiz.notiz.artikel)}
              <p class="leise klein">Den Artikel dazu gibt es nicht mehr.</p>
            {/if}
            {#if e.art === "kommentar"}
              {@const k = e.kommentar}
              {#if k.konto_weg}<p class="leise klein">Das Konto ist gelöscht. Der Kommentar erscheint deshalb bei keinem Spieler.</p>{/if}
              {#if k.freigabe && k.freigabe.text !== k.text}
                <p class="leise klein">Geändert. Die Spieler sehen noch diese Fassung:</p>
                <p class="volltext frueher">{k.freigabe.text}</p>
              {/if}
              <div class="knoepfe">
                {#if k.stand !== "freigegeben" && !k.konto_weg}<Knopf art="haupt" onclick={() => undWeiter(e, () => entscheide(k, "freigeben"))}>Freigeben</Knopf>{/if}
                {#if k.stand === "wartet"}<Knopf onclick={() => undWeiter(e, () => entscheide(k, "verdecken"))}>Verdeckt lassen</Knopf>{/if}
                {#if k.freigabe}<Knopf onclick={() => entscheide(k, "zurueckziehen")}>Freigabe zurücknehmen</Knopf>{/if}
                <Knopf art="gefahr" onclick={() => (loeschen = e)}>Löschen</Knopf>
              </div>
            {:else}
              <div class="knoepfe">
                {#if e.status !== "erledigt"}
                  <Knopf art="haupt" onclick={() => undWeiter(e, () => setze(e, "erledigt"))}>Erledigt</Knopf>
                {:else}
                  <Knopf onclick={() => setze(e, "gelesen")}>Wieder offen</Knopf>
                {/if}
                {#if e.status !== "neu"}
                  <Knopf art="still" onclick={() => setze(e, "neu")}>Als neu markieren</Knopf>
                {/if}
                {#if e.art === "feedback"}<Knopf art="gefahr" onclick={() => (loeschen = e)}>Löschen</Knopf>{/if}
              </div>
            {/if}
          </div>
        {/if}
      </li>
    {/each}
  </ul>
</section>

{#if gross}
  <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
  <div
    class="gross"
    role="dialog"
    aria-modal="true"
    aria-label="Bild groß"
    tabindex="-1"
    use:dialogfokus={() => (gross = null)}
    onclick={() => (gross = null)}
  >
    <img src={gross} alt="Bild groß" />
  </div>
{/if}

{#if loeschen}
  {@const e = loeschen}
  <Rueckfrage
    titel={e.art === "kommentar" ? "Kommentar löschen?" : "Feedback löschen?"}
    text={e.art === "kommentar"
      ? `Der Kommentar von ${e.name} verschwindet bei dir und bei allen Spielern. Zurückholen lässt er sich nicht.`
      : `Das Feedback von ${e.name} vom ${datum(e.zeit)} wird mit seinen Bildern gelöscht, auch auf deinen anderen Geräten.`}
    knopf="Löschen"
    gefahr
    onja={() => loesche(e)}
    onnein={() => (loeschen = null)}
  />
{/if}

<style>
  .punktkopf {
    margin: var(--abstand-2) 0 0;
    font-size: 1em;
  }
  .punkte {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .punkte li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-1) var(--abstand-3);
    border-top: var(--rahmen) solid var(--rand);
  }
  .feedback {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  .kopf {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-3);
  }
  h1 {
    margin: 0;
    font-family: var(--schrift-titel);
  }
  p {
    margin: 0;
  }
  .filter {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .filter button {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-1);
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  .filter button[aria-pressed="true"] {
    border-color: var(--akzent);
    color: var(--akzent-text);
  }
  .liste {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .eintrag {
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
  }
  .eintrag.neu {
    border-color: var(--akzent);
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
    width: 100%;
    min-height: var(--ziel);
    padding: var(--abstand-2) var(--abstand-3);
    border: 0;
    background: none;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .name {
    font-weight: 600;
  }
  .vorschau {
    flex: 1;
    min-width: 8rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .marke,
  .status {
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    font-size: 0.85em;
  }
  .marke.fehler {
    border-color: var(--gefahr);
  }
  .marke.kommentar,
  .marke.wunsch {
    border-color: var(--akzent);
  }
  .status.neu {
    border-color: var(--akzent);
    color: var(--akzent-text);
  }
  .status.erledigt {
    color: var(--text-leise);
  }
  .inhalt {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: 0 var(--abstand-3) var(--abstand-3);
  }
  .volltext {
    white-space: pre-wrap;
  }
  .frueher {
    padding-left: var(--abstand-3);
    border-left: 3px solid var(--rand);
  }
  .verweisknopf {
    padding: 0;
    border: 0;
    background: none;
    color: var(--akzent-text);
    font: inherit;
    text-decoration: underline;
    cursor: pointer;
  }
  .bilder {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .bildknopf {
    padding: 0;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: none;
    cursor: zoom-in;
  }
  .bildknopf img {
    display: block;
    width: 12rem;
    height: 7.5rem;
    object-fit: cover;
    border-radius: var(--ecke-1);
  }
  pre {
    max-height: 20rem;
    overflow: auto;
    font-family: var(--schrift-code);
    font-size: 0.85em;
    white-space: pre-wrap;
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .gross {
    position: fixed;
    inset: var(--testband) 0 0 0;
    z-index: 60;
    display: grid;
    place-items: center;
    padding: var(--abstand-4);
    background: color-mix(in srgb, var(--flaeche-0) 85%, transparent);
    cursor: zoom-out;
  }
  .gross img {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
    box-shadow: var(--schatten-2);
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: 0.9em;
  }
</style>
