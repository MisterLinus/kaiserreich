<script lang="ts">
  // Eigene Regeln einer Kampagne (0.6.12): Sie liegen über den Grundregeln.
  // Wer hier spielt, rechnet danach, alle anderen nach den Grundregeln. Vor
  // jedem Speichern zeigt die App, wen es betrifft.
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import type { Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import { festeWirkungen, wirkungenAlsText, wirkungenAusText } from "../../lib/kampagne";
  import { fehlertext, liesKampagnenregeln, pruefeKampagnenregeln, type Regeleintrag, type Regelvorschau } from "../../lib/kern";

  let { blatt }: { blatt: Kampagnenblatt } = $props();
  const k = $derived(blatt.kampagne!);
  const regeln = $derived(k.regeln ?? []);
  /** Das Level, zu dem eine Zeile der Leveltabelle gehört. */
  const levelVon = (e: Regeleintrag) => Math.min(...(e.wirkungen ?? []).map((w) => w.ab_level ?? 0).filter((l) => l > 0), Number(/-(\d+)$/.exec(e.id)?.[1] ?? Infinity));
  const zeilen = $derived(regeln.filter((e) => e.liste === "stufe").map((e) => ({ e, level: levelVon(e) })).sort((a, b) => a.level - b.level));
  const letztes = $derived(Math.max(0, ...zeilen.map((x) => x.level).filter(Number.isFinite)));
  const uebrige = $derived(regeln.filter((e) => e.liste !== "stufe" && e.liste !== "ersetzt" && e.liste !== "entfaellt").length);

  /** Was gespeichert werden soll, mit dem, was die App dazu sagt. */
  let offen = $state<{ neu: Regeleintrag[]; vorschau: Regelvorschau; was: string } | null>(null);
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  let aendert = $state<{ id: string; text: string; rechnet: string } | null>(null);
  /** Ziele, die in den eigenen Regeln schon vorkommen: als Hilfe beim Schreiben. */
  const ziele = $derived([...new Set(regeln.flatMap((e) => (e.wirkungen ?? []).map((w) => w.ziel ?? "")).filter(Boolean))].sort());
  function pruefeZeile(e: Regeleintrag, level: number) {
    if (!aendert) return;
    const { wirkungen, fehler: f } = wirkungenAusText(e, aendert.rechnet, Number.isFinite(level) ? level : 0);
    if (f.length) return void (fehler = f.join(" "));
    void zeige(regeln.map((x) => (x.id === e.id ? { ...x, text: aendert!.text.trim(), wirkungen } : x)), `Level ${level} geändert`);
  }
  let grenze = $state("");
  $effect(() => void (grenze = k.level_bis ? String(k.level_bis) : ""));

  async function zeige(neu: Regeleintrag[], was: string) {
    [fehler, laeuft] = [null, true];
    try {
      offen = { neu, vorschau: await pruefeKampagnenregeln(k.id, neu), was };
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
  }
  async function liesEin() {
    [fehler, laeuft] = [null, true];
    try {
      const d = await liesKampagnenregeln(k.id);
      if (d) offen = { neu: d.eintraege, vorschau: d.vorschau, was: "Eigene Regeln eingelesen" };
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
  }
  async function uebernimm() {
    if (!offen) return;
    const { neu, was } = $state.snapshot(offen) as NonNullable<typeof offen>;
    if (await blatt.aendere((x) => ({ ...x, regeln: neu }), was)) [offen, aendert] = [null, null];
  }
  const setzeGrenze = () => {
    const n = Math.max(0, Math.round(Number(grenze) || 0));
    if (n !== (k.level_bis ?? 0)) void blatt.aendere((x) => ({ ...x, level_bis: n }), n ? `Aufstieg bis Level ${n} freigegeben` : "Aufstieg ohne Grenze");
  };
</script>

<section aria-labelledby="eigeneregeln">
  <h3 id="eigeneregeln">Eigene Regeln dieser Kampagne</h3>
  {#if regeln.length}
    <p class="leise">{zeilen.length} {zeilen.length === 1 ? "Zeile" : "Zeilen"} in der Leveltabelle{letztes ? `, bis Level ${letztes}` : ""}{uebrige ? `, dazu ${uebrige === 1 ? "1 weiterer Eintrag" : `${uebrige} weitere Einträge`}` : ""}. Charaktere dieser Kampagne rechnen danach, alle anderen nach den Grundregeln.</p>
  {:else}
    <p class="leise">Keine. Charaktere dieser Kampagne rechnen nach den Grundregeln. Eigene Regeln, etwa eine eigene Leveltabelle, liest du aus einer Datei ein.</p>
  {/if}
  <div class="zeile">
    <Knopf disabled={laeuft} onclick={liesEin}>Regeln aus Datei einlesen …</Knopf>
    {#if regeln.length}<Knopf art="still" disabled={laeuft} onclick={() => zeige([], "Eigene Regeln entfernt")}>Eigene Regeln entfernen</Knopf>{/if}
  </div>
  {#if fehler}<Hinweis art="fehler" ruhig>{fehler}</Hinweis>{/if}

  {#if offen}
    <div class="vorschau" role="group" aria-label="Das ändert sich">
      <h4>Das ändert sich</h4>
      {#each offen.vorschau.fehler as f (f)}<Hinweis art="fehler" ruhig>{f}</Hinweis>{/each}
      {#if !offen.vorschau.betroffen.length}
        <p>{offen.vorschau.gleich ? `Bei ${offen.vorschau.gleich === 1 ? "dem einen Charakter" : `keinem der ${offen.vorschau.gleich} Charaktere`} dieser Kampagne ändert sich ${offen.vorschau.gleich === 1 ? "keine" : "eine"} Zahl.` : "In dieser Kampagne spielt noch kein Charakter."}</p>
      {/if}
      {#each offen.vorschau.betroffen as b (b.bogen)}
        <div>
          <strong>{b.name || "Ohne Namen"}</strong>: {b.anzahl} {b.anzahl === 1 ? "Wert ändert" : "Werte ändern"} sich.
          <ul>
            {#each b.werte as [name, vorher, nachher] (name)}<li>{name}: {vorher || "nichts"} wird {nachher || "nichts"}</li>{/each}
            {#if b.anzahl > b.werte.length}<li>und {b.anzahl - b.werte.length} weitere</li>{/if}
          </ul>
        </div>
      {/each}
      <div class="zeile">
        <Knopf art="haupt" disabled={laeuft || offen.vorschau.fehler.length > 0} onclick={uebernimm}>Übernehmen</Knopf>
        <Knopf art="still" onclick={() => (offen = null)}>Verwerfen</Knopf>
      </div>
    </div>
  {/if}

  {#if regeln.length}
    <div class="zeile unten">
      <Textfeld beschriftung="Aufstieg freigegeben bis Level (leer: ohne Grenze)" type="number" min="0" bind:wert={grenze} onchange={setzeGrenze} />
    </div>
    <p class="leise">Über dieses Level steigt bei den Spielern niemand auf. Du selbst kannst es weiter.</p>
    <Schalter beschriftung="Spätere Zeilen der Leveltabelle den Spielern schon zeigen" bind:an={() => !!k.spaeter_zeigen, (an) => void blatt.aendere((x) => ({ ...x, spaeter_zeigen: an }), an ? "Spätere Level sichtbar" : "Spätere Level verborgen")} />
    <details>
      <summary>Leveltabelle ansehen und ändern</summary>
      <ul class="tabelle">
        {#each zeilen as { e, level } (e.id)}
          <li class:zu={!!k.level_bis && level > k.level_bis}>
            <span class="level">{Number.isFinite(level) ? `Level ${level}` : e.name}</span>
            {#if aendert?.id === e.id}
              <span class="feld">
                <Textfeld beschriftung={`Text für Level ${level}`} bind:wert={aendert.text} />
                <label class="rechnet"><span>Was Level {level} rechnet, je Zeile „Ziel Wert“</span><textarea rows="3" aria-label={`Was Level ${level} rechnet`} bind:value={aendert.rechnet} placeholder="leben +5"></textarea></label>
                {#if festeWirkungen(e)}<span class="leise">{festeWirkungen(e)} weitere {festeWirkungen(e) === 1 ? "Wirkung ist" : "Wirkungen sind"} zu verwickelt für dieses Feld und {festeWirkungen(e) === 1 ? "bleibt" : "bleiben"}, wie {festeWirkungen(e) === 1 ? "sie ist" : "sie sind"}.</span>{/if}
              </span>
              <Knopf disabled={laeuft} onclick={() => pruefeZeile(e, level)}>Prüfen</Knopf>
              <Knopf art="still" onclick={() => (aendert = null)}>Abbrechen</Knopf>
            {:else}
              <span class="text">{e.text || "Noch leer"}</span>
              <Knopf art="still" aria-label={`Text für Level ${level} ändern`} onclick={() => (aendert = { id: e.id, text: e.text ?? "", rechnet: wirkungenAlsText(e) })}>Ändern</Knopf>
            {/if}
          </li>
        {/each}
      </ul>
      <p class="leise">Hier änderst du den Text einer Zeile und was sie rechnet. Vor dem Speichern siehst du, bei welchem Charakter sich welche Zahl ändert. Ein Ziel, das die Regeln nicht kennen, lehnt die Prüfung ab.{ziele.length ? ` Ziele, die in diesen Regeln vorkommen: ${ziele.join(", ")}.` : ""}</p>
    </details>
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  h3,
  h4,
  p,
  ul {
    margin: 0;
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2);
  }
  .vorschau {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .tabelle {
    padding: 0;
    list-style: none;
  }
  .tabelle li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
    padding: var(--abstand-1) 0;
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .tabelle li.zu {
    opacity: 0.7;
  }
  .level {
    flex: 0 0 5.5rem;
    font-weight: 600;
  }
  .text,
  .feld {
    flex: 1 1 16rem;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .rechnet {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .rechnet textarea {
    font: inherit;
    color: var(--text);
    background: var(--flaeche-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    padding: var(--abstand-2);
    resize: vertical;
  }
</style>
