<script lang="ts" module>
  export type Macht = { id: string; name: string; portraet: string; vertreter: string };
  export type Auftrag = { id: string; titel: string; text: string; wappen: string; ziele: { id: string; art: string; text: string; stand: string }[] };
</script>

<script lang="ts">
  // Die Startseite einer Kampagne (0.6.14): eine Leiste mit den Tagen, große
  // Zugänge und die Fraktionen mit ihren Vertretern. Aufbau und Texte stehen in
  // der Kampagne. Spieler und Spielleitung sehen dieselbe Seite.
  import type { Snippet } from "svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { nameAus, ZIELARTEN, ZIELSTAENDE } from "../../lib/kampagne";
  import { kampagnen } from "../../lib/kampagnen.svelte";
  import type { Ablagedatei, Kampagnenaussehen, Kampagnenstart, Kampagnentor, Werkzeug } from "../../lib/kern";
  import { werkzeugstand } from "../../lib/werkzeug";
  import { anfang } from "../../lib/unterschriften";
  import Langtext from "../bogen/Langtext.svelte";
  import Ablage from "./Ablage.svelte";
  import Sternkarte from "./Sternkarte.svelte";
  import Szene from "./Szene.svelte";
  import Werkzeugansicht from "./Werkzeugansicht.svelte";

  let { id, start: s, aussehen, maechte, auftraege, dateien = [], ondatei, blattsatz = "", geheim = true, ort = $bindable(""), unterschriften, karte, unten, name = "", werkzeuge = [], ongehe, onort, frueher = false }: {
    id: string;
    name?: string;
    /** Die Werkzeuge, zu denen Zugänge führen können. */
    werkzeuge?: Werkzeug[];
    /** Öffnet, was neben der Startseite liegt: `bogen`, `sitzungen`, `dateien`, `quests`, `blogs` oder `karte`. */
    ongehe?: (art: string) => void;
    /** Beim Bearbeiten: der Ort eines Klicks auf die Szene. */
    onort?: (x: number, y: number) => void;
    start: Kampagnenstart;
    aussehen: Kampagnenaussehen;
    maechte: Macht[];
    auftraege: Auftrag[];
    dateien?: Ablagedatei[];
    ondatei?: (datei: string) => void;
    /** Was am Zugang zu den Unterschriften steht. */
    blattsatz?: string;
    /** Beim Spieler: Sein Blatt sieht nur er. */
    geheim?: boolean;
    /** Leer für die Startseite, sonst die Art des Zugangs. */
    ort?: string;
    unterschriften?: Snippet;
    /** Die Karte in klein (0.6.22). */
    karte?: Snippet;
    unten?: Snippet;
    /** Er hat seinen Platz verlassen und sieht den Stand von damals (0.6.28). */
    frueher?: boolean;
  } = $props();
  const ohneBlatt = $derived(frueher ? "Als du die Kampagne verlassen hast, lag hier kein Blatt für dich." : "Hier steht dein Blatt, sobald du einen Platz hast.");
  const tage = $derived(s.tage ?? []);
  const heute = $derived(tage.find((t) => t.id === s.heute));
  let gewaehlt = $state<string | null>(null);
  const tag = $derived(tage.find((t) => t.id === gewaehlt) ?? heute ?? tage[0]);
  const NAMEN: Record<string, string> = { tage: "Tagesordnung", auftrag: "Euer Auftrag", unterschriften: "Unterschriften", bogen: "Zum Charakterbogen", sitzungen: "Was bisher geschah", dateien: "Dateien", quests: "Quests", blogs: "Blogs", karte: "Karte" };
  const werkzeugZu = (t: Kampagnentor) => (t.art === "werkzeug" ? werkzeuge.find((w) => w.id === t.ziel) : undefined);
  const titel = (t: Kampagnentor) => t.titel || werkzeugZu(t)?.name || NAMEN[t.art ?? ""] || "Öffnen";
  const szene = $derived(kampagnen.datei(id, s.bild));
  /** `werkzeug:` und die Kennung, solange ein Werkzeug offen ist. */
  const werkzeug = $derived(ort.startsWith("werkzeug:") ? werkzeuge.find((w) => w.id === ort.slice(9)) : undefined);
  const bildZu = (t: Kampagnentor) => t.bild || (t.art === "tage" ? aussehen.banner : t.art === "auftrag" && auftraege.length === 1 ? auftraege[0].wappen : "") || aussehen.bild || "";
  $effect(() => {
    for (const n of [s.bild, ...(s.tore ?? []).map(bildZu), ...maechte.map((m) => m.portraet), ...auftraege.map((a) => a.wappen)]) kampagnen.hole(id, n);
  });
  const satz = (t: Kampagnentor) => {
    if (t.text) return t.text;
    if (t.art === "tage") return heute ? `Heute: ${heute.titel || heute.name}.${heute.punkte?.length ? ` ${heute.punkte.length === 1 ? "Ein Punkt" : `${heute.punkte.length} Punkte`}, zuerst „${heute.punkte[0].text}“.` : ""}` : "";
    if (t.art === "auftrag") return !auftraege.length ? ohneBlatt : geheim ? `${auftraege[0].titel}. Nur du siehst dieses Blatt.` : `${auftraege.length === 1 ? "Ein Blatt" : `${auftraege.length} Blätter`}, jeder Spieler sieht nur seins.`;
    if (t.art === "unterschriften") return blattsatz;
    const w = werkzeugZu(t);
    return w ? werkzeugstand(w) : "";
  };
  const oeffne = (t: Kampagnentor | undefined) => {
    const art = t?.art ?? "";
    if (art === "werkzeug") return void (ort = `werkzeug:${t!.ziel}`);
    if (["bogen", "sitzungen", "dateien", "quests", "blogs", "karte"].includes(art)) return ongehe?.(art);
    if (art === "tage") gewaehlt = null;
    ort = art;
  };
  const fertig = async () => {};
</script>

{#if tage.length}
  <div class="tage" role="group" aria-label="Tage">
    {#each tage as t (t.id)}
      <button type="button" aria-current={t.id === s.heute ? "date" : undefined} aria-pressed={ort === "tage" ? t.id === tag?.id : t.id === s.heute} onclick={() => ((gewaehlt = t.id), (ort = "tage"))}><b>{t.name}</b><span>{t.titel}{t.id === s.heute ? ", heute" : ""}</span></button>
    {/each}
  </div>
{/if}

{#if werkzeug?.art === "sternkarte"}
  <Sternkarte kampagne={id} {werkzeug} onschliessen={() => (ort = "")} />
{:else if ort}
  <div><Knopf art="still" onclick={() => (ort = "")}>Zurück zur Startseite</Knopf></div>
{/if}
{#if ort === "tage" && !tag}<p>Für die Tagesordnung steht noch nichts fest.</p>
{:else if ort === "tage" && tag}
  <section>
    <h3>{[tag.name, tag.titel].filter(Boolean).join(": ")}</h3>
    {#if tag.text}<p class="leise">{tag.text}</p>{/if}
    {#if tag.punkte?.length}<ol>{#each tag.punkte as p (p.id)}<li>{p.text}</li>{/each}</ol>{:else}<p>Für diesen Tag steht noch nichts auf der Liste.</p>{/if}
  </section>
{:else if ort === "auftrag"}
  {#each auftraege as a (a.id)}
    {@const wappen = kampagnen.datei(id, a.wappen)}
    <section class="auftrag" class:mitbild={!!wappen}>
      {#if wappen}<img src={wappen} alt={`Wappen: ${a.titel}`} />{/if}
      <div>
        <h3>{a.titel}</h3>
        {#if a.text}<Langtext fest text={a.text} beschriftung={a.titel} onfertig={fertig} />{/if}
        {#if a.ziele.length}
          <h4>Eure Ziele</h4>
          {#each a.ziele as g (g.id)}<div class="ziel"><strong>{nameAus(ZIELARTEN, g.art)}</strong><p>{g.text}</p><span class="leise">Stand: {nameAus(ZIELSTAENDE, g.stand)}</span></div>{/each}
        {/if}
      </div>
    </section>
  {:else}<p>{ohneBlatt}</p>{/each}
  {#if dateien.length}<section><h3>Briefe und Dateien</h3><Ablage {id} {dateien} ongesehen={ondatei} /></section>{/if}
{:else if ort === "unterschriften"}
  {@render unterschriften?.()}
{:else if werkzeug && werkzeug.art !== "sternkarte"}
  <Werkzeugansicht kampagne={id} {werkzeug} />
{:else if !ort || werkzeug}
  {#if szene}
    <Szene bild={szene} {name} zeilen={s.zeilen} zugaenge={(s.tore ?? []).map((t) => ({ ...t, titel: titel(t), satz: satz(t) }))} onoeffne={(x) => oeffne(s.tore?.find((t) => t.id === x))} {onort} />
  {:else if s.tore?.length}
    <div class="tore">
      {#each s.tore as t (t.id)}
        {@const bild = kampagnen.datei(id, bildZu(t))}
        <button type="button" class="tor" onclick={() => oeffne(t)}>
          {#if bild}<img src={bild} alt="" />{/if}
          <span><b>{titel(t)}</b>{satz(t)}</span>
        </button>
      {/each}
    </div>
  {/if}
  {@render karte?.()}
  {#if maechte.length}
    <section>
      <h3>{s.gruppe || "Fraktionen"}</h3>
      <div class="maechte">
        {#each maechte as m (m.id)}
          {@const bild = kampagnen.datei(id, m.portraet)}
          <figure>
            {#if bild}<img src={bild} alt="" />{:else}<span class="leer" aria-hidden="true">{anfang(m.name)}</span>{/if}
            <figcaption><strong>{m.name}</strong>{#if m.vertreter}<span class="leise">{m.vertreter}</span>{/if}</figcaption>
          </figure>
        {/each}
      </div>
    </section>
  {/if}
  {@render unten?.()}
{/if}

<style>
  h3,
  h4,
  p,
  figure {
    margin: 0;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    min-width: 0;
  }
  .tage {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(11rem, 1fr));
    margin-top: calc(-1 * var(--abstand-4));
    background: var(--k-hell);
    color: var(--k-bannertext);
  }
  .tage button {
    min-height: calc(var(--ziel) + 1rem);
    padding: var(--abstand-2) var(--abstand-3);
    border: 0;
    border-right: var(--rahmen) solid color-mix(in oklab, currentColor 22%, transparent);
    background: none;
    color: inherit;
    font: inherit;
    line-height: 1.25;
    text-align: left;
    cursor: pointer;
  }
  .tage button:hover {
    background: color-mix(in oklab, currentColor 12%, transparent);
  }
  .tage button[aria-pressed="true"] {
    background: color-mix(in oklab, currentColor 14%, transparent);
    box-shadow: inset 0 -4px currentColor;
  }
  .tage button:focus-visible {
    outline: 3px solid currentColor;
    outline-offset: -5px;
  }
  .tage b {
    display: block;
    font-family: var(--k-schrift);
    font-size: 1.25rem;
    font-weight: 400;
  }
  ol {
    margin: 0;
    padding-left: 1.4em;
    font-size: 1.3rem;
  }
  li {
    padding: var(--abstand-1) 0;
  }
  .tore {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr));
    gap: var(--abstand-4);
  }
  .tor {
    display: flex;
    flex-direction: column;
    min-width: 0;
    padding: 0;
    border: var(--k-tor) solid var(--k-linie);
    border-image: var(--k-rahmen) 25% / var(--k-tor) stretch;
    background: var(--bogen-feld) padding-box;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .tor img {
    display: block;
    width: 100%;
    aspect-ratio: 16 / 10;
    object-fit: cover;
  }
  .tor span {
    flex: 1;
    padding: var(--abstand-3);
  }
  .tor b {
    display: block;
    margin-bottom: var(--abstand-1);
    font-family: var(--k-schrift);
    font-size: 1.6rem;
    font-weight: 400;
    line-height: 1.1;
    color: var(--k-ton);
  }
  .tor:hover b {
    text-decoration: underline;
    text-underline-offset: 5px;
  }
  .maechte {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(9.5rem, 1fr));
    gap: var(--abstand-4) var(--abstand-3);
  }
  .maechte img,
  .leer {
    display: grid;
    place-items: center;
    width: 100%;
    aspect-ratio: 4 / 5;
    border: var(--rahmen) solid var(--k-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
    object-fit: cover;
    object-position: top;
  }
  .leer {
    font-family: var(--k-schrift);
    font-size: 2.9rem;
    color: var(--k-ton);
  }
  figcaption {
    display: flex;
    flex-direction: column;
    margin-top: var(--abstand-1);
    line-height: 1.25;
    overflow-wrap: anywhere;
  }
  .auftrag {
    display: grid;
    gap: var(--abstand-5);
  }
  .auftrag.mitbild {
    grid-template-columns: minmax(0, 1fr) minmax(0, 2fr);
    align-items: start;
  }
  .auftrag > img {
    width: 100%;
    border-radius: var(--ecke-1);
  }
  .auftrag > div {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    min-width: 0;
  }
  .ziel {
    padding-top: var(--abstand-2);
    border-top: var(--rahmen) solid var(--k-linie);
  }
  .ziel strong {
    color: var(--k-ton);
  }
  @media (max-width: 760px) {
    .tage {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .auftrag.mitbild {
      grid-template-columns: minmax(0, 1fr);
    }
    .auftrag > img {
      max-width: 12rem;
    }
    .tor img {
      aspect-ratio: 2 / 1;
    }
    .maechte {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
</style>
