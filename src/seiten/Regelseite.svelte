<script lang="ts">
  // Das Regelbuch (0.6.1 als „Regelwerk“, seit 0.6.5 für alle): eine erste
  // Seite mit allen Kapiteln, dann links die Einträge einer Liste und rechts
  // der gewählte. Ändern kann nur die Spielleitung.
  import { tick } from "svelte";
  import Aktionsfilter from "../ansichten/regeln/Aktionsfilter.svelte";
  import Regeleintrag from "../ansichten/regeln/Regeleintrag.svelte";
  import Regelformular from "../ansichten/regeln/Regelformular.svelte";
  import Verbinden from "../ansichten/regeln/Verbinden.svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { fehlertext, type Regeleintrag as Eintrag } from "../lib/kern";
  import { regelbuch as buch } from "../lib/regelbuch.svelte";
  import { gehoertIn, gruppenname, hatAktionsart, KAPITEL, kurzzeile, LEISTENLISTEN, nameVon, neueKennung, istGenerisch, sucheRegeln, ton } from "../lib/regelwerk";
  import { istWaehlbar, startzeile } from "../lib/bogen";
  import Groessenwahl from "../ansichten/bogen/Groessenwahl.svelte";
  import { bogenansicht as wie } from "../lib/bogenansicht.svelte";
  import { REGELVERWALTUNG } from "../lib/seiten";
  import { ungespeichert } from "../lib/ungespeichert.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  /** Bei Völkern stehen dieselben Startwerte wie im Assistenten. */
  const zeileZu = (e: Eintrag) => (e.liste === "volk" && startzeile(e, buch.finde)) || kurzzeile(e, buch.finde);

  const z = holeZustand();
  $effect(() => buch.oeffne());

  /** Der neue oder geänderte Eintrag im Formular. */
  let formular = $state.raw<Eintrag | null>(null);
  let fehler = $state<string | null>(null);

  const wort = $derived(buch.suche.trim());
  const eintraege = $derived(z.darfRegeln ? buch.eintraege : buch.eintraege.filter((e) => e.id !== "regelstand"));
  const treffer = $derived(sucheRegeln(eintraege, wort, buch.finde));
  /** Bei Zaubern lässt sich nach dem Element eingrenzen (0.6.11). Ein Unterelement zählt zu seinem Element. */
  let element = $state("");
  const vomElement = (e: Eintrag) => !element || buch.liste !== "zauber" || e.element === element || !!buch.finde(e.element ?? "")?.bezug?.includes(element);
  const zauberelemente = $derived(buch.liste === "zauber" ? eintraege.filter((x) => x.liste === "element" && treffer.some((e) => e.liste === "zauber" && (e.element === x.id || buch.finde(e.element ?? "")?.bezug?.includes(x.id)))) : []);
  $effect(() => {
    if (element && !zauberelemente.some((x) => x.id === element)) element = "";
  });
  /** Bei Kampfkünsten, Kampftechniken und Zaubern auch nach der Aktionsart, mehrere zugleich. */
  let arten = $state<string[]>([]);
  const mitArten = $derived(["kampfkunst", "kampftechnik", "zauber"].includes(buch.liste));
  /** Bei den Klassenkombinationen: eine Klasse zeigt alle mit ihr, die zweite grenzt auf die eine ein. */
  let klasseEins = $state("");
  let klasseZwei = $state("");
  const kombiklassen = $derived(buch.liste === "kombination" ? eintraege.filter((x) => x.liste === "klasse" && eintraege.some((e) => e.liste === "kombination" && e.bezug?.includes(x.id))) : []);
  const zweite = $derived(klasseEins ? kombiklassen.filter((x) => x.id !== klasseEins && eintraege.some((e) => e.liste === "kombination" && e.bezug?.includes(klasseEins) && e.bezug.includes(x.id))) : []);
  $effect(() => {
    if (klasseZwei && !zweite.some((x) => x.id === klasseZwei)) klasseZwei = "";
    if (klasseEins && !kombiklassen.some((x) => x.id === klasseEins)) klasseEins = "";
  });
  const vonKlasse = (e: Eintrag) => buch.liste !== "kombination" || ((!klasseEins || !!e.bezug?.includes(klasseEins)) && (!klasseZwei || !!e.bezug?.includes(klasseZwei)));
  const inListe = $derived(treffer.filter((e) => gehoertIn(e, buch.liste) && vomElement(e) && (!mitArten || hatAktionsart(e, arten)) && vonKlasse(e)));
  const listen = $derived((buch.stand?.listen ?? []).filter((l) => l.id !== "unterklasse"));
  const anzahl = (liste: string) => eintraege.filter((e) => gehoertIn(e, liste)).length;
  const seiten = $derived(eintraege.filter((e) => e.liste === "sammelseite"));
  /** Spielregeln, die auf keiner Sammelseite stehen. */
  const uebrige = $derived(eintraege.filter((e) => e.liste === "regel" && !seiten.some((s) => s.bezug?.includes(e.id))));
  /** Listen, die in keinem Kapitel vorkommen, stehen am Ende. Nichts fehlt. */
  const kapitel = $derived.by(() => {
    const genannt = new Set([...KAPITEL.flatMap(([, l]) => l), "sammelseite", "regel", "probengruppe"]);
    return [...KAPITEL, ["Weiteres", listen.map((l) => l.id).filter((l) => !genannt.has(l))] as [string, string[]]].map(([titel, ids]) => ({ titel, listen: ids.filter((l) => anzahl(l) || (z.darfRegeln && l === "zauber")) })).filter((k) => k.listen.length);
  });
  let verbinden = $state(false);
  const sieht = (e: Eintrag) => e.liste !== "zauber" || e.oeffentlich;
  const gezeigteZauber = $derived(buch.liste === "zauber" ? inListe : []);
  async function oeffne(liste: string, id: string | null = null) {
    if (formular && !(await ungespeichert.pruefe())) return;
    formular = null;
    buch.suche = "";
    buch.liste = liste;
    buch.gewaehlt = id;
  }
  /** Wo es außerhalb der Liste noch Treffer gibt. */
  const anderswo = $derived(wort ? listen.map((l) => ({ id: l.id, titel: buch.listentitel(l.id), zahl: treffer.filter((e) => gehoertIn(e, l.id)).length })).filter((l) => l.zahl && l.id !== buch.liste) : []);
  const untertitel = (e: Eintrag) => (e.liste === "klasse" ? e.name : e.liste === "unterklasse" ? (e.bezug ?? []).map((id) => nameVon(id, buch.finde)).join(", ") : gruppenname(e.gruppe, buch.finde));
  const gruppen = $derived.by(() => {
    const aus = new Map<string, Eintrag[]>();
    for (const e of inListe.filter((e) => !istGenerisch(e))) aus.set(untertitel(e), [...(aus.get(untertitel(e)) ?? []), e]);
    return [...aus];
  });
  /** Was jeder lernen kann, steht rechts unter dem gewählten Eintrag (0.6.6). */
  const generische = $derived(inListe.filter(istGenerisch));
  async function zurueck() {
    if (formular && !(await ungespeichert.pruefe())) return;
    formular = null;
    buch.zurueck();
  }
  $effect(() => buch.merkeOrt());
  const eintrag = $derived(buch.gewaehlt ? buch.finde(buch.gewaehlt) : undefined);

  let feld = $state<HTMLElement | null>(null);
  async function waehle(id: string) {
    if (formular && !(await ungespeichert.pruefe())) return;
    formular = null;
    buch.gewaehlt = id;
    // Wer unten in der Liste rechts wählt, soll den Eintrag darüber auch sehen.
    await tick();
    feld?.scrollIntoView?.({ block: "nearest" });
  }
  // Wer einem Verweis folgt, soll den Eintrag links auch sehen.
  let verzeichnis = $state<HTMLElement | null>(null);
  $effect(() => {
    if (!buch.gewaehlt || !verzeichnis) return;
    void tick().then(() => verzeichnis?.querySelector("[aria-current]")?.scrollIntoView?.({ block: "nearest" }));
  });
  async function neu() {
    if (formular && !(await ungespeichert.pruefe())) return;
    formular = null;
    await tick();
    buch.gewaehlt = null;
    formular = { id: neueKennung(buch.liste, (id) => !!buch.finde(id)), liste: buch.liste, name: "" };
  }
  async function tu(was: () => Promise<unknown>) {
    fehler = null;
    try {
      await was();
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  // Wechselt die Liste in der Leiste, bleibt kein Formular einer anderen stehen.
  // Was darin offen war, steht dann im Entwurf.
  let liste = buch.liste;
  $effect(() => {
    if (buch.liste === liste) return;
    liste = buch.liste;
    if (!formular) return;
    void ungespeichert.pruefe().then((gut) => gut && (formular = null));
  });
</script>

{#snippet verzeichnisliste(teile: [string, Eintrag[]][])}
  {#each teile as [titel, eintraege] (titel)}
    {#if titel && !(eintraege.length === 1 && eintraege[0].name === titel)}<h4>{titel}</h4>{/if}
    <ul>
      {#each eintraege as e (e.id)}
        <li>
          <button type="button" class:matt={!istWaehlbar(e)} data-ton={ton(e)} aria-current={buch.gewaehlt === e.id ? "true" : undefined} onclick={() => waehle(e.id)}>
            <span class="name">{e.name}</span>
            {#if buch.geaendert(e.id)}<span class="marke">{buch.geltend(e.id) ? "geändert" : "neu"}</span>{/if}
            {#if z.darfRegeln && !sieht(e)}<span class="marke">nur du</span>{/if}
            {#if zeileZu(e)}<span class="kurz">{zeileZu(e)}</span>{/if}
          </button>
        </li>
      {/each}
    </ul>
  {/each}
{/snippet}

<div class="regeln bogenstil {wie.groesse}">
<div class="titelzeile"><Knopf art="still" aria-label="Zurück zur vorherigen Seite" title="Zurück zur vorherigen Seite" disabled={!buch.kannZurueck} onclick={zurueck}><Zeichen name="links" /></Knopf><h2>Regelbuch</h2>{#if buch.liste}<Knopf art="still" onclick={() => oeffne("")}>Alle Kapitel</Knopf>{/if}<Groessenwahl /></div>
{#if buch.fehler}<Hinweis art="fehler">{buch.fehler}</Hinweis>{/if}

{#if buch.stand && !buch.eintraege.length && !formular}
  <Hinweis ruhig>{z.darfRegeln ? "Hier stehen noch keine Regeln. Lies unter „Regeln ändern“ deine Regeldatei ein." : "Hier stehen noch keine Regeln. Sie kommen mit dem nächsten Abgleich von deiner Spielleitung."}</Hinweis>
  {#if z.darfRegeln}<div><Knopf art="haupt" onclick={() => z.flaeche.zeige(REGELVERWALTUNG)}>Zu „Regeln ändern“</Knopf></div>{/if}
{:else if buch.stand}
  <div class="werkzeuge">
    <div class="suche"><Textfeld beschriftung="Suchen" type="search" bind:wert={buch.suche} placeholder="Name oder Wort im Text" /></div>
    {#if zauberelemente.length > 1}<Auswahl nebenbei beschriftung="Element" bind:wert={element} moeglichkeiten={[{ wert: "", anzeige: "Alle" }, ...zauberelemente.map((x) => ({ wert: x.id, anzeige: x.name }))]} />{/if}
    {#if mitArten}<Aktionsfilter bind:gewaehlt={arten} />{/if}
    {#if kombiklassen.length}
      <Auswahl nebenbei beschriftung="Klasse" bind:wert={klasseEins} moeglichkeiten={[{ wert: "", anzeige: "Alle" }, ...kombiklassen.map((x) => ({ wert: x.id, anzeige: x.name }))]} />
      {#if klasseEins}<Auswahl nebenbei beschriftung="mit" bind:wert={klasseZwei} moeglichkeiten={[{ wert: "", anzeige: "jeder anderen" }, ...zweite.map((x) => ({ wert: x.id, anzeige: x.name }))]} />{/if}
    {/if}
    {#if z.darfRegeln && buch.liste}
      <Knopf onclick={neu}>Neuer Eintrag in „{buch.listentitel(buch.liste)}“</Knopf>
      <Knopf onclick={() => (verbinden = true)}>Mit Wikiartikeln verbinden</Knopf>
      {#if gezeigteZauber.some((e) => !e.oeffentlich)}<Knopf title="Alle, die gerade in der Liste stehen" onclick={() => tu(() => buch.setzeOeffentlich(gezeigteZauber.map((e) => e.id), true))}>{wort ? "Alle gefundenen" : "Alle"} öffentlich machen</Knopf>{/if}
    {/if}
  </div>
  {#if buch.offen}
    <p class="leise">Du siehst die Regeln mit deinem Entwurf. {buch.offen === 1 ? "Eine Änderung ist" : `${buch.offen} Änderungen sind`} noch nicht übernommen.</p>
  {/if}
  {#if anderswo.length && buch.liste}
    <p class="anderswo"><span class="leise">Auch in:</span> {#each anderswo as l (l.id)}<Knopf art="still" onclick={() => ((buch.liste = l.id), (buch.gewaehlt = null))}>{l.titel} ({l.zahl})</Knopf>{/each}</p>
  {/if}
  {#if !buch.liste && wort}
    {#each anderswo as l (l.id)}
      <section class="kapitel" aria-label={l.titel}>
        <h3>{l.titel} <span class="leise">{l.zahl}</span></h3>
        <div class="kacheln">
          {#each treffer.filter((e) => gehoertIn(e, l.id)).slice(0, 12) as e (e.id)}<button type="button" class="kachel" data-ton={ton(e)} onclick={() => { const id = e.id; void oeffne(l.id, id); }}><strong>{e.name}</strong><span class="kurz">{kurzzeile(e, buch.finde)}</span></button>{/each}
        </div>
        {#if l.zahl > 12}<div><Knopf art="still" onclick={() => (buch.liste = l.id)}>Alle {l.zahl} in „{l.titel}“ zeigen</Knopf></div>{/if}
      </section>
    {:else}<p class="leise">Dazu steht nichts in den Regeln.</p>{/each}
  {:else if !buch.liste}
    {#if seiten.length || uebrige.length}
      <section class="kapitel" aria-label="Kampf und Spielregeln">
        <h3>Kampf und Spielregeln</h3>
        <div class="kacheln">
          {#each seiten as s (s.id)}<button type="button" class="kachel" onclick={() => oeffne("sammelseite", s.id)}><strong>{s.name}</strong><span class="kurz">{(s.bezug ?? []).map((id) => nameVon(id, buch.finde)).join(", ")}</span></button>{/each}
          {#if uebrige.length}<button type="button" class="kachel" onclick={() => oeffne("regel", uebrige[0].id)}><strong>{seiten.length ? "Weitere Spielregeln" : "Spielregeln"}</strong><span class="kurz">{uebrige.map((e) => e.name).join(", ")}</span></button>{/if}
        </div>
      </section>
    {/if}
    {#each kapitel as k (k.titel)}
      <section class="kapitel" aria-label={k.titel}>
        <h3>{k.titel}</h3>
        <div class="kacheln">
          {#each k.listen as l (l)}<button type="button" class="kachel" onclick={() => oeffne(l)}><strong>{buch.listentitel(l)}</strong><span class="kurz">{anzahl(l) === 1 ? "1 Eintrag" : `${anzahl(l)} Einträge`}</span></button>{/each}
        </div>
      </section>
    {/each}
  {:else}
  <div class="zweispaltig">
    <section bind:this={verzeichnis} class="verzeichnis" aria-label={buch.listentitel(buch.liste)}>
      <h3>{buch.listentitel(buch.liste)} <span class="leise">{inListe.length}</span></h3>
      {@render verzeichnisliste(gruppen)}
      {#if !gruppen.length}
        <p class="leise">{generische.length ? "Passendes steht rechts." : wort ? "Hier passt nichts zur Suche." : buch.liste === "zauber" && !z.darfRegeln ? "Deine Spielleitung hat noch keinen Zauber für alle freigegeben." : "Diese Liste ist leer."}</p>
      {/if}
    </section>
    <div class="rechts">
    <section bind:this={feld} class="eintrag" aria-live="polite">
      {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
      {#if formular}
        {#key formular}
          <h3>{formular.name || `Neuer Eintrag in „${buch.listentitel(formular.liste)}“`}</h3>
          <Regelformular
            eintrag={formular}
            onfertig={() => {
              if (formular && buch.finde(formular.id)) buch.gewaehlt = formular.id;
              formular = null;
            }}
          />
        {/key}
      {:else if eintrag}
        <div class="kopf">
          <h3>{eintrag.name}</h3>
          {#if z.darfRegeln}
          <Knopf onclick={() => (formular = eintrag)}>Ändern</Knopf>
          {#if buch.geaendert(eintrag.id)}
            <Knopf art="still" onclick={() => tu(() => buch.verwirf(eintrag.id))}>Änderung verwerfen</Knopf>
          {:else if buch.entwurf.entfernt.includes(eintrag.id)}
            <Knopf onclick={() => tu(() => buch.verwirf(eintrag.id))}>Doch behalten</Knopf>
          {:else}
            <Knopf art="still" onclick={() => tu(() => buch.entferne(eintrag.id))}>Löschen</Knopf>
          {/if}
          {/if}
        </div>
        {#if buch.entwurf.entfernt.includes(eintrag.id)}<Hinweis ruhig>Im Entwurf gelöscht.</Hinweis>{/if}
        <Regeleintrag {eintrag} />
      {:else}
        <p class="leise">{generische.length ? "Wähle einen Eintrag." : "Wähle links einen Eintrag."}</p>
      {/if}
    </section>
    {#if generische.length}
      <section class="generisch" aria-label={buch.liste === "kampftechnik" ? "Generische Waffentechniken" : "Generische Kampfkünste"}>
        <h3>Generisch <span class="leise">{generische.length}, für jeden Charakter</span></h3>
        {@render verzeichnisliste([["", generische]])}
      </section>
    {/if}
    </div>
  </div>
  {/if}
{:else if !buch.fehler}
  <p class="leise">Lädt …</p>
{/if}
{#if verbinden}<Verbinden eintraege={eintraege.filter((e) => gehoertIn(e, buch.liste))} onschliessen={() => (verbinden = false)} />{/if}
</div>

<style>
  .regeln {
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
    padding: var(--abstand-5);
    border-radius: var(--ecke-2);
    background: var(--bogen-grundbild) center top / 900px auto var(--bogen-grund);
  }
  /* Auch die Überschriften gehen mit der Größe mit (0.6.18). */
  .regeln {
    --titelzeile: max(36px, 2.3rem);
    --text-titel: max(27px, 1.75rem);
  }
  .regeln.mittel {
    --titelzeile: 30px;
    --text-titel: 22px;
  }
  .regeln.klein {
    --titelzeile: 26px;
    --text-titel: 19px;
  }
  .titelzeile {
    flex-wrap: wrap;
    display: flex;
    align-items: center;
    gap: var(--abstand-4);
  }
  .kapitel {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .kapitel h3 {
    color: var(--akzent-text);
    font-size: var(--text-gross);
  }
  .kacheln {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(14rem, 1fr));
    gap: var(--abstand-2);
  }
  .kachel {
    display: flex;
    flex-direction: column;
    justify-content: center;
    min-height: var(--ziel);
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .kachel:hover {
    border-color: var(--bogen-linie);
  }
  .kachel[data-ton] {
    border-left: 4px solid var(--ton);
  }
  .kurz {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    color: var(--text-leise);
    font-size: var(--text-klein);
    font-weight: 400;
  }
  h2 {
    margin: 0;
    font-family: var(--bogen-schrift-titel);
    font-size: var(--titelzeile);
    font-weight: 400;
  }
  h3 {
    margin: 0;
    font-family: var(--schrift-titel);
    font-size: var(--text-titel);
  }
  h4 {
    margin: var(--abstand-3) 0 var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--akzent-text);
  }
  p {
    margin: 0;
  }
  .werkzeuge {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-3);
  }
  .suche {
    flex: 1;
    min-width: 14rem;
    max-width: 30rem;
  }
  .anderswo {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1) var(--abstand-2);
  }
  /* Links die Liste, so viele Spalten wie hineinpassen; rechts oben der
     gewählte Eintrag mit vollem Text, darunter, was jeder lernen kann (0.6.11). */
  .zweispaltig {
    display: grid;
    grid-template-columns: minmax(16rem, 1.15fr) minmax(22rem, 1fr);
    align-items: start;
    gap: var(--abstand-5);
  }
  .verzeichnis {
    position: sticky;
    top: var(--abstand-3);
    max-height: calc(100vh - 8rem);
    overflow-y: auto;
  }
  .verzeichnis h3 {
    font-size: var(--text-gross);
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .verzeichnis ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 15rem), 1fr));
    gap: 0 var(--abstand-2);
  }
  .verzeichnis li {
    display: flex;
  }
  li button {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0 var(--abstand-2);
    width: 100%;
    min-height: 2.25rem;
    margin-bottom: 2px;
    padding: var(--abstand-1) var(--abstand-3);
    border: 0;
    border-left: 4px solid transparent;
    border-radius: var(--ecke-1);
    background-color: var(--bogen-feld);
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  li button[data-ton] {
    border-left-color: var(--ton);
    background-color: color-mix(in oklab, var(--ton) 15%, var(--bogen-feld));
  }
  li button:hover {
    outline: var(--rahmen) solid var(--bogen-linie);
  }
  li button[aria-current] {
    outline: 2px solid var(--bogen-siegel);
    outline-offset: -2px;
  }
  li .name {
    flex: 1;
    font-weight: 600;
  }
  li .kurz {
    flex-basis: 100%;
  }
  .matt {
    color: var(--text-leise);
  }
  .marke {
    font-size: var(--text-klein);
    color: var(--akzent-text);
  }
  .eintrag {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    padding: var(--abstand-4) var(--abstand-5) var(--abstand-5);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
  }
  .rechts {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
    min-width: 0;
  }
  .generisch h3 {
    margin-bottom: var(--abstand-2);
    font-size: var(--text-gross);
  }
  .generisch ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 17rem), 1fr));
    gap: 2px var(--abstand-2);
  }
  .kopf {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  .kopf h3 {
    flex: 1;
    min-width: 12rem;
  }
  .leise {
    color: var(--text-leise);
    font-weight: 400;
  }
  @container (max-width: 46rem) {
    .zweispaltig {
      grid-template-columns: 1fr;
    }
    .verzeichnis {
      position: static;
      max-height: 20rem;
    }
  }
</style>
