<script lang="ts">
  // Freigaben (0.6.15), nur für die Spielleitung: welche Profilbilder, Banner
  // und Hintergründe ein Spieler benutzen darf. Einmal vom Bild her gesehen,
  // einmal vom Spieler her.
  import Artikelwahl from "../Artikelwahl.svelte";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";
  import Freigabebild from "./Freigabebild.svelte";
  import Fenster from "../bogen/Fenster.svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import { ARTEN, artikelfreigabe, gilt, mitSpieler, verlierer } from "../../lib/profilfreigaben";
  import { neueZeile } from "../../lib/bogen";
  import { fehlertext, ladeAkten, speichereAkten, waehleFreigabebilder, type Profilfreigabe, type Spielerwelt } from "../../lib/kern";
  import { spielerwelt as welt } from "../../lib/spielerwelt.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";

  const z = holeZustand();
  let da = $state.raw<Spielerwelt | null>(null);
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  ladeAkten().then((w) => (da = w), (e) => (fehler = fehlertext(e)));
  const spieler = $derived((welt.stand?.spieler ?? []).filter((s) => !s.ohne_konto));
  const alle = $derived(da?.freigaben ?? []);
  const bereich = $derived(z.bereiche?.find((b) => b.art === "welt" && b.id)?.id ?? "");
  let blick = $state<"bild" | "spieler">("bild");
  let art = $state("banner");
  let offen = $state<string | null>(null);
  let wer = $state("");
  const person = $derived(spieler.find((s) => s.konto === wer) ?? spieler[0]);
  $effect(() => {
    for (const f of alle) if (f.artikel) welt.holeArtikel(f.artikel);
  });
  const nameVon = (f: Profilfreigabe) => (f.artikel ? (welt.artikel[f.artikel]?.titel ?? "Artikel") : f.name || "Ohne Namen");
  const einsVon = (f: Profilfreigabe) => ARTEN.find((a) => a.art === f.art)?.eins ?? "";
  const fuerWen = (f: Profilfreigabe) => (f.alle ? "Für alle" : spieler.filter((s) => gilt(f, s.konto)).map((s) => s.name).join(", ") || "Noch für niemanden");

  async function aendere(tu: (l: Profilfreigabe[]) => Profilfreigabe[], was: string, vorher?: () => Promise<boolean>) {
    if (!da || laeuft) return false;
    laeuft = true;
    fehler = null;
    try {
      if (vorher && !(await vorher())) return true;
      da = await speichereAkten(da, { ...da, freigaben: tu(da.freigaben ?? []) });
      void welt.lade();
      z.melde(was);
      return true;
    } catch (e) {
      fehler = fehlertext(e);
      return false;
    } finally {
      laeuft = false;
    }
  }
  // Wer etwas entzieht, das gerade jemand zeigt, erfährt es vorher.
  type Tat = (f: Profilfreigabe) => Profilfreigabe | null;
  let frage = $state.raw<{ f: Profilfreigabe; tu: Tat; ganz: boolean; namen: string[] } | null>(null);
  // Angewandt wird auf den Eintrag, wie er beim Schreiben dasteht, nicht auf eine alte Fassung.
  const schreibe = (id: string, tu: Tat, ganz: boolean, vorher?: () => Promise<boolean>) => aendere((l) => l.flatMap((x) => (x.id === id ? (tu(x) ?? []) : [x])), ganz ? "Aus der Liste genommen." : "Freigabe gespeichert.", vorher);
  const setze = (f: Profilfreigabe, tu: Tat) =>
    schreibe(f.id, tu, false, async () => {
      // Er kann seit dem Öffnen dieser Seite umgewählt haben.
      await welt.lade();
      const neu = tu(f);
      const namen = verlierer(f, neu, welt.stand?.spieler ?? []).map((s) => s.name);
      if (!namen.length && neu) return true;
      frage = { f, tu, ganz: !neu, namen };
      return false;
    });
  /** Mehr bekommt ein Spieler nicht zur Wahl, siehe `HOECHSTENS_AUSWAHL` im Kern. */
  const HOECHSTENS = 24;
  const zuViel = $derived(spieler.filter((s) => alle.filter((f) => !!f.bild && gilt(f, s.konto)).length > HOECHSTENS).map((s) => s.name));
  async function nimmBilder() {
    fehler = null;
    try {
      const neue = await waehleFreigabebilder();
      const dazu = art;
      if (neue?.length) await aendere((l) => [...l, ...neue.map(([name, bild]) => ({ id: neueZeile(), art: dazu, name, bild }))], neue.length === 1 ? "Bild dazugelegt. Benutzen darf es noch niemand." : `${neue.length} Bilder dazugelegt. Benutzen darf sie noch niemand.`);
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
</script>

{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
{#if !da && !fehler}<p class="leise">Wird geladen …</p>{/if}
{#if zuViel.length}<Hinweis art="warnung" ruhig>Für {zuViel.join(", ")} sind mehr als {HOECHSTENS} eigene Profilbilder, Banner und Hintergründe frei. Zur Wahl stehen dort nur die ersten {HOECHSTENS}.</Hinweis>{/if}
{#if da}
  <div class="zeile" role="group" aria-label="Ansicht">
    <Knopf art={blick === "bild" ? "haupt" : "neben"} aria-pressed={blick === "bild"} onclick={() => (blick = "bild")}>Nach Bild</Knopf>
    <Knopf art={blick === "spieler" ? "haupt" : "neben"} aria-pressed={blick === "spieler"} onclick={() => (blick = "spieler")}>Nach Spieler</Knopf>
  </div>
  {#if blick === "bild"}
    <div class="zeile" role="group" aria-label="Art">
      {#each ARTEN as a (a.art)}<Knopf art={art === a.art ? "haupt" : "still"} aria-pressed={art === a.art} onclick={() => ((art = a.art), (offen = null))}>{a.name} ({alle.filter((f) => f.art === a.art).length})</Knopf>{/each}
    </div>
    {#if art === "profilbild"}
      <p class="leise">Ein Profilbild ist ein eigenes Bild von deinem PC oder das Bild eines Artikels. Im Profil steht es rund. Ein Artikel, den ein Spieler nicht sehen darf, erscheint bei ihm nicht, auch wenn er hier freigegeben ist.</p>
      {#if bereich}<Artikelwahl {bereich} beschriftung="Artikelbild dazunehmen" ohne={alle.filter((f) => f.artikel).map((f) => f.artikel!.split("/")[1])} onwahl={(a) => void aendere((l) => [...l, artikelfreigabe(`${bereich}/${a.kennung}`)], "Bild dazugelegt. Benutzen darf es noch niemand.")} />{/if}
    {:else}
      <p class="leise">{art === "banner" ? "Das Banner steht oben im Profil, dreimal so breit wie hoch. Bei einem anderen Format zeigt es die Mitte." : "Der Hintergrund liegt hinter der ganzen Seite, am besten im Format 16 zu 9."} Den Namen lesen alle, die das Bild benutzen dürfen. Er stammt zunächst vom Namen der Datei.</p>
    {/if}
    <div><Knopf disabled={laeuft} onclick={nimmBilder}>Eigene Bilder dazulegen …</Knopf></div>
    <ul class={art}>
      {#each alle.filter((f) => f.art === art) as f (f.id)}
        <li class:offen={offen === f.id}>
          <button type="button" class="karte" aria-expanded={offen === f.id} onclick={() => (offen = offen === f.id ? null : f.id)}><Freigabebild {...f} art={f.art} /><strong>{nameVon(f)}</strong><small>{fuerWen(f)}</small></button>
          {#if offen === f.id}
            <div class="wahl">
              {#if !f.artikel}<Schreibfeld einzeilig beschriftung="Name" text={f.name ?? ""} onfertig={(t: string) => aendere((l) => l.map((x) => (x.id === f.id ? { ...x, name: t.trim() } : x)), "Name gespeichert.")} />{/if}
              <Schalter beschriftung="Für alle Spieler, auch spätere" disabled={laeuft} bind:an={() => !!f.alle, (v) => void setze(f, (x) => ({ ...x, alle: v }))} />
              <div class="zeile" role="group" aria-label={`${nameVon(f)} freigeben für`}>
                {#each spieler as s (s.konto)}<button type="button" class="chip" aria-pressed={gilt(f, s.konto)} disabled={laeuft || f.alle} onclick={() => setze(f, (x) => mitSpieler(x, s.konto, !gilt(f, s.konto)))}>{gilt(f, s.konto) ? "✓ " : ""}{s.name}</button>{:else}<span class="leise">Noch keine Spieler mit Konto.</span>{/each}
              </div>
              <div><Knopf art="still" disabled={laeuft} onclick={() => setze(f, () => null)}>Aus der Liste nehmen …</Knopf></div>
            </div>
          {/if}
        </li>
      {:else}<li class="leer leise">Noch nichts da.</li>{/each}
    </ul>
  {:else if person}
    <Auswahl beschriftung="Spieler" bind:wert={() => person.konto, (v) => (wer = v)} moeglichkeiten={spieler.map((s) => ({ wert: s.konto, anzeige: s.name }))} />
    {#each ARTEN as a (a.art)}
      {@const hier = alle.filter((f) => f.art === a.art)}
      <section aria-label={a.name}>
        <h2>{a.name}</h2>
        <ul class={a.art}>
          {#each hier as f (f.id)}
            <li><button type="button" class="karte" aria-pressed={gilt(f, person.konto)} disabled={laeuft || f.alle} onclick={() => setze(f, (x) => mitSpieler(x, person.konto, !gilt(f, person.konto)))}><Freigabebild {...f} art={f.art} /><strong>{gilt(f, person.konto) ? "✓ " : ""}{nameVon(f)}</strong><small>{f.alle ? "Für alle freigegeben" : gilt(f, person.konto) ? "Freigegeben" : "Nicht freigegeben"}</small></button></li>
          {:else}<li class="leer leise">Noch nichts da.</li>{/each}
        </ul>
      </section>
    {/each}
  {:else}<p class="leise">Noch keine Spieler mit Konto.</p>{/if}
{/if}

{#if frage}
  {@const q = frage}
  <Fenster titel={q.ganz ? "Aus der Liste nehmen" : "Freigabe entziehen"} onschliessen={() => (frage = null)}>
    {#if q.namen.length}<p>{einsVon(q.f)} „{nameVon(q.f)}“ {q.namen.length === 1 ? "benutzt" : "benutzen"} gerade {q.namen.join(", ")}. Danach steht dort wieder das Übliche.</p>{/if}
    {#if q.ganz}<p>{q.f.artikel ? "Der Artikel und sein Bild bleiben im Wiki." : "Um es zurückzuholen, legst du das Bild wieder von deinem PC dazu und gibst es neu frei."}</p>{/if}
    {#snippet fuss()}<Knopf art="gefahr" onclick={() => { const { f, tu, ganz } = q; frage = null; void schreibe(f.id, tu, ganz); }}>{q.ganz ? "Aus der Liste nehmen" : "Entziehen"}</Knopf><Knopf onclick={() => (frage = null)}>Behalten</Knopf>{/snippet}
  </Fenster>
{/if}

<style>
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(20rem, 1fr));
    align-items: start;
    gap: var(--abstand-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  ul.profilbild {
    grid-template-columns: repeat(auto-fill, minmax(10rem, 1fr));
  }
  li {
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  li.offen {
    border-color: var(--akzent-text);
  }
  .profilbild li.offen {
    grid-column: span 2;
  }
  .leer {
    border: 0;
  }
  .karte {
    display: grid;
    gap: var(--abstand-1);
    width: 100%;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    overflow-wrap: anywhere;
    cursor: pointer;
  }
  .karte[aria-pressed="false"] :global(.rahmen) {
    opacity: 0.45;
  }
  .karte:disabled,
  .chip:disabled {
    cursor: default;
  }
  .wahl,
  section {
    display: grid;
    gap: var(--abstand-2);
  }
  .wahl {
    margin-top: var(--abstand-2);
  }
  .chip {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: 999px;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .chip[aria-pressed="true"] {
    border-color: var(--akzent-text);
    background: var(--flaeche-2);
    font-weight: 600;
  }
  h2,
  p {
    margin: 0;
  }
  small,
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
