<script lang="ts">
  // Ein Rätsel des Tages: Hinweise, Eingabe mit Vorschlägen, die bisherigen
  // Tipps im Vergleich und am Ende die Lösung (0.4.6). Ein Vorschlag füllt
  // nur das Feld; erst „Raten“ kostet einen Versuch.
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import charakter from "../design/wiki/raetsel/charakter.webp";
  import geloest from "../design/wiki/raetsel/geloest.webp";
  import ort from "../design/wiki/raetsel/ort.webp";
  import verloren from "../design/wiki/raetsel/verloren.webp";
  import { dateiUrl, ladeLoesungsbild, ladeRaetselvorschlaege, type Raetselansicht, type Raetselvorschlag, type Vergleich } from "../lib/kern";
  import { bildbreite, bildlage } from "../lib/bildlage";
  import { artikelseite } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  import { profilseite } from "../lib/seiten";
  import { spielerwelt as welt } from "../lib/spielerwelt.svelte";
  let { bereich, tag, r, andere = null, ohneServer = false, ontipp }: {
    bereich: string;
    tag: string;
    r: Raetselansicht;
    /** Wer das Rätsel auch beendet hat; `null`, solange es niemand weiß. */
    andere?: { konto?: string; name: string; geloest: boolean; versuche: number }[] | null;
    ohneServer?: boolean;
    ontipp: (kennung: string) => Promise<string | null>;
  } = $props();
  const z = holeZustand();
  const uid = $props.id();

  const TITEL = { charakter: "Charakter des Tages", ort: "Ort des Tages" } as const;
  const WORT: Record<Vergleich, { zeichen: string; text: string }> = {
    gleich: { zeichen: "✓", text: "stimmt" },
    teilweise: { zeichen: "≈", text: "zum Teil" },
    anders: { zeichen: "✗", text: "anders" },
    mehr: { zeichen: "▲", text: "Lösung hat mehr" },
    weniger: { zeichen: "▼", text: "Lösung hat weniger" },
  };
  const bild = $derived(r.lage === "geloest" ? geloest : r.lage === "verloren" ? verloren : r.art === "charakter" ? charakter : ort);
  const uebrig = $derived(r.versuche - r.tipps.length);

  /** Aufgeklappt ist nur der neueste Tipp, bis jemand einen anderen anklickt (E-186). */
  let geklickt = $state<Record<number, boolean>>({});
  const istOffen = (i: number) => geklickt[i] ?? i === r.tipps.length - 1;
  const inWorten = (l: Raetselansicht["tipps"][number]["vergleich"]) => l.map((v) => `${v.name}: ${WORT[v.ergebnis].text}`).join(", ");

  let text = $state("");
  let wahl = $state<Raetselvorschlag | null>(null);
  let vorschlaege = $state<Raetselvorschlag[]>([]);
  let markiert = $state(-1);
  let laeuft = $state(false);
  let meldung = $state<string | null>(null);
  let feld: HTMLInputElement | undefined = $state();
  let anfrage = 0;

  async function suche() {
    wahl = null;
    meldung = null;
    const n = ++anfrage;
    const v = text.trim() ? await ladeRaetselvorschlaege(bereich, r.art, text).catch(() => []) : [];
    if (n !== anfrage) return;
    vorschlaege = v ?? [];
    markiert = vorschlaege.length ? 0 : -1;
  }
  function schliesse() {
    anfrage++;
    vorschlaege = [];
    markiert = -1;
  }
  function nimm(v: Raetselvorschlag) {
    wahl = v;
    text = v.titel;
    schliesse();
    feld?.focus();
  }
  async function raten() {
    if (!wahl || laeuft) return;
    laeuft = true;
    meldung = await ontipp(wahl.kennung);
    laeuft = false;
    if (!meldung) {
      wahl = null;
      text = "";
      geklickt = {};
      feld?.focus();
    }
  }
  function taste(e: KeyboardEvent) {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      if (!vorschlaege.length) return;
      e.preventDefault();
      markiert = (markiert + (e.key === "ArrowDown" ? 1 : -1) + vorschlaege.length) % vorschlaege.length;
      document.getElementById(`${uid}-v${markiert}`)?.scrollIntoView?.({ block: "nearest" });
    } else if (e.key === "Enter") {
      e.preventDefault();
      if (vorschlaege[markiert]) nimm(vorschlaege[markiert]);
      else raten();
    } else if (e.key === "Escape" && vorschlaege.length) {
      e.stopPropagation();
      schliesse();
    }
  }
  /** Das Bild der Lösung (0.6.7). Gefragt wird erst, wenn das Rätsel beendet ist. */
  let loesungsbild = $state<Awaited<ReturnType<typeof ladeLoesungsbild>>>(null);
  const beendet = $derived(r.loesung?.kennung ?? "");
  $effect(() => {
    loesungsbild = null;
    if (!beendet) return;
    let gilt = true;
    ladeLoesungsbild(bereich, tag, r.art).then((b) => gilt && (loesungsbild = b ?? null), () => {});
    return () => (gilt = false);
  });
  function oeffne(e: MouseEvent) {
    if (!r.loesung) return;
    const seite = artikelseite(bereich, r.loesung.kennung);
    if (e.ctrlKey || e.button === 1) z.flaeche.oeffne(seite);
    else z.flaeche.zeige(seite);
  }
  // Von „Die anderen heute“ geht es zum Profil, sobald man es sehen darf (0.6.13).
  $effect(() => (z.darfPenPaper && andere?.length ? welt.oeffne() : undefined));
</script>

<section aria-labelledby={`${uid}-titel`}>
  <img src={bild} alt="" width="150" height="150" draggable="false" />
  <h2 id={`${uid}-titel`}>{TITEL[r.art]}</h2>

  {#if r.lage === "leer"}
    <Hinweis>Für heute ist noch kein Rätsel da. Es kommt mit dem nächsten Abgleich.</Hinweis>
  {:else if r.lage === "entfaellt"}
    <p class="leise mitte">Dieses Rätsel fällt heute aus. Deine Serie bleibt.</p>
  {:else}
    <div class="ausgang" aria-live="polite">
      {#if r.lage === "offen"}
        <p class="leise">{uebrig === 1 ? "Noch ein Versuch" : `Noch ${uebrig} Versuche`}</p>
      {:else}
        <p>
          {r.lage === "geloest" ? (r.tipps.length === 1 ? "Beim ersten Versuch gelöst!" : `In ${r.tipps.length} Versuchen gelöst!`) : "Nicht gelöst."}
          Die Lösung ist <button type="button" class="verweis" onclick={oeffne} onauxclick={(e) => e.button === 1 && oeffne(e)}>{r.loesung?.titel}</button>.
        </p>
        {#if loesungsbild}
          <button type="button" class="loesungsbild" aria-label={`${r.loesung?.titel} öffnen`} onclick={oeffne} onauxclick={(e) => e.button === 1 && oeffne(e)}>
            <img src={dateiUrl(loesungsbild.bild, bildbreite(480, loesungsbild.mitte))} alt="" style={bildlage(loesungsbild.mitte)} draggable="false" onerror={() => (loesungsbild = null)} />
          </button>
        {/if}
      {/if}
    </div>

    <dl class="hinweise" aria-label="Hinweise">
      {#each r.hinweise as h (h.name)}
        <div><dt>{h.name}</dt><dd>{h.wert}</dd></div>
      {/each}
    </dl>
    {#if r.aus_artikel.length}
      <ol class="spuren" aria-label="Hinweise aus dem Artikel">
        {#each r.aus_artikel as spur, i (i)}<li>{spur}</li>{/each}
      </ol>
    {/if}
    {#if r.lage === "offen" && r.weitere > 0}
      <p class="leise klein mitte">Nach jedem falschen Tipp kommt ein Hinweis dazu, {r.weitere === 1 ? "einer fehlt" : `${r.weitere} fehlen`} noch.</p>
    {/if}

    {#if r.lage === "offen"}
      <div class="eingabe">
        <div class="feld">
          <input
            bind:this={feld}
            bind:value={text}
            type="text"
            role="combobox"
            autocomplete="off"
            spellcheck="false"
            aria-label={r.art === "charakter" ? "Charakter raten" : "Ort raten"}
            aria-expanded={vorschlaege.length > 0}
            aria-controls={`${uid}-liste`}
            aria-activedescendant={markiert >= 0 ? `${uid}-v${markiert}` : undefined}
            placeholder={r.art === "charakter" ? "Name eines Charakters" : "Name eines Ortes"}
            oninput={suche}
            onkeydown={taste}
            onblur={schliesse}
          />
          <ul id={`${uid}-liste`} role="listbox" aria-label="Vorschläge" hidden={vorschlaege.length === 0}>
            {#each vorschlaege as v, i (v.kennung)}
              <!-- svelte-ignore a11y_click_events_have_key_events -->
              <li id={`${uid}-v${i}`} role="option" aria-selected={i === markiert} onmousedown={(e) => e.preventDefault()} onclick={() => nimm(v)}>
                <span>{v.titel}</span><span class="leise klein">{v.typ}</span>
              </li>
            {/each}
          </ul>
        </div>
        <Knopf art="haupt" disabled={!wahl || laeuft} onclick={raten}>Raten</Knopf>
      </div>
      {#if meldung}<Hinweis art="warnung">{meldung}</Hinweis>{/if}
    {/if}

    {#if r.tipps.length}
      <ol class="tipps" aria-label="Deine Tipps">
        <!-- Der neueste steht oben, gleich unter der Eingabe. -->
        {#each r.tipps.map((t, i) => ({ t, i })).reverse() as { t, i } (i)}
          <li class:richtig={t.richtig}>
            <h3>
              {#if t.richtig}
                {i + 1}. {t.titel} <span class="treffer">✓ richtig</span>
              {:else}
                <button type="button" class="tippkopf" aria-expanded={istOffen(i)} onclick={() => (geklickt[i] = !istOffen(i))}>
                  <span class="winkel" class:offen={istOffen(i)} aria-hidden="true">▸</span>
                  <span class="tippname">{i + 1}. {t.titel}</span>
                  {#if !istOffen(i)}
                    <span class="kurz" title={inWorten(t.vergleich)}>
                      <span class="unsichtbar">{inWorten(t.vergleich)}</span>
                      {#each t.vergleich as v (v.name)}<span class={v.ergebnis} aria-hidden="true">{WORT[v.ergebnis].zeichen}</span>{/each}
                    </span>
                  {/if}
                </button>
              {/if}
            </h3>
            {#if !t.richtig && istOffen(i)}
              <dl>
                {#each t.vergleich as v (v.name)}
                  <div class={v.ergebnis}>
                    <dt>{v.name}</dt>
                    <dd>{v.wert}</dd>
                    <dd class="urteil"><span aria-hidden="true">{WORT[v.ergebnis].zeichen}</span> {WORT[v.ergebnis].text}</dd>
                  </div>
                {/each}
              </dl>
            {/if}
          </li>
        {/each}
      </ol>
    {/if}
  {/if}

  {#if r.lage === "geloest" || r.lage === "verloren"}
    <h3>Die anderen heute</h3>
    {#if andere?.length}
      <ul class="andere" aria-label="Ergebnisse der anderen">
        {#each andere as m, i (i)}
          <li>{#if m.konto && welt.von(m.konto)}<button type="button" class="profil" title="Zum Profil" onclick={() => z.flaeche.zeige(profilseite(m.konto!))}>{m.name}</button>{:else}<span>{m.name}</span>{/if}<span class:treffer={m.geloest}>{m.geloest ? `✓ in ${m.versuche} ${m.versuche === 1 ? "Versuch" : "Versuchen"}` : "✗ nicht gelöst"}</span></li>
        {/each}
      </ul>
    {:else}
      <p class="leise klein">{andere ? "Noch hat es niemand sonst beendet." : ohneServer ? "Die Ergebnisse der anderen kommen, sobald der Server erreichbar ist." : "Lädt …"}</p>
    {/if}
  {/if}

  {#if r.statistik.gespielt > 0}
    <h3>Deine Statistik</h3>
    <dl class="zahlen">
      <div><dt>Gespielt</dt><dd>{r.statistik.gespielt}</dd></div>
      <div><dt>Gelöst</dt><dd>{r.statistik.geloest}</dd></div>
      <div><dt>Serie</dt><dd>{r.statistik.serie}</dd></div>
      <div><dt>Längste Serie</dt><dd>{r.statistik.laengste}</dd></div>
    </dl>
    <ol class="verteilung" aria-label="Gelöst nach Versuchen">
      {#each r.statistik.verteilung as n, i (i)}
        <li aria-label={`${i + 1} ${i ? "Versuche" : "Versuch"}: ${n}-mal`}><span>{i + 1}</span><span class="balken" style:--anteil={n / Math.max(1, ...r.statistik.verteilung)}></span><span>{n}</span></li>
      {/each}
    </ol>
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    padding: var(--abstand-5);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-1);
  }
  img {
    align-self: center;
    object-fit: contain;
  }
  .loesungsbild {
    display: block;
    width: min(100%, 18rem);
    aspect-ratio: 1;
    margin: var(--abstand-3) auto 0;
    padding: 0;
    overflow: hidden;
    border: var(--rahmen) solid var(--akzent);
    border-radius: var(--ecke-2);
    background: var(--flaeche-2);
    box-shadow: var(--schatten-1);
    cursor: pointer;
  }
  .loesungsbild img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  h2,
  h3,
  p,
  dl,
  dd {
    margin: 0;
  }
  h2,
  .mitte,
  .ausgang {
    text-align: center;
  }
  h3 {
    font-size: var(--text-normal);
  }
  .andere,
  .verteilung {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .andere li {
    display: flex;
    justify-content: space-between;
    gap: var(--abstand-3);
    padding: var(--abstand-1) 0;
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .zahlen {
    display: grid;
    grid-template-columns: repeat(4, auto);
    justify-content: space-between;
    gap: var(--abstand-2);
  }
  .zahlen dd {
    font-size: var(--text-gross);
    font-weight: 600;
  }
  .verteilung li {
    display: grid;
    grid-template-columns: 1.2rem 1fr 2rem;
    align-items: center;
    gap: var(--abstand-2);
    font-size: var(--text-klein);
    font-variant-numeric: tabular-nums;
  }
  .balken {
    height: 0.7rem;
    border-radius: var(--ecke-1);
    background: linear-gradient(to right, var(--akzent) calc(var(--anteil) * 100%), var(--flaeche-3) 0);
  }
  .hinweise {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(8.5rem, 1fr));
    gap: var(--abstand-2);
  }
  .spuren {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    list-style: none;
    counter-reset: spur;
  }
  .spuren li {
    display: grid;
    grid-template-columns: 1.4rem 1fr;
    padding: var(--abstand-2) var(--abstand-3);
    border-left: 3px solid var(--akzent);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
    counter-increment: spur;
    overflow-wrap: anywhere;
  }
  .spuren li::before {
    content: counter(spur) ".";
    color: var(--text-leise);
  }
  .hinweise > div,
  .tipps dl > div {
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
    overflow-wrap: anywhere;
  }
  dt {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .hinweise dd {
    font-weight: 600;
  }
  .eingabe {
    display: flex;
    gap: var(--abstand-2);
  }
  .feld {
    position: relative;
    flex: 1;
  }
  input {
    box-sizing: border-box;
    width: 100%;
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .feld ul {
    position: absolute;
    z-index: 5;
    inset: calc(100% + 2px) 0 auto;
    max-height: 17rem;
    margin: 0;
    padding: var(--abstand-1);
    overflow-y: auto;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
    list-style: none;
  }
  .feld li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 0 var(--abstand-3);
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border-radius: var(--ecke-1);
    cursor: pointer;
  }
  .feld li:hover {
    background: var(--flaeche-2);
  }
  .feld li[aria-selected="true"] {
    background: var(--flaeche-3);
  }
  .tipps {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .tipps li {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  /* Ein älterer Tipp ist eine Zeile: Name und je Angabe ein Zeichen. */
  .tippkopf {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    width: 100%;
    min-height: 2rem;
    padding: 0 var(--abstand-1);
    border: 0;
    border-radius: var(--ecke-1);
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .tippkopf:hover {
    background: var(--flaeche-2);
  }
  .tippname {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .winkel {
    font-size: 0.8em;
    transition: transform var(--tempo);
  }
  .winkel.offen {
    transform: rotate(90deg);
  }
  .kurz {
    display: flex;
    flex: none;
    gap: var(--abstand-2);
  }
  .kurz > :global([aria-hidden]) {
    width: 1rem;
    text-align: center;
  }
  .kurz .teilweise,
  .kurz .mehr,
  .kurz .weniger {
    color: var(--warnung);
  }
  .kurz .anders {
    color: var(--text-leise);
  }
  .tipps dl {
    display: grid;
    grid-template-columns: repeat(6, 1fr);
    gap: var(--abstand-2);
  }
  /* Fünf Felder: drei oben, zwei unten. */
  .tipps dl > div {
    grid-column: span 2;
  }
  .tipps dl > div:nth-child(n + 4) {
    grid-column: span 3;
  }
  .urteil {
    font-size: var(--text-klein);
    font-weight: 600;
  }
  .gleich,
  .treffer {
    color: var(--erfolg);
  }
  .tipps dl > .gleich {
    border-color: var(--erfolg);
  }
  .tipps dl > .gleich dd:not(.urteil) {
    color: var(--text);
  }
  .teilweise .urteil,
  .mehr .urteil,
  .weniger .urteil {
    color: var(--warnung);
  }
  .verweis {
    padding: 0;
    border: 0;
    background: none;
    color: var(--akzent-text);
    font: inherit;
    font-weight: 600;
    text-decoration: underline;
    cursor: pointer;
  }
  .profil {
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-decoration: underline;
    cursor: pointer;
  }
</style>
