<script lang="ts">
  // Gegner mit Statblock (0.6.19), nur für die Spielleitung. Schaden und
  // Runden rechnet die App nicht aus, sie führt nur Leben und Häkchen.
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { neueZeile } from "../../lib/bogen";
  import { lege, nimm, zeilen } from "../../lib/kampagne";
  import { kampagnen, type Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import { fehlertext, waehleKampagnendatei, type Gegner, type Gegneraktion } from "../../lib/kern";
  import { aendereLeben, aktionen, alleFiguren, figurVon, gesicht, jetztLeben, kopiere, neuerGegner, neuerKampf, nutze, setzeAnzahl, SLOTS, stueckname } from "../../lib/machtapparat";
  import { reihe } from "../../lib/mappen";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Artikelwahl from "../Artikelwahl.svelte";
  import { seitenblick } from "../../lib/seitenblick.svelte";
  import Langtext from "../bogen/Langtext.svelte";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";
  import Reihenknoepfe from "../Reihenknoepfe.svelte";

  let { blatt }: { blatt: Kampagnenblatt } = $props();
  const z = holeZustand();
  const k = $derived(blatt.kampagne!);
  const alle = $derived(zeilen(k, "gegner"));
  let gewaehlt = $state<string | null>(null);
  const g = $derived(alle.find((x) => x.id === gewaehlt) ?? alle[0] ?? null);
  const figuren = $derived(alleFiguren(k));
  const welt = $derived(z.bereiche?.find((x) => x.art === "welt" && x.id)?.id);
  let fehler = $state<string | null>(null);
  $effect(() => {
    for (const x of alle) kampagnen.hole(k.id, gesicht(k, x).bild);
  });
  const mit = (id: string, tu: (x: Gegner) => Gegner, was: string) => blatt.aendere((x) => ({ ...x, gegner: zeilen(x, "gegner").map((y) => (y.id === id ? tu(y) : y)) }), was);
  const setze = (id: string, neu: Partial<Gegner>, was = "Gegner geändert") => mit(id, (x) => ({ ...x, ...neu }), was);
  const aktion = (id: string, a: string, neu: Partial<Gegneraktion>) => mit(id, (x) => ({ ...x, aktionen: x.aktionen?.map((y) => (y.id === a ? { ...y, ...neu } : y)) }), "Aktion geändert");
  const wert = (id: string, w: string, neu: { name?: string; zahl?: number }) => mit(id, (x) => ({ ...x, passivwerte: x.passivwerte?.map((y) => (y.id === w ? { ...y, ...neu } : y)) }), "Wert geändert");
  async function dazu(n: Gegner, was: string) {
    if (await blatt.aendere((x) => lege(x, "gegner", n), was)) gewaehlt = n.id;
  }
  async function waehleBild(id: string) {
    fehler = null;
    try {
      const name = await waehleKampagnendatei(k.id, "portraet");
      if (name) await setze(id, { bild: name }, "Bild gewählt");
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  const ganz = (e: Event) => Math.max(0, Math.trunc((e.currentTarget as HTMLInputElement).valueAsNumber) || 0);
  /** Wie viel abgezogen oder geheilt wird, je Gegner ein eigenes Feld. */
  let mengen = $state<Record<string, number | null>>({});
  function treffe(id: string, s: string, richtung: 1 | -1) {
    const n = Math.max(0, Math.trunc(mengen[s] ?? 0));
    if (!n) return;
    mengen[s] = null;
    void mit(id, (x) => aendereLeben(x, s, richtung * n), richtung < 0 ? "Leben abgezogen" : "Leben zurückgegeben");
  }
  const TEXTE = [["resistenzen", "Resistenzen"], ["schwaechen", "Schwächen"], ["immunitaeten", "Immunitäten"]] as const;
</script>

<p class="leise">Gegner siehst nur du. Schaden würfelst du am Tisch, hier hältst du fest, was übrig ist.</p>
{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
<div class="aufbau">
  <nav aria-label="Gegner">
    {#each alle as x (x.id)}
      {@const wer = gesicht(k, x)}
      <div class="eintrag"><button type="button" aria-current={g?.id === x.id ? "true" : undefined} onclick={() => (gewaehlt = x.id)}>{wer.name}<span class="leise">{(x.stuecke?.length ?? 1) > 1 ? `${x.stuecke!.length} Stück, je ` : ""}{x.leben ?? 0} Leben</span></button><Reihenknoepfe liste={alle.map((y) => y.id)} eintrag={x.id} name={wer.name} onvor={(v) => void blatt.aendere((y) => ({ ...y, gegner: reihe(zeilen(y, "gegner"), x.id, v ?? null) }), "Gegner verschoben")} /></div>
    {:else}<p class="leise">Noch kein Gegner.</p>{/each}
    <Knopf art="still" onclick={() => dazu(neuerGegner(), "Gegner angelegt")}>+ Gegner anlegen</Knopf>
    {#if alle.length > 1}<Knopf onclick={() => blatt.aendere((x) => ({ ...x, gegner: zeilen(x, "gegner").map(neuerKampf) }), "Neuer Kampf für alle")}>Neuer Kampf für alle</Knopf>{/if}
  </nav>
  {#if g}
    {#key g.id}
      {@const id = g.id}
      {@const wer = gesicht(k, g)}
      <div class="offen">
        <div class="kopf">
          {#if kampagnen.datei(k.id, wer.bild)}<img src={kampagnen.datei(k.id, wer.bild)} alt={`Bild: ${wer.name}`} />{/if}
          <div class="breit"><h3>{wer.name}</h3><p>{[`${g.leben ?? 0} Leben`, g.bewegung ? `${g.bewegung} Fuß` : "", g.initiative ? `Initiative ${g.initiative}` : ""].filter(Boolean).join(" · ")}</p></div>
          {#if g.artikel}<Knopf onclick={() => seitenblick.zeige(g.artikel!)}>Artikel lesen</Knopf>{/if}
          <Knopf art="haupt" onclick={() => mit(id, neuerKampf, "Neuer Kampf")}>Neuer Kampf</Knopf>
        </div>

        <ul class="stuecke" aria-label="Im Kampf">
          {#each g.stuecke ?? [] as s (s.id)}
            {@const name = stueckname(g, s, wer.name)}
            {@const da = jetztLeben(g, s)}
            <li class:tot={da === 0 && !!g.leben}>
              <div class="zeile">
                <strong class="breit">{name}</strong>
                <output aria-label={`Leben von ${name}`}>{da} von {g.leben ?? 0}</output>
                <input type="number" min="0" step="1" aria-label={`Wie viel bei ${name}`} bind:value={mengen[s.id]} onkeydown={(e) => e.key === "Enter" && treffe(id, s.id, -1)} />
                <Knopf aria-label={`Schaden an ${name}`} onclick={() => treffe(id, s.id, -1)}>Schaden</Knopf>
                <Knopf aria-label={`Heilung für ${name}`} onclick={() => treffe(id, s.id, 1)}>Heilung</Knopf>
              </div>
              {#if aktionen(g, 0).length}
                <div class="zeile">
                  {#each aktionen(g, 0) as a (a.id)}
                    {@const weg = !!s.genutzt?.some((x) => x.id === a.id)}
                    <label class:weg><input type="checkbox" checked={weg} disabled={weg} aria-label={`${a.name || "Einzigartige Aktion"} von ${name} verbraucht`} onchange={() => void mit(id, (x) => nutze(x, s.id, a.id, true), "Einzigartige Aktion verbraucht")} /> {a.name || "Ohne Namen"}{weg ? " (verbraucht)" : ""}</label>
                  {/each}
                </div>
              {/if}
            </li>
          {/each}
        </ul>

        <h4>Grundwerte</h4>
        <div class="zeile">
          <div class="breit"><Schreibfeld einzeilig beschriftung="Name" platzhalter={wer.name} text={g.name ?? ""} onfertig={(t) => setze(id, { name: t.trim() })} /></div>
          <label>Anzahl <input type="number" min="1" max="30" value={g.stuecke?.length ?? 1} onchange={(e) => void mit(id, (x) => setzeAnzahl(x, ganz(e)), "Anzahl geändert")} /></label>
        </div>
        <div class="zeile">
          <label>Leben <input type="number" min="0" value={g.leben ?? 0} onchange={(e) => void setze(id, { leben: ganz(e) })} /></label>
          <label>Bewegung in Fuß <input type="number" min="0" value={g.bewegung ?? 0} onchange={(e) => void setze(id, { bewegung: ganz(e) })} /></label>
          <div><Schreibfeld einzeilig beschriftung="Initiative" text={g.initiative ?? ""} onfertig={(t) => setze(id, { initiative: t.trim() })} /></div>
        </div>
        <div class="zeile">
          {#if figuren.length}<Auswahl nebenbei beschriftung="Ist diese Figur" moeglichkeiten={[{ wert: "", anzeige: "Keine" }, ...figuren.map((v) => ({ wert: v.id, anzeige: v.name }))]} bind:wert={() => figurVon(k, g)?.id ?? "", (v) => void setze(id, { vertreter: v, ...(v && g.name === "Neuer Gegner" && { name: "" }) }, v ? "Mit Figur verbunden" : "Verbindung gelöst")} />{/if}
          <Knopf onclick={() => waehleBild(id)}>{g.bild ? "Anderes Bild" : "Eigenes Bild auswählen"}</Knopf>
          {#if g.bild}<Knopf art="still" onclick={() => setze(id, { bild: "" }, "Bild entfernt")}>Bild entfernen</Knopf>{/if}
        </div>
        <div class="zeile">
          {#if g.artikel}<Knopf art="still" onclick={() => setze(id, { artikel: "" }, "Verweis gelöst")}>Verweis auf den Wikiartikel lösen</Knopf>
          {:else if welt}<Artikelwahl bereich={welt} beschriftung={`Wikiartikel zu ${wer.name}`} platzhalter="Wikiartikel dazu …" onwahl={(a) => void setze(id, { artikel: `${welt}/${a.kennung}` }, "Artikel verbunden")} />{/if}
        </div>
        {#if g.vertreter}<p class="leise">Name und Bild kommen von der Figur, solange hier keine eigenen stehen.</p>{/if}

        <h4>Schutz</h4>
        {#each TEXTE as [feld, wort] (feld)}<Schreibfeld einzeilig beschriftung={wort} text={g[feld] ?? ""} onfertig={(t) => setze(id, { [feld]: t.trim() })} />{/each}

        <h4>Passives</h4>
        <Schreibfeld beschriftung="Passive Fähigkeiten" text={g.passiv ?? ""} onfertig={(t) => setze(id, { passiv: t.trim() })} />
        <ul>
          {#each g.passivwerte ?? [] as w (w.id)}
            <li class="zeile">
              <div class="breit"><Schreibfeld einzeilig beschriftung="Passiver Wert" text={w.name ?? ""} onfertig={(t) => wert(id, w.id, { name: t.trim() })} /></div>
              <label>Zahl <input type="number" step="1" value={w.zahl ?? 0} aria-label={`Zahl: ${w.name}`} onchange={(e) => void wert(id, w.id, { zahl: Math.trunc(e.currentTarget.valueAsNumber) || 0 })} /></label>
              <Knopf art="still" aria-label={`Wert entfernen: ${w.name}`} onclick={() => mit(id, (x) => ({ ...x, passivwerte: x.passivwerte?.filter((y) => y.id !== w.id) }), "Wert entfernt")}>Entfernen</Knopf>
            </li>
          {/each}
        </ul>
        <div><Knopf onclick={() => mit(id, (x) => ({ ...x, passivwerte: [...(x.passivwerte ?? []), { id: neueZeile() }] }), "Wert angelegt")}>+ Passiver Wert</Knopf></div>

        {#each SLOTS as { slot, titel } (slot)}
          <h4>{titel}</h4>
          {#if !slot}<p class="leise">Je einmal pro Kampf, jederzeit, auch im Zug eines anderen.</p>{/if}
          <ul aria-label={titel}>
            {#each aktionen(g, slot) as a (a.id)}
              <li>
                <div class="zeile">
                  <div class="breit"><Schreibfeld einzeilig beschriftung="Aktion" text={a.name ?? ""} onfertig={(t) => aktion(id, a.id, { name: t.trim() })} /></div>
                  <div><Schreibfeld einzeilig beschriftung="Schaden" platzhalter="etwa 2W6 + 3" text={a.schaden ?? ""} onfertig={(t) => aktion(id, a.id, { schaden: t.trim() })} /></div>
                  <Knopf art="still" aria-label={`Aktion entfernen: ${a.name}`} onclick={() => mit(id, (x) => ({ ...x, aktionen: x.aktionen?.filter((y) => y.id !== a.id) }), "Aktion entfernt")}>Entfernen</Knopf>
                </div>
                <Schreibfeld beschriftung="Was sie tut" text={a.text ?? ""} onfertig={(t) => aktion(id, a.id, { text: t.trim() })} />
              </li>
            {/each}
          </ul>
          <div><Knopf aria-label={`Aktion anlegen: ${titel}`} onclick={() => mit(id, (x) => ({ ...x, aktionen: [...(x.aktionen ?? []), { id: neueZeile(), slot }] }), "Aktion angelegt")}>+ Aktion</Knopf></div>
        {/each}

        <h4>Notiz</h4>
        <Langtext text={g.notiz ?? ""} beschriftung="Notiz zum Gegner" onfertig={(t) => setze(id, { notiz: t }, "Notiz geändert")} />
        <div class="zeile">
          <Knopf onclick={() => dazu(kopiere(g, wer.name), "Gegner kopiert")}>Kopieren</Knopf>
          <Knopf art="still" onclick={() => void blatt.aendere((x) => nimm(x, "gegner", id), `„${wer.name}“ gelöscht`).then((ok) => ok && z.melde(`„${wer.name}“ ist gelöscht. Strg+Z holt den Gegner zurück.`))}>Gegner löschen</Knopf>
        </div>
      </div>
    {/key}
  {/if}
</div>

<style>
  .aufbau {
    display: grid;
    grid-template-columns: minmax(12rem, 17rem) minmax(0, 1fr);
    gap: var(--abstand-5);
  }
  nav,
  .offen {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    min-width: 0;
  }
  .offen {
    gap: var(--abstand-3);
  }
  .eintrag {
    display: flex;
    align-items: center;
  }
  .eintrag button {
    display: flex;
    flex: 1;
    flex-direction: column;
    padding: var(--abstand-2) var(--abstand-3);
    border: 0;
    border-left: 5px solid var(--k-linie);
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .eintrag button[aria-current] {
    border-left-color: var(--k-ton);
    background: color-mix(in oklab, var(--k-ton) 18%, transparent);
    font-weight: 600;
  }
  .eintrag .leise {
    font-weight: 400;
  }
  h3,
  h4,
  p {
    margin: 0;
  }
  h4 {
    padding-top: var(--abstand-3);
    border-top: var(--rahmen) solid var(--k-linie);
    font-size: 1.15rem;
  }
  .kopf,
  .zeile {
    display: flex;
    flex-flow: row wrap;
    align-items: flex-end;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .kopf {
    align-items: center;
  }
  .kopf img {
    width: 6rem;
    aspect-ratio: 3 / 4;
    object-fit: cover;
    object-position: center top;
    border-radius: var(--ecke-1);
  }
  ul {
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
  .stuecke li {
    border-left: 5px solid var(--k-ton);
  }
  .stuecke .zeile {
    align-items: center;
  }
  .stuecke li.tot {
    border-left-color: var(--k-linie);
    opacity: 0.7;
  }
  .weg {
    text-decoration: line-through;
    opacity: 0.75;
  }
  output {
    font-size: 1.25rem;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .breit {
    flex: 1;
    min-width: 12rem;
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
