<script lang="ts">
  // Einstellungen › Allgemeines › Einrichtungsassistent (Schritt 15): Welche
  // fünf Punkte in Klein und welche fünf zusätzlich in Groß stehen, in welcher
  // Reihenfolge, was empfohlen wird, eigene Hinweise und Texte. Je einmal für
  // die Spielleitung und für die Spieler; die Spieler-Fassung reist mit dem
  // Spielerpaket und dem Spielerarchiv. Nur die Spielleitung sieht die Karte.
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import {
    geordnet,
    gruppenname,
    haken as hakenVon,
    HAKEN,
    istNeu,
    KATALOG,
    type Eintrag,
    type Rolle,
  } from "../lib/einrichtung/katalog";
  import {
    fehlertext,
    ladeEinrichtung,
    passeEinrichtungAn,
    type Einrichtungsanpassung,
    type Empfehlungsanpassung,
    type Nachtragsart,
  } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  let fuer = $state<Rolle>("admin");
  let admin = $state<Einrichtungsanpassung>({});
  let spieler = $state<Einrichtungsanpassung>({});
  let nachtrag = $state<Nachtragsart>("automatisch");
  let geladen = $state(false);
  let geaendert = $state(false);
  let offen = $state<string | null>(null);
  let meldung = $state<{ art: "erfolg" | "fehler" | "info"; text: string } | null>(null);
  let gezogen = $state<string | null>(null);

  $effect(() => {
    ladeEinrichtung()
      .then((s) => {
        admin = s.admin ?? {};
        spieler = s.spieler ?? {};
        nachtrag = s.nachtrag ?? "automatisch";
        geladen = true;
      })
      .catch((e) => (meldung = { art: "fehler", text: fehlertext(e) }));
  });

  const entwurf = $derived(fuer === "admin" ? admin : spieler);
  const liste = $derived(geordnet(fuer, entwurf));
  const h = $derived(hakenVon(fuer, entwurf));

  function aendere(teil: Partial<Einrichtungsanpassung>) {
    const neu = { ...entwurf, ...teil };
    if (fuer === "admin") admin = neu;
    else spieler = neu;
    geaendert = true;
    meldung = null;
  }

  function setzeHaken(e: Eintrag, spalte: "klein" | "gross", an: boolean) {
    let klein = h.klein.filter((k) => k !== e.kennung);
    let gross = h.gross.filter((k) => k !== e.kennung);
    if (an && spalte === "klein") klein = [...klein, e.kennung];
    if (an && spalte === "gross") gross = [...gross, e.kennung];
    aendere({ klein, gross });
  }

  function verschiebe(kennung: string, nach: number) {
    const reihe = liste.map((e) => e.kennung).filter((k) => k !== kennung);
    const ziel = Math.max(0, Math.min(reihe.length, nach));
    reihe.splice(ziel, 0, kennung);
    aendere({ reihenfolge: reihe });
  }

  // Ziehen mit Maus oder Finger: Der Griff fängt den Zeiger, die Zeile unter ihm ist das Ziel.
  function beginneZiehen(ereignis: PointerEvent, kennung: string) {
    ereignis.preventDefault();
    (ereignis.currentTarget as HTMLElement).setPointerCapture?.(ereignis.pointerId);
    gezogen = kennung;
  }
  function ziehe(ereignis: PointerEvent) {
    if (!gezogen) return;
    const zeile = document.elementFromPoint?.(ereignis.clientX, ereignis.clientY)?.closest<HTMLElement>("[data-punkt]");
    const ziel = zeile?.dataset.punkt;
    if (!ziel || ziel === gezogen) return;
    verschiebe(
      gezogen,
      liste.findIndex((e) => e.kennung === ziel),
    );
  }
  const beendeZiehen = () => (gezogen = null);

  function taste(ereignis: KeyboardEvent, kennung: string, i: number) {
    if (ereignis.key === "ArrowUp" || ereignis.key === "ArrowDown") {
      ereignis.preventDefault();
      verschiebe(kennung, i + (ereignis.key === "ArrowUp" ? -1 : 1));
      // Der Griff behält den Fokus, damit man weiter schieben kann.
      queueMicrotask(() => document.querySelector<HTMLElement>(`[data-griff="${kennung}"]`)?.focus());
    }
  }

  function setzeEmpfehlung(e: Eintrag, teil: Partial<Empfehlungsanpassung>) {
    const alt = entwurf.empfehlungen?.[e.kennung] ?? {};
    const neu: Empfehlungsanpassung = { ...alt, ...teil };
    const empfehlungen = { ...(entwurf.empfehlungen ?? {}) };
    if (!neu.aus && neu.wert === undefined && !neu.text) delete empfehlungen[e.kennung];
    else empfehlungen[e.kennung] = neu;
    aendere({ empfehlungen });
  }

  function setzeHinweis(e: Eintrag, text: string) {
    const hinweise = { ...(entwurf.hinweise ?? {}) };
    if (text.trim()) hinweise[e.kennung] = text;
    else delete hinweise[e.kennung];
    aendere({ hinweise });
  }

  async function speichere() {
    try {
      const s = await passeEinrichtungAn({ ...$state.snapshot(admin), katalog: KATALOG.stand }, { ...$state.snapshot(spieler), katalog: KATALOG.stand }, nachtrag);
      admin = s.admin;
      spieler = s.spieler;
      nachtrag = s.nachtrag;
      z.einrichtungsstand = s;
      geaendert = false;
      meldung = { art: "erfolg", text: "Gespeichert. Die Fassung für Spieler reist mit dem nächsten Abgleich zu ihnen." };
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    }
  }

  function werkszustand() {
    if (fuer === "admin") admin = {};
    else spieler = {};
    geaendert = true;
    meldung = { art: "info", text: "Der Werkszustand ist eingetragen. Mit „Speichern“ gilt er." };
  }

  const vorschau = () => z.oeffneEinrichtung({ art: "vorschau", rolle: fuer, anpassung: $state.snapshot(entwurf) as Einrichtungsanpassung });

  /** Der Wert einer Wahl als Text für die Auswahl (Werte können Zahlen sein). */
  const alsText = (wert: unknown) => JSON.stringify(wert ?? null);
</script>

<Karte gross titel="Einrichtungsassistent anpassen">
  <div class="reiter" role="group" aria-label="Für wen">
    <button type="button" aria-pressed={fuer === "admin"} onclick={() => (fuer = "admin")}>Für dich</button>
    <button type="button" aria-pressed={fuer === "spieler"} onclick={() => (fuer = "spieler")}>Für Spieler</button>
  </div>
  <p class="leise klein">
    {#if fuer === "admin"}
      Klein zeigt bis zu {HAKEN} Punkte, Groß bis zu {HAKEN} weitere. Vollständig zeigt immer alles. Der Datenordner steht immer in Klein.
    {:else}
      So sieht der Assistent bei deinen Spielern aus. Er zeigt nie etwas, das nur die Spielleitung betrifft, und schlägt nur vor.
    {/if}
  </p>
  {#if meldung}<Hinweis art={meldung.art}>{meldung.text}</Hinweis>{/if}

  {#if !geladen}
    <p class="leise">Lade …</p>
  {:else}
    <div class="zaehler">
      <span data-testid="zaehler-klein">Klein: {h.klein.length} von {HAKEN}</span>
      <span data-testid="zaehler-gross">Groß: {h.gross.length} von {HAKEN}</span>
    </div>
    {#if h.klein.length < HAKEN || h.gross.length < HAKEN}
      <p class="leise klein">Weniger als {HAKEN} Haken in einer Spalte sind erlaubt; die Stufe ist dann eben kürzer.</p>
    {/if}

    <ol class="liste" onpointermove={ziehe} onpointerup={beendeZiehen} onpointercancel={beendeZiehen}>
      {#each liste as e, i (e.kennung)}
        {@const klein = h.klein.includes(e.kennung)}
        {@const gross = h.gross.includes(e.kennung)}
        {@const emp = entwurf.empfehlungen?.[e.kennung]}
        <li data-punkt={e.kennung} class:gezogen={gezogen === e.kennung}>
          <div class="zeile">
            <button
              type="button"
              class="griff"
              data-griff={e.kennung}
              aria-label="{e.titel} verschieben (Pfeiltasten)"
              onpointerdown={(ev) => beginneZiehen(ev, e.kennung)}
              onkeydown={(ev) => taste(ev, e.kennung, i)}>⋮⋮</button
            >
            <span class="titel">
              <strong>{e.titel}</strong>
              <span class="leise klein">{gruppenname(e.gruppe)}</span>
              {#if istNeu(e, entwurf)}<span class="neu">neu</span>{/if}
            </span>
            <label class="haken">
              <input
                type="checkbox"
                checked={klein}
                disabled={e.pflicht || (!klein && h.klein.length >= HAKEN)}
                onchange={(ev) => setzeHaken(e, "klein", ev.currentTarget.checked)}
              />
              Klein
            </label>
            <label class="haken">
              <input
                type="checkbox"
                checked={gross}
                disabled={e.pflicht || klein || (!gross && h.gross.length >= HAKEN)}
                onchange={(ev) => setzeHaken(e, "gross", ev.currentTarget.checked)}
              />
              Groß
            </label>
            <Knopf art="still" aria-label="{e.titel} nach oben" disabled={i === 0} onclick={() => verschiebe(e.kennung, i - 1)}>↑</Knopf>
            <Knopf art="still" aria-label="{e.titel} nach unten" disabled={i === liste.length - 1} onclick={() => verschiebe(e.kennung, i + 1)}>↓</Knopf>
            <Knopf art="still" aria-expanded={offen === e.kennung} onclick={() => (offen = offen === e.kennung ? null : e.kennung)}>Empfehlung und Hinweis</Knopf>
          </div>
          {#if offen === e.kennung}
            <div class="einzelheiten">
              {#if e.empfehlung}
                <p class="klein">
                  Ab Werk: <strong>{e.empfehlung.anzeige ?? "Empfohlen"}</strong>, weil {e.empfehlung.warum.charAt(0).toLowerCase() + e.empfehlung.warum.slice(1)}
                </p>
                <label class="haken">
                  <input type="checkbox" checked={!!emp?.aus} onchange={(ev) => setzeEmpfehlung(e, { aus: ev.currentTarget.checked })} />
                  Hier nichts empfehlen
                </label>
                {#if !emp?.aus}
                  {#if e.empfehlung.art === "wahl" && e.empfehlung.optionen}
                    <Auswahl
                      beschriftung="Empfohlener Wert"
                      wert={alsText(emp?.wert ?? e.empfehlung.wert)}
                      moeglichkeiten={e.empfehlung.optionen.map((o) => ({ wert: alsText(o.wert), anzeige: o.anzeige }))}
                      onchange={(ev) => setzeEmpfehlung(e, { wert: JSON.parse(ev.currentTarget.value) })}
                    />
                  {:else if e.empfehlung.art === "schalter"}
                    <label class="haken">
                      <input
                        type="checkbox"
                        checked={(emp?.wert ?? e.empfehlung.wert) === true}
                        onchange={(ev) => setzeEmpfehlung(e, { wert: ev.currentTarget.checked })}
                      />
                      Empfohlen: an
                    </label>
                  {/if}
                  <label class="feld">
                    <span>Eigene Begründung (leer: die ab Werk)</span>
                    <input type="text" maxlength={300} value={emp?.text ?? ""} onchange={(ev) => setzeEmpfehlung(e, { text: ev.currentTarget.value.trim() || null })} />
                  </label>
                {/if}
              {:else}
                <p class="leise klein">Dieser Punkt empfiehlt ab Werk nichts.</p>
              {/if}
              <label class="feld">
                <span>Eigener Hinweis bei diesem Punkt</span>
                <textarea rows="2" maxlength={2000} value={entwurf.hinweise?.[e.kennung] ?? ""} onchange={(ev) => setzeHinweis(e, ev.currentTarget.value)}></textarea>
              </label>
            </div>
          {/if}
        </li>
      {/each}
    </ol>

    <label class="feld">
      <span>Eigener Willkommenstext (leer: der ab Werk)</span>
      <textarea rows="2" maxlength={2000} value={entwurf.willkommen ?? ""} onchange={(ev) => aendere({ willkommen: ev.currentTarget.value.trim() || null })}></textarea>
    </label>
    <label class="feld">
      <span>Eigener Abschlusstext (leer: der ab Werk)</span>
      <textarea rows="2" maxlength={2000} value={entwurf.abschluss ?? ""} onchange={(ev) => aendere({ abschluss: ev.currentTarget.value.trim() || null })}></textarea>
    </label>
    {#if fuer === "admin"}
      <Auswahl
        beschriftung="Nach einem Update mit neuen Punkten"
        wert={nachtrag}
        moeglichkeiten={[
          { wert: "automatisch", anzeige: "Nachtrag öffnet sich von selbst" },
          { wert: "hinweis", anzeige: "Kleiner Hinweis unten rechts" },
        ]}
        onchange={(ev) => {
          nachtrag = ev.currentTarget.value as Nachtragsart;
          geaendert = true;
        }}
      />
    {/if}

    <div class="reihe">
      <Knopf art="haupt" disabled={!geaendert} onclick={speichere}>Speichern</Knopf>
      <Knopf onclick={vorschau}>Vorschau</Knopf>
      <Knopf art="still" onclick={werkszustand}>Werkszustand</Knopf>
    </div>
    <p class="leise klein">Die Vorschau zeigt den Assistenten so, wie er hier eingestellt ist, und ändert nichts.</p>
  {/if}
</Karte>

<style>
  .reiter {
    display: flex;
    gap: var(--abstand-1);
  }
  .reiter button {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: none;
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  .reiter button[aria-pressed="true"] {
    background: var(--flaeche-1);
    font-weight: 600;
  }
  .zaehler {
    display: flex;
    gap: var(--abstand-4);
    font-weight: 600;
  }
  .liste {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .liste li {
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    padding: var(--abstand-1) var(--abstand-2);
  }
  .liste li.gezogen {
    border-color: var(--akzent);
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  .griff {
    min-width: var(--ziel);
    min-height: var(--ziel);
    border: none;
    background: none;
    color: var(--text-leise);
    font: inherit;
    cursor: grab;
    touch-action: none;
  }
  .titel {
    display: flex;
    flex: 1 1 12rem;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--abstand-2);
  }
  .neu {
    padding: 0 var(--abstand-2);
    border-radius: var(--ecke-rund);
    background: var(--verlauf-akzent);
    color: var(--auf-akzent);
    font-size: var(--text-klein);
    font-weight: 600;
  }
  .haken {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-1);
    min-height: var(--ziel);
  }
  .einzelheiten {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-2) 0 var(--abstand-2) calc(var(--ziel) + var(--abstand-2));
  }
  .einzelheiten p {
    margin: 0;
  }
  .feld {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .feld input,
  .feld textarea {
    min-height: var(--ziel);
    padding: var(--abstand-1) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
</style>
