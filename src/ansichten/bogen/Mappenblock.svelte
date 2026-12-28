<script lang="ts">
  // Die Ordner eines Charakters (0.6.5): links Ordner und Einträge, rechts
  // der geöffnete. Was die Spielleitung hineinlegt, kann ein Spieler nur lesen.
  import { untrack } from "svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import Zeichen from "../../design/Zeichen.svelte";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { bogenliste } from "../../lib/bogenliste.svelte";
  import { bogenordner } from "../../lib/bogenordner.svelte";
  import { fehlertext, ladeArtikelansicht, liesBogen, speichereBogen, type Bogenseite, type Kurz } from "../../lib/kern";
  import { aendereSeite, ARTNAME, ARTZEICHEN, artikelzeile, benenneMappe, eigenerArtikel, felderVon, HILFE, inhalt, istNeu, legeMappeAn, legeSeiteAn, loeseMappeAuf, mappen, merkeGesehen, neueSeite, nimmSeite, reihe, setzeEigenen, SPIELLEITUNG, uebergib, VORLAGEN, type Vorlage } from "../../lib/mappen";
  import { seitenblick, zerlegeZiel } from "../../lib/seitenblick.svelte";
  import { neueZeile } from "../../lib/bogen";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Artikelwahl from "../Artikelwahl.svelte";
  import Reihenknoepfe from "../Reihenknoepfe.svelte";
  import Fenster from "./Fenster.svelte";
  import Langtext from "./Langtext.svelte";
  import Schreibfeld from "./Schreibfeld.svelte";

  let { blatt, kampagne = false }: { blatt: Pick<Bogenblatt, "id" | "bogen" | "aendere">; /** Die Notizen einer Kampagne: Dort gibt es keinen Spieler und keinen eigenen Artikel (0.6.8). */ kampagne?: boolean } = $props();
  const z = holeZustand();
  const b = $derived(blatt.bogen!);
  const id = untrack(() => blatt.id);
  const leitung = $derived(z.darfRegeln);
  /** Der Bogen gehört einem Spieler. */
  const fremd = $derived(!!b.besitzer && b.besitzer !== SPIELLEITUNG);
  const wem = $derived(bogenliste.besitzername(b.besitzer ?? ""));
  const welt = $derived(z.bereiche?.find((x) => x.art === "welt" && x.id)?.id);
  const alle = $derived([...mappen(b).map((m) => ({ id: m.id, titel: m.titel || "Ohne Namen" })), ...(inhalt(b, "").length || !mappen(b).length ? [{ id: "", titel: "Ohne Ordner" }] : [])]);
  const mappe = $derived(alle.some((m) => m.id === bogenordner.mappe[id]) ? bogenordner.mappe[id] : alle[0].id);
  const eintraege = $derived(inhalt(b, mappe));
  const seite = $derived((b.seiten ?? []).find((s) => s.id === bogenordner.seite[id]) ?? null);
  /** Nur lesen: Schriftstücke und Notizen der Spielleitung. */
  const fest = $derived(!leitung && !!seite && (seite.von === SPIELLEITUNG || seite.art === "schriftstueck"));
  let stand = $state(0);
  const neu = (s: Bogenseite) => (void stand, istNeu(b, s, leitung));
  let anpinnen = $state(false);
  let umbenennen = $state(false);
  let weitergeben = $state(false);
  let an = $state<string[]>([]);
  let laeuft = $state(false);
  let gewartet = $state<string | null>(null);

  $effect(() => {
    void stand;
    const [bogen, l] = [b, leitung];
    untrack(() => bogenordner.melde(bogen, l));
  });
  // Wer einen Eintrag offen hat, hat ihn gesehen.
  $effect(() => {
    if (!seite || !istNeu(b, seite, leitung)) return;
    merkeGesehen(b, seite.id);
    untrack(() => stand++);
  });

  function waehle(m: string) {
    bogenordner.mappe[id] = m;
    bogenordner.seite[id] = null;
    umbenennen = false;
    anpinnen = false;
  }
  function oeffne(s: Bogenseite) {
    bogenordner.seite[id] = s.id;
    if (s.art === "artikel" && s.ziel) seitenblick.zeige(s.ziel);
  }
  async function neueMappe() {
    const m = neueZeile();
    if (await blatt.aendere((x) => legeMappeAn(x, "Neuer Ordner", m), "Ordner angelegt")) {
      waehle(m);
      umbenennen = true;
    }
  }
  const von = () => (leitung && fremd ? SPIELLEITUNG : "");
  async function lege(v: Vorlage) {
    const s = neueSeite(v, mappe, v.leitung ? SPIELLEITUNG : von());
    if (v.id === "sitzung") {
      const n = Math.max(0, ...(b.seiten ?? []).map((x) => Number(x.felder?.Nummer) || 0)) + 1;
      s.titel = `Sitzung ${n}`;
      s.felder!.Nummer = String(n);
    }
    if (await blatt.aendere((x) => legeSeiteAn(x, s), `„${s.titel}“ angelegt`)) bogenordner.seite[id] = s.id;
  }
  async function pinne(a: Kurz) {
    const s = artikelzeile(`${welt}/${a.kennung}`, a.titel, mappe, von());
    anpinnen = false;
    if (!(await blatt.aendere((x) => legeSeiteAn(x, s), `„${a.titel}“ angepinnt`))) return;
    bogenordner.seite[id] = s.id;
  }
  const aendere = (neu: Partial<Bogenseite>, was: string) => blatt.aendere((x) => aendereSeite(x, seite!.id, neu), was);
  function weg(s: Bogenseite) {
    bogenordner.seite[id] = null;
    void blatt.aendere((x) => nimmSeite(x, s.id), `„${s.titel}“ gelöscht`).then((ok) => ok && z.melde(`„${s.titel}“ ist gelöscht. Strg+Z holt es zurück.`));
  }

  // Der Titel eines Artikels kann sich ändern, und den Artikel kann es nicht mehr geben.
  let ziele = $state<Record<string, { titel: string } | null>>({});
  $effect(() => {
    const fehlt = (b.seiten ?? []).flatMap((s) => (s.art === "artikel" && s.ziel && !(s.ziel in ziele) ? [s.ziel] : []));
    untrack(() => {
      for (const ziel of new Set(fehlt)) {
        const [w, k] = zerlegeZiel(ziel);
        ladeArtikelansicht(w, k).then((a) => (ziele[ziel] = { titel: a.titel }), () => (ziele[ziel] = null));
      }
    });
  });
  const titel = (s: Bogenseite) => (s.art === "artikel" && s.ziel ? ziele[s.ziel]?.titel : "") || s.titel || "Ohne Titel";

  const andere = $derived((bogenliste.karten ?? []).filter((k) => k.id !== id && !k.problem));
  async function gibWeiter() {
    if (!seite) return;
    laeuft = true;
    gewartet = null;
    const ordner = mappen(b).find((m) => m.id === seite.mappe)?.titel ?? "";
    let n = 0;
    try {
      for (const k of an) {
        const alt = (await liesBogen(k)).bogen;
        await speichereBogen(alt, uebergib(alt, seite, ordner));
        n++;
      }
      weitergeben = false;
      z.melde(n === 1 ? "Ein weiterer Charakter hat es jetzt auch." : `${n} weitere Charaktere haben es jetzt auch.`);
    } catch (e) {
      gewartet = `Bei ${n} von ${an.length} hat es geklappt, dann nicht mehr: ${fehlertext(e)}`;
    }
    laeuft = false;
  }
</script>

{#if fremd}
  <p class="leise satz">{leitung ? `Was ${wem} hier schreibt, siehst du mit. Was du hineinlegst, kann ${wem} nur lesen.` : "Deine Spielleitung sieht alles in diesen Ordnern. Ganz Privates gehört in deine Lese-Ecke."}</p>
{/if}
<div class="ordnerblock">
  <nav aria-label="Ordner">
    <div class="mappen">
      {#each alle as m (m.id)}
        <button type="button" class="mappe" aria-current={m.id === mappe ? "true" : undefined} onclick={() => waehle(m.id)}><Zeichen name="ordner" /><span>{m.titel}</span>{#if inhalt(b, m.id).some(neu)}<span class="punkt" title="Etwas Neues"><span class="unsichtbar">Neu</span></span>{/if}</button>
      {/each}
      <Knopf art="still" onclick={neueMappe}>+ Ordner anlegen</Knopf>
    </div>
    {#if mappe}
      <div class="zeile">
        {#if umbenennen}
          {#key mappe}<Schreibfeld einzeilig gleich beschriftung="Name des Ordners" text={mappen(b).find((m) => m.id === mappe)?.titel ?? ""} onfertig={(t) => blatt.aendere((x) => benenneMappe(x, mappe, t.trim()), "Ordner umbenannt")} />{/key}
          <Knopf onclick={() => (umbenennen = false)}>Fertig</Knopf>
        {:else}
          <Reihenknoepfe quer liste={mappen(b).map((m) => m.id)} eintrag={mappe} name="Ordner" onvor={(v) => blatt.aendere((x) => ({ ...x, mappen: reihe(mappen(x), mappe, v) }), "Ordner verschoben")} />
          <Knopf art="still" onclick={() => (umbenennen = true)}>Umbenennen</Knopf>
          <Knopf art="still" title="Der Inhalt bleibt und steht danach unter „Ohne Ordner“" onclick={() => { const m = mappe; void blatt.aendere((x) => loeseMappeAuf(x, m), "Ordner aufgelöst"); }}>Ordner auflösen</Knopf>
        {/if}
      </div>
    {/if}
    <ul>
      {#each eintraege as s (s.id)}
        <li>
          <button type="button" class="eintrag" aria-current={seite?.id === s.id ? "true" : undefined} onclick={() => oeffne(s)}>
            <Zeichen name={ARTZEICHEN[(s.art ?? "frei") as keyof typeof ARTZEICHEN] ?? "stift"} />
            <span class="name">{titel(s)}</span>
            {#if neu(s)}<span class="punkt" title="Neu"><span class="unsichtbar">Neu</span></span>{/if}
            {#if leitung && fremd && s.verdeckt}<span class="marke">noch geheim</span>{/if}
          </button>
          <Reihenknoepfe liste={eintraege.map((x) => x.id)} eintrag={s.id} name={titel(s)} onvor={(v) => blatt.aendere((x) => ({ ...x, seiten: reihe(x.seiten ?? [], s.id, v ?? null) }), "Reihenfolge geändert")} />
        </li>
      {:else}<li class="leise">Hier liegt noch nichts.</li>{/each}
    </ul>
    <div class="neu" role="group" aria-label="Neu in diesem Ordner">
      <span class="leise">Hinzufügen:</span>
      {#if welt}<Knopf aria-expanded={anpinnen} onclick={() => (anpinnen = !anpinnen)}>Wikiartikel anpinnen</Knopf>{/if}
      {#each VORLAGEN.filter((v) => !v.leitung || (leitung && !kampagne)) as v (v.id)}<Knopf onclick={() => lege(v)}>{v.name}</Knopf>{/each}
    </div>
    {#if anpinnen && welt}<Artikelwahl bereich={welt} beschriftung="Artikel suchen" onwahl={pinne} />{/if}
  </nav>
  <section class="offen" aria-label="Geöffneter Eintrag">
    {#if !seite}
      <p class="leise">Wähle links etwas aus, oder leg etwas Neues an.</p>
    {:else}
      {#key seite.id}
        {@const s = seite}
        <p class="leise art">{ARTNAME[s.art ?? ""] ?? "Text"}{s.von === SPIELLEITUNG ? " von der Spielleitung" : ""}</p>
        {#if s.art === "artikel"}
          <h3>{titel(s)}</h3>
          {#if s.ziel && ziele[s.ziel] === null}
            <Hinweis art="warnung" ruhig>Diesen Artikel gibt es im Wiki nicht mehr{leitung ? ", oder er liegt im Papierkorb" : ""}.</Hinweis>
          {:else if s.ziel}
            <div class="zeile"><Knopf art="haupt" onclick={() => seitenblick.zeige(s.ziel!)}>Lesen</Knopf></div>
            {#if !kampagne && (leitung || s.von !== SPIELLEITUNG)}<Schalter beschriftung={`Das ist der Artikel über ${b.name || "diesen Charakter"}`} bind:an={() => eigenerArtikel(b)?.id === s.id, (x) => void blatt.aendere((y) => setzeEigenen(y, s.id, x), "Artikel des Charakters geändert")} />{/if}
          {/if}
          {#if leitung && fremd && s.verdeckt}<Hinweis art="warnung" ruhig>{wem} darf diesen Artikel noch nicht sehen und erfährt auch nicht, dass er hier liegt. Sobald du ihn im Wiki freigibst, erscheint er von selbst.</Hinweis>{/if}
        {:else if fest}
          <h3>{titel(s)}</h3>
          {#each felderVon(s).filter(([, w]) => w) as [n, w] (n)}<p><strong>{n}:</strong> {w}</p>{/each}
          <Langtext fest text={s.text ?? ""} beschriftung={titel(s)} onfertig={async () => {}} />
        {:else}
          {#if s.art === "schriftstueck"}
            <Schalter beschriftung="Noch geheim" bind:an={() => !!s.geheim, (x) => void aendere({ geheim: x }, x ? "Schriftstück zurückgenommen" : "Schriftstück übergeben")} />
            <p class="leise klein">{s.geheim ? `${fremd ? wem : "Der Spieler"} weiß noch nichts davon. Schalte es aus, um das Schriftstück zu übergeben.` : "Übergeben. Der Spieler kann es lesen, aber nicht ändern."}</p>
          {/if}
          <Schreibfeld einzeilig beschriftung={s.felder && "Volk" in s.felder ? "Name" : "Titel"} text={s.titel ?? ""} onfertig={(t) => aendere({ titel: t.trim() }, "Titel geändert")} />
          {#if felderVon(s).length}
            <div class="felder">
              {#each felderVon(s) as [n, w] (n)}<Schreibfeld einzeilig beschriftung={n} platzhalter={HILFE[n] ?? ""} text={w} onfertig={(t) => blatt.aendere((x) => aendereSeite(x, s.id, { felder: { ...x.seiten?.find((y) => y.id === s.id)?.felder, [n]: t.trim() } }), `${n} geändert`)} />{/each}
            </div>
          {/if}
          {#if s.felder && "Volk" in s.felder && welt}
            <div class="zeile">
              {#if s.ziel}<Knopf onclick={() => seitenblick.zeige(s.ziel!)}>Artikel im Wiki lesen</Knopf><Knopf art="still" onclick={() => aendere({ ziel: "" }, "Verweis gelöst")}>Verweis lösen</Knopf>
              {:else}<Artikelwahl bereich={welt} beschriftung="Artikel im Wiki dazu" platzhalter="Artikel im Wiki dazu …" onwahl={(a) => aendere({ ziel: `${welt}/${a.kennung}` }, "Artikel verbunden")} />{/if}
            </div>
          {/if}
          <Langtext text={s.text ?? ""} beschriftung={`Text: ${titel(s)}`} onfertig={(t) => blatt.aendere((x) => aendereSeite(x, s.id, { text: t }), `„${titel(s)}“ geändert`)} />
        {/if}
        {#if !fest || s.art === "artikel"}
          {#if !(s.art === "artikel" && !leitung && s.von === SPIELLEITUNG)}
            <div class="zeile fuss">
              <Auswahl nebenbei beschriftung="Ordner" moeglichkeiten={[{ wert: "", anzeige: "Ohne Ordner" }, ...mappen(b).map((m) => ({ wert: m.id, anzeige: m.titel || "Ohne Namen" }))]} bind:wert={() => (mappen(b).some((m) => m.id === s.mappe) ? s.mappe! : ""), (m) => { void aendere({ mappe: m }, "In anderen Ordner gelegt"); bogenordner.mappe[id] = m; }} />
              {#if leitung && andere.length}<Knopf onclick={() => ((an = []), (weitergeben = true))}>An weitere Charaktere geben</Knopf>{/if}
              <Knopf art="still" onclick={() => weg(s)}>Löschen</Knopf>
            </div>
          {/if}
        {/if}
      {/key}
    {/if}
  </section>
</div>
{#if weitergeben && seite}
  <Fenster titel={`„${titel(seite)}“ weitergeben`} onschliessen={() => (weitergeben = false)}>
    {#if gewartet}<Hinweis art="fehler">{gewartet}</Hinweis>{/if}
    <p>Jeder bekommt eine eigene Abschrift{seite.geheim ? ", die ebenfalls noch geheim ist" : ""}. Spätere Änderungen gelten nur hier.</p>
    {#each andere as k (k.id)}<label class="wahl"><input type="checkbox" value={k.id} bind:group={an} /> {k.name || "Ohne Namen"} <span class="leise">{bogenliste.besitzername(k.besitzer ?? "")}</span></label>{/each}
    {#snippet fuss()}
      <Knopf art="haupt" disabled={!an.length || laeuft} onclick={gibWeiter}>Weitergeben</Knopf>
      <Knopf art="still" onclick={() => (weitergeben = false)}>Abbrechen</Knopf>
    {/snippet}
  </Fenster>
{/if}

<style>
  .satz {
    margin: 0 0 var(--abstand-2);
    font-size: var(--text-klein);
  }
  .ordnerblock {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-4);
  }
  nav {
    flex: 1 1 18em;
    max-width: 30em;
    min-width: 0;
  }
  .offen {
    display: flex;
    flex: 2 1 22em;
    flex-direction: column;
    gap: var(--abstand-2);
    min-width: 0;
  }
  .offen h3,
  .offen p {
    margin: 0;
  }
  .art {
    font-size: var(--text-klein);
  }
  .mappen,
  .zeile,
  .neu {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1);
  }
  .neu,
  .fuss {
    margin-top: var(--abstand-2);
  }
  .felder {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(9em, 1fr));
    gap: var(--abstand-2);
  }
  .mappe,
  .eintrag {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .mappe[aria-current] {
    border-color: var(--bogen-siegel);
    font-weight: 600;
  }
  ul {
    margin: var(--abstand-2) 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    margin-bottom: 2px;
  }
  .eintrag {
    flex: 1;
    min-width: 0;
  }
  .eintrag[aria-current] {
    border-color: var(--bogen-siegel);
    background: var(--flaeche-1);
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .punkt {
    flex: none;
    width: 0.6em;
    height: 0.6em;
    border-radius: 50%;
    background: var(--bogen-siegel);
  }
  .marke {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .wahl {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
  }
</style>
