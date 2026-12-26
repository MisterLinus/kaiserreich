<script lang="ts">
  // Einträge mit ihren Wikiartikeln verbinden (0.6.5). Die App schlägt vor,
  // was denselben Namen trägt, seit 0.6.6 auch Einzahl und Mehrzahl.
  // Gespeichert wird erst, was man bestätigt.
  import { untrack } from "svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { fehlertext, LEERE_SUCHE, sucheImWiki, type Regeleintrag } from "../../lib/kern";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { namensnaehe } from "../../lib/regelwerk";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Fenster from "../bogen/Fenster.svelte";

  let { eintraege, onschliessen }: { eintraege: Regeleintrag[]; onschliessen: () => void } = $props();
  const z = holeZustand();
  type Vorschlag = { id: string; name: string; ziel: string; titel: string; ort: string; an: boolean; art: "genau" | "aehnlich" | "teil" };
  let vorschlaege = $state<Vorschlag[]>([]);
  let ohne = $state<string[]>([]);
  let fertig = $state(0);
  let laeuft = $state(true);
  let fehler = $state<string | null>(null);
  const offen = untrack(() => eintraege.filter((e) => !e.artikel));
  const TEILE = [["genau", "Gleicher Name"], ["aehnlich", "Ähnlicher Name"], ["teil", "Nur ein Teil des Namens. Setze den Haken selbst, wenn es passt."]] as const;

  type Fund = { art: Vorschlag["art"]; ziel: string; titel: string; ort: string };
  async function funde(name: string, text: string): Promise<Fund[]> {
    const aus: Fund[] = [];
    for (const w of z.bereiche.filter((b) => b.art === "welt" && b.id)) {
      const { treffer } = await sucheImWiki(w.id!, { ...LEERE_SUCHE, text, umfang: "nur_titel", anzahl: 50 });
      for (const { artikel: a } of treffer) {
        const art = namensnaehe(name, a.titel);
        if (art) aus.push({ art, ziel: `${w.id}/${a.kennung}`, titel: a.titel, ort: [w.name, a.unter].filter(Boolean).join(", ") });
      }
    }
    return aus;
  }
  async function suche() {
    for (const e of offen) {
      const namen = [e.name, ...(e.andere_namen ?? [])];
      const alle: Fund[] = [];
      for (const n of namen) alle.push(...(await funde(n, n.replace(/\s*\([^)]*\)/g, "").trim() || n)));
      // Aus „Fee“ wird „Feen“, aber aus „Name“ auch „Namen“: Ein e am Ende darf fehlen.
      if (!alle.some((f) => f.art !== "teil") && /[^e]e$/.test(e.name)) alle.push(...(await funde(e.name, e.name.slice(0, -1))));
      // Bei Völkern hilft auch der letzte Teil eines Namens weiter.
      if (!alle.some((f) => f.art !== "teil") && e.liste === "volk")
        for (let i = 1; i <= e.name.length - 4 && !alle.length; i++) alle.push(...(await funde(e.name, e.name.slice(i))));
      const beste = TEILE.map(([art]) => alle.filter((f) => f.art === art)).find((l) => l.length) ?? [];
      const verschieden = beste.filter((f, i) => beste.findIndex((x) => x.ziel === f.ziel) === i);
      // Passen mehrere gleich gut, wählt der Mensch.
      vorschlaege.push(...verschieden.map((f, i) => ({ ...f, id: e.id, name: e.name, an: f.art === "genau" ? i === 0 : f.art === "aehnlich" && verschieden.length === 1 })));
      if (!verschieden.length) ohne.push(e.name);
      fertig += 1;
    }
  }
  $effect(() => {
    untrack(suche).catch((e) => (fehler = fehlertext(e))).finally(() => (laeuft = false));
  });
  const gewaehlt = $derived(vorschlaege.filter((v) => v.an));
  function schalte(v: Vorschlag) {
    const an = !v.an;
    for (const x of vorschlaege) if (x.id === v.id) x.an = false;
    v.an = an;
  }
  async function verbinde() {
    laeuft = true;
    try {
      await buch.verbinde(Object.fromEntries(gewaehlt.map((v) => [v.id, v.ziel])));
      onschliessen();
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
  }
</script>

<Fenster titel="Mit Wikiartikeln verbinden" {onschliessen}>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <p>Verbunden wird nur, was einen Haken trägt. Spieler sehen einen Verweis nur, wenn sie auch den Artikel sehen dürfen.</p>
  {#if laeuft && fertig < offen.length}<p class="leise" aria-live="polite">Sucht … {fertig} von {offen.length}</p>{/if}
  {#each TEILE as [art, titel] (art)}
    {@const teil = vorschlaege.filter((v) => v.art === art)}
    {#if teil.length}
      <h3>{titel}</h3>
      <ul>
        {#each teil as v (v.id + v.ziel)}
          <li><label><input type="checkbox" checked={v.an} onchange={() => schalte(v)} /> <strong>{v.name}</strong>{#if v.titel !== v.name}<span>zu „{v.titel}“</span>{/if} <span class="leise">{v.ort}</span></label></li>
        {/each}
      </ul>
    {/if}
  {/each}
  {#if !laeuft && !vorschlaege.length}<p class="leise">Kein Artikel heißt so oder ähnlich wie ein Eintrag ohne Verweis.</p>{/if}
  {#if ohne.length}<details><summary>Ohne passenden Artikel: {ohne.length}</summary><p class="leise">{ohne.join(", ")}. Du kannst sie einzeln am Eintrag verbinden.</p></details>{/if}
  {#snippet fuss()}
    <Knopf art="haupt" disabled={laeuft || !gewaehlt.length} onclick={verbinde}>{gewaehlt.length === 1 ? "Einen verbinden" : `${gewaehlt.length} verbinden`}</Knopf>
    <Knopf art="still" onclick={onschliessen}>Abbrechen</Knopf>
  {/snippet}
</Fenster>

<style>
  h3 {
    margin: 0;
    font-size: var(--text-normal);
  }
  p,
  ul {
    margin: 0;
  }
  ul {
    padding: 0;
    list-style: none;
  }
  label {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
  }
</style>
