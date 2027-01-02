<script lang="ts">
  // Alle Präsentationen eines Arbeitsbereichs, in Ordnern und frei
  // geordnet. Hinzu kommen sie über den Knopf oder indem man Dateien
  // hineinzieht. Die Reihenfolge ändert sich per Ziehen oder mit den
  // Pfeil-Knöpfen, die auch mit der Tastatur gehen.
  import { untrack } from "svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Leerbild from "../design/Leerbild.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import {
    fehlertext,
    holeAusPapierkorb,
    ladePraesentationen,
    legePraesentationAb,
    speicherePraesentationsordnung,
    waehlePraesentationen,
    wirfPraesentationWeg,
    type Ordnung,
    type Praesentation,
    type Praesentationsuebersicht,
  } from "../lib/kern";
  import { lesestand, praesentationsnamen, praesentationsseite, stosseLesenAn } from "../lib/wiki.svelte";
  import { dieseAnmeldung } from "../lib/anmelderunde";
  import { grundform } from "../lib/grundform";
  import { nacheinander, UNVERAENDERT } from "../lib/reihe";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();
  // Spieler sehen nur ihre Präsentationen und ändern nichts (Schritt 11).
  const verwalten = $derived(z.darfVerwalten);

  let liste = $state<Praesentationsuebersicht | null>(null);
  let fehler = $state<string | null>(null);

  async function lade() {
    const gilt = dieseAnmeldung();
    try {
      liste = await ladePraesentationen(bereich);
      if (gilt()) for (const p of alle(liste)) praesentationsnamen[p.id] = p.name;
      fehler = null;
    } catch (f) {
      fehler = fehlertext(f);
    }
  }
  // Auch nach dem Wegwerfen oder Zurückholen auf der Seite einer Präsentation.
  $effect(() => {
    void lesestand(bereich);
    untrack(() => void lade());
  });

  const alle = (l: Praesentationsuebersicht) => [...l.ordner.flatMap((o) => o.praesentationen), ...l.ohne_ordner];

  /** Die Ordnung, wie sie jetzt gespeichert ist. Was hier zu sehen ist, kann älter sein. */
  async function ordnungJetzt(): Promise<Ordnung> {
    const l = await ladePraesentationen(bereich);
    return {
      ordner: l.ordner.map((o) => ({ name: o.name, praesentationen: o.praesentationen.map((p) => p.id) })),
      ohne_ordner: l.ohne_ordner.map((p) => p.id),
    };
  }

  const kennungen = (o: Ordnung) => [...o.ordner.flatMap((x) => x.praesentationen), ...o.ohne_ordner];
  /** Die Ordnung ohne alles, was `andere` nicht kennt. */
  function nurAus(o: Ordnung, andere: Ordnung): Ordnung {
    const da = new Set(kennungen(andere));
    const nur = (ids: string[]) => ids.filter((id) => da.has(id));
    return { ordner: o.ordner.map((x) => ({ name: x.name, praesentationen: nur(x.praesentationen) })), ohne_ordner: nur(o.ohne_ordner) };
  }

  async function ordne(name: string, aendern: (o: Ordnung) => Ordnung) {
    const inReihe = (arbeit: () => Promise<void>) => nacheinander(`praesentationsordnung:${bereich}`, arbeit);
    const tun = (o: Ordnung) => speicherePraesentationsordnung(bereich, o).then(lade);
    // Rückgängig und Wiederholen nur, solange niemand anders umgeordnet hat.
    // Was seither dazukam oder im Papierkorb liegt, hindert daran nicht.
    const wechsle = (von: Ordnung, nach: Ordnung) =>
      inReihe(async () => {
        const jetzt = await ordnungJetzt();
        if (JSON.stringify(nurAus(jetzt, von)) !== JSON.stringify(nurAus(von, jetzt))) {
          await lade();
          throw UNVERAENDERT;
        }
        const ziel = structuredClone(nach);
        const da = new Set(kennungen(nach));
        for (const id of jetzt.ohne_ordner) if (!da.has(id)) ziel.ohne_ordner.push(id);
        for (const o of jetzt.ordner)
          for (const id of o.praesentationen) if (!da.has(id)) (ziel.ordner.find((x) => x.name === o.name)?.praesentationen ?? ziel.ohne_ordner).push(id);
        await tun(ziel);
      });
    const gilt = dieseAnmeldung();
    try {
      await inReihe(async () => {
        const vorher = await ordnungJetzt();
        await speicherePraesentationsordnung(bereich, aendern(structuredClone(vorher)));
        // Der Kern räumt beim Speichern auf. Verglichen wird mit dem, was wirklich dasteht.
        const nachher = await ordnungJetzt();
        if (gilt()) z.verlauf.merke({ name, zurueck: () => wechsle(nachher, vorher), wieder: () => wechsle(vorher, nachher) });
        await lade();
      });
    } catch (f) {
      z.melde(`Die Ordnung ließ sich nicht speichern: ${fehlertext(f)}`, null, "fehler");
    }
  }

  /** Nimmt eine Präsentation heraus und setzt sie in einen Ordner (null: ohne) an eine Stelle. */
  function setze(o: Ordnung, id: string, ordner: string | null, stelle: number | null): Ordnung {
    for (const x of o.ordner) x.praesentationen = x.praesentationen.filter((p) => p !== id);
    o.ohne_ordner = o.ohne_ordner.filter((p) => p !== id);
    const ziel = ordner === null ? o.ohne_ordner : o.ordner.find((x) => x.name === ordner)?.praesentationen;
    if (!ziel) return o;
    ziel.splice(stelle === null ? ziel.length : Math.max(0, Math.min(stelle, ziel.length)), 0, id);
    return o;
  }

  function verschiebe(p: Praesentation, ordner: string | null, schritt: number) {
    const gruppe = ordner === null ? liste!.ohne_ordner : liste!.ordner.find((o) => o.name === ordner)!.praesentationen;
    const i = gruppe.findIndex((x) => x.id === p.id);
    void ordne(`„${p.name}“ verschoben`, (o) => setze(o, p.id, ordner, i + schritt));
  }

  // ---------- Hinzufügen ----------

  let ablegen = $state(false);

  async function fuegeHinzu(ordner: string | null = null) {
    try {
      const neu = await waehlePraesentationen(bereich, ordner);
      if (neu.length) await lade();
    } catch (f) {
      z.melde(`Die Präsentation ließ sich nicht hinzufügen: ${fehlertext(f)}`, null, "fehler");
    }
  }

  async function nimmDateien(dateien: FileList | File[], ordner: string | null) {
    ablegen = false;
    const liste = Array.from(dateien);
    for (const d of liste) {
      try {
        await legePraesentationAb(bereich, d.name, d, ordner);
      } catch (f) {
        z.melde(fehlertext(f), null, "fehler");
      }
    }
    if (liste.length) await lade();
  }

  // ---------- Ziehen ----------

  let gezogen = $state<string | null>(null);

  function fallen(e: DragEvent, ordner: string | null, stelle: number | null) {
    e.preventDefault();
    e.stopPropagation();
    if (!verwalten) return;
    if (e.dataTransfer?.files?.length) return void nimmDateien(e.dataTransfer.files, ordner);
    const id = gezogen;
    gezogen = null;
    const p = liste && alle(liste).find((x) => x.id === id);
    if (p) void ordne(`„${p.name}“ verschoben`, (o) => setze(o, p.id, ordner, stelle));
  }

  // ---------- Ordner ----------

  let neuerOrdner = $state("");

  function legeOrdnerAn(e: SubmitEvent) {
    e.preventDefault();
    const name = neuerOrdner.trim();
    neuerOrdner = "";
    if (!name) return;
    if (liste?.ordner.some((o) => gleicherName(o.name, name))) return z.melde(`Den Ordner „${name}“ gibt es schon.`);
    void ordne(`Ordner „${name}“ angelegt`, (o) => ({ ...o, ordner: [...o.ordner, { name, praesentationen: [] }] }));
  }

  // Wie im Kern: Der legte gleich benannte Ordner sonst zusammen.
  const gleicherName = (a: string, b: string) => grundform(a.trim()) === grundform(b.trim());

  function benenneOrdner(alt: string, feld: HTMLInputElement) {
    const name = feld.value.trim();
    const vergeben = liste?.ordner.some((o) => o.name !== alt && gleicherName(o.name, name));
    if (!name || name === alt || vergeben) {
      feld.value = alt;
      if (vergeben) z.melde(`Den Ordner „${name}“ gibt es schon. „${alt}“ behält seinen Namen.`);
      return;
    }
    void ordne(`Ordner „${alt}“ umbenannt`, (o) => ({ ...o, ordner: o.ordner.map((x) => (x.name === alt ? { ...x, name } : x)) }));
  }

  function loescheOrdner(name: string) {
    void ordne(`Ordner „${name}“ aufgelöst`, (o) => {
      const weg = o.ordner.find((x) => x.name === name)?.praesentationen ?? [];
      return { ordner: o.ordner.filter((x) => x.name !== name), ohne_ordner: [...o.ohne_ordner, ...weg] };
    });
  }

  function schiebeOrdner(name: string, schritt: number) {
    void ordne(`Ordner „${name}“ verschoben`, (o) => {
      const i = o.ordner.findIndex((x) => x.name === name);
      const [x] = o.ordner.splice(i, 1);
      o.ordner.splice(Math.max(0, Math.min(i + schritt, o.ordner.length)), 0, x);
      return o;
    });
  }

  // ---------- Wegwerfen ----------

  async function wirfWeg(p: Praesentation) {
    try {
      let eintrag = await wirfPraesentationWeg(bereich, p.id);
      const neu = () => (stosseLesenAn(bereich), lade());
      await neu();
      z.verlauf.merke({ name: `„${p.name}“ in den Papierkorb gelegt`, zurueck: () => holeAusPapierkorb(eintrag).then(neu), wieder: async () => ((eintrag = await wirfPraesentationWeg(bereich, p.id)), await neu()) });
      z.melde(`„${p.name}“ liegt im Papierkorb. Strg+Z holt sie zurück.`);
    } catch (f) {
      z.melde(`Die Präsentation ließ sich nicht wegwerfen: ${fehlertext(f)}`, null, "fehler");
    }
  }

  function oeffne(p: Praesentation, e: MouseEvent) {
    const seite = praesentationsseite(bereich, p.id);
    if (e.ctrlKey || e.button === 1) z.flaeche.oeffne(seite);
    else z.flaeche.zeige(seite);
  }

  const groesse = (b: number) => (b >= 1e6 ? `${(b / 1e6).toLocaleString("de-DE", { maximumFractionDigits: 1 })} MB` : `${Math.max(1, Math.round(b / 1e3))} KB`);
  const ordnernamen = $derived(liste?.ordner.map((o) => o.name) ?? []);
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="seite"
  class:ablegen
  ondragover={(e) => {
    if (verwalten && e.dataTransfer?.types.includes("Files")) {
      e.preventDefault();
      ablegen = true;
    }
  }}
  ondragleave={(e) => e.currentTarget === e.target && (ablegen = false)}
  ondrop={(e) => fallen(e, null, null)}
>
  <header class="kopf">
    <h1>Präsentationen</h1>
    {#if verwalten}
    <div class="reihe">
      <Knopf art="haupt" onclick={() => fuegeHinzu()}><Zeichen name="plus" /> Präsentation hinzufügen</Knopf>
      <form class="reihe" onsubmit={legeOrdnerAn}>
        <input bind:value={neuerOrdner} aria-label="Name des neuen Ordners" placeholder="Neuer Ordner, etwa Sitzung 12" />
        <Knopf art="neben" type="submit" disabled={!neuerOrdner.trim()}>Ordner anlegen</Knopf>
      </form>
    </div>
    {/if}
  </header>
  {#if verwalten}
    <p class="leise klein">PowerPoint (.pptx) und PDF. Dateien lassen sich auch einfach hierher ziehen. Neue Präsentationen sind zuerst nur für die Spielleitung.</p>
  {:else}
    <p class="leise klein">Die Präsentationen, die die Spielleitung für dich freigegeben hat. Ansehen, vorführen und als PDF speichern geht, ändern nicht.</p>
  {/if}

  {#if fehler}<Hinweis art="warnung">{fehler}</Hinweis>{/if}

  {#snippet zeilen(gruppe: Praesentation[], ordner: string | null)}
    <ol class="liste" ondragover={(e) => e.preventDefault()} ondrop={(e) => fallen(e, ordner, null)}>
      {#each gruppe as p, i (p.id)}
        <li
          class="zeile"
          class:zieht={gezogen === p.id}
          draggable={verwalten}
          ondragstart={(e) => {
            gezogen = p.id;
            e.dataTransfer?.setData("text/plain", p.name);
          }}
          ondragend={() => (gezogen = null)}
          ondragover={(e) => e.preventDefault()}
          ondrop={(e) => fallen(e, ordner, i)}
        >
          <span class="art">{p.art.toUpperCase()}</span>
          <a class="name" href="#{praesentationsseite(bereich, p.id)}" onclick={(e) => (e.preventDefault(), oeffne(p, e))} onauxclick={(e) => e.button === 1 && oeffne(p, e)}>
            {p.name}
          </a>
          <span class="leise klein">{groesse(p.groesse)}{verwalten && p.nur_spielleitung ? " · nur Spielleitung" : ""}</span>
          {#if verwalten}
          <span class="knoepfe">
            <Knopf art="still" aria-label="{p.name} nach oben" disabled={i === 0} onclick={() => verschiebe(p, ordner, -1)}>↑</Knopf>
            <Knopf art="still" aria-label="{p.name} nach unten" disabled={i === gruppe.length - 1} onclick={() => verschiebe(p, ordner, 1)}>↓</Knopf>
            <select
              aria-label="Ordner von {p.name}"
              value={ordner ?? ""}
              onchange={(e) => {
                const ziel = e.currentTarget.value || null;
                void ordne(`„${p.name}“ verschoben`, (o) => setze(o, p.id, ziel, null));
              }}
            >
              <option value="">Ohne Ordner</option>
              {#each ordnernamen as n (n)}<option value={n}>{n}</option>{/each}
            </select>
            <Knopf art="still" aria-label="{p.name} in den Papierkorb" onclick={() => wirfWeg(p)}><Zeichen name="papierkorb" /></Knopf>
          </span>
          {/if}
        </li>
      {/each}
    </ol>
  {/snippet}

  {#if liste}
    {#each liste.ordner as o, oi (o.name)}
      <section class="ordner" aria-label="Ordner {o.name}">
        <div class="ordnerkopf">
          <h2>
            {#if verwalten}
              <input class="ordnername" value={o.name} aria-label="Name des Ordners {o.name}" onchange={(e) => benenneOrdner(o.name, e.currentTarget)} />
            {:else}
              <span class="ordnername">{o.name}</span>
            {/if}
            <span class="zahl leise">· {o.praesentationen.length}</span>
          </h2>
          {#if verwalten}
          <span class="knoepfe">
            <Knopf art="still" aria-label="Ordner {o.name} nach oben" disabled={oi === 0} onclick={() => schiebeOrdner(o.name, -1)}>↑</Knopf>
            <Knopf art="still" aria-label="Ordner {o.name} nach unten" disabled={oi === liste.ordner.length - 1} onclick={() => schiebeOrdner(o.name, 1)}>↓</Knopf>
            <Knopf art="still" onclick={() => fuegeHinzu(o.name)}>Hinzufügen</Knopf>
            <Knopf art="still" onclick={() => loescheOrdner(o.name)}>Ordner auflösen</Knopf>
          </span>
          {/if}
        </div>
        {#if o.praesentationen.length === 0}
          <div class="leer leise klein" role="group" aria-label="Leerer Ordner {o.name}" ondragover={(e) => e.preventDefault()} ondrop={(e) => fallen(e, o.name, null)}>
            <Leerbild bild="ordner"><p>{verwalten ? "Leer. Präsentationen hierher ziehen." : "Dieser Ordner ist leer."}</p></Leerbild>
          </div>
        {:else}
          {@render zeilen(o.praesentationen, o.name)}
        {/if}
      </section>
    {/each}
    <section class="ordner" aria-label="Ohne Ordner">
      {#if liste.ordner.length > 0}<h2 class="ohne">Ohne Ordner</h2>{/if}
      {#if liste.ohne_ordner.length === 0}
        <p class="leer leise klein">{alle(liste).length === 0 ? (verwalten ? "Noch keine Präsentationen." : "Für dich ist noch keine Präsentation freigegeben.") : "Hier liegt nichts."}</p>
      {:else}
        {@render zeilen(liste.ohne_ordner, null)}
      {/if}
    </section>
  {/if}
</div>

<style>
  .seite {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    min-height: 20rem;
    border-radius: var(--ecke-2);
  }
  .seite.ablegen {
    outline: 2px dashed var(--akzent);
    outline-offset: var(--abstand-2);
  }
  .kopf {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
    align-items: flex-end;
    justify-content: space-between;
  }
  h1 {
    margin: 0;
    font-family: var(--schrift-titel);
  }
  h2 {
    display: flex;
    gap: var(--abstand-1);
    align-items: baseline;
    margin: 0;
    font-family: var(--schrift-titel);
    font-size: var(--text-gross);
  }
  p {
    margin: 0;
  }
  .reihe,
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: center;
  }
  .ordner {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding-top: var(--abstand-3);
    border-top: var(--rahmen) solid var(--rand);
  }
  .ordnerkopf {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: center;
    justify-content: space-between;
  }
  .ordnername {
    field-sizing: content;
    min-width: 4ch;
    min-height: auto;
    padding: 0;
    border: 0;
    border-bottom: var(--rahmen) dashed transparent;
    background: none;
    color: var(--text);
    font: inherit;
  }
  .ordnername:hover,
  .ordnername:focus {
    border-bottom-color: var(--rand);
  }
  .liste {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-3);
    align-items: center;
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    cursor: grab;
  }
  .zeile.zieht {
    opacity: 0.5;
  }
  .art {
    padding: 0 var(--abstand-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .name {
    flex: 1;
    min-width: 10rem;
    font-weight: 600;
  }
  .leer {
    padding: var(--abstand-3);
    border: var(--rahmen) dashed var(--rand);
    border-radius: var(--ecke-1);
  }
  input:not(.ordnername),
  select {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
