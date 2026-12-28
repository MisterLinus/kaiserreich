<script lang="ts">
  // Unterschriften, wie die Spielleitung sie führt (0.6.14). Hier steht alles,
  // auch was noch verdeckt ist. Ob etwas gelingt, sagt die App nirgends.
  import { SvelteSet } from "svelte/reactivity";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { zeilen } from "../../lib/kampagne";
  import { kampagnen, type Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import type { Unterschriftenblatt, Vorlage } from "../../lib/kern";
  import { reihe } from "../../lib/mappen";
  import { aendereBlatt, alleFertig, entschieden, galtAlt, gibVorlageZurueck, legeVorlageAus, neuesBlatt, nimmBlatt, setzeStimmen, setzeWortlaut, stimme, stimmende, STIMMEN, VORMERKUNGEN, vormerkwort } from "../../lib/unterschriften";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";
  import Reihenknoepfe from "../Reihenknoepfe.svelte";

  let { blatt }: { blatt: Kampagnenblatt } = $props();
  const z = holeZustand();
  const k = $derived(blatt.kampagne!);
  const alle = $derived(k.blaetter ?? []);
  const waehler = $derived(stimmende(k));
  const tage = $derived(k.start?.tage ?? []);
  const vorlagen = $derived(kampagnen.stand?.vorlagen?.[k.id] ?? []);
  const gruppen = $derived([...tage.map((t) => ({ id: t.id, name: [t.name, t.titel].filter(Boolean).join(": "), blaetter: alle.filter((b) => b.tag === t.id) })), { id: "", name: tage.length ? "Ohne Tag" : "Blätter", blaetter: alle.filter((b) => !tage.some((t) => t.id === b.tag)) }].filter((g) => g.blaetter.length));
  let gewaehlt = $state<string | null>(null);
  const b = $derived(alle.find((x) => x.id === gewaehlt) ?? alle.find((x) => x.stand === "ausgelegt") ?? alle[0] ?? null);
  const an = new SvelteSet<string>();
  const waehle = (id: string) => ((gewaehlt = id), an.clear());
  const platzVon = (f: string) => zeilen(k, "plaetze").find((p) => p.fraktion === f);
  const STAND: Record<string, string> = { "": "nur bei dir", ausgelegt: "liegt aus", aufgedeckt: "aufgedeckt" };
  const setze = (neu: Partial<Unterschriftenblatt>, was: string) => blatt.aendere((x) => aendereBlatt(x, b!.id, neu), was);
  const trage = (fraktionen: string[], neu: Parameters<typeof setzeStimmen>[3], was: string) => blatt.aendere((x) => setzeStimmen(x, b!.id, fraktionen, neu), was);
  async function neu(von: Partial<Unterschriftenblatt> = {}) {
    let id = "";
    if (await blatt.aendere((x) => { const [y, i] = neuesBlatt(x, von); id = i; return y; }, von.zu ? "Nachtrag angelegt" : "Blatt angelegt")) waehle(id);
  }
  function nimmAuswahl(wie: string) {
    an.clear();
    for (const f of waehler) {
      const s = stimme(b!, f.id);
      if (wie === "alle" || (wie === "offen" && !s.stand) || (wie === "frei" && !platzVon(f.id)) || (wie === "freioffen" && !platzVon(f.id) && !s.stand) || (wie.startsWith("v:") && (s.vormerkung ?? "") === wie.slice(2))) an.add(f.id);
    }
  }
  const legeAus = (ids: string[]) => blatt.aendere((x) => ids.reduce((y, id) => aendereBlatt(y, id, { stand: "ausgelegt" }), x), ids.length === 1 ? "Blatt ausgelegt" : `${ids.length} Blätter ausgelegt`);
  // Vorlagen der Spieler
  let zurueck = $state<string | null>(null);
  let grund = $state("");
  async function nimmVorlage(v: Vorlage) {
    let id = "";
    if (await blatt.aendere((x) => { const [y, i] = legeVorlageAus(x, v); id = i; return y; }, "Vorlage ausgelegt")) {
      waehle(id);
      await kampagnen.lade();
    }
  }
  async function gibZurueck(v: Vorlage) {
    if (await blatt.aendere((x) => gibVorlageZurueck(x, v, grund.trim()), "Vorlage zurückgegeben")) {
      zurueck = null;
      grund = "";
      await kampagnen.lade();
    }
  }
</script>

{#if !k.mit_fraktionen}
  <Hinweis>Unterschrieben wird für Fraktionen. Schalte sie unter „Fraktionen“ ein.</Hinweis>
{:else if !waehler.length}
  <Hinweis>Noch stimmt keine Fraktion mit. Schalte es unter „Fraktionen“ bei jeder ein, die unterschreiben darf.</Hinweis>
{/if}

{#if vorlagen.length}
  <section class="vorlagen">
    <h3>Eingebracht von deinen Spielern</h3>
    {#each vorlagen as v (v.id)}
      <article>
        <p><strong>{v.name}</strong> <span class="leise">von {v.charakter || "Ohne Namen"}{k.fraktionen?.find((f) => f.id === v.fraktion)?.name ? `, ${k.fraktionen.find((f) => f.id === v.fraktion)!.name}` : ""}</span></p>
        <p class="wortlaut">{v.text}</p>
        {#if zurueck === v.id}
          <Textfeld beschriftung="Was du dazu sagst, freiwillig" bind:wert={grund} />
          <div class="zeile"><Knopf onclick={() => gibZurueck(v)}>Zurückgeben</Knopf><Knopf art="still" onclick={() => (zurueck = null)}>Abbrechen</Knopf></div>
        {:else}<div class="zeile"><Knopf art="haupt" onclick={() => nimmVorlage(v)}>Auslegen</Knopf><Knopf onclick={() => ((zurueck = v.id), (grund = ""))}>Zurückgeben …</Knopf></div>{/if}
      </article>
    {/each}
  </section>
{/if}

<div class="aufbau">
  <nav aria-label="Blätter">
    {#each gruppen as g (g.id)}
      {@const drin = g.blaetter.filter((x) => !x.stand && !x.zu).map((x) => x.id)}
      <h4>{g.name}</h4>
      {#each g.blaetter as x (x.id)}
        <button type="button" class:nachtrag={!!x.zu} aria-current={b?.id === x.id ? "true" : undefined} onclick={() => waehle(x.id)}><span>{x.nummer ? `${x.nummer}. ` : ""}{x.name || "Ohne Namen"}</span><small>{x.zu ? "Nachtrag, " : ""}{STAND[x.stand ?? ""]}{x.stand === "ausgelegt" ? `, ${alleFertig(k, x) ? "alle haben entschieden" : `${entschieden(k, x)} von ${waehler.length}`}` : ""}</small></button>
      {/each}
      {#if drin.length > 1 && g.id}<Knopf art="still" title="Nachträge bleiben noch bei dir" onclick={() => legeAus(drin)}>{drin.length} Blätter auslegen</Knopf>{/if}
    {/each}
    <Knopf art="still" onclick={() => neu({ tag: b?.tag })}>+ Blatt anlegen</Knopf>
    <Schalter beschriftung="Spieler dürfen eigene Vorlagen einbringen" bind:an={() => !!k.antraege, (x) => void blatt.aendere((y) => ({ ...y, antraege: x }), x ? "Eigene Vorlagen erlaubt" : "Eigene Vorlagen aus")} />
    {#if k.antraege && tage.length}<Auswahl beschriftung="Ab wann" moeglichkeiten={[{ wert: "", anzeige: "Sofort" }, ...tage.map((t) => ({ wert: t.id, anzeige: `Ab ${t.name}` }))]} bind:wert={() => k.antraege_ab ?? "", (x) => void blatt.aendere((y) => ({ ...y, antraege_ab: x }), "Beginn eigener Vorlagen geändert")} />{/if}
  </nav>
  {#if b}
    {#key b.id}
      {@const id = b.id}
      {@const geteilt = alle.filter((x) => (x.zu ?? "") === (b.zu ?? "") && (x.tag ?? "") === (b.tag ?? ""))}
      <div class="offen">
        <div class="zeile">
          <div class="schmal"><Schreibfeld einzeilig beschriftung="Nummer" text={b.nummer ?? ""} onfertig={(t) => setze({ nummer: t.trim() }, "Nummer geändert")} /></div>
          <div class="breit"><Schreibfeld einzeilig beschriftung="Name" text={b.name ?? ""} onfertig={(t) => setze({ name: t.trim() }, "Name geändert")} /></div>
          <Reihenknoepfe liste={geteilt.map((x) => x.id)} eintrag={id} name={b.name ?? ""} onvor={(v) => blatt.aendere((x) => ({ ...x, blaetter: reihe(x.blaetter ?? [], id, v ?? null) }), "Blatt verschoben")} />
        </div>
        <div class="zeile">
          {#if tage.length}<Auswahl nebenbei beschriftung="Tag" moeglichkeiten={[{ wert: "", anzeige: "Ohne" }, ...tage.map((t) => ({ wert: t.id, anzeige: t.name || "Ohne Namen" }))]} bind:wert={() => b.tag ?? "", (t) => void setze({ tag: t }, "Tag geändert")} />{/if}
          {#if b.zu}<span class="leise">Nachtrag zu „{alle.find((x) => x.id === b.zu)?.name}“</span>{/if}
          {#if b.von}<span class="leise">Eingebracht von: {k.fraktionen?.find((f) => f.id === b.von)?.name}</span>{/if}
        </div>

        <div class="stand">
          <strong>{b.stand === "aufgedeckt" ? "Aufgedeckt: Alle Spieler sehen das Ergebnis." : b.stand ? "Liegt aus: Die Spieler entscheiden verdeckt." : "Nur bei dir: Die Spieler wissen nichts von diesem Blatt."}</strong>
          {#if b.stand === "ausgelegt"}<span role="status">{alleFertig(k, b) ? "Alle haben entschieden." : `${entschieden(k, b)} von ${waehler.length} haben entschieden.`}</span>{/if}
          <div class="zeile">
            {#if !b.stand}<Knopf art="haupt" onclick={() => legeAus([id])}>Auslegen</Knopf>
            {:else if b.stand === "ausgelegt"}<Knopf art="haupt" onclick={() => setze({ stand: "aufgedeckt" }, "Ergebnis aufgedeckt")}>Ergebnis aufdecken</Knopf><Knopf art="still" onclick={() => setze({ stand: "" }, "Blatt eingesammelt")}>Wieder einsammeln</Knopf>
            {:else}<Knopf onclick={() => setze({ stand: "ausgelegt" }, "Wieder verdeckt")} title="Was die Spieler schon gesehen haben, wissen sie">Wieder verdecken</Knopf>{/if}
          </div>
        </div>

        <Schreibfeld beschriftung="Wortlaut" text={b.text ?? ""} onfertig={(t) => blatt.aendere((x) => setzeWortlaut(x, id, t.trim()), "Wortlaut geändert")} />
        {#if b.gezeigt === (b.fassung ?? 1) || b.fassungen?.length}<p class="leise">{b.fassungen?.length ? `Das ist Fassung ${b.fassung}.` : "Änderst du den Wortlaut jetzt, bleibt der alte nachlesbar."} Alte Entscheidungen bleiben stehen und sind als „für den alten Wortlaut“ gekennzeichnet.</p>{/if}
        {#each b.fassungen ?? [] as f (f.id)}<details><summary>Fassung {f.nummer}</summary><p class="wortlaut">{f.text}</p></details>{/each}

        <h4>Wer wie steht</h4>
        <div class="zeile schnell">
          <Auswahl nebenbei beschriftung="Auswählen" moeglichkeiten={[{ wert: "", anzeige: an.size ? `${an.size} ausgewählt` : "Wen?" }, { wert: "freioffen", anzeige: "Alle offenen ohne Spieler" }, { wert: "frei", anzeige: "Alle ohne Spieler" }, { wert: "offen", anzeige: "Alle offenen" }, { wert: "alle", anzeige: "Alle" }, ...VORMERKUNGEN.filter((v) => v.wert).map((v) => ({ wert: `v:${v.wert}`, anzeige: `Vorgemerkt: ${v.anzeige}` }))]} bind:wert={() => "", (x) => x && nimmAuswahl(x)} />
          {#if an.size}
            <span>Eintragen:</span>
            {#each STIMMEN.filter((s) => s.wert !== "bedingung") as s (s.wert)}<Knopf onclick={() => trage([...an], { stand: s.wert, text: "" }, `${an.size} eingetragen: ${s.anzeige}`).then((ok) => ok && an.clear())}>{s.anzeige}</Knopf>{/each}
            <Knopf art="still" onclick={() => an.clear()}>Auswahl aufheben</Knopf>
          {/if}
        </div>
        <ul>
          {#each waehler as f (f.id)}
            {@const s = stimme(b, f.id)}
            {@const p = platzVon(f.id)}
            <li class={s.stand || "leer"}>
              <label class="wer"><input type="checkbox" checked={an.has(f.id)} onchange={(e) => (e.currentTarget.checked ? an.add(f.id) : an.delete(f.id))} /> <span><strong>{f.name || "Ohne Namen"}</strong>{#if p}<small>{p.bogen ? "entscheidet selbst" : "Platz noch frei"}</small>{/if}</span></label>
              <Auswahl nebenbei beschriftung="Eintrag" aria-label={`Eintrag: ${f.name}`} moeglichkeiten={STIMMEN} bind:wert={() => s.stand ?? "", (x) => void trage([f.id], { stand: x, ...(x === "bedingung" ? { text: s.text || b.text || "" } : { text: "" }) }, `${f.name}: ${STIMMEN.find((y) => y.wert === x)?.anzeige}`)} />
              <Auswahl nebenbei beschriftung="Vorgemerkt" aria-label={`Vorgemerkt: ${f.name}`} moeglichkeiten={VORMERKUNGEN.some((v) => v.wert === (s.vormerkung ?? "")) ? VORMERKUNGEN : [...VORMERKUNGEN, { wert: s.vormerkung!, anzeige: vormerkwort(s.vormerkung) }]} bind:wert={() => s.vormerkung ?? "", (x) => void trage([f.id], { vormerkung: x }, "Vormerkung geändert")} />
              {#if galtAlt(b, s)}<span class="alt">für den alten Wortlaut</span>{/if}
              {#if s.stand === "bedingung"}
                <div class="bedingung">
                  <Schreibfeld beschriftung={`${f.name} unterschreibt, wenn der Text so lautet`} text={s.text ?? ""} onfertig={(t) => trage([f.id], { text: t.trim() }, "Bedingung geändert")} />
                  {#if s.text && s.text !== b.text}<Knopf onclick={() => blatt.aendere((x) => setzeWortlaut(x, id, s.text!), "Wortlaut übernommen")}>Diesen Wortlaut für alle übernehmen</Knopf>{/if}
                </div>
              {/if}
            </li>
          {/each}
        </ul>
        <h4>Notiz, nur für dich</h4>
        <Schreibfeld beschriftung="Notiz" text={b.notiz ?? ""} onfertig={(t) => setze({ notiz: t }, "Notiz geändert")} />
        <div class="zeile">
          {#if !b.zu}<Knopf onclick={() => neu({ zu: id, tag: b.tag, name: "Neuer Nachtrag", nummer: "" })}>Nachtrag anlegen</Knopf>{/if}
          <Knopf art="still" onclick={() => { const name = b.name; void blatt.aendere((x) => nimmBlatt(x, id), `„${name}“ gelöscht`).then((ok) => ok && z.melde(`„${name}“ ist gelöscht. Strg+Z holt es zurück.`)); }}>Blatt löschen</Knopf>
        </div>
      </div>
    {/key}
  {:else}<p class="leise">Noch kein Blatt. Leg eines an, die Spieler sehen es erst, wenn du es auslegst.</p>{/if}
</div>

<style>
  h3,
  h4,
  p {
    margin: 0;
  }
  .vorlagen,
  article,
  .offen,
  nav,
  .stand {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    min-width: 0;
  }
  article,
  .stand {
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--k-linie);
    border-left: 5px solid var(--k-ton);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .aufbau {
    display: grid;
    grid-template-columns: minmax(15rem, 1fr) minmax(0, 2.6fr);
    align-items: start;
    gap: var(--abstand-5);
  }
  nav {
    gap: 0;
  }
  nav h4 {
    margin-top: var(--abstand-3);
  }
  nav button:not(:global(.knopf)) {
    display: flex;
    flex-direction: column;
    width: 100%;
    min-height: var(--ziel);
    padding: var(--abstand-2);
    border: 0;
    border-bottom: var(--rahmen) solid var(--k-linie);
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  nav .nachtrag {
    padding-left: var(--abstand-5);
  }
  nav [aria-current="true"] {
    background: var(--bogen-feld);
    box-shadow: inset 4px 0 0 var(--k-ton);
  }
  small {
    display: block;
    font-size: var(--text-klein);
    font-weight: 400;
    color: var(--text-leise);
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .breit {
    flex: 1 1 14rem;
  }
  .schmal {
    flex: 0 1 6rem;
  }
  .wortlaut {
    white-space: pre-line;
    overflow-wrap: anywhere;
  }
  ul {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-4);
    padding: var(--abstand-2);
    border-bottom: var(--rahmen) solid var(--k-linie);
    border-left: 5px solid transparent;
  }
  li.unterschrieben,
  li.bedingung {
    border-left-color: var(--k-ton);
  }
  li.bedingung {
    border-left-style: dashed;
  }
  .wer {
    display: flex;
    flex: 1 1 13rem;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
  }
  .alt {
    font-style: italic;
  }
  .bedingung > :global(*) {
    max-width: 100%;
  }
  .bedingung:is(div) {
    display: flex;
    flex: 1 1 100%;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--abstand-2);
  }
  @media (max-width: 60rem) {
    .aufbau {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
