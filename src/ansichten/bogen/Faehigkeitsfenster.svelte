<script lang="ts">
  // Einen Zauber, eine eigene Kampfkunst oder einen Buff eintragen (0.6.3).
  // Geteilte Zauber stehen in den Regeln und ändern sich bei allen zugleich.
  import { untrack } from "svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { neueZeile } from "../../lib/bogen";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { alsRegel, ANGABEN, ARTWORT, elementwort, ELEMENTTEXT, fehltFuerListe, fehltNoch, gleicherName, nimmFaehigkeit, nurHier, nurVerweis, PUNKTE, setzeFaehigkeit, vollstaendig, ZUSTAND, type Faehigkeitsart } from "../../lib/faehigkeit";
  import { fehlertext, teileZauber, type Bogenfaehigkeit, type Regeleintrag } from "../../lib/kern";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { GRUPPEN } from "../../lib/aktionen";
  import { AKTIONSARTEN, BEGRENZT, liesZahl, nameVon, zahl } from "../../lib/regelwerk";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Fenster from "./Fenster.svelte";

  type Props = { blatt: Bogenblatt; art: Faehigkeitsart; zeile?: Bogenfaehigkeit | null; /** Wohin sie kommt, wenn sie nicht unmittelbar am Charakter steht, etwa zu einem Begleiter (0.6.7). */ woanders?: { setze: (f: Bogenfaehigkeit) => void; nimm: (id: string) => void; punkte?: boolean; }; /** Soll in die Zauberliste (0.6.19). */ aufnehmen?: boolean; onschliessen: () => void };
  let { blatt, art, zeile = null, woanders, aufnehmen = false, onschliessen }: Props = $props();
  const frei = $derived(art === "buff" || art === "eigen");
  const wort = $derived(ARTWORT[art]);
  const alt = untrack(() => (zeile ? vollstaendig(zeile, buch.finde) : null));

  let name = $state(alt?.name ?? "");
  let text = $state(alt?.text ?? "");
  const waffenlos = $derived(art === "waffenlos");
  let aktionsart = $state(alt?.aktionsarten?.[0] ?? (untrack(() => art) === "waffenlos" ? "haupt" : ""));
  let gruppe = $state(alt?.gruppe ?? "");
  /** Jede Schadensart mit ihrer Höhe (0.6.22). Eine Zeile steht immer da. */
  let schaden = $state((alt?.schadensteile?.length ? alt.schadensteile : [{ id: neueZeile() }]).map((s) => ({ id: s.id, hoehe: s.hoehe ?? "", art: s.art ?? "" })));
  let zustand = $state(alt?.felder?.[ZUSTAND] ?? "");
  let je = $state(alt?.begrenzungen?.[0]?.je ?? "");
  let anzahl = $state(String(alt?.begrenzungen?.[0]?.anzahl ?? 1));
  const KEINS = "-";
  let element = $state(alt ? alt.element || KEINS : "");
  let elementtext = $state(alt?.felder?.[ELEMENTTEXT] ?? "");
  /** Manche Elemente sagen nicht genug, dann schreibt man dazu, welches gemeint ist. */
  const freitext = $derived(buch.finde(element)?.felder?.Freitext);
  let vorrat = $state(alt?.kosten?.[0]?.vorrat ?? "mana");
  let menge = $state(alt && (alt.kosten?.length || untrack(() => art) === "zauber") ? zahl(alt.kosten?.[0]?.menge ?? 0) : "");
  let angaben = $state<Record<string, string>>(Object.fromEntries(ANGABEN.map((a) => [a, alt?.felder?.[a] ?? ""])));
  if (untrack(() => art) === "waffenlos" && !alt) angaben.Reichweite = "5 ft";
  const z = holeZustand();
  // Nur die Spielleitung legt Zauber in die Sammlung. Ändert ein Spieler einen
  // daraus, gehört er danach nur noch seinem Charakter (0.6.5).
  let geteilt = $state(untrack(() => (!!zeile?.vorlage || aufnehmen) && z.darfRegeln));
  let oeffentlich = $state(untrack(() => !!(zeile?.vorlage && buch.finde(zeile.vorlage)?.oeffentlich)));
  let laeuft = $state(false);
  let fehler = $state<string | null>(null);

  const elemente = $derived(buch.eintraege.filter((e) => e.liste === "element")); // Unterelemente stehen eingerückt unter ihrem Element (0.6.4).
  const vorraete = $derived(buch.eintraege.filter((e) => e.liste === "vorrat"));
  const gelesen = $derived(liesZahl(menge));
  const neu = $derived<Bogenfaehigkeit>({
    ...(alt ?? { id: "" }),
    art,
    name: name.trim(),
    text: text.trim(),
    ...(aktionsart ? { aktionsarten: [aktionsart, ...(alt?.aktionsarten?.slice(1) ?? [])] } : { aktionsarten: [] }),
    begrenzungen: je ? [{ je, ...(je === "beliebig" ? {} : { anzahl: Math.max(1, Math.round(Number(anzahl)) || 1) }) }, ...(alt?.begrenzungen?.slice(1) ?? [])] : [],
    ...(art === "zauber" ? { element: element === KEINS ? "" : element, kosten: gelesen === null ? [] : [{ vorrat, menge: gelesen }], felder: { ...alt?.felder, ...Object.fromEntries(ANGABEN.map((a) => [a, angaben[a].trim()])), [ELEMENTTEXT]: freitext ? elementtext.trim() : "" } } : {}),
    ...(frei && !woanders?.punkte ? { ...(gelesen === null && !alt?.kosten?.length ? {} : { kosten: gelesen ? [{ vorrat, menge: gelesen }, ...(alt?.kosten?.slice(1) ?? [])] : [] }), felder: { ...alt?.felder, ...Object.fromEntries(ANGABEN.filter((a) => angaben[a].trim() || alt?.felder?.[a]).map((a) => [a, angaben[a].trim()])) } } : {}),
    ...(waffenlos ? { schadensteile: schaden.filter((s) => s.hoehe.trim()).map((s) => ({ id: s.id, hoehe: s.hoehe.trim(), art: s.art.trim() })), felder: { ...alt?.felder, Reichweite: angaben.Reichweite.trim(), [ZUSTAND]: zustand.trim() } } : {}),
    ...(frei || waffenlos ? { gruppe } : {}),
    ...(woanders?.punkte ? { kosten: gelesen === null ? [] : [{ vorrat: PUNKTE, menge: gelesen }] } : {}),
  });
  const fehlt = $derived([...(art === "zauber" && geteilt ? fehltFuerListe(neu, buch.finde) : fehltNoch(neu, art, element !== "")), ...(waffenlos && schaden.some((s) => s.art.trim() && !s.hoehe.trim()) ? ["Höhe des Schadens"] : [])]);
  /** Gibt es den Namen in der Zauberliste schon? Wer ihn dort selbst trägt, behält ihn (0.6.19). */
  const gleich = $derived(art === "zauber" && geteilt && !(zeile?.vorlage && neu.name === alt?.name) ? gleicherName(buch.stand?.eintraege ?? [], neu.name ?? "", zeile?.vorlage) : undefined);
  async function nimmAusListe(e: Regeleintrag) {
    const f = nurVerweis({ id: zeile?.id ?? neueZeile() }, e.id);
    if (await blatt.aendere((b) => setzeFaehigkeit(b, f), `Zauber „${e.name}“ aus der Liste genommen`)) onschliessen();
    else fehler = blatt.fehler;
  }

  async function sichere() {
    laeuft = true;
    fehler = null;
    try {
      const id = zeile?.id ?? neueZeile();
      let f: Bogenfaehigkeit = { ...neu, id };
      if (woanders) {
        woanders.setze(f);
        return onschliessen();
      }
      if (art === "zauber" && geteilt) {
        const e = { ...alsRegel(f, buch.finde), oeffentlich };
        await teileZauber($state.snapshot(e) as typeof e);
        f = nurVerweis(f, e.id);
      } else f = nurHier(f);
      if (await blatt.aendere((b) => setzeFaehigkeit(b, f), `${wort} „${neu.name}“ ${zeile ? "geändert" : "eingetragen"}`)) onschliessen();
      else fehler = blatt.fehler;
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
  }
  async function nimm() {
    if (zeile && woanders) {
      woanders.nimm(zeile.id);
      return onschliessen();
    }
    if (zeile && (await blatt.aendere((b) => nimmFaehigkeit(b, zeile.id), `${wort} „${alt?.name}“ weggenommen`))) onschliessen();
  }
</script>

<Fenster titel={zeile ? `${wort} ändern` : `${wort} eintragen`} {onschliessen}>
  <div class="felder" data-zuerst>
    <div class="ganz"><Textfeld beschriftung="Name (nötig)" bind:wert={name} maxlength={120} /></div>
    <Auswahl nebenbei beschriftung={frei ? "Aktionsart (falls es eine ist)" : "Aktionsart (nötig)"} bind:wert={aktionsart} moeglichkeiten={[{ wert: "", anzeige: frei ? "Wirkt immer" : "Aussuchen …" }, ...AKTIONSARTEN]} />
    <Auswahl nebenbei beschriftung={art === "zauber" ? "Begrenzung (nötig)" : "Begrenzung"} bind:wert={je} moeglichkeiten={[{ wert: "", anzeige: art === "kampfkunst" ? "wie üblich" : art === "zauber" ? "Aussuchen …" : "keine" }, ...BEGRENZT]} />
    {#if je && je !== "beliebig"}<Textfeld beschriftung="Wie oft" type="number" min="1" max="99" bind:wert={anzahl} />{/if}
    {#if woanders?.punkte}<Textfeld beschriftung="Kosten in Fähigkeitspunkten" bind:wert={menge} inputmode="numeric" placeholder="keine" />{/if}
    {#if frei && !woanders?.punkte}
      <Textfeld beschriftung="Kosten" bind:wert={menge} inputmode="numeric" placeholder="keine" />
      <Auswahl nebenbei beschriftung="wovon" bind:wert={vorrat} moeglichkeiten={vorraete.map((v) => ({ wert: v.id, anzeige: v.name }))} />
      {#each ANGABEN as a (a)}<Textfeld beschriftung={a} bind:wert={angaben[a]} maxlength={200} placeholder={a === "Schaden" ? "etwa 4W10+22" : a === "Reichweite" ? "etwa 15 ft" : ""} />{/each}
    {/if}
    {#if waffenlos}
      <Textfeld beschriftung="Reichweite" bind:wert={angaben.Reichweite} maxlength={200} />
      <Textfeld beschriftung="Zustand beim Treffer" bind:wert={zustand} maxlength={200} placeholder="keiner" />
      <fieldset class="ganz">
        <legend>Schaden</legend>
        {#each schaden as s, i (s.id)}
          <div class="teil">
            <Textfeld beschriftung={schaden.length > 1 ? `Höhe ${i + 1}` : "Höhe"} bind:wert={s.hoehe} maxlength={80} placeholder={i ? "etwa 1W6" : "wie ohne Waffe üblich"} />
            <Textfeld beschriftung={schaden.length > 1 ? `Schadensart ${i + 1}` : "Schadensart"} bind:wert={s.art} maxlength={60} list="schadensarten" placeholder="etwa Klinge" />
            {#if schaden.length > 1}<Knopf art="still" aria-label={`Schaden ${i + 1} wegnehmen`} onclick={() => (schaden = schaden.filter((x) => x.id !== s.id))}>Weg</Knopf>{/if}
          </div>
        {/each}
        <datalist id="schadensarten">{#each elemente as e (e.id)}<option value={e.name}></option>{/each}</datalist>
        <div><Knopf onclick={() => (schaden = [...schaden, { id: neueZeile(), hoehe: "", art: "" }])}>Noch eine Schadensart</Knopf></div>
        <p class="leise">Würfel, feste Zahlen und Level gehen zusammen, etwa 3W10+LVL. Das Level rechnet die App ein. Getroffen wird mit der Attacke ohne Waffe.</p>
      </fieldset>
    {/if}
    {#if (frei || waffenlos) && !woanders?.punkte}<Auswahl nebenbei beschriftung="Reiter im Kampf" bind:wert={gruppe} moeglichkeiten={[{ wert: "", anzeige: waffenlos ? "wie üblich (Kampf)" : "wie üblich (Anderes)" }, ...GRUPPEN]} />{/if}
    {#if art === "zauber"}
      <Auswahl nebenbei beschriftung="Element (nötig)" bind:wert={element} moeglichkeiten={[{ wert: "", anzeige: "Aussuchen …" }, ...elemente.map((e) => ({ wert: e.id, anzeige: (e.bezug?.length ? "\u2003" : "") + e.name })), ...(alt?.element && !elemente.some((e) => e.id === alt.element) ? [{ wert: alt.element, anzeige: alt.element }] : []), { wert: KEINS, anzeige: "Kein Element" }]} />
      {#if freitext}<Textfeld beschriftung={freitext} bind:wert={elementtext} maxlength={60} />{/if}
      <Textfeld beschriftung="Kosten (nötig)" bind:wert={menge} inputmode="numeric" placeholder="12" />
      <Auswahl nebenbei beschriftung="wovon" bind:wert={vorrat} moeglichkeiten={vorraete.map((v) => ({ wert: v.id, anzeige: v.name }))} />
      {#each ANGABEN as a (a)}<Textfeld beschriftung={a} bind:wert={angaben[a]} maxlength={200} />{/each}
    {/if}
    <label class="ganz text"><span>{art === "zauber" ? "Effekt" : "Was es bewirkt"}</span><textarea rows="3" bind:value={text}></textarea></label>
    {#if art === "zauber"}
      <div class="ganz">
        {#if z.darfRegeln}<Schalter beschriftung="Für mehrere Charaktere" bind:an={geteilt} />{/if}
        {#if geteilt}<Schalter beschriftung="Öffentlich: steht im Regelbuch der Spieler" bind:an={oeffentlich} />{/if}
        <p class="leise">{geteilt ? "Der Zauber liegt in der Sammlung. Eine Änderung gilt bei allen, die ihn haben." : zeile?.vorlage ? "Ab jetzt gehört er nur diesem Charakter. In der Sammlung bleibt er, wie er war." : "Der Zauber gehört nur diesem Charakter."}</p>
      </div>
    {/if}
  </div>
  {#if menge.trim() && gelesen === null}<Hinweis art="warnung">„{menge}“ ist keine Zahl.</Hinweis>{/if}
  {#if geteilt && element === KEINS}<Hinweis art="warnung">Ein Zauber mit „Kein Element“ kann nicht in die Zauberliste. Such ihm ein Element aus.</Hinweis>{/if}
  {#if gleich}
    <Hinweis art="warnung">
      In der Zauberliste gibt es schon „{gleich.name}“ ({[elementwort(gleich, buch.finde), ...(gleich.kosten ?? []).map((k) => `${zahl(k.menge)} ${nameVon(k.vorrat, buch.finde)}`)].filter(Boolean).join(", ")}). Er bleibt, wie er ist. Gib deinem einen anderen Namen, oder nimm den aus der Liste statt deinem.
      <Knopf onclick={() => nimmAusListe(gleich)}>Den aus der Liste nehmen</Knopf>
    </Hinweis>
  {/if}
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#snippet fuss()}
    <Knopf art="haupt" disabled={laeuft || fehlt.length > 0 || !!gleich} onclick={sichere}>{aufnehmen ? "In die Zauberliste aufnehmen" : zeile ? "Speichern" : "Eintragen"}</Knopf>
    <Knopf art="still" onclick={onschliessen}>Abbrechen</Knopf>
    {#if zeile}<Knopf art="still" onclick={nimm}>{woanders ? "Wegnehmen" : "Vom Bogen nehmen"}</Knopf>{/if}
    {#if fehlt.length}<span class="leise" aria-live="polite">Es fehlt noch: {fehlt.join(", ")}</span>{/if}
  {/snippet}
</Fenster>

<style>
  .felder {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 9.5rem), 1fr));
    gap: var(--abstand-3);
    align-items: end;
  }
  .ganz {
    grid-column: 1 / -1;
  }
  .text {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  textarea {
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
    resize: vertical;
  }
  fieldset {
    display: grid;
    gap: var(--abstand-2);
    margin: 0;
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .teil {
    display: grid;
    grid-template-columns: 1fr 1fr auto;
    align-items: end;
    gap: var(--abstand-2);
  }
  p {
    margin: var(--abstand-1) 0 0;
  }
</style>
