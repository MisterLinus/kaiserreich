<script lang="ts">
  // Ein Level aufsteigen (0.6.3): alles, was es dabei auszusuchen gibt, auf
  // einer Seite, und daneben, was von selbst dazukommt. Gesperrt ist nichts,
  // gespeichert wird erst mit dem letzten Knopf.
  import { untrack } from "svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { LETZTES_LEVEL, eigeneZeile, hoechstesLevel, leereWahl, steigeAb, steigeAuf, type Aufstiegswahl } from "../../lib/aufstieg";
  import { gewaehlt, neueZeile, probenzeile, prozent, waehlbareKampfkuenste, waehlbareSkills, wahltitel, wuerfle, zurWahl } from "../../lib/bogen";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { fehlertext, rechneAufstieg, type Aufstiegsangebot, type Rechnung, type Regeleintrag } from "../../lib/kern";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { aktionsart, gruppenname, liesZahl, nameVon, wirkungssatz } from "../../lib/regelwerk";
  import Fenster from "./Fenster.svelte";

  let { blatt, onschliessen }: { blatt: Bogenblatt; onschliessen: () => void } = $props();
  const b = $derived(blatt.bogen!);
  const level = untrack(() => hoechstesLevel(blatt.bogen!)) + 1;
  const fertigEnde = level > LETZTES_LEVEL;
  let w = $state<Aufstiegswahl>(leereWahl());
  /** Je Angebot, was an welcher Stelle gewählt ist. */
  let stellen = $state<Record<string, string[]>>({});
  let buffs = $state<{ id: string; name: string; text: string; ziel: string; zahl: string; zahlId: string }[]>([]);
  let wurf = $state("");
  let stand = $state.raw<{ angebot: Aufstiegsangebot; rechnung: Rechnung } | null>(null);
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);

  const NEU = ["skill", "kampfkunst", "geuebt", "element"];
  const VORSATZ: Record<string, string> = { punkte: "wahlpunkte:" };
  const schluessel = (x: { id: string; nur: string[] }) => [x.id, ...x.nur].join("|");
  const fertig = $derived.by<Aufstiegswahl>(() => {
    const aus: Aufstiegswahl = { ...$state.snapshot(w), bonuswurf: wurf.trim() ? Math.round(Number(wurf)) || null : null, frei: [], neu: w.neu.filter((n) => n.art === "nebenunterklasse"), tausch: [], eigene: [], zahlen: [] };
    for (const x of stand?.angebot.wahlen ?? []) {
      const da = (stellen[schluessel(x)] ?? []).filter(Boolean);
      if (NEU.includes(x.id)) aus.neu.push(...da.map((v) => ({ art: x.id, vorlage: v })));
      else if (x.id.endsWith("tausch")) for (const t of da) {
        const [weg, vorlage] = t.split("|");
        if (weg && vorlage) aus.tausch.push({ art: x.id.replace(/tausch$/, ""), weg, vorlage });
      }
      else if (x.id !== "buff") aus.frei.push(...da.map((v) => (VORSATZ[x.id] ?? `${x.id}:`) + v));
    }
    for (const f of buffs) {
      if (!f.name.trim()) continue;
      aus.eigene.push({ ...eigeneZeile("buff"), id: f.id, name: f.name.trim(), text: f.text.trim() });
      const n = liesZahl(f.zahl);
      if (f.ziel && n !== null) aus.zahlen.push({ id: f.zahlId, ziel: f.ziel, art: "plus", wert: n, grund: f.name.trim(), von: "spielleitung", seit_level: level });
    }
    return aus;
  });
  const danach = $derived(steigeAuf(b, level, fertig));

  let runde = 0;
  $effect(() => {
    const bogen = danach;
    const ich = ++runde;
    rechneAufstieg($state.snapshot(bogen) as typeof bogen, level).then(
      (s) => ich === runde && ([stand, fehler] = [s, null]),
      (e) => ich === runde && (fehler = fehlertext(e)),
    );
  });
  $effect(() => {
    const n = stand?.angebot.wahlen.filter((x) => x.id === "buff").reduce((s, x) => s + x.anzahl, 0) ?? 0;
    untrack(() => {
      while (buffs.length < n) buffs.push({ id: neueZeile(), name: "", text: "", ziel: "", zahl: "", zahlId: neueZeile() });
    });
  });

  const setze = (k: string, i: number, v: string) => {
    const liste = [...(stellen[k] ?? [])];
    liste[i] = v;
    stellen = { ...stellen, [k]: Array.from(liste, (x) => x ?? "") };
  };
  const mitText = (e: Regeleintrag) => ({ wert: e.id, anzeige: [e.name, e.gruppe && gruppenname(e.gruppe, buch.finde)].filter(Boolean).join(" · ") });
  function moeglich(x: Aufstiegsangebot["wahlen"][number]): Regeleintrag[] {
    if (x.id === "skill") return waehlbareSkills(buch.eintraege, b, level).filter((e) => !gewaehlt(b, "skill").includes(e.id));
    if (x.id === "kampfkunst") return waehlbareKampfkuenste(buch.eintraege, danach).filter((e) => !gewaehlt(b, "kampfkunst").includes(e.id));
    if (x.id === "geuebt") return zurWahl(buch.eintraege, "waffe").filter((e) => !gewaehlt(b, "geuebt").includes(e.id));
    if (x.id === "element") return buch.eintraege.filter((e) => e.liste === "element");
    if (x.id === "vorteil") return buch.eintraege.filter((e) => e.liste === "probe" && (!x.nur.length || x.nur.includes(e.gruppe ?? "")));
    if (x.id === "punkte") return buch.eintraege.filter((e) => e.liste === "probengruppe" && (!x.nur.length || x.nur.includes(e.id)));
    if (x.id === "kampfwert") return buch.eintraege.filter((e) => e.liste === "wert" && e.gruppe === "kampfwert");
    return buch.eintraege.filter((e) => e.liste === "grundwert");
  }
  const tauschbar = (id: string) => (b.wahl ?? []).filter((z) => z.art === id.replace(/tausch$/, ""));
  const gegen = (id: string) => moeglich({ id: id.replace(/tausch$/, ""), anzahl: 1, nur: [] });

  const gruppen = $derived(buch.eintraege.filter((e) => e.liste === "probengruppe"));
  const budget = $derived(stand?.rechnung.budgets.find((x) => x.id === w.gruppe));
  const frei = $derived(budget ? budget.hat - budget.ausgegeben : 0);
  const proben = $derived(stand?.rechnung.proben.filter((p) => p.gruppe === w.gruppe) ?? []);
  const punkt = (id: string, n: number) => (w.punkte = { ...w.punkte, [id]: Math.max(0, (w.punkte[id] ?? 0) + n) });
  const klassen = $derived(buch.eintraege.filter((e) => e.liste === "klasse").map((k) => ({ k, unter: zurWahl(buch.eintraege, "unterklasse").filter((u) => u.bezug?.includes(k.id) && !gewaehlt(b, "unterklasse").some((g) => buch.finde(g)?.bezug?.includes(k.id))) })).filter((x) => x.unter.length));
  const neben = $derived(w.neu.find((n) => n.art === "nebenunterklasse")?.vorlage ?? "");

  const a = $derived(stand?.angebot);
  // Bei Proben genügt, wie oft sie nun gelingen: der letzte Teil der Zeile.
  const probennamen = $derived(new Set(stand?.rechnung.proben.map((p) => p.name)));
  const andere = $derived(a?.neues.filter((n) => !probennamen.has(n.name)) ?? []);
  const probenneu = $derived((a?.neues.filter((n) => probennamen.has(n.name)) ?? []).map((n) => ({ name: n.name, vorher: n.vorher.split(", ").at(-1), nachher: n.nachher.split(", ").at(-1) })));
  const offen = $derived.by(() => {
    if (!a) return [];
    const aus: string[] = [];
    if (a.zuwachs.length && !w.zuwachs) aus.push(a.zuwachs.map((x) => x.name).join(" oder "));
    if (a.sonder.length && !w.bonus) aus.push("Sonderzuwachs");
    else if (a.sonder.length && fertig.bonuswurf === null) aus.push("Wurf für den Sonderzuwachs");
    if (a.punkte && !w.gruppe) aus.push("Probengruppe");
    else if (a.punkte && frei > 0) aus.push(`${frei} ${frei === 1 ? "Punkt" : "Punkte"} für Proben`);
    for (const x of a.wahlen) {
      if (x.id.endsWith("tausch")) continue;
      const da = x.id === "buff" ? fertig.eigene.length : (stellen[schluessel(x)] ?? []).filter(Boolean).length;
      if (da < x.anzahl) aus.push(wahltitel(x.id));
    }
    if (a.nebenklasse && !neben) aus.push("Nebenklasse");
    return aus;
  });

  async function steige() {
    laeuft = true;
    const wahl = $state.snapshot(fertig) as Aufstiegswahl;
    if (await blatt.aendere((x) => steigeAuf(x, level, wahl), `Aufstieg auf Level ${level}`)) onschliessen();
    else fehler = blatt.fehler;
    laeuft = false;
  }
  const zurueck = async () => (await blatt.aendere(steigeAb, `Level ${level - 1} zurückgenommen`)) && onschliessen();
</script>

{#snippet neu(n: { name: string; vorher?: string; nachher?: string })}
  <li><span>{n.name}</span><span><span class="leise">{n.vorher || "nichts"} auf</span> <strong>{n.nachher || "nichts"}</strong></span></li>
{/snippet}

<Fenster breit titel={fertigEnde ? `Level ${level - 1}` : `Aufstieg auf Level ${level}`} {onschliessen}>
  {#if fertigEnde}<p>Weiter geht es nicht: Level {LETZTES_LEVEL} ist das letzte.</p>{/if}
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#if fertigEnde}
    <!-- nichts mehr zu wählen -->
  {:else if !a || !stand}
    {#if !fehler}<p class="leise">Rechnet …</p>{/if}
  {:else}
    {#if a.text}<p class="leise">{a.text}</p>{/if}
    <div class="spalten">
      <div class="wahl">
        {#if a.zuwachs.length}
          <fieldset>
            <legend>Zuwachs: eines davon</legend>
            {#each a.zuwachs as x (x.id)}<label class="knopf"><input type="radio" name="zuwachs" value={x.id} bind:group={w.zuwachs} /> {x.zahl} {x.name}</label>{/each}
          </fieldset>
        {/if}
        {#if a.sonder.length}
          <fieldset>
            <legend>Sonderzuwachs: eines davon, dazu ein Wurf</legend>
            {#each a.sonder as x (x.id)}<label class="knopf"><input type="radio" name="bonus" value={x.id} bind:group={w.bonus} /> {x.zahl} + 1W{a.seiten} {x.name}</label>{/each}
            <span class="wurf"><Textfeld beschriftung={`Wurf (1W${a.seiten})`} type="number" min="1" max={a.seiten} bind:wert={() => wurf, (x) => (wurf = String(x ?? ""))} /><Knopf onclick={() => (wurf = String(wuerfle(a.seiten)))}>Würfeln</Knopf></span>
          </fieldset>
        {/if}
        {#each a.wahlen as x (schluessel(x))}
          {#if x.id === "buff"}
            {#each buffs as f, i (f.id)}
              <fieldset class="buff">
                <legend>Eigener Buff{buffs.length > 1 ? ` ${i + 1}` : ""}</legend>
                <Textfeld beschriftung="Name" bind:wert={f.name} maxlength={120} />
                <Textfeld beschriftung="Was er bewirkt" bind:wert={f.text} />
                <Auswahl nebenbei beschriftung="Ändert eine Zahl (freiwillig)" bind:wert={f.ziel} moeglichkeiten={[{ wert: "", anzeige: "Nein" }, ...buch.eintraege.filter((e) => ["grundwert", "vorrat", "wert"].includes(e.liste) && !e.id.startsWith("regeneration")).map((e) => ({ wert: e.id, anzeige: e.name }))]} />
                {#if f.ziel}<Textfeld beschriftung="um wie viel" bind:wert={f.zahl} inputmode="text" placeholder="2 oder -1" />{/if}
              </fieldset>
            {/each}
          {:else if x.id.endsWith("tausch")}
            <fieldset>
              <legend>{wahltitel(x.id)} (freiwillig)</legend>
              {#each { length: x.anzahl } as _, i (i)}
                {@const [weg = "", dafuer = ""] = (stellen[schluessel(x)]?.[i] ?? "").split("|")}
                <Auswahl nebenbei beschriftung="Weg" bind:wert={() => weg, (v) => setze(schluessel(x), i, `${v}|${dafuer}`)} moeglichkeiten={[{ wert: "", anzeige: "Nichts tauschen" }, ...tauschbar(x.id).map((t) => ({ wert: t.id, anzeige: t.name || nameVon(t.vorlage, buch.finde) }))]} />
                {#if weg}<Auswahl nebenbei beschriftung="Dafür" bind:wert={() => dafuer, (v) => setze(schluessel(x), i, `${weg}|${v}`)} moeglichkeiten={[{ wert: "", anzeige: "Aussuchen …" }, ...gegen(x.id).map(mitText)]} />{/if}
                {#if dafuer}<p class="dazu">{buch.finde(dafuer)?.text}</p>{/if}
              {/each}
            </fieldset>
          {:else}
            <fieldset>
              <legend>{wahltitel(x.id)}{x.nur.length ? ` (nur ${x.nur.map((g) => gruppenname(g, buch.finde)).join(" oder ")})` : ""}</legend>
              {#each { length: x.anzahl } as _, i (i)}
                {@const da = stellen[schluessel(x)]?.[i] ?? ""}
                {@const e = da ? buch.finde(da) : undefined}
                <Auswahl nebenbei beschriftung={x.anzahl > 1 ? `${i + 1}. Wahl` : "Deine Wahl"} bind:wert={() => da, (v) => setze(schluessel(x), i, v)} moeglichkeiten={[{ wert: "", anzeige: "Aussuchen …" }, ...moeglich(x).filter((m) => !NEU.includes(x.id) || m.id === da || !(stellen[schluessel(x)] ?? []).includes(m.id)).map(mitText)]} />
                {#if e && NEU.includes(x.id)}<p class="dazu">{[e.aktionsarten?.map(aktionsart).join(", "), e.text || e.wirkungen?.map((y) => wirkungssatz(y, buch.finde)).join(", ")].filter(Boolean).join(": ")}</p>{/if}
              {/each}
              {#if x.id === "kampfkunst"}<p class="dazu">Eine selbst erfundene trägst du danach auf dem Bogen unter „Zauber und Inventar“ ein.</p>{/if}
            </fieldset>
          {/if}
        {/each}
        {#if a.nebenklasse}
          <fieldset>
            <legend>Nebenklasse</legend>
            <label class="auswahl"><span>Deine zweite Klasse</span>
              <select value={neben} onchange={(e) => (w.neu = e.currentTarget.value ? [{ art: "nebenunterklasse", vorlage: e.currentTarget.value }] : [])}>
                <option value="">Aussuchen …</option>
                {#each klassen as { k, unter } (k.id)}<optgroup label={k.name}>{#each unter as u (u.id)}<option value={u.id}>{u.name}</option>{/each}</optgroup>{/each}
              </select>
            </label>
          </fieldset>
        {/if}
        {#if a.punkte}
          <fieldset>
            <legend>{a.punkte} Punkte für Proben, alle in einer Gruppe</legend>
            {#each gruppen as g (g.id)}<label class="knopf"><input type="radio" name="gruppe" value={g.id} checked={w.gruppe === g.id} onchange={() => ([w.gruppe, w.punkte] = [g.id, {}])} /> {g.name}</label>{/each}
            {#if w.gruppe}
              <p class="rest" class:zuviel={frei < 0} aria-live="polite">{frei < 0 ? `${-frei} zu viel verteilt` : `Noch ${frei} zu verteilen`}</p>
              <ul>
                {#each proben as p (p.id)}
                  <li class:mehr={w.punkte[p.id]}>
                    <span>{p.name} <span class="leise">{probenzeile(p.werte, buch.eintraege)}</span></span>
                    <span class="leise">{prozent(p.chance)}</span>
                    <button type="button" aria-label={`${p.name}: einen Punkt weniger`} disabled={!w.punkte[p.id]} onclick={() => punkt(p.id, -1)}>−</button>
                    <strong aria-label={`${p.name}: ${p.punkte}`}>{p.punkte}</strong>
                    <button type="button" aria-label={`${p.name}: einen Punkt mehr`} disabled={(stand.rechnung.preise[p.id]?.naechster ?? null) === null} onclick={() => punkt(p.id, 1)}>+</button>
                  </li>
                {/each}
              </ul>
            {/if}
          </fieldset>
        {/if}
      </div>
      <aside aria-label="Was sich ändert">
        {#if a.gibt.length}
          <h3>Neu dabei</h3>
          <ul>{#each a.gibt as [name, text] (name)}<li class="block"><strong>{name}</strong> <span class="leise">{text}</span></li>{/each}</ul>
        {/if}
        <h3>Danach</h3>
        <ul>{#each andere as n (n.name)}{@render neu(n)}{:else}{#if !probenneu.length}<li class="leise">Noch ändert sich nichts.</li>{/if}{/each}</ul>
        {#if probenneu.length}
          <details>
            <summary>{probenneu.length === 1 ? "Eine Probe gelingt anders" : `${probenneu.length} Proben gelingen anders`}</summary>
            <ul>{#each probenneu as n (n.name)}{@render neu(n)}{/each}</ul>
          </details>
        {/if}
      </aside>
    </div>
  {/if}
  {#snippet fuss()}
    {#if !fertigEnde}<Knopf art="haupt" disabled={laeuft || !stand} onclick={steige}>{offen.length ? "Trotzdem aufsteigen" : "Aufsteigen"}</Knopf>{/if}
    <Knopf art="still" onclick={onschliessen}>Abbrechen</Knopf>
    {#if level > 1}<Knopf art="still" onclick={zurueck}>Level {level - 1} zurücknehmen</Knopf>{/if}
    {#if offen.length && !fertigEnde}<span class="leise" aria-live="polite">Noch offen: {offen.join(", ")}</span>{/if}
  {/snippet}
</Fenster>

<style>
  .spalten {
    display: grid;
    grid-template-columns: minmax(0, 1.5fr) minmax(0, 1fr);
    gap: var(--abstand-5);
    align-items: start;
  }
  .wahl {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  fieldset {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2) var(--abstand-3);
    min-width: 0;
    margin: 0;
    padding: var(--abstand-2) var(--abstand-3) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  legend,
  h3 {
    font-size: 1em;
    font-weight: 700;
  }
  h3,
  p {
    margin: 0;
  }
  .knopf {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--bogen-linie, var(--rand));
    border-radius: var(--ecke-rund);
    background: var(--flaeche-0);
    cursor: pointer;
  }
  .wurf {
    display: flex;
    align-items: end;
    gap: var(--abstand-2);
  }
  .dazu,
  .rest {
    flex-basis: 100%;
  }
  .dazu {
    color: var(--text-leise);
    white-space: pre-line;
  }
  .rest {
    font-weight: 600;
  }
  .zuviel {
    color: var(--gefahr);
  }
  .auswahl {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  select {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
  }
  ul {
    flex-basis: 100%;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .wahl li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto var(--ziel) 2rem var(--ziel);
    align-items: center;
    gap: var(--abstand-1);
    border-top: var(--rahmen) solid var(--rand);
    text-align: left;
  }
  .wahl li strong {
    text-align: center;
  }
  .mehr {
    background: color-mix(in oklab, var(--bogen-messing-hell) 20%, transparent);
  }
  li button {
    width: var(--ziel);
    height: var(--ziel);
    border: 0;
    border-radius: 50%;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  li button:disabled {
    opacity: 0.35;
  }
  aside li:not(.block) {
    display: flex;
    justify-content: space-between;
    gap: var(--abstand-2);
  }
  aside li {
    padding: 2px 0;
    border-top: var(--rahmen) solid var(--rand);
  }
  @media (max-width: 48rem) {
    .spalten {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
