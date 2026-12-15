<script lang="ts">
  // Die Effekte eines Hintergrundbildes einrichten: Das Bild läuft mit seinen
  // Effekten, das Feld des gewählten Effekts lässt sich mit der Maus oder den
  // Pfeiltasten verschieben und an der Ecke in der Größe ziehen. Gespeichert
  // wird erst mit „Speichern“.
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Effekte from "../design/Effekte.svelte";
  import { EFFEKTARTEN, ebenenpfad, einstellungenFuer, istStrecke, neuerEffekt, type Effekt, type Effektart, type Einstellung } from "../lib/effekte";
  import { dateiUrl, fehlertext, type Menuehintergrund } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bild, onschliessen }: { bild: Menuehintergrund; onschliessen: () => void } = $props();
  const z = holeZustand();
  const dateiname = (pfad: string) => pfad.split(/[\\/]/).pop() ?? pfad;
  const kopie = (liste: readonly Effekt[]): Effekt[] => liste.map((e) => ({ ...e }));
  const anzeige = (art: Effektart) => EFFEKTARTEN.find((a) => a.wert === art)?.anzeige ?? art;

  let liste = $state<Effekt[]>([]);
  let gewaehlt = $state(0);
  let neueArt = $state<Effektart>("nebel");
  let masse = $state({ b: 16, h: 9 });
  let buehne = $state<HTMLDivElement>();
  let meldung = $state<{ art: "erfolg" | "fehler"; text: string } | null>(null);
  let pfad = "";
  // Ein anderes Bild beginnt mit dessen gespeicherten Effekten.
  $effect(() => {
    if (bild.pfad === pfad) return;
    pfad = bild.pfad;
    liste = kopie(bild.effekte ?? []);
    gewaehlt = 0;
    meldung = null;
  });
  let bildelement = $state<HTMLImageElement | null>(null);
  function geladen(ereignis: Event) {
    const b = ereignis.currentTarget as HTMLImageElement;
    masse = { b: b.naturalWidth || 16, h: b.naturalHeight || 9 };
  }
  const e = $derived(liste[gewaehlt]);
  const geaendert = $derived(JSON.stringify(liste) !== JSON.stringify(bild.effekte ?? []));
  const runde = (wert: number) => Math.round(wert * 10) / 10;
  const grenze = (wert: number, von: number, bis: number) => Math.min(bis, Math.max(von, wert));

  function fuegeHinzu() {
    liste.push({ ...neuerEffekt(neueArt), name: anzeige(neueArt).split(" (")[0] });
    gewaehlt = liste.length - 1;
  }
  function entferne() {
    liste.splice(gewaehlt, 1);
    gewaehlt = Math.max(0, Math.min(gewaehlt, liste.length - 1));
  }
  function wechsleArt(art: Effektart) {
    if (!e) return;
    const vorher = istStrecke(e.art);
    e.art = art;
    if (istStrecke(art) && !vorher) {
      e.zu_x = grenze(e.x + e.breite, 0, 100);
      e.zu_y = grenze(e.y + e.hoehe, 0, 100);
      e.breite = 2;
      e.hoehe = 0;
    } else if (!istStrecke(art) && vorher) {
      e.breite = Math.max(5, Math.abs((e.zu_x ?? e.x) - e.x));
      e.hoehe = Math.max(5, Math.abs((e.zu_y ?? e.y) - e.y));
      e.x = grenze(Math.min(e.x, e.zu_x ?? e.x), 0, 95);
      e.y = grenze(Math.min(e.y, e.zu_y ?? e.y), 0, 95);
      e.zu_x = null;
      e.zu_y = null;
    }
  }

  // ---------- Ziehen mit der Maus ----------
  type Griff = "feld" | "ecke" | "anfang" | "ende";
  let zug: { griff: Griff; px: number; py: number; start: Effekt } | null = null;

  function greife(ereignis: PointerEvent, griff: Griff) {
    if (!e || !buehne) return;
    ereignis.preventDefault();
    ereignis.stopPropagation();
    (ereignis.currentTarget as HTMLElement).setPointerCapture?.(ereignis.pointerId);
    zug = { griff, px: ereignis.clientX, py: ereignis.clientY, start: { ...e } };
  }
  function ziehe(ereignis: PointerEvent) {
    if (!zug || !e || !buehne) return;
    const r = buehne.getBoundingClientRect();
    if (r.width < 1 || r.height < 1) return;
    const dx = ((ereignis.clientX - zug.px) / r.width) * 100;
    const dy = ((ereignis.clientY - zug.py) / r.height) * 100;
    verschiebe(zug.griff, zug.start, dx, dy);
  }
  function verschiebe(griff: Griff, s: Effekt, dx: number, dy: number) {
    if (!e) return;
    const strecke = istStrecke(e.art);
    const [von, bis] = strecke ? [-20, 120] : [0, 100];
    if (griff === "feld" || griff === "anfang") {
      e.x = runde(grenze(s.x + dx, von, strecke ? bis : 100 - s.breite));
      e.y = runde(grenze(s.y + dy, von, strecke ? bis : 100 - s.hoehe));
    }
    if (griff === "ende" || (griff === "feld" && strecke)) {
      e.zu_x = runde(grenze((s.zu_x ?? 50) + dx, von, bis));
      e.zu_y = runde(grenze((s.zu_y ?? 50) + dy, von, bis));
    }
    if (griff === "ecke") {
      e.breite = runde(grenze(s.breite + dx, 0.5, 100 - s.x));
      e.hoehe = runde(grenze(s.hoehe + dy, 0.5, 100 - s.y));
    }
  }
  /** Pfeiltasten schieben fein, mit Umschalt die Größe bzw. das Ende. */
  function taste(ereignis: KeyboardEvent, ende = false) {
    const richtung: Record<string, [number, number]> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };
    const r = richtung[ereignis.key];
    if (!r || !e) return;
    ereignis.preventDefault();
    const schritt = ereignis.altKey ? 0.1 : 0.5;
    const griff: Griff = istStrecke(e.art) ? (ende || ereignis.shiftKey ? "ende" : "anfang") : ereignis.shiftKey ? "ecke" : "feld";
    verschiebe(griff, { ...e }, r[0] * schritt, r[1] * schritt);
  }

  function zahl(feld: "x" | "y" | "breite" | "hoehe" | "zu_x" | "zu_y" | "dauer" | "alle" | "streuung" | "anzahl", ereignis: Event) {
    const wert = Number((ereignis.currentTarget as HTMLInputElement).value.replace(",", "."));
    if (e && Number.isFinite(wert)) e[feld] = wert;
  }

  // ---------- Feinere Einstellungen ----------
  const feines = $derived(e ? einstellungenFuer(e.art) : []);
  const andereNamen = $derived(liste.filter((x, i) => i !== gewaehlt && x.name.trim()).map((x) => x.name.trim()));
  const hatFeines = $derived(!!e && feines.some((s) => e[s.feld] !== undefined && e[s.feld] !== null));
  const mitPunkten = $derived(!!e && (e.art === "lauflicht" || e.art === "lichter"));

  /** Setzt einen feineren Wert. Leer nimmt ihn heraus: Dann gilt, was die Art vorsieht. */
  function setze(feld: Einstellung["feld"], wert: unknown) {
    if (!e) return;
    const ziel = e as Record<string, unknown>;
    if (wert === undefined || wert === null || wert === "" || (typeof wert === "number" && !Number.isFinite(wert))) delete ziel[feld];
    else ziel[feld] = wert;
  }
  function zahlFein(feld: Einstellung["feld"], ereignis: Event) {
    const text = (ereignis.currentTarget as HTMLInputElement).value.trim().replace(",", ".");
    setze(feld, text === "" ? undefined : Number(text));
  }
  const punkteText = (punkte: unknown) =>
    Array.isArray(punkte) ? punkte.map(([x, y]: [number, number]) => `${runde(x)}, ${runde(y)}`).join("; ") : "";
  function punkteLesen(ereignis: Event) {
    const text = (ereignis.currentTarget as HTMLInputElement).value;
    const punkte = text
      .split(";")
      .map((teil) => teil.split(",").map((z) => Number(z.trim())))
      .filter((p) => p.length === 2 && p.every((z) => Number.isFinite(z)))
      .map(([x, y]) => [grenze(x, 0, 100), grenze(y, 0, 100)] as [number, number]);
    setze("punkte", punkte.length > 0 ? punkte : undefined);
  }
  /** Mit Strg-Klick ins Bild setzt man bei Lichtern einen festen Punkt. */
  function punktSetzen(ereignis: MouseEvent) {
    if (!e || !mitPunkten || !(ereignis.ctrlKey || ereignis.metaKey) || !buehne) return;
    const r = buehne.getBoundingClientRect();
    if (r.width < 1 || r.height < 1) return;
    const punkt: [number, number] = [runde(((ereignis.clientX - r.left) / r.width) * 100), runde(((ereignis.clientY - r.top) / r.height) * 100)];
    setze("punkte", [...(e.punkte ?? []), punkt]);
  }

  async function speichere() {
    try {
      const gespeichert = await z.speichereEffekte(bild.pfad, kopie(liste));
      liste = kopie(gespeichert);
      gewaehlt = Math.min(gewaehlt, Math.max(0, liste.length - 1));
      meldung = { art: "erfolg", text: liste.length === 0 ? "Das Bild hat jetzt keine Effekte mehr." : "Die Effekte sind gespeichert." };
    } catch (fehler) {
      meldung = { art: "fehler", text: fehlertext(fehler) };
    }
  }
  function verwirf() {
    liste = kopie(bild.effekte ?? []);
    gewaehlt = 0;
    meldung = null;
  }
</script>

<section class="editor" data-testid="effekt-editor" aria-label={`Effekte für ${dateiname(bild.pfad)}`}>
  <header>
    <h3>Effekte für „{dateiname(bild.pfad)}“</h3>
    <Knopf art="still" onclick={onschliessen}>Schließen</Knopf>
  </header>

  <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
  <div class="buehne" bind:this={buehne} style:aspect-ratio={`${masse.b} / ${masse.h}`} onpointermove={ziehe} onpointerup={() => (zug = null)} onpointercancel={() => (zug = null)} onclick={punktSetzen}>
    <img bind:this={bildelement} src={dateiUrl(bild.pfad)} alt="" onload={geladen} />
    <Effekte effekte={liste} bildbreite={masse.b} bildhoehe={masse.h} passung="contain" {bildelement} ebenen={(name) => dateiUrl(ebenenpfad(bild.pfad, name))} />
    {#if e && mitPunkten && e.punkte}
      {#each e.punkte as [px, py], i (i)}
        <span class="fixpunkt" style:left={`${px}%`} style:top={`${py}%`} aria-hidden="true">{i + 1}</span>
      {/each}
    {/if}
    {#if e}
      {#if istStrecke(e.art)}
        <svg class="strecke" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
          <line x1={e.x} y1={e.y} x2={e.zu_x ?? 50} y2={e.zu_y ?? 50} />
        </svg>
        <button type="button" class="punkt" data-testid="effekt-anfang" aria-label="Anfang der Strecke. Pfeiltasten verschieben." style:left={`${e.x}%`} style:top={`${e.y}%`} onpointerdown={(ev) => greife(ev, "anfang")} onkeydown={taste}>A</button>
        <button type="button" class="punkt" data-testid="effekt-ende" aria-label="Ende der Strecke. Pfeiltasten verschieben." style:left={`${e.zu_x ?? 50}%`} style:top={`${e.zu_y ?? 50}%`} onpointerdown={(ev) => greife(ev, "ende")} onkeydown={(ev) => taste(ev, true)}>E</button>
      {:else}
        <div
          class="feld"
          data-testid="effekt-feld"
          role="button"
          tabindex="0"
          aria-label={`Feld von ${e.name || anzeige(e.art)}. Pfeiltasten verschieben, mit Umschalt ändern sie die Größe.`}
          style:left={`${e.x}%`}
          style:top={`${e.y}%`}
          style:width={`${e.breite}%`}
          style:height={`${e.hoehe}%`}
          onpointerdown={(ev) => greife(ev, "feld")}
          onkeydown={taste}
        >
          <span class="ecke" data-testid="effekt-ecke" onpointerdown={(ev) => greife(ev, "ecke")}></span>
        </div>
      {/if}
    {/if}
  </div>
  <p class="leise klein">
    Zieh das Feld mit der Maus an seine Stelle und an der Ecke rechts unten auf seine Größe. Die Pfeiltasten schieben fein (mit Alt noch feiner), mit
    Umschalt ändern sie die Größe. Alle Orte stehen in Prozent des Bildes und passen deshalb bei jeder Auflösung. Eigene Ebenen-Bilder
    gehören in einen Ordner neben dem Bild, der wie das Bild mit dem Zusatz „.ebenen“ heißt.
  </p>

  <div class="spalten">
    <div class="liste">
      {#if liste.length === 0}
        <p class="leise" data-testid="effekt-liste">Dieses Bild hat noch keine Effekte.</p>
      {:else}
        <ul data-testid="effekt-liste">
          {#each liste as eintrag, i (i)}
            <li>
              <button type="button" class="eintrag" class:aktiv={i === gewaehlt} class:aus={!eintrag.an} aria-pressed={i === gewaehlt} onclick={() => (gewaehlt = i)}>
                {eintrag.name || anzeige(eintrag.art)}
              </button>
            </li>
          {/each}
        </ul>
      {/if}
      <label class="zeile">
        <span>Neuer Effekt</span>
        <select bind:value={neueArt} data-testid="effekt-neue-art">
          {#each EFFEKTARTEN as a (a.wert)}<option value={a.wert}>{a.anzeige}</option>{/each}
        </select>
      </label>
      <div><Knopf art="still" onclick={fuegeHinzu}>Hinzufügen</Knopf></div>
    </div>

    {#if e}
      <div class="werte" data-testid="effekt-werte">
        <label class="zeile breit"><span>Name</span><input type="text" maxlength="60" bind:value={e.name} /></label>
        <label class="zeile breit">
          <span>Art</span>
          <select value={e.art} onchange={(ev) => wechsleArt(ev.currentTarget.value as Effektart)}>
            {#each EFFEKTARTEN as a (a.wert)}<option value={a.wert}>{a.anzeige}</option>{/each}
          </select>
        </label>
        <label class="zeile"><span>{istStrecke(e.art) ? "Anfang x (%)" : "x (%)"}</span><input type="number" step="0.1" value={e.x} oninput={(ev) => zahl("x", ev)} /></label>
        <label class="zeile"><span>{istStrecke(e.art) ? "Anfang y (%)" : "y (%)"}</span><input type="number" step="0.1" value={e.y} oninput={(ev) => zahl("y", ev)} /></label>
        {#if istStrecke(e.art)}
          <label class="zeile"><span>Ende x (%)</span><input type="number" step="0.1" value={e.zu_x ?? 50} oninput={(ev) => zahl("zu_x", ev)} /></label>
          <label class="zeile"><span>Ende y (%)</span><input type="number" step="0.1" value={e.zu_y ?? 50} oninput={(ev) => zahl("zu_y", ev)} /></label>
          <label class="zeile"><span>Größe (%)</span><input type="number" step="0.1" min="0" value={e.breite} oninput={(ev) => zahl("breite", ev)} /></label>
        {:else}
          <label class="zeile"><span>Breite (%)</span><input type="number" step="0.1" min="0.5" value={e.breite} oninput={(ev) => zahl("breite", ev)} /></label>
          <label class="zeile"><span>Höhe (%)</span><input type="number" step="0.1" min="0.5" value={e.hoehe} oninput={(ev) => zahl("hoehe", ev)} /></label>
        {/if}
        <label class="zeile">
          <span>Stärke ({Math.round(e.staerke * 100)} %)</span>
          <input type="range" min="0" max="100" value={Math.round(e.staerke * 100)} oninput={(ev) => (e.staerke = Number(ev.currentTarget.value) / 100)} />
        </label>
        <label class="zeile"><span>Dauer (Sekunden)</span><input type="number" step="0.1" min="0.05" value={e.dauer} oninput={(ev) => zahl("dauer", ev)} /></label>
        <label class="zeile"><span>Alle … Sekunden (0: dauernd)</span><input type="number" step="1" min="0" value={e.alle} oninput={(ev) => zahl("alle", ev)} /></label>
        <label class="zeile"><span>Unregelmäßig um ± Sekunden</span><input type="number" step="1" min="0" value={e.streuung} oninput={(ev) => zahl("streuung", ev)} /></label>
        <label class="zeile"><span>Anzahl (0: von selbst)</span><input type="number" step="1" min="0" max="400" value={e.anzahl} oninput={(ev) => zahl("anzahl", ev)} /></label>
        <label class="zeile"><span>Farbe</span><input type="color" bind:value={e.farbe} /></label>
        <label class="haken"><input type="checkbox" bind:checked={e.an} /> <span>Eingeschaltet</span></label>
        <div><Knopf art="still" onclick={entferne}>Diesen Effekt entfernen</Knopf></div>

        <details class="feines breit" open={hatFeines} data-testid="effekt-feines">
          <summary>Feinere Einstellungen{hatFeines ? " (genutzt)" : ""}</summary>
          <p class="leise klein">Leer lassen heißt: Es gilt, was die Art von sich aus tut.</p>
          <div class="werte">
            {#each feines as s (s.feld)}
              {#if s.typ === "zahl"}
                <label class="zeile">
                  <span>{s.anzeige}</span>
                  <input type="number" step={s.schritt ?? 0.1} placeholder={s.leer ?? "von selbst"} value={e[s.feld] ?? ""} oninput={(ev) => zahlFein(s.feld, ev)} />
                </label>
              {:else if s.typ === "wahl"}
                <label class="zeile">
                  <span>{s.anzeige}</span>
                  <select value={e[s.feld] ?? ""} onchange={(ev) => setze(s.feld, ev.currentTarget.value)}>
                    <option value="">Von selbst</option>
                    {#each s.werte ?? [] as w (w.wert)}<option value={w.wert}>{w.anzeige}</option>{/each}
                  </select>
                </label>
              {:else if s.typ === "effekt"}
                <label class="zeile">
                  <span>{s.anzeige}</span>
                  <select value={e[s.feld] ?? ""} onchange={(ev) => setze(s.feld, ev.currentTarget.value)}>
                    <option value="">An keinem</option>
                    {#each andereNamen as n (n)}<option value={n}>{n}</option>{/each}
                  </select>
                </label>
              {:else if s.typ === "farbe"}
                <label class="zeile">
                  <span>{s.anzeige}</span>
                  <span class="farbwahl">
                    <input type="color" value={e[s.feld] ?? e.farbe} oninput={(ev) => setze(s.feld, ev.currentTarget.value)} />
                    {#if e[s.feld]}<Knopf art="still" onclick={() => setze(s.feld, undefined)}>Ohne</Knopf>{/if}
                  </span>
                </label>
              {:else if s.typ === "haken"}
                <label class="haken">
                  <input type="checkbox" checked={s.feld === "ruhezone" ? e.ruhezone !== false : e[s.feld] === true} onchange={(ev) => setze(s.feld, s.feld === "ruhezone" ? (ev.currentTarget.checked ? undefined : false) : ev.currentTarget.checked || undefined)} />
                  <span>{s.anzeige}</span>
                </label>
              {:else if s.typ === "punkte"}
                <label class="zeile breit">
                  <span>{s.anzeige}. Mit Strg-Klick ins Bild kommt ein Punkt dazu.</span>
                  <input type="text" value={punkteText(e.punkte)} onchange={punkteLesen} />
                </label>
              {:else}
                <label class="zeile breit">
                  <span>{s.anzeige}</span>
                  <input type="text" value={e[s.feld] ?? ""} placeholder="etwa Kopf.png" onchange={(ev) => setze(s.feld, ev.currentTarget.value.trim())} />
                </label>
              {/if}
            {/each}
          </div>
        </details>
      </div>
    {/if}
  </div>

  <div class="reihe">
    <Knopf onclick={speichere} disabled={!geaendert}>Speichern</Knopf>
    <Knopf art="still" onclick={verwirf} disabled={!geaendert}>Verwerfen</Knopf>
  </div>
  {#if meldung}
    <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
  {/if}
</section>

<style>
  .editor {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-3);
  }
  h3 {
    margin: 0;
    font-size: var(--text-normal);
  }
  .buehne {
    position: relative;
    width: 100%;
    overflow: hidden;
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    touch-action: none;
    user-select: none;
  }
  .buehne img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  .feld {
    position: absolute;
    box-sizing: border-box;
    border: 2px dashed var(--akzent);
    background: color-mix(in oklab, var(--akzent) 12%, transparent);
    cursor: move;
  }
  .feld:focus-visible,
  .punkt:focus-visible {
    outline: 2px solid var(--text);
    outline-offset: 2px;
  }
  .ecke {
    position: absolute;
    right: -7px;
    bottom: -7px;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: var(--akzent);
    cursor: nwse-resize;
  }
  .strecke {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
  .strecke line {
    stroke: var(--akzent);
    stroke-width: 2;
    stroke-dasharray: 6 4;
    vector-effect: non-scaling-stroke;
  }
  .punkt {
    position: absolute;
    width: 22px;
    height: 22px;
    margin: -11px 0 0 -11px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: var(--akzent);
    color: var(--flaeche-0);
    font-size: var(--text-klein);
    font-weight: 700;
    cursor: move;
  }
  .spalten {
    display: grid;
    grid-template-columns: minmax(12rem, 1fr) minmax(0, 2fr);
    gap: var(--abstand-4);
    align-items: start;
  }
  .liste {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .eintrag {
    width: 100%;
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .eintrag.aktiv {
    border-color: var(--akzent);
    background: var(--flaeche-3);
  }
  .eintrag.aus {
    color: var(--text-leise);
    text-decoration: line-through;
  }
  .werte {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(11rem, 1fr));
    gap: var(--abstand-2) var(--abstand-3);
    align-items: end;
  }
  .zeile {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .breit {
    grid-column: 1 / -1;
  }
  .zeile input:not([type="range"]):not([type="color"]),
  .zeile select {
    min-height: var(--ziel);
    width: 100%;
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .zeile input[type="color"] {
    width: 100%;
    min-height: var(--ziel);
    padding: 0;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
  }
  .haken {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
  }
  .reihe {
    display: flex;
    gap: var(--abstand-2);
  }
  .feines {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding-top: var(--abstand-2);
    border-top: var(--rahmen) solid var(--rand);
  }
  .feines summary {
    cursor: pointer;
    color: var(--text);
  }
  .farbwahl {
    display: flex;
    gap: var(--abstand-2);
    align-items: center;
  }
  .fixpunkt {
    position: absolute;
    width: 16px;
    height: 16px;
    margin: -8px 0 0 -8px;
    border-radius: 50%;
    background: var(--akzent);
    color: var(--flaeche-0);
    font-size: 10px;
    line-height: 16px;
    text-align: center;
    pointer-events: none;
  }
  .klein {
    font-size: var(--text-klein);
  }
  .leise {
    margin: 0;
    color: var(--text-leise);
  }
</style>
