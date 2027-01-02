<script lang="ts">
  // Akten (0.6.13), nur für die Spielleitung: Charaktere ohne Bogen, auch von
  // früheren Spielern ohne Konto. Bilder fürs Profil stehen seit 0.6.15 unter
  // „Freigaben“.
  import Artikelwahl from "../ansichten/Artikelwahl.svelte";
  import Schreibfeld from "../ansichten/bogen/Schreibfeld.svelte";
  import Grabgestaltung from "../ansichten/welt/Grabgestaltung.svelte";
  import Figur from "../ansichten/welt/Figur.svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import { offeneSpieler, schlageVor, STAENDE, uebernimm, type Zuordnung } from "../lib/akten";
  import { neueZeile } from "../lib/bogen";
  import { fehlertext, ladeAkten, liesCharakterliste, speichereAkten, waehleAktenbild, type Akte, type Spielerwelt } from "../lib/kern";
  import { gedenkseite } from "../lib/seiten";
  import { spielerwelt as welt } from "../lib/spielerwelt.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  $effect(() => welt.oeffne());
  let da = $state.raw<Spielerwelt | null>(null);
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  ladeAkten().then((w) => (da = w), (e) => (fehler = fehlertext(e)));
  const konten = $derived((welt.stand?.spieler ?? []).filter((s) => !s.ohne_konto).map((s) => ({ id: s.konto, name: s.name })));
  /** Kam auf einem anderen PC noch eine Akte dazu, als ihr Spieler hier schon gelöscht war, bleibt sie erreichbar. */
  const verwaist = $derived(welt.stand ? [...new Set((da?.akten ?? []).map((a) => a.spieler))].filter((id) => !konten.some((k) => k.id === id) && !(da?.spieler ?? []).some((s) => s.id === id && s.name)) : []);
  const leute = $derived([...konten.map((k) => ({ ...k, konto: true })), ...(da?.spieler ?? []).filter((s) => s.name && !konten.some((k) => k.id === s.id)).map((s) => ({ id: s.id, name: s.name!, konto: false })), ...verwaist.map((id) => ({ id, name: "Unbekannter Spieler", konto: false }))]);
  const bereich = $derived(z.bereiche?.find((b) => b.art === "welt" && b.id)?.id ?? "");
  let wer = $state("");
  const person = $derived(leute.find((l) => l.id === wer) ?? leute[0]);
  const akten = $derived((da?.akten ?? []).filter((a) => a.spieler === person?.id).sort((a, b) => a.name.localeCompare(b.name, "de")));
  let offen = $state<string | null>(null);
  $effect(() => {
    for (const a of akten.map((x) => x.artikel)) if (a) welt.holeArtikel(a);
  });

  async function aendere(tu: (w: Spielerwelt) => Spielerwelt, was: string) {
    if (!da || laeuft) return false;
    laeuft = true;
    fehler = null;
    try {
      da = await speichereAkten(da, tu(da));
      z.melde(was);
      laeuft = false;
      return true;
    } catch (e) {
      fehler = fehlertext(e);
      laeuft = false;
      return false;
    }
  }
  const mit = (id: string, neu: Partial<Akte>, was = "Gespeichert.") => aendere((w) => ({ ...w, akten: (w.akten ?? []).map((a) => (a.id === id ? { ...a, ...neu } : a)) }), was);
  async function lege() {
    const id = neueZeile();
    if (await aendere((w) => ({ ...w, akten: [...(w.akten ?? []), { id, spieler: person!.id, stand: "gefallen", name: "Neuer Eintrag", nr: 0 }] }), "Akte angelegt.")) offen = id;
  }
  /** Dieselbe Akte zieht um (0.6.22). Nur ihr Platz auf dem Friedhof ist ein neuer. */
  async function ordneZu(a: Akte, spieler: string) {
    const l = leute.find((x) => x.id === spieler);
    if (!l || spieler === a.spieler || !(await mit(a.id, { spieler }, `„${a.name}“ gehört jetzt zu ${l.name}.`))) return;
    [wer, offen] = [spieler, a.id];
    void welt.lade();
  }
  let fragt = $state<string | null>(null);

  /** Nur ohne Konto und ohne Akten (0.6.28). */
  const loeschbar = $derived(!!welt.stand && !!person && !person.konto && !!da?.spieler?.some((s) => s.id === person.id));
  let fragtSpieler = $state(false);
  async function loescheSpieler() {
    const { id, name } = person!;
    fragtSpieler = false;
    if (!(await aendere((w) => ({ ...w, spieler: (w.spieler ?? []).filter((s) => s.id !== id) }), `„${name}“ gelöscht.`))) return;
    [wer, offen] = ["", null];
    void welt.lade();
  }

  // ---------- Liste einlesen ----------
  let liste = $state<Zuordnung | null>(null);
  async function lies() {
    fehler = null;
    try {
      const l = await liesCharakterliste();
      if (l && da) liste = schlageVor(l, konten, da);
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  const fehlt = $derived(liste ? offeneSpieler(liste) : []);
  async function nimmListe() {
    if (!liste || !da) return;
    const e = uebernimm(da, $state.snapshot(liste) as Zuordnung);
    if (await aendere(() => e.welt, `${e.neu} ${e.neu === 1 ? "Akte" : "Akten"} angelegt${e.schonDa ? `, ${e.schonDa} gab es schon` : ""}.`)) liste = null;
  }
</script>

<div class="seite">
  <header><h1>Akten</h1><Knopf onclick={lies} disabled={!da || laeuft}>Liste einlesen …</Knopf></header>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <p class="leise">Hier stehen Charaktere ohne Bogen, auch aus der Zeit vor der App. Einen Charakter mit Bogen setzt du an seinem Bogen auf „Gefallen“, sein Stein erscheint dann von selbst.</p>

  {#if liste}
    <section class="liste" aria-label="Liste einlesen">
      <h2>{liste.zeilen.length} Charaktere in der Datei</h2>
      <p class="leise">Noch ist nichts gespeichert. Ordne zuerst die Spieler zu. Artikel schlägt die App nur vor, wenn einer genau so heißt: Prüfe sie, bevor du übernimmst.</p>
      <div class="gitter">
        {#each Object.keys(liste.spieler).sort() as n (n)}
          <Auswahl beschriftung={n} bind:wert={liste.spieler[n]} moeglichkeiten={[{ wert: "", anzeige: "Bitte wählen" }, { wert: "neu", anzeige: "Ohne Konto, nur du siehst es" }, ...leute.map((l) => ({ wert: l.id, anzeige: l.konto ? l.name : `${l.name} (ohne Konto)` }))]} />
        {/each}
      </div>
      <div class="rollt">
        <table>
          <thead><tr><th>Nehmen</th><th>Name</th><th>Volk</th><th>Spieler</th><th>Kampagnen</th><th>In der Datei</th><th>Stand</th><th>Artikel</th></tr></thead>
          <tbody>
            {#each liste.zeilen as l, i (i)}
              <tr class:aus={!l.nimm}>
                <td><input type="checkbox" aria-label={`${l.name} übernehmen`} bind:checked={l.nimm} /></td>
                <td><input type="text" aria-label="Name" bind:value={l.name} /></td>
                <td>{l.volk}</td><td>{l.spieler}</td><td>{l.kampagnen.join(", ")}</td><td>{l.angabe}</td>
                <td><select aria-label={`Stand von ${l.name}`} bind:value={l.stand}>{#each STAENDE as [w, t] (w)}<option value={w}>{t}</option>{/each}</select></td>
                <td>{#if l.vorschlaege.length}<select aria-label={`Artikel zu ${l.name}`} bind:value={l.artikel}><option value="">Keiner</option>{#each l.vorschlaege as [ziel, titel] (ziel)}<option value={ziel}>{titel}</option>{/each}</select>{:else}<span class="leise">keiner gefunden</span>{/if}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      {#if fehlt.length}<p class="leise">Noch zuzuordnen: {fehlt.join(", ")}.</p>{/if}
      <div class="knoepfe"><Knopf art="haupt" disabled={laeuft || !!fehlt.length} onclick={nimmListe}>Übernehmen</Knopf><Knopf onclick={() => (liste = null)}>Verwerfen</Knopf></div>
    </section>
  {:else if da && person}
    <Auswahl beschriftung="Spieler" bind:wert={() => person?.id ?? "", (v) => ((wer = v), (offen = null), (fragtSpieler = false))} moeglichkeiten={leute.map((l) => ({ wert: l.id, anzeige: l.konto ? l.name : `${l.name} (ohne Konto, nur für dich)` }))} />
    {#if loeschbar}
      <div class="knoepfe">
        {#if akten.length}<Knopf art="still" disabled>Spieler löschen …</Knopf><span class="leise">Geht erst, wenn keine Akte mehr an {person.name} hängt. Noch {akten.length === 1 ? "ist es eine" : `sind es ${akten.length}`}: Ordne sie jemand anderem zu oder lösche sie.</span>
        {:else if fragtSpieler}<span>„{person.name}“ löschen? Der Name verschwindet überall, auch auf deinen anderen PCs.</span><Knopf art="gefahr" disabled={laeuft} onclick={loescheSpieler}>Löschen</Knopf><Knopf onclick={() => (fragtSpieler = false)}>Behalten</Knopf>
        {:else}<Knopf art="still" disabled={laeuft} onclick={() => (fragtSpieler = true)}>Spieler löschen …</Knopf>{/if}
      </div>
    {/if}
    <section aria-label="Akten">
      <header><h2>{akten.length === 1 ? "Eine Akte" : `${akten.length} Akten`}</h2><Knopf disabled={laeuft} onclick={lege}>Neue Akte</Knopf></header>
      {#each akten as a (a.id)}
        <div class="akte">
          <button type="button" class="zeile" aria-expanded={offen === a.id} onclick={() => (offen = offen === a.id ? null : a.id)}>
            <span class="klein"><Figur rund wer={a.bogen || a.id} name={a.name} bild={a.bild} artikel={a.artikel} /></span>
            <strong>{a.name}</strong><span class="leise">{[STAENDE.find(([w]) => w === a.stand)?.[1], a.volk, a.todestag, a.bogen ? "mit Bogen" : ""].filter(Boolean).join(", ")}</span>
          </button>
          {#if offen === a.id}
            <div class="gitter">
              <Schreibfeld einzeilig beschriftung="Name" text={a.name} onfertig={async (t: string) => !t.trim() || (await mit(a.id, { name: t.trim() }))} />
              {#if a.bogen}<p class="leise">Gehört zu einem Bogen. Den Stand änderst du dort.</p>{:else}
                <Auswahl beschriftung="Stand" bind:wert={() => a.stand, (v) => void mit(a.id, { stand: v })} moeglichkeiten={STAENDE.map(([wert, anzeige]) => ({ wert, anzeige }))} />
                <Auswahl beschriftung="Gehört zu" bind:wert={() => a.spieler, (v) => void ordneZu(a, v)} moeglichkeiten={leute.map((l) => ({ wert: l.id, anzeige: l.konto ? l.name : `${l.name} (ohne Konto)` }))} />
                <Schreibfeld einzeilig beschriftung="Volk" text={a.volk ?? ""} onfertig={(t: string) => mit(a.id, { volk: t.trim() })} />
              {/if}
              <Schreibfeld einzeilig beschriftung="Todestag oder nur das Jahr" platzhalter="Leer: das Datum aus dem Artikel" text={a.todestag ?? ""} onfertig={(t: string) => mit(a.id, { todestag: t.trim() })} />
              <Schreibfeld einzeilig beschriftung="Notiz, nur für dich" text={a.notiz ?? ""} onfertig={(t: string) => mit(a.id, { notiz: t.trim() })} />
              {#if a.kampagnen?.length}<p class="leise">Kampagnen: {a.kampagnen.map((k) => k.name || "in der App").join(", ")}</p>{/if}
              <Schalter beschriftung="Besonderes Grab" bind:an={() => !!a.besonders, (v) => void mit(a.id, { besonders: v })} />
              {#if a.besonders}<Grabgestaltung {a} {bereich} onaendere={(gedenken, was) => mit(a.id, { gedenken }, was)} onansehen={() => void welt.lade().then(() => z.flaeche.zeige(gedenkseite(a.spieler, a.id)))} onfehler={(f) => (fehler = f)} />{/if}
              <p class="zeile">
                {#if a.artikel}<span>Artikel: {welt.artikel[a.artikel]?.titel ?? "…"}</span><Knopf art="still" onclick={() => mit(a.id, { artikel: "" }, "Artikel gelöst.")}>Lösen</Knopf>{:else}<span class="leise">Kein Artikel verknüpft.</span>{/if}
                {#if !a.bogen}<Knopf art="still" onclick={async () => { const b = await waehleAktenbild().catch((e) => ((fehler = fehlertext(e)), null)); if (b) await mit(a.id, { bild: b }, "Bild gewählt."); }}>Bild wählen …</Knopf>{/if}
              </p>
              {#if bereich && !a.artikel}<Artikelwahl {bereich} beschriftung="Artikel verknüpfen" onwahl={(x) => void mit(a.id, { artikel: `${bereich}/${x.kennung}` }, "Artikel verknüpft.")} />{/if}
              {#if !a.bogen}
                <div class="knoepfe">
                  {#if fragt === a.id}<span>Diese Akte löschen? Das lässt sich nicht zurücknehmen.</span><Knopf art="gefahr" onclick={async () => { fragt = null; await aendere((w) => ({ ...w, akten: (w.akten ?? []).filter((x) => x.id !== a.id) }), "Akte gelöscht."); }}>Löschen</Knopf><Knopf onclick={() => (fragt = null)}>Behalten</Knopf>
                  {:else}<Knopf art="still" onclick={() => (fragt = a.id)}>Akte löschen …</Knopf>{/if}
                </div>
              {/if}
            </div>
          {/if}
        </div>
      {/each}
    </section>
  {:else if da}<p class="leise">Noch keine Spieler. Mit „Liste einlesen …“ legst du auch welche ohne Konto an.</p>{/if}
</div>

<style>
  .seite,
  section,
  .akte {
    display: grid;
    gap: var(--abstand-3);
  }
  .seite {
    padding: var(--abstand-4);
  }
  header,
  .knoepfe,
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  header {
    justify-content: space-between;
  }
  h1,
  h2,
  .zeile {
    margin: 0;
  }
  .gitter {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(16rem, 1fr));
    gap: var(--abstand-2);
    align-items: end;
  }
  .akte {
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  button.zeile {
    width: 100%;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .klein {
    width: 2.25rem;
    height: 2.25rem;
  }
  .rollt {
    max-height: 60vh;
    overflow: auto;
  }
  th,
  td {
    padding: var(--abstand-1) var(--abstand-2);
    text-align: left;
    vertical-align: middle;
  }
  tr.aus {
    opacity: 0.5;
  }
  .leise {
    margin: 0;
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
