<script lang="ts">
  // Formen, Pfade, Effekte und Zähler als Datei sichern oder einlesen
  // (0.6.22). Vor dem Einlesen steht da, was dazukäme.
  import Hinweis from "../../../design/Hinweis.svelte";
  import Knopf from "../../../design/Knopf.svelte";
  import { zielVon } from "../../../lib/besonderheit";
  import { abweichungssatz, neueZeile } from "../../../lib/bogen";
  import { EIGENE, seitenbaustein, zeigeKachel } from "../../../lib/bogenbausteine";
  import type { Bogenblatt } from "../../../lib/bogenblatt.svelte";
  import { fehlertext, liesKacheldatei, sichereKacheln, type Bogenseite, type Bogenstufe, type Kachelvorschau } from "../../../lib/kern";
  import { regelbuch as buch } from "../../../lib/regelbuch.svelte";
  import { zahl } from "../../../lib/regelwerk";

  let { blatt, onfertig }: { blatt: Bogenblatt; onfertig: () => void } = $props();
  const ARTEN = ["effekte", "form", "pfad", "zaehler"];
  const eigene = $derived((blatt.bogen?.seiten ?? []).filter((s) => ARTEN.includes(s.art ?? "") && !s.verdeckt));
  let vorschau = $state.raw<Kachelvorschau | null>(null);
  let nimm = $state<string[]>([]);
  let sichert = $state(false);
  let wahl = $state<string[]>([]);
  let fehler = $state<string | null>(null);
  let gesichert = $state<string | null>(null);
  const wort = (s: Bogenseite) => EIGENE.find((e) => e.art === s.art)?.titel ?? "Kachel";
  const bringt = (x: Bogenstufe) => [...(x.wirkung ?? []).map((a) => `${zielVon(a.ziel, blatt.rechnung, buch.finde)} ${abweichungssatz(a)}`), x.deckel_plus ? `Obergrenze der Kampfwerte +${x.deckel_plus}` : "", x.kosten_mal ? `Kosten in Mana × ${zahl(x.kosten_mal)}` : "", x.leben_dazu ? `Leben +${x.leben_dazu}` : ""].filter(Boolean).join(" · ");

  async function lies() {
    fehler = gesichert = null;
    try {
      const v = await liesKacheldatei(blatt.id);
      if (v) (vorschau = v), (nimm = v.kacheln.map((s) => s.id));
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  async function uebernimm() {
    const neu = vorschau!.kacheln.filter((s) => nimm.includes(s.id)).map((s) => ({ ...s, id: neueZeile() }));
    const gut = await blatt.aendere((b) => neu.reduce((x, s) => zeigeKachel({ ...x, seiten: [...(x.seiten ?? []), s] }, seitenbaustein(s.id)), b), `Kacheln aus „${vorschau!.datei}“ eingelesen`);
    if (gut) onfertig();
    else fehler = blatt.fehler;
  }
  async function sichere() {
    fehler = null;
    try {
      gesichert = await sichereKacheln(blatt.id, $state.snapshot(wahl));
      if (gesichert) sichert = false;
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
</script>

{#if vorschau}
  <p>Aus „{vorschau.datei}“ {nimm.length === 1 ? "käme eine Kachel" : `kämen ${nimm.length} Kacheln`} dazu. Was schon am Bogen steht, bleibt, wie es ist.</p>
  {#each vorschau.kacheln as s (s.id)}
    <article>
      <label><input type="checkbox" value={s.id} bind:group={nimm} /> <strong>{s.titel || wort(s)}</strong> <span class="leise">{wort(s)}</span></label>
      <ul>
        {#each s.stufen ?? [] as x (x.id)}
          <li><strong>{x.titel || "Ohne Namen"}</strong>{#if bringt(x)}: {bringt(x)}{/if}{#if x.faehigkeiten?.length}<br /><span class="leise">Fähigkeiten: {x.faehigkeiten.map((f) => f.name).join(", ")}</span>{/if}</li>
        {/each}
        {#each s.zeilen ?? [] as x (x.id)}<li>{x.name}{x.hoechstens ? `, höchstens ${zahl(x.hoechstens)}` : ""}</li>{/each}
      </ul>
    </article>
  {/each}
  {#if vorschau.hinweise.length}<Hinweis art="warnung"><ul>{#each vorschau.hinweise as h, i (i)}<li>{h}</li>{/each}</ul></Hinweis>{/if}
  <div class="knoepfe"><Knopf art="haupt" disabled={!nimm.length} onclick={uebernimm}>Dazunehmen</Knopf><Knopf art="still" onclick={() => (vorschau = null)}>Doch nicht</Knopf></div>
{:else if sichert}
  <p class="leise">Welche Kacheln sollen in die Datei? Noch Geheimes bleibt draußen.</p>
  {#each eigene as s (s.id)}<label><input type="checkbox" value={s.id} bind:group={wahl} /> {s.titel || wort(s)} <span class="leise">{wort(s)}</span></label>{/each}
  <div class="knoepfe"><Knopf art="haupt" disabled={!wahl.length} onclick={sichere}>Datei speichern …</Knopf><Knopf art="still" onclick={() => (sichert = false)}>Doch nicht</Knopf></div>
{:else}
  <div class="knoepfe">
    <Knopf onclick={lies}>Aus einer Datei einlesen …</Knopf>
    {#if eigene.length}<Knopf onclick={() => ((sichert = true), (wahl = eigene.map((s) => s.id)), (gesichert = null))}>Eigene Kacheln als Datei sichern …</Knopf>{/if}
  </div>
{/if}
{#if gesichert}<p role="status">Gespeichert: {gesichert}</p>{/if}
{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}

<style>
  p,
  ul {
    margin: 0;
  }
  ul {
    padding-left: 1.2em;
  }
  article {
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    overflow-wrap: anywhere;
  }
  label {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1);
    min-height: var(--ziel);
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
</style>
