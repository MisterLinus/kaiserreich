<script lang="ts">
  // Tag der Handlung, Fälligliste und Machtapparat (0.6.19), nur für die
  // Spielleitung. Gerechnet wird im Kern. Hier hakt sich nichts von selbst ab.
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { neueZeile } from "../../lib/bogen";
  import { aendere, lege as legeZeile, nameAus, nimm as nimmZeile, zeilen } from "../../lib/kampagne";
  import type { Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import { berechneLage, fehlertext, verschiebeTage, type Fraktion, type Kampagnenlage, type Plan, type Planschritt } from "../../lib/kern";
  import { dauerwort, FAELLIG, lege, mitFraktion, mitPlan, neuerPlan, neuerSchritt, nimm, PLANSTAENDE, setze, setzeSchritt, wannwort, WISSENSSTUFEN, zuSpaet } from "../../lib/machtapparat";
  import { reihe } from "../../lib/mappen";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Langtext from "../bogen/Langtext.svelte";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";
  import Reihenknoepfe from "../Reihenknoepfe.svelte";

  let { blatt }: { blatt: Kampagnenblatt } = $props();
  const z = holeZustand();
  const k = $derived(blatt.kampagne!);
  const alle = $derived(zeilen(k, "fraktionen"));
  const welt = $derived(z.bereiche?.find((x) => x.art === "welt" && x.id)?.id ?? "");
  let gewaehlt = $state<string | null>(null);
  const f = $derived(alle.find((x) => x.id === gewaehlt) ?? alle[0] ?? null);
  let offenerPlan = $state<string | null>(null);
  let fehler = $state<string | null>(null);

  let lage = $state.raw<Kampagnenlage | null>(null);
  $effect(() => {
    let gilt = true;
    berechneLage(welt, k).then((l) => gilt && (lage = l), (e) => gilt && (fehler = fehlertext(e)));
    return () => (gilt = false);
  });
  const planzeit = (id: string) => lage?.plaene.find((p) => p.id === id);

  let schrittweite = $state(1);
  let verschub = $state(1);
  async function verschobenUm(text: string, tage: number): Promise<string | null> {
    fehler = null;
    try {
      return (await verschiebeTage(welt, [text], tage))[0];
    } catch (e) {
      fehler = fehlertext(e);
      return null;
    }
  }
  /** Ändert nur den Tag, nie einen Plan. */
  async function stelle(tage: number) {
    const neu = tage && (await verschobenUm(k.heute ?? "", tage));
    if (neu) await blatt.aendere((x) => ({ ...x, heute: neu }), tage > 0 ? `Tag der Handlung ${dauerwort(tage)} weiter` : `Tag der Handlung ${dauerwort(-tage)} zurück`);
  }
  async function verschiebe(p: Plan, tage: number) {
    const id = f!.id;
    const neu = tage && (await verschobenUm(p.beginn ?? "", tage));
    if (neu) await blatt.aendere((x) => mitFraktion(x, id, (y) => setze(y, "plaene", p.id, { beginn: neu })), "Plan verschoben");
  }

  const mit = (tu: (x: Fraktion) => Fraktion, was: string) => {
    const id = f!.id;
    return blatt.aendere((x) => mitFraktion(x, id, tu), was);
  };
  const plan = (id: string, neu: Partial<Plan>, was: string) => mit((x) => setze(x, "plaene", id, neu), was);
  const schritt = (p: string, s: string, neu: Partial<Planschritt>, was: string) => mit((x) => mitPlan(x, p, (y) => setzeSchritt(y, s, neu)), was);
  async function neuesVorhaben() {
    const n = neuerPlan();
    if (await mit((x) => lege(x, "plaene", n), "Plan angelegt")) offenerPlan = n.id;
  }
  const oeffne = (e: Kampagnenlage["faellig"][number]) => ((gewaehlt = e.fraktion), (offenerPlan = e.plan));
  /** Ein Haken in der Liste hakt genau diesen Schritt oder Termin ab. */
  const hake = (e: Kampagnenlage["faellig"][number]) =>
    e.art === "termin" ? blatt.aendere((x) => aendere(x, "termine", e.eintrag, { fertig: true }), "Termin abgehakt") : blatt.aendere((x) => mitFraktion(x, e.fraktion, (y) => mitPlan(y, e.plan, (p) => setzeSchritt(p, e.eintrag, { fertig: true }))), "Schritt abgehakt");
  const zahl = (e: Event) => (e.currentTarget as HTMLInputElement).valueAsNumber;
  const GRUNDFELDER = [["ziel", "Ziel"], ["ausloeser", "Auslöser"], ["anzeichen", "Anzeichen, woran die Spieler es merken"], ["gegenmittel", "Gegenmittel"], ["folge", "Folge, wenn er gelingt"]] as const;
</script>

<p class="leise">Davon erfahren die Spieler nichts, auch nicht, dass es das gibt.</p>
{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}

<section class="tag" aria-label="Tag der Handlung">
  <div class="datum"><Schreibfeld einzeilig beschriftung="Tag der Handlung" platzhalter="etwa 3. Mai 788" text={k.heute ?? ""} onfertig={(t) => blatt.aendere((x) => ({ ...x, heute: t.trim() }), "Tag der Handlung geändert")} /></div>
  {#if k.heute}
    <Knopf onclick={() => stelle(-1)}>1 Tag zurück</Knopf>
    <Knopf art="haupt" onclick={() => stelle(1)}>1 Tag weiter</Knopf>
    <label>Tage <input type="number" step="1" bind:value={schrittweite} /></label>
    <Knopf disabled={!schrittweite} onclick={() => stelle(Math.trunc(schrittweite))}>Um so viele Tage stellen</Knopf>
  {/if}
</section>
{#if lage?.fehler}<Hinweis art="warnung" ruhig>{lage.fehler}</Hinweis>
{:else if k.heute}<p class="leise">Der Tag gilt nur für diese Kampagne. Mit einer Zahl unter null geht es zurück. Pläne und Schritte ändern sich dabei nie von selbst.</p>
{:else}<p class="leise">Trag ein, welcher Tag in eurer Spielwelt gerade ist. Dann rechnet die App, was fällig ist.</p>{/if}

<section aria-label="Fälligliste">
  <h3>Fälligliste</h3>
  {#each FAELLIG as g (g.id)}
    {@const hier = lage?.faellig.filter((e) => e.gruppe === g.id) ?? []}
    {#if hier.length}
      <h4 class={g.id}>{g.titel}</h4>
      <ul class="faellig">
        {#each hier as e, i (i)}
          {@const wer = alle.find((x) => x.id === e.fraktion)}
          <li class={g.id} style:--ton={wer?.farbe || "var(--k-ton)"}>
            {#if (e.art === "schritt" || e.art === "termin") && g.id !== "spaet"}<input type="checkbox" aria-label={`Erledigt: ${e.titel}`} checked={false} onchange={(x) => { x.currentTarget.checked = false; void hake(e); }} />{/if}
            <div class="breit">
              <strong>{e.titel || "Ohne Titel"}</strong>
              <span class="leise">{[wer?.name, e.art === "beginn" ? "Beginn des Plans" : e.art === "termin" ? "Termin" : "", e.zusatz].filter(Boolean).join(" · ")}</span>
            </div>
            {#if g.id === "spaet"}<span class="wann">{zuSpaet(e.tage)}</span>{:else if e.datum}<span class="wann">{wannwort(e.tage)}<span class="leise">{e.datum}</span></span>{/if}
            {#if e.plan}<Knopf art="still" aria-label={`Plan öffnen: ${e.titel}`} onclick={() => oeffne(e)}>Zum Plan</Knopf>{/if}
          </li>
        {/each}
      </ul>
    {/if}
  {/each}
  {#if lage && !lage.faellig.length}<p class="leise">Gerade ist nichts fällig.</p>{/if}
</section>

<details class="termine" open={!zeilen(k, "termine").length ? undefined : true}>
  <summary>Feste Termine ({zeilen(k, "termine").length})</summary>
  <ul>
    {#each zeilen(k, "termine") as t (t.id)}
      {@const zeit = lage?.termine.find((x) => x.id === t.id)}
      <li>
        <input type="checkbox" aria-label={`Termin erledigt: ${t.titel}`} checked={!!t.fertig} onchange={(e) => void blatt.aendere((x) => aendere(x, "termine", t.id, { fertig: e.currentTarget.checked }), "Termin abgehakt")} />
        <div><Schreibfeld einzeilig beschriftung="Datum" text={t.datum ?? ""} onfertig={(s) => blatt.aendere((x) => aendere(x, "termine", t.id, { datum: s.trim() }), "Termin geändert")} /></div>
        <div class="breit"><Schreibfeld einzeilig beschriftung="Was" text={t.titel ?? ""} onfertig={(s) => blatt.aendere((x) => aendere(x, "termine", t.id, { titel: s.trim() }), "Termin geändert")} /></div>
        {#if t.datum && zeit?.fehler}<span class="mangel">{zeit.fehler}</span>{:else if zeit && zeit.tage !== null}<span class="leise">{wannwort(zeit.tage)}</span>{/if}
        <Knopf art="still" aria-label={`Termin entfernen: ${t.titel}`} onclick={() => blatt.aendere((x) => nimmZeile(x, "termine", t.id), "Termin entfernt")}>Entfernen</Knopf>
      </li>
    {/each}
  </ul>
  <div><Knopf onclick={() => blatt.aendere((x) => legeZeile(x, "termine", { id: neueZeile(), datum: x.heute ?? "" }), "Termin angelegt")}>+ Termin</Knopf></div>
</details>

<h3>Machtapparat</h3>
{#if !alle.length}<p class="leise">Leg zuerst im Reiter „Fraktionen“ eine Fraktion an.</p>{/if}
<div class="aufbau">
  <nav aria-label="Fraktionen im Machtapparat">
    {#each alle as x (x.id)}
      {@const laufen = (x.plaene ?? []).filter((p) => p.stand === "laeuft").length}
      <button type="button" style:--ton={x.farbe || "var(--k-ton)"} aria-current={f?.id === x.id ? "true" : undefined} onclick={() => (gewaehlt = x.id)}>{x.name || "Ohne Namen"}<span class="leise">{laufen === 1 ? "1 Plan läuft" : `${laufen} Pläne laufen`}</span></button>
    {/each}
  </nav>
  {#if f}
    {#key f.id}
      <div class="offen">
        <Schreibfeld einzeilig beschriftung={`Lage: Was ${f.name || "diese Fraktion"} gerade treibt`} text={f.kurzlage ?? ""} onfertig={(t) => mit((x) => ({ ...x, kurzlage: t.trim() }), "Lage geändert")} />

        <h4>Pläne</h4>
        {#each f.plaene ?? [] as p (p.id)}
          {@const zeit = planzeit(p.id)}
          <details class="plan {p.stand}" open={offenerPlan === p.id} ontoggle={(e) => { if (e.currentTarget.open) offenerPlan = p.id; else if (offenerPlan === p.id) offenerPlan = null; }}>
            <summary><strong>{p.titel || "Ohne Titel"}</strong> <span class="leise">{nameAus(PLANSTAENDE, p.stand)}{zeit?.ende ? ` · fertig am ${zeit.ende}` : ""}</span>{#if zeit?.zu_spaet}<span class="mangel">{" "}· {zuSpaet(zeit.zu_spaet)}</span>{/if}</summary>
            {#if offenerPlan === p.id}
              <Schreibfeld einzeilig beschriftung="Titel" text={p.titel ?? ""} onfertig={(t) => plan(p.id, { titel: t.trim() }, "Titel geändert")} />
              <div class="zeile">
                <Auswahl nebenbei beschriftung="Stand" aria-label={`Stand: ${p.titel}`} moeglichkeiten={PLANSTAENDE} bind:wert={() => p.stand || "idee", (s) => void plan(p.id, { stand: s }, "Stand des Plans geändert")} />
                <div><Schreibfeld einzeilig beschriftung="Beginn" text={p.beginn ?? ""} onfertig={(t) => plan(p.id, { beginn: t.trim() }, "Beginn geändert")} /></div>
                <div><Schreibfeld einzeilig beschriftung="Muss fertig sein bis" text={p.bis ?? ""} onfertig={(t) => plan(p.id, { bis: t.trim() }, "Frist geändert")} /></div>
                {#if !p.beginn && k.heute}<Knopf onclick={() => plan(p.id, { beginn: lage?.heute || k.heute, stand: "laeuft" }, "Plan begonnen")}>Heute beginnen</Knopf>{/if}
              </div>
              {#if p.beginn}
                <div class="zeile"><label>Tage <input type="number" step="1" bind:value={verschub} /></label><Knopf disabled={!verschub} onclick={() => verschiebe(p, Math.trunc(verschub))}>Plan verschieben</Knopf><span class="leise">Verschoben wird der Beginn. Feste Termine und die Frist bleiben stehen.</span></div>
              {/if}
              {#each zeit?.fehler ?? [] as x, i (i)}<p class="mangel">{x}</p>{/each}
              <h5>Schritte, einer nach dem anderen</h5>
              <ol>
                {#each p.schritte ?? [] as s (s.id)}
                  {@const wann = zeit?.schritte.find((x) => x.id === s.id)}
                  <li class:fertig={s.fertig}>
                    <div class="zeile">
                      <input type="checkbox" aria-label={`Erledigt: ${s.text}`} checked={!!s.fertig} onchange={(e) => void schritt(p.id, s.id, { fertig: e.currentTarget.checked }, "Schritt abgehakt")} />
                      <div class="breit"><Schreibfeld einzeilig beschriftung="Schritt" text={s.text ?? ""} onfertig={(t) => schritt(p.id, s.id, { text: t.trim() }, "Schritt geändert")} /></div>
                      <label>Tage <input type="number" min="0" step="1" value={s.dauer ?? 0} aria-label={`Dauer in Tagen: ${s.text}`} onchange={(e) => void schritt(p.id, s.id, { dauer: Math.max(0, Math.trunc(zahl(e)) || 0) }, "Dauer geändert")} /></label>
                      <Reihenknoepfe liste={(p.schritte ?? []).map((x) => x.id)} eintrag={s.id} name={s.text ?? ""} onvor={(v) => void mit((x) => mitPlan(x, p.id, (y) => ({ ...y, schritte: reihe(y.schritte ?? [], s.id, v ?? null) })), "Schritt verschoben")} />
                    </div>
                    {#if wann?.ende}<p class={wann.zu_spaet ? "mangel" : "leise"}>{wann.beginn === wann.ende ? wann.ende : `${wann.beginn} bis ${wann.ende}`}{wann.zu_spaet ? `, ${zuSpaet(wann.zu_spaet)}` : ""}</p>{/if}
                    <details><summary>Fester Termin, Weg und wer{s.termin || s.wer || s.von || s.nach ? `: ${[s.termin, s.wer, [s.von, s.nach].filter(Boolean).join(" nach ")].filter(Boolean).join(", ")}` : ""}</summary>
                      <div class="zeile">
                        <div><Schreibfeld einzeilig beschriftung="Endet fest am" text={s.termin ?? ""} onfertig={(t) => schritt(p.id, s.id, { termin: t.trim() }, "Termin geändert")} /></div>
                        <div><Schreibfeld einzeilig beschriftung="Wer" text={s.wer ?? ""} onfertig={(t) => schritt(p.id, s.id, { wer: t.trim() }, "Schritt geändert")} /></div>
                        <div><Schreibfeld einzeilig beschriftung="Von" text={s.von ?? ""} onfertig={(t) => schritt(p.id, s.id, { von: t.trim() }, "Schritt geändert")} /></div>
                        <div><Schreibfeld einzeilig beschriftung="Nach" text={s.nach ?? ""} onfertig={(t) => schritt(p.id, s.id, { nach: t.trim() }, "Schritt geändert")} /></div>
                        <Knopf art="still" aria-label={`Schritt entfernen: ${s.text}`} onclick={() => mit((x) => mitPlan(x, p.id, (y) => ({ ...y, schritte: y.schritte?.filter((t) => t.id !== s.id) })), "Schritt entfernt")}>Schritt entfernen</Knopf>
                      </div>
                    </details>
                  </li>
                {/each}
              </ol>
              <div><Knopf onclick={() => mit((x) => mitPlan(x, p.id, (y) => ({ ...y, schritte: [...(y.schritte ?? []), neuerSchritt()] })), "Schritt angelegt")}>+ Schritt</Knopf></div>
              {#each GRUNDFELDER as [feld, wort] (feld)}<Schreibfeld beschriftung={wort} text={p[feld] ?? ""} onfertig={(t) => plan(p.id, { [feld]: t.trim() }, "Plan geändert")} />{/each}
              <div><Knopf art="still" onclick={() => void mit((x) => nimm(x, "plaene", p.id), `„${p.titel}“ gelöscht`).then((ok) => ok && z.melde(`„${p.titel}“ ist gelöscht. Strg+Z holt den Plan zurück.`))}>Plan löschen</Knopf></div>
            {/if}
          </details>
        {:else}<p class="leise">Noch kein Plan.</p>{/each}
        <div><Knopf onclick={neuesVorhaben}>+ Plan</Knopf></div>

        <h4>Wissen</h4>
        <ul>
          {#each f.wissen ?? [] as w (w.id)}
            <li>
              <Auswahl nebenbei beschriftung="Wie sicher" aria-label={`Wie sicher: ${w.text}`} moeglichkeiten={WISSENSSTUFEN} bind:wert={() => w.stufe || "ahnt", (s) => void mit((x) => setze(x, "wissen", w.id, { stufe: s }), "Wissen geändert")} />
              <div class="breit"><Schreibfeld einzeilig beschriftung="Was" text={w.text ?? ""} onfertig={(t) => mit((x) => setze(x, "wissen", w.id, { text: t.trim() }), "Wissen geändert")} /></div>
              <div><Schreibfeld einzeilig beschriftung="Seit wann" text={w.seit ?? ""} onfertig={(t) => mit((x) => setze(x, "wissen", w.id, { seit: t.trim() }), "Wissen geändert")} /></div>
              <div><Schreibfeld einzeilig beschriftung="Woher" text={w.woher ?? ""} onfertig={(t) => mit((x) => setze(x, "wissen", w.id, { woher: t.trim() }), "Wissen geändert")} /></div>
              <Knopf art="still" aria-label={`Wissen entfernen: ${w.text}`} onclick={() => mit((x) => nimm(x, "wissen", w.id), "Wissen entfernt")}>Entfernen</Knopf>
            </li>
          {:else}<li class="leise">Noch nichts eingetragen.</li>{/each}
        </ul>
        <div><Knopf onclick={() => mit((x) => lege(x, "wissen", { id: neueZeile(), stufe: "ahnt" }), "Wissen angelegt")}>+ Wissen</Knopf></div>

        <h4>Ressourcen</h4>
        <ul>
          {#each f.ressourcen ?? [] as r (r.id)}
            <li>
              <div class="breit"><Schreibfeld einzeilig beschriftung="Was" text={r.name ?? ""} onfertig={(t) => mit((x) => setze(x, "ressourcen", r.id, { name: t.trim() }), "Ressource geändert")} /></div>
              <Auswahl nebenbei beschriftung="Stufe" aria-label={`Stufe: ${r.name}`} moeglichkeiten={[0, 1, 2, 3, 4, 5].map((n) => ({ wert: n, anzeige: `${n} von 5` }))} bind:wert={() => r.stufe ?? 0, (s) => void mit((x) => setze(x, "ressourcen", r.id, { stufe: s }), "Stufe geändert")} />
              <label>Anzahl <input type="number" step="1" value={r.zahl ?? null} aria-label={`Anzahl: ${r.name}`} onchange={(e) => { const n = zahl(e); void mit((x) => setze(x, "ressourcen", r.id, { zahl: Number.isFinite(n) ? Math.trunc(n) : undefined }), "Anzahl geändert"); }} /></label>
              <div class="breit"><Schreibfeld einzeilig beschriftung="Notiz" text={r.notiz ?? ""} onfertig={(t) => mit((x) => setze(x, "ressourcen", r.id, { notiz: t.trim() }), "Notiz geändert")} /></div>
              <Knopf art="still" aria-label={`Ressource entfernen: ${r.name}`} onclick={() => mit((x) => nimm(x, "ressourcen", r.id), "Ressource entfernt")}>Entfernen</Knopf>
            </li>
          {:else}<li class="leise">Noch nichts eingetragen.</li>{/each}
        </ul>
        <div><Knopf onclick={() => mit((x) => lege(x, "ressourcen", { id: neueZeile(), stufe: 1 }), "Ressource angelegt")}>+ Ressource</Knopf></div>
      </div>
    {/key}
  {/if}
</div>

<style>
  section,
  .offen,
  details[open] {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    min-width: 0;
  }
  .tag,
  .zeile,
  li {
    display: flex;
    flex-flow: row wrap;
    align-items: flex-end;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .tag {
    padding: var(--abstand-4);
    border: var(--rahmen) solid var(--k-ton);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .datum {
    flex: 1;
    min-width: 14rem;
    font-size: 1.2rem;
  }
  h3,
  h4,
  h5,
  p {
    margin: 0;
  }
  .offen h4 {
    padding-top: var(--abstand-3);
    border-top: var(--rahmen) solid var(--k-linie);
    font-size: 1.15rem;
  }
  ul,
  ol {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--k-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  ol li {
    flex-direction: column;
    align-items: stretch;
  }
  ol li.fertig {
    opacity: 0.7;
  }
  .faellig li {
    align-items: center;
    border-left: 5px solid var(--ton);
  }
  .faellig .breit,
  .wann {
    display: flex;
    flex-direction: column;
  }
  .wann {
    text-align: right;
    font-weight: 600;
  }
  .wann .leise {
    font-weight: 400;
  }
  h4.heute,
  h4.spaet,
  .mangel {
    color: var(--gefahr);
  }
  .mangel {
    font-weight: 600;
  }
  .breit {
    flex: 1;
    min-width: 12rem;
  }
  .aufbau {
    display: grid;
    grid-template-columns: minmax(12rem, 17rem) minmax(0, 1fr);
    gap: var(--abstand-5);
  }
  nav {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  nav button {
    display: flex;
    flex-direction: column;
    padding: var(--abstand-2) var(--abstand-3);
    border: 0;
    border-left: 5px solid var(--ton);
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  nav button[aria-current] {
    background: color-mix(in oklab, var(--ton) 18%, transparent);
    font-weight: 600;
  }
  nav .leise {
    font-weight: 400;
  }
  .plan {
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--k-linie);
    border-left: 5px solid var(--k-linie);
    border-radius: var(--ecke-1);
  }
  .plan.laeuft {
    border-left-color: var(--k-ton);
  }
  summary {
    min-height: var(--ziel);
    line-height: var(--ziel);
    cursor: pointer;
  }
  label {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
  }
  input[type="number"] {
    width: 5.5rem;
    min-height: var(--ziel);
  }
  @media (max-width: 55rem) {
    .aufbau {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
