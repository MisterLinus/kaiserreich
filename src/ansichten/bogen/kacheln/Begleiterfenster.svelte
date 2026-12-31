<script lang="ts">
  // Einen Begleiter anlegen oder ändern (0.6.7). Man sieht nur die Angaben,
  // die man braucht; „Mehr Angaben“ blendet jede ein oder aus.
  import { untrack } from "svelte";
  import Auswahl from "../../../design/Auswahl.svelte";
  import Hinweis from "../../../design/Hinweis.svelte";
  import Knopf from "../../../design/Knopf.svelte";
  import Textfeld from "../../../design/Textfeld.svelte";
  import { TEILE, WERTE } from "../../../lib/begleiter";
  import { wertDer, wirkungAus, zeileAus } from "../../../lib/besonderheit";
  import { neueZeile, SCHUTZ } from "../../../lib/bogen";
  import type { Bogenblatt } from "../../../lib/bogenblatt.svelte";
  import type { Begleiter, Bogenfaehigkeit, Bogenschutz, Kachelzeile } from "../../../lib/kern";
  import { holeZustand } from "../../../lib/zustand.svelte";
  import Artikelwahl from "../../Artikelwahl.svelte";
  import Fenster from "../Fenster.svelte";
  import Wirkungswahl from "../Wirkungswahl.svelte";
  import Faehigkeiten from "./Faehigkeiten.svelte";

  type Props = { blatt: Bogenblatt; alt: Begleiter; neu: boolean; bild?: string; onsichere: (x: Begleiter) => Promise<boolean>; onweg: () => void; onschliessen: () => void };
  let { blatt, alt, neu, bild, onsichere, onweg, onschliessen }: Props = $props();
  const z = holeZustand();
  const welt = $derived(z.bereiche?.find((x) => x.art === "welt" && x.id)?.id);
  const a = untrack(() => alt);
  let name = $state(a.name ?? "");
  let level = $state(a.level ? String(a.level) : "");
  let text = $state(a.text ?? "");
  let ziel = $state(a.ziel ?? "");
  let zeigt = $state([...(a.zeigt ?? [])]);
  let werte = $state<Record<string, string>>({ ...a.werte });
  let schutz = $state((a.schutz ?? []).map((s) => ({ ...s })) as Bogenschutz[]);
  let faehigkeiten = $state([...(a.faehigkeiten ?? [])] as Bogenfaehigkeit[]);
  let zeilen = $state((a.wirkung ?? []).map(zeileAus));
  let tabelle = $state((a.tabelle ?? []).map((t) => ({ ...t, felder: { ...t.felder } })) as (Kachelzeile & { felder: Record<string, string> })[]);
  const spalten = $derived(WERTE.filter((w) => zeigt.includes(w)));
  const levelgut = $derived(!level.trim() || /^\d{1,3}$/.test(level.trim()));
  const bereit = $derived(!!name.trim() && levelgut && zeilen.every((x) => wertDer(x) !== null) && tabelle.every((t) => /^\d{1,3}$/.test((t.name ?? "").trim())));
  async function sichere() {
    const s = <T,>(x: T) => $state.snapshot(x) as T;
    const fertig: Begleiter = { ...a, name: name.trim(), level: Number(level.trim() || 0), text: text.trim(), ziel, zeigt: s(zeigt), werte: s(werte), schutz: s(schutz).filter((x) => x.name?.trim()), faehigkeiten: s(faehigkeiten), wirkung: wirkungAus(s(zeilen)), tabelle: s(tabelle) };
    if (await onsichere(fertig)) onschliessen();
  }
</script>

<Fenster breit titel={neu ? "Neuer Begleiter" : `${a.name} ändern`} {onschliessen}>
  <div class="felder" data-zuerst>
    <div class="breit"><Textfeld beschriftung="Name (nötig)" bind:wert={name} maxlength={80} /></div>
    <Textfeld beschriftung="Level" bind:wert={level} inputmode="numeric" />
    {#each spalten as w (w)}<Textfeld beschriftung={w === "Leben" || w === "Fähigkeitspunkte" ? `${w}, höchstens` : w === "Proben" ? "Probenwert für alles" : w} bind:wert={() => werte[w] ?? "", (x) => (werte[w] = x)} maxlength={60} />{/each}
  </div>
  <label class="text"><span>Beschreibung</span><textarea rows="3" bind:value={text}></textarea></label>
  {#if zeigt.includes("Schutz und Schwächen")}
    <section>
      <h3>Schutz und Schwächen</h3>
      {#each schutz as s (s.id)}
        <div class="reihe"><Auswahl nebenbei beschriftung="Was" bind:wert={() => s.art ?? "resistenz", (w) => (s.art = w)} moeglichkeiten={SCHUTZ} /><Textfeld beschriftung="Wogegen" bind:wert={() => s.name ?? "", (w) => (s.name = w)} maxlength={80} /><Knopf art="still" aria-label={`${s.name || "Zeile"} wegnehmen`} onclick={() => (schutz = schutz.filter((x) => x.id !== s.id))}>Weg</Knopf></div>
      {/each}
      <div><Knopf onclick={() => schutz.push({ id: neueZeile(), art: "resistenz", name: "" })}>Schutz oder Schwäche eintragen</Knopf></div>
    </section>
  {/if}
  {#if zeigt.includes("Fähigkeiten")}<Faehigkeiten {blatt} bind:alle={faehigkeiten} punkte={zeigt.includes("Fähigkeitspunkte")} />{/if}
  {#if zeigt.includes("Wirkung auf dich")}
    <section><h3>Wirkung auf dich</h3><Wirkungswahl {blatt} bind:zeilen haken frage="Ändert er einen Wert von dir, solange er dabei ist?" /></section>
  {/if}
  {#if zeigt.includes("Leveltabelle")}
    <section>
      <h3>Leveltabelle</h3>
      <p class="leise">Es gilt die Zeile seines Levels. Was dort leer ist, nimmt er aus einer früheren Zeile oder von oben.</p>
      {#each tabelle as t (t.id)}
        <div class="reihe"><Textfeld beschriftung="Ab Level" bind:wert={() => t.name ?? "", (w) => (t.name = w)} inputmode="numeric" />{#each spalten as w (w)}<Textfeld beschriftung={w} bind:wert={() => t.felder[w] ?? "", (x) => (t.felder[w] = x)} maxlength={60} />{/each}<Knopf art="still" aria-label={`Zeile für Level ${t.name} wegnehmen`} onclick={() => (tabelle = tabelle.filter((x) => x.id !== t.id))}>Weg</Knopf></div>
      {/each}
      <div><Knopf onclick={() => tabelle.push({ id: neueZeile(), name: String(Math.max(-1, ...tabelle.map((t) => Number(t.name) || 0)) + 1), felder: {} })}>Zeile dazu</Knopf></div>
    </section>
  {/if}
  <details>
    <summary>Mehr Angaben ein- oder ausblenden</summary>
    <div class="angaben">{#each [...WERTE, ...TEILE] as w (w)}<label><input type="checkbox" value={w} bind:group={zeigt} /> {w}</label>{/each}</div>
    <p class="leise">Ausgeblendetes bleibt gespeichert. Fähigkeiten und Wirkungen gelten weiter, bis du sie wegnimmst.</p>
  </details>
  <div class="reihe">
    {#if neu}<p class="leise">Ein Bild kannst du nach dem Anlegen wählen.</p>
    {:else}
      {#if bild}<img src={bild} alt={a.name} />{/if}
      <Knopf onclick={() => blatt.waehleBild(a.id)}>{bild ? "Anderes Bild" : "Bild wählen"}</Knopf>
    {/if}
    {#if ziel}<Knopf art="still" onclick={() => (ziel = "")}>Verweis auf den Wikiartikel lösen</Knopf>
    {:else if welt}<Artikelwahl bereich={welt} beschriftung="Sein Artikel im Wiki" platzhalter="Sein Artikel im Wiki …" onwahl={(x) => (ziel = `${welt}/${x.kennung}`)} />{/if}
  </div>
  {#if !levelgut}<Hinweis art="fehler">Das Level muss eine ganze Zahl sein.</Hinweis>{/if}
  {#if blatt.fehler}<Hinweis art="fehler">{blatt.fehler}</Hinweis>{/if}
  {#snippet fuss()}
    <Knopf art="haupt" disabled={!bereit} onclick={sichere}>{neu ? "Anlegen" : "Speichern"}</Knopf>
    <Knopf art="still" onclick={onschliessen}>Abbrechen</Knopf>
    {#if !neu}<Knopf art="still" onclick={onweg}>Wegnehmen</Knopf>{/if}
  {/snippet}
</Fenster>

<style>
  .felder {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 8.5rem), 1fr));
    gap: var(--abstand-2);
  }
  .breit {
    grid-column: span 2;
  }
  .text,
  section {
    display: grid;
    gap: var(--abstand-1);
  }
  .text span {
    font-size: var(--text-klein);
  }
  textarea {
    width: 100%;
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    resize: vertical;
  }
  h3,
  p {
    margin: 0;
  }
  h3 {
    font-size: 1em;
  }
  .reihe,
  .angaben {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2);
  }
  .angaben label {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-1);
    min-height: var(--ziel);
  }
  summary {
    min-height: var(--ziel);
    cursor: pointer;
  }
  img {
    width: 5em;
    height: 6em;
    border-radius: var(--ecke-1);
    object-fit: cover;
  }
</style>
