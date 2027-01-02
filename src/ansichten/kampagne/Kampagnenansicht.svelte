<script lang="ts">
  // Eine Kampagne, wie ein Spieler sie sieht (0.6.8). Dieselbe Ansicht steht
  // bei der Spielleitung hinter „Ansehen als …“.
  import { untrack, type Snippet } from "svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { nameAus, standname, sympathiewort, ZIELARTEN, zahlwort, ZIELSTAENDE } from "../../lib/kampagne";
  import { kampagnen } from "../../lib/kampagnen.svelte";
  import { ladeUnterschriften, type Figurensicht, type Fraktionssicht, type Kampagnensicht } from "../../lib/kern";
  import { wartende } from "../../lib/unterschriften";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { nameVon } from "../../lib/regelwerk";
  import { neues, type Teil } from "../../lib/neues.svelte";
  import { seitenblick } from "../../lib/seitenblick.svelte";
  import { QUESTARTEN, QUESTSTAENDE, nachStand, sitzungsname, tag } from "../../lib/sitzungen";
  import Ablage from "./Ablage.svelte";
  import Pdffenster from "../bogen/Pdffenster.svelte";
  import Kampagnenfriedhof from "./Kampagnenfriedhof.svelte";
  import Kartenansicht from "./Kartenansicht.svelte";
  import Kartenvorschau from "./Kartenvorschau.svelte";
  import Neublock from "./Neublock.svelte";
  import Startansicht from "./Startansicht.svelte";
  import Unterschriftenraum from "./Unterschriftenraum.svelte";
  import Werkzeugansicht from "./Werkzeugansicht.svelte";
  import Blogliste from "./Blogliste.svelte";
  import Bildnis from "../bogen/Bildnis.svelte";
  import Siegel from "../welt/Siegel.svelte";
  import Langtext from "../bogen/Langtext.svelte";
  import Kampagnenrahmen from "./Kampagnenrahmen.svelte";

  import { spielerwelt as welt } from "../../lib/spielerwelt.svelte";
  import { bogenseite, profilseite } from "../../lib/seiten";
  import { innenort } from "../../lib/ort";
  import { holeZustand } from "../../lib/zustand.svelte";
  let { sicht: k, platzfuss, eigen = false }: { sicht: Kampagnensicht; /** Beim Spieler selbst, nicht in der Vorschau. */ eigen?: boolean; /** Was unter einem freien Platz steht. */ platzfuss?: Snippet<[Kampagnensicht["plaetze"][number]]> } = $props();
  const bild = (name: string | undefined) => kampagnen.datei(k.id, name);
  $effect(() => {
    for (const n of [...k.bloecke.map((b) => b.bild), ...k.fraktionen.flatMap((f) => [f.wappen, ...(f.vertretung ?? []).map((v) => v.bild)]), ...(k.figuren ?? []).map((v) => v.bild), ...k.plaetze.map((p) => p.person?.bild)]) kampagnen.hole(k.id, n);
  });
  const person = (bogen: string) => k.plaetze.find((p) => p.person?.bogen === bogen)?.person?.name || "Ohne Namen";
  const andere = (id: string) => k.fraktionen.find((f) => f.id === id)?.name ?? "";
  const mitspieler = $derived(k.bloecke.some((b) => b.art === "mitspieler"));
  const fertig = async () => {};
  /** Was an einem freien Platz vorgesehen ist (0.6.14). Gesperrt wird nichts. */
  const grenzen = (p: Kampagnensicht["plaetze"][number]) => [p.level_bis ? `Bis Level ${p.level_bis}` : "", p.eigene_voelker ? `Völker: ${(p.voelker ?? []).map((v) => nameVon(v, buch.finde)).join(", ") || "keines"}` : ""].filter(Boolean).join(". ");
  // Neben der Übersicht steht nur, worin etwas steht (0.6.9). Der eigene Blog zählt immer.
  const dabei = $derived(k.plaetze.some((p) => p.mein));
  // Die Startseite (0.6.14) ersetzt die Übersicht. Ihre Zugänge führen auf Unterseiten.
  const start = $derived(k.start?.an ? { ...k.start, tore: k.zugaenge ?? k.start.tore } : null);
  // Wo man darin ist: der Teil und auf der Startseite ihre Unterseite. Beides
  // steht im Verlauf des Tabs, der Pfeil in der Leiste nimmt es zurück (0.6.19).
  const z = holeZustand();
  const innen = innenort(untrack(() => z.flaeche));
  const gewaehlt = $derived(innen.wert.split("/")[0]);
  const ort = $derived(gewaehlt ? "" : innen.wert.slice(1));
  const geh = (teil: string, wohin = "") => innen.geh(wohin ? `${teil}/${wohin}` : teil);
  const meine = $derived(k.fraktionen.find((f) => f.id === k.plaetze.find((p) => p.mein)?.fraktion));
  const auftraege = $derived(
    k.plaetze.filter((p) => p.mein && (p.auftrag || p.fraktion)).map((p) => ({ id: p.id, titel: meine?.name || p.name || "Euer Auftrag", text: p.auftrag ?? "", wappen: meine?.wappen ?? "", ziele: meine?.ziele ?? [] })),
  );
  // Die eigene steht vorn, wie im Entwurf.
  const maechte = $derived([...k.fraktionen].sort((a, b) => Number(b.id === meine?.id) - Number(a.id === meine?.id)).map((f) => ({ id: f.id, name: f.name, portraet: f.portraet || f.wappen, vertreter: f.id === meine?.id ? "Eure Macht" : f.vertreter || (k.plaetze.some((p) => p.fraktion === f.id) ? "Mitspieler" : "") })));
  let eigene = $state.raw<Awaited<ReturnType<typeof ladeUnterschriften>>>({ abgaben: [], antraege: [] });
  const hatBlaetter = $derived(!!k.blaetter?.length || !!k.antraege);
  async function ladeEigene() {
    // In der Vorschau der Spielleitung gibt es keinen eigenen Bogen.
    eigene = (await ladeUnterschriften(k.id).catch(() => null)) ?? { abgaben: [], antraege: [] };
  }
  $effect(() => {
    void k;
    if (eigen && dabei && hatBlaetter) untrack(() => void ladeEigene());
  });
  const warten = $derived(wartende(k.blaetter ?? [], eigene.abgaben));
  const blattsatz = $derived.by(() => {
    const offen = (k.blaetter ?? []).filter((b) => b.aufgedeckt).length;
    const liegt = offen ? `, ${offen === 1 ? "eines liegt" : `${offen} liegen`} offen` : "";
    if (!k.blaetter?.length) return dabei ? "Noch liegt nichts aus." : "Sobald du einen Platz hast.";
    return `${warten ? `${warten === 1 ? "1 Blatt wartet" : `${warten} Blätter warten`} auf euch` : "Alles abgegeben"}${liegt}.`;
  });
  const reiter = $derived([
    { id: "", titel: start ? "Startseite" : "Übersicht" },
    ...(!start && hatBlaetter ? [{ id: "unterschriften", titel: "Unterschriften" }] : []),
    ...(!start && auftraege.some((a) => a.text) ? [{ id: "auftrag", titel: "Euer Auftrag" }] : []),
    ...(k.karten?.length ? [{ id: "karte", titel: "Karte" }] : []),
    ...(k.quests?.length ? [{ id: "quests", titel: "Quests" }] : []),
    ...(k.sitzungen?.length ? [{ id: "sitzungen", titel: "Was bisher geschah" }] : []),
    ...(k.werkzeuge?.length ? [{ id: "werkzeuge", titel: "Werkzeuge" }] : []),
    ...(k.ablage?.length ? [{ id: "dateien", titel: "Dateien" }] : []),
    ...(k.anhaenge?.length ? [{ id: "pdfs", titel: "PDFs der Mitspieler" }] : []),
    ...(dabei || k.blogs?.length ? [{ id: "blogs", titel: "Blogs" }] : []),
    ...(k.friedhof ? [{ id: "friedhof", titel: "Friedhof" }] : []),
  ]);
  let pdf = $state.raw<NonNullable<Kampagnensicht["anhaenge"]>[number] | null>(null);
  const hier = $derived(reiter.some((r) => r.id === gewaehlt) ? gewaehlt : "");
  /** Auf der Szene stehen Titel und Zeilen im Bild, der Kopf darüber fällt weg (0.6.17). */
  const inSzene = $derived(!!start?.bild && !hier && (!ort || !!k.werkzeuge?.some((w) => w.art === "sternkarte" && ort === `werkzeug:${w.id}`)) && !!bild(start.bild));
  // Neues seit dem letzten Besuch (0.6.23). Quests und Zusammenfassungen stehen
  // auf ihrer Seite ganz da und gelten dort als gesehen, eine Datei erst, wenn
  // sie geöffnet wird. Bis man weitergeht, bleibt „neu“ dabei stehen.
  const neu = $derived(neues.in(k));
  const zahlNeu = (teil: string) => neu.filter((n) => n.teil === teil).length;
  let eben = $state.raw<string[]>([]);
  $effect(() => {
    void hier;
    return () => (eben = []);
  });
  $effect(() => {
    const da = hier === "quests" || hier === "sitzungen" ? neu.filter((n) => n.teil === hier) : [];
    if (da.length) untrack(() => {
      eben = [...eben, ...da.map((n) => n.schluessel)];
      neues.gesehen(k.id, da);
    });
  });
  const oeffneTeil = (teil: Teil) => geh(teil);
  const neueDateien = $derived(neu.filter((n) => n.teil === "dateien").map((n) => n.schluessel.slice("dateien:".length)));
  const dateiGesehen = (id: string) => neues.gesehen(k.id, neu.filter((n) => n.schluessel === `dateien:${id}`));
  function gehe(art: string) {
    if (art !== "bogen") return geh(art);
    const meiner = k.plaetze.find((p) => p.mein)?.person?.bogen;
    if (eigen && meiner) z.flaeche.zeige(bogenseite(meiner));
  }
  $effect(() => welt.oeffne());
</script>

{#snippet plaetze()}
  <ul class="plaetze">
    {#each k.plaetze as p (p.id)}
      <li class:mein={p.mein}>
        {#if p.person}
          <Bildnis klein name={p.person.name} bild={bild(p.person.bild)} />
          <div>
            <strong>{p.person.name || "Ohne Namen"} <Siegel bogen={p.person.bogen} /></strong>
            {#if p.name}<span class="leise">{p.name}</span>{/if}
            <span>{[p.person.volk, p.person.klasse].filter(Boolean).join(", ") || "Noch nichts gewählt"}</span>
            <span class="leise">Level {p.person.level}{p.mein ? " · dein Charakter" : ""}</span>
            {#if welt.kontoVon(p.person.bogen)}<Knopf art="still" onclick={() => z.flaeche.zeige(profilseite(welt.kontoVon(p.person!.bogen)!))}>Zum Profil</Knopf>{/if}
          </div>
        {:else}
          <div class="frei">
            <strong>{p.name || "Freier Charakter"}</strong>
            <span class="leise">{p.freigehalten ? "Freigehalten für jemand anderen" : "Noch frei"}</span>
            {#if grenzen(p)}<span class="leise">{grenzen(p)}</span>{/if}
            {#if !p.freigehalten}{@render platzfuss?.(p)}{/if}
          </div>
        {/if}
      </li>
    {:else}<li class="leise">Noch keine Plätze.</li>{/each}
  </ul>
{/snippet}

{#snippet gesichter(liste: Figurensicht[])}
  <ul class="gesichter">
    {#each liste as v (v.id)}
      <li>
        {#if v.bild && bild(v.bild)}<img src={bild(v.bild)} alt={v.name ? `Bild: ${v.name}` : "Eine unbekannte Person"} />{/if}
        <strong>{v.name || "Unbekannt"}</strong>
        {#if v.rolle}<span class="leise">{v.rolle}</span>{/if}
        {#if v.artikel}<Knopf art="still" onclick={() => seitenblick.zeige(v.artikel!)}>Im Wiki lesen</Knopf>{/if}
      </li>
    {/each}
  </ul>
{/snippet}

{#snippet fraktion(f: Fraktionssicht)}
  <article class="fraktion" style:--ton={f.farbe || "var(--k-ton)"}>
    <header>
      {#if f.wappen && bild(f.wappen)}<img src={bild(f.wappen)} alt={`Wappen: ${f.name}`} />{/if}
      <h4>{f.name}</h4>
      {#if f.artikel}<Knopf art="still" onclick={() => seitenblick.zeige(f.artikel)}>Im Wiki lesen</Knopf>{/if}
    </header>
    {#if f.vertretung?.length}{@render gesichter(f.vertretung)}{/if}
    {#if f.text && !f.stichpunkte}<Langtext fest text={f.text} beschriftung={f.name} onfertig={fertig} />{:else if f.text}<p>{f.text}</p>{/if}
    {#if f.charaktere.length}<p><strong>Zugeordnet:</strong> {f.charaktere.map(person).join(", ")}</p>{/if}
    {#if f.ziele.length}
      <ul class="ziele">
        {#each f.ziele as z (z.id)}<li class={z.stand}><span>{z.text || "Ohne Text"}</span> <span class="leise">{nameAus(ZIELARTEN, z.art)} · {nameAus(ZIELSTAENDE, z.stand)}</span></li>{/each}
      </ul>
    {/if}
    {#if f.sympathien.length}
      <ul class="sympathien">
        {#each f.sympathien as s (s.id)}<li><strong>{andere(s.id)}:</strong> {sympathiewort(s.wert)} ({zahlwort(s.wert)}){#if s.grund && !f.stichpunkte}<span class="leise">, {s.grund}</span>{/if}</li>{/each}
      </ul>
    {/if}
  </article>
{/snippet}

{#snippet quests()}
  <ul class="quests">
    {#each nachStand(k.quests ?? []) as q (q.id)}
      <li class={q.stand}>
        <header><h4>{q.titel || "Ohne Titel"}{#if eben.includes(`quests:${q.id}`)} <span class="neu">neu</span>{/if}</h4><span class="leise">{nameAus(QUESTARTEN, q.art)} · {nameAus(QUESTSTAENDE, q.stand)}</span>{#if q.artikel}<Knopf art="still" onclick={() => seitenblick.zeige(q.artikel)}>Im Wiki lesen</Knopf>{/if}</header>
        {#if q.text}<Langtext fest text={q.text} beschriftung={q.titel} onfertig={fertig} />{/if}
        {#if q.auftrag}<p><strong>Auftraggeber:</strong> {q.auftrag}</p>{/if}
        {#if q.belohnung}<p><strong>Belohnung:</strong> {q.belohnung}</p>{/if}
        {#if q.schritte.length}<ul class="ziele">{#each q.schritte as s (s.id)}<li class={s.fertig ? "erreicht" : ""}>{s.fertig ? "Erledigt: " : ""}{s.text}</li>{/each}</ul>{/if}
      </li>
    {/each}
  </ul>
{/snippet}

<Kampagnenrahmen id={k.id} aussehen={k.aussehen} name={k.name} unterzeile={start?.zeilen ? "" : k.kurz} zeilen={start?.zeilen} ohnerahmen={!!start} ohnekopf={inSzene} onbanner={start || hier ? () => geh("") : undefined} marke={k.stand === "laeuft" ? "" : standname(k.stand)}>
  {#if reiter.length > 1 && (!start || hier)}
    <div class="reiter" role="group" aria-label="Teile der Kampagne">{#each reiter as r (r.id)}<button type="button" aria-pressed={hier === r.id} onclick={() => geh(r.id)}>{r.titel}{#if zahlNeu(r.id)} <span class="neu" title="Neu für dich">{zahlNeu(r.id)}</span>{/if}</button>{/each}</div>
  {/if}
  {#if !hier && !ort}<Neublock kampagne={k.id} liste={neu} onoeffne={oeffneTeil} />{/if}
  {#if hier === "karte"}<Kartenansicht kampagne={k.id} karte={k.karten![0]} />
  {:else if hier === "quests"}{@render quests()}
  {:else if hier === "sitzungen"}
    {#each k.sitzungen ?? [] as s (s.id)}
      <section class="block"><h3>{sitzungsname(s)}{#if eben.includes(`sitzungen:${s.id}`)} <span class="neu">neu</span>{/if}</h3><p class="leise">{[tag(s.datum), s.kapitel, [s.welt_von, s.welt_bis].filter(Boolean).join(" bis ")].filter(Boolean).join(" · ")}</p><Langtext fest text={s.text} beschriftung={sitzungsname(s)} onfertig={fertig} /></section>
    {/each}
  {:else if hier === "werkzeuge"}
    {#each k.werkzeuge ?? [] as w (w.id)}<section class="block"><Werkzeugansicht kampagne={k.id} werkzeug={w} /></section>{/each}
  {:else if hier === "dateien"}<Ablage id={k.id} dateien={k.ablage ?? []} ordner={k.dateiordner ?? []} neu={neueDateien} ongesehen={dateiGesehen} />
  {:else if hier === "pdfs"}
    <p class="leise">Was Mitspieler an ihren Charakteren teilen.</p>
    <ul class="pdfs">
      {#each k.anhaenge ?? [] as a (a.datei)}<li><span>{a.name} <span class="leise">von {person(a.bogen)}</span></span><Knopf aria-label={`${a.name} lesen`} onclick={() => (pdf = a)}>Lesen</Knopf></li>{/each}
    </ul>
  {:else if hier === "friedhof" && k.friedhof}<Kampagnenfriedhof id={k.id} name={k.name} friedhof={k.friedhof} />
  {:else if hier === "blogs"}<Blogliste kampagne={k.id} blogs={k.blogs ?? []} eigen={eigen && dabei} />
  {:else if hier === "unterschriften"}{@render raum()}
  {:else if hier === "auftrag"}{#each auftraege as a (a.id)}<section class="block"><h3>{a.titel}</h3><Langtext fest text={a.text} beschriftung={a.titel} onfertig={fertig} /></section>{/each}
  {:else if start}
    <Startansicht id={k.id} name={k.name} frueher={!!k.frueher_seit} werkzeuge={k.werkzeuge ?? []} ongehe={gehe} {start} aussehen={k.aussehen} {maechte} {auftraege} dateien={(k.ablage ?? []).filter((d) => d.nur_hier)} ondatei={dateiGesehen} {blattsatz} unterschriften={raum} karte={vorschau} unten={bloecke} bind:ort={() => ort, (o) => geh("", o)} />
  {:else}{@render vorschau()}{@render bloecke()}{/if}
</Kampagnenrahmen>

{#if pdf}<Pdffenster bogen={pdf.bogen} datei={pdf.datei} name={pdf.name} kampagne={k.id} onschliessen={() => (pdf = null)} />{/if}

{#snippet vorschau()}{#if k.karten?.length && !k.ohne_kartenvorschau}<Kartenvorschau kampagne={k.id} karte={k.karten[0]} onoeffne={() => geh("karte")} />{/if}{/snippet}

{#snippet raum()}<Unterschriftenraum sicht={k} abgaben={eigene.abgaben} vorlagen={eigene.antraege} eigen={eigen && dabei} onneu={ladeEigene} />{/snippet}

{#snippet bloecke()}
  {#each k.bloecke as b (b.id)}
    <section class="block" aria-label={b.titel || undefined}>
      {#if b.titel}<h3>{b.titel}</h3>{:else if b.art === "mitspieler"}<h3>Mitspieler</h3>{:else if b.art === "fraktionen"}<h3>Fraktionen</h3>{:else if b.art === "quests"}<h3>Quests</h3>{/if}
      {#if b.art === "text"}<Langtext fest text={b.text} beschriftung={b.titel || "Text"} onfertig={fertig} />
      {:else if b.art === "bild"}{#if bild(b.bild)}<img class="gross" src={bild(b.bild)} alt={b.titel} />{/if}
      {:else if b.art === "artikel"}<div><Knopf onclick={() => seitenblick.zeige(b.ziel)}>{b.titel ? "Lesen" : "Artikel lesen"}</Knopf></div>
      {:else if b.art === "mitspieler"}{@render plaetze()}
      {:else if b.art === "fraktionen"}<div class="fraktionen">{#each k.fraktionen as f (f.id)}{@render fraktion(f)}{/each}</div>
        {#if k.figuren?.length}<h4>Weitere Figuren</h4>{@render gesichter(k.figuren)}{/if}
      {:else if b.art === "quests"}{@render quests()}
      {/if}
    </section>
  {/each}
  {#if !mitspieler}
    <section class="block"><h3>Mitspieler</h3>{@render plaetze()}</section>
  {/if}
  {#if start && reiter.length > 1}
    <section class="block"><h3>Außerdem</h3><div class="reiter">{#each reiter.slice(1) as r (r.id)}<button type="button" onclick={() => geh(r.id)}>{r.titel}{#if zahlNeu(r.id)} <span class="neu" title="Neu für dich">{zahlNeu(r.id)}</span>{/if}</button>{/each}</div></section>
  {/if}
{/snippet}

<style>
  .reiter {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
  }
  .reiter button {
    min-height: calc(var(--ziel) + 4px);
    padding: 0 var(--abstand-4);
    border: var(--rahmen) solid var(--k-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
    color: inherit;
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .neu {
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--k-ton);
    border-radius: 999px;
    font-size: 0.8em;
    font-weight: 600;
  }
  .reiter button[aria-pressed="true"] {
    background: color-mix(in oklab, var(--k-ton) 24%, var(--flaeche-1));
    box-shadow: inset 0 -3px 0 var(--k-ton);
  }
  .quests {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .quests > li {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--k-linie);
    border-left: 5px solid var(--k-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .quests > li.laeuft {
    border-left-color: var(--k-ton);
  }
  .quests header {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .quests h4 {
    margin: 0;
    font-size: 1.1rem;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  h3,
  h4,
  p {
    margin: 0;
  }
  h4 {
    flex: 1;
    font-family: var(--k-schrift);
    font-size: 1.35rem;
    font-weight: 500;
    color: color-mix(in oklab, var(--ton) 55%, var(--text));
  }
  .block {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    min-width: 0;
  }
  .gross {
    max-width: 100%;
    border-radius: var(--ecke-1);
  }
  .pdfs {
    display: grid;
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .pdfs li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-2);
  }
  .plaetze,
  .fraktionen {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 17rem), 1fr));
    gap: var(--abstand-3);
  }
  .fraktionen {
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 24rem), 1fr));
  }
  .plaetze li {
    display: grid;
    grid-template-columns: 5.4rem minmax(0, 1fr);
    align-items: center;
    gap: var(--abstand-3);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--k-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .plaetze li.mein {
    border-color: var(--k-ton);
    box-shadow: inset 4px 0 0 var(--k-ton);
  }
  .plaetze div {
    display: flex;
    flex-direction: column;
    gap: 2px;
    overflow-wrap: anywhere;
  }
  .plaetze strong {
    font-size: var(--text-gross);
  }
  .plaetze .frei {
    grid-column: 1 / -1;
    align-items: flex-start;
    gap: var(--abstand-2);
  }
  .fraktion {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--k-linie);
    border-left: 5px solid var(--ton);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .fraktion header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  .fraktion header img {
    width: 3.2rem;
    height: 3.2rem;
    object-fit: contain;
  }
  .gesichter {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
  }
  .gesichter li {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    width: 9rem;
    text-align: center;
    overflow-wrap: anywhere;
  }
  .gesichter img {
    width: 100%;
    aspect-ratio: 3 / 4;
    object-fit: cover;
    object-position: center top;
    border-radius: var(--ecke-1);
  }
  .ziele li,
  .sympathien li {
    padding: var(--abstand-1) 0;
    border-top: var(--rahmen) solid var(--k-linie);
  }
  .ziele .erreicht > span:first-child {
    text-decoration: line-through;
  }
</style>
