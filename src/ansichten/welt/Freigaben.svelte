<script lang="ts">
  // Freigaben (0.6.15), nur für die Spielleitung: welche Profilbilder, Banner
  // und Hintergründe ein Spieler benutzen darf, seit 0.6.27 auch welche
  // Hintergründe des Hauptmenüs, Designs und Bogenstile. Einmal vom Bild her
  // gesehen, einmal vom Spieler her.
  import Artikelwahl from "../Artikelwahl.svelte";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";
  import Freigabebild from "./Freigabebild.svelte";
  import Fenster from "../bogen/Fenster.svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import { ARTEN, artikelfreigabe, benutzt, nachSets, aussehensfreigaben, aussehensname, AUSSEHENSARTEN, ausgesperrte, gilt, istAussehen, mitSpieler, verlierer } from "../../lib/profilfreigaben";
  import { neueZeile } from "../../lib/bogen";
  import { hintergrundname } from "../../lib/menue";
  import { fehlertext, ladeAkten, ladeBoegen, speichereAkten, waehleFreigabebilder, waehleRahmen, type Profilfreigabe, type Spielerwelt } from "../../lib/kern";
  import { spielerwelt as welt } from "../../lib/spielerwelt.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";

  const z = holeZustand();
  let da = $state.raw<Spielerwelt | null>(null);
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  ladeAkten().then((w) => (da = w), (e) => (fehler = fehlertext(e)));
  const spieler = $derived((welt.stand?.spieler ?? []).filter((s) => !s.ohne_konto));
  const ALLE_ARTEN = [...ARTEN, ...AUSSEHENSARTEN];
  const alle = $derived([...(da?.freigaben ?? []).filter((f) => !istAussehen(f.art)), ...aussehensfreigaben(da?.freigaben ?? [], z.menue?.alle ?? [])]);
  const hintergrundVon = (f: Profilfreigabe) => (f.art === "menue" ? z.menue?.alle.find((h) => hintergrundname(h.pfad) === f.name) : undefined);
  const bereich = $derived(z.bereiche?.find((b) => b.art === "welt" && b.id)?.id ?? "");
  let blick = $state<"bild" | "spieler">("bild");
  let art = $state("banner");
  let offen = $state<string | null>(null);
  let wer = $state("");
  const person = $derived(spieler.find((s) => s.konto === wer) ?? spieler[0]);
  $effect(() => {
    for (const f of alle) if (f.artikel) welt.holeArtikel(f.artikel);
  });
  const nameVon = (f: Profilfreigabe) => (f.artikel ? (welt.artikel[f.artikel]?.titel ?? "Artikel") : istAussehen(f.art) ? aussehensname(f) : f.name || "Ohne Namen");
  const einsVon = (f: Profilfreigabe) => ALLE_ARTEN.find((a) => a.art === f.art)?.eins ?? "";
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
  let frage = $state.raw<{ f: Profilfreigabe; tu: Tat; ganz: boolean; namen: string[]; /** Mehrere auf einmal: ein ganzes Set. */ ids: string[] } | null>(null);
  // Angewandt wird auf den Eintrag, wie er beim Schreiben dasteht, nicht auf eine alte Fassung.
  const schreibe = (ids: string[], tu: Tat, ganz: boolean, vorher?: () => Promise<boolean>) => aendere((l) => {
      // Ein Aussehen, das noch nie jemand gesperrt hat, steht noch nicht in der Liste.
      const neu = alle.filter((x) => ids.includes(x.id) && istAussehen(x.art) && !l.some((y) => y.id === x.id));
      return [...l, ...neu].flatMap((x) => (ids.includes(x.id) ? (tu(x) ?? []) : [x]));
    }, ganz ? "Aus der Liste genommen." : "Freigabe gespeichert.", vorher);
  /** Wer es gerade benutzt. Welches Design oder welchen Hintergrund ein Spieler
      an seinem PC gewählt hat, weiß die App nicht: Dort sind es alle, die es verlieren. */
  async function betroffene(f: Profilfreigabe, neu: Profilfreigabe | null) {
    const spielende = (welt.stand?.spieler ?? []).filter((s) => !s.ohne_konto);
    if (!istAussehen(f.art)) return verlierer(f, neu, spielende).map((s) => s.name);
    const weg = ausgesperrte(f, neu, spielende);
    if (f.art !== "bogenstil" || !weg.length) return weg.map((s) => s.name);
    const mit = await ladeBoegen();
    return weg.filter((s) => mit.some((k) => k.besitzer === s.konto && k.stil === f.name)).map((s) => s.name);
  }
  const setze = (f: Profilfreigabe, tu: Tat, mit = [f]) =>
    schreibe(mit.map((x) => x.id), tu, false, async () => {
      // Er kann seit dem Öffnen dieser Seite umgewählt haben.
      await welt.lade();
      const neu = tu(f);
      const namen = [...new Set((await Promise.all(mit.map((x) => betroffene(x, tu(x))))).flat())];
      if (!neu && welt.stand?.leitung && benutzt(f, welt.stand.leitung)) namen.push("dein eigenes Profil");
      if (!namen.length && neu) return true;
      frage = { f, tu, ganz: !neu, namen, ids: mit.map((x) => x.id) };
      return false;
    });
  /** Mehr bekommt ein Spieler nicht zur Wahl, siehe `HOECHSTENS_AUSWAHL` im Kern. */
  const HOECHSTENS = 24;
  const zuViel = $derived(spieler.filter((s) => alle.filter((f) => !!f.bild && f.art !== "rahmen" && gilt(f, s.konto)).length > HOECHSTENS).map((s) => s.name));
  /** In dieses Set kommen neue Rahmen (0.6.27). */
  let set = $state("Standard");
  const sets = $derived(nachSets(alle.filter((f) => f.art === "rahmen")));
  async function nimmBilder() {
    fehler = null;
    try {
      const dazu = art;
      const neue: Partial<Profilfreigabe>[] = dazu === "rahmen" ? ((await waehleRahmen()) ?? []).map(([name, bild, oeffnung]) => ({ name, bild, oeffnung, set: set.trim() })) : ((await waehleFreigabebilder()) ?? []).map(([name, bild]) => ({ name, bild }));
      if (neue.length) await aendere((l) => [...l, ...neue.map((n) => ({ ...n, id: neueZeile(), art: dazu }))], neue.length === 1 ? "Bild dazugelegt. Benutzen darf es noch niemand." : `${neue.length} Bilder dazugelegt. Benutzen darf sie noch niemand.`);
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
      {#each ALLE_ARTEN as a (a.art)}<Knopf art={art === a.art ? "haupt" : "still"} aria-pressed={art === a.art} onclick={() => ((art = a.art), (offen = null))}>{a.name} ({alle.filter((f) => f.art === a.art).length})</Knopf>{/each}
    </div>
    {#if art === "profilbild"}
      <p class="leise">Ein Profilbild ist ein eigenes Bild von deinem PC oder das Bild eines Artikels. Im Profil steht es rund. Ein Artikel, den ein Spieler nicht sehen darf, erscheint bei ihm nicht, auch wenn er hier freigegeben ist.</p>
      {#if bereich}<Artikelwahl {bereich} beschriftung="Artikelbild dazunehmen" ohne={alle.filter((f) => f.artikel).map((f) => f.artikel!.split("/")[1])} onwahl={(a) => void aendere((l) => [...l, artikelfreigabe(`${bereich}/${a.kennung}`)], "Bild dazugelegt. Benutzen darf es noch niemand.")} />{/if}
    {:else if art === "menue"}
      <p class="leise">Wer einen Hintergrund nicht bekommt, hat ihn auch nicht auf seinem PC und liest seinen Namen nirgends. Neue Hintergründe sind zuerst für niemanden frei. Ob ein Video als Film oder als Standbild kommt, sagt weiter der Haken „Video für Spieler“ in den Einstellungen unter „Start und Hauptmenü“. Dort legst du auch neue dazu. Abgeschaltete Hintergründe bekommt niemand.</p>
    {:else if art === "design"}
      <p class="leise">„Wie Windows“, „Hell“ und „Dunkel“ hat jeder. Was hier gesperrt ist, steht beim Spieler nicht zur Wahl. Ein Geheimnis ist es nicht, denn jedes Design steckt in der App.</p>
    {:else if art === "bogenstil"}
      <p class="leise">„Kaiserliche Akte“ und „Schlicht“ hat jeder. Nimmst du einen Stil zurück, wechseln die Bögen dieses Spielers zur „Kaiserlichen Akte“. An ihren Werten ändert das nichts.</p>
    {:else if art === "rahmen"}
      <p class="leise">Ein Rahmen liegt rund um das Profilbild. Er muss in der Mitte und außen durchsichtig oder einfarbig magenta sein, die App misst die Öffnung selbst. Jeder Rahmen gehört zu einem Set, das du frei benennst, und du kannst ein ganzes Set auf einmal freigeben.</p>
      <label class="set">Set für neue Rahmen <input type="text" maxlength="40" list="rahmensets" bind:value={set} /></label>
      <datalist id="rahmensets">{#each sets as [name] (name)}<option value={name}></option>{/each}</datalist>
    {:else}
      <p class="leise">{art === "banner" ? "Das Banner steht oben im Profil, dreimal so breit wie hoch. Bei einem anderen Format zeigt es die Mitte." : "Der Hintergrund liegt hinter der ganzen Seite, am besten im Format 16 zu 9."} Den Namen lesen alle, die das Bild benutzen dürfen. Er stammt zunächst vom Namen der Datei.</p>
    {/if}
    {#if !istAussehen(art)}<div><Knopf disabled={laeuft || (art === "rahmen" && !set.trim())} onclick={nimmBilder}>{art === "rahmen" ? "Rahmen dazulegen …" : "Eigene Bilder dazulegen …"}</Knopf></div>{/if}
    {#each art === "rahmen" && sets.length ? sets : [["", alle.filter((f) => f.art === art)] as [string, Profilfreigabe[]]] as [setname, darin] (setname)}
    {#if setname}
      <section aria-label={`Set ${setname}`}>
        <h2>{setname}</h2>
        <Schalter beschriftung="Ganzes Set für alle Spieler, auch spätere" disabled={laeuft} bind:an={() => darin.every((f) => !!f.alle), (v) => void setze(darin[0], (x) => ({ ...x, alle: v }), darin)} />
        <div class="zeile" role="group" aria-label={`Ganzes Set ${setname} freigeben für`}>
          {#each spieler as s (s.konto)}
            {@const hat = darin.every((f) => gilt(f, s.konto))}
            <button type="button" class="chip" aria-pressed={hat} disabled={laeuft || darin.every((f) => f.alle)} onclick={() => setze(darin[0], (x) => mitSpieler(x, s.konto, !hat), darin)}>{hat ? "✓ " : ""}{s.name}</button>
          {/each}
        </div>
      </section>
    {/if}
    <ul class={art}>
      {#each darin as f (f.id)}
        <li class:offen={offen === f.id}>
          <button type="button" class="karte" aria-expanded={offen === f.id} onclick={() => (offen = offen === f.id ? null : f.id)}><Freigabebild {...f} art={f.art} hintergrund={hintergrundVon(f)} /><strong>{nameVon(f)}</strong><small>{fuerWen(f)}</small></button>
          {#if offen === f.id}
            <div class="wahl">
              {#if !f.artikel && !istAussehen(f.art)}<Schreibfeld einzeilig beschriftung="Name" text={f.name ?? ""} onfertig={(t: string) => aendere((l) => l.map((x) => (x.id === f.id ? { ...x, name: t.trim() } : x)), "Name gespeichert.")} />{/if}
              {#if f.art === "rahmen"}<Schreibfeld einzeilig beschriftung="Set" text={f.set ?? ""} onfertig={(t: string) => aendere((l) => l.map((x) => (x.id === f.id ? { ...x, set: t.trim() } : x)), "Set gespeichert.")} />{/if}
              <Schalter beschriftung="Für alle Spieler, auch spätere" disabled={laeuft} bind:an={() => !!f.alle, (v) => void setze(f, (x) => ({ ...x, alle: v }))} />
              <div class="zeile" role="group" aria-label={`${nameVon(f)} freigeben für`}>
                {#each spieler as s (s.konto)}<button type="button" class="chip" aria-pressed={gilt(f, s.konto)} disabled={laeuft || f.alle} onclick={() => setze(f, (x) => mitSpieler(x, s.konto, !gilt(f, s.konto)))}>{gilt(f, s.konto) ? "✓ " : ""}{s.name}</button>{:else}<span class="leise">Noch keine Spieler mit Konto.</span>{/each}
              </div>
              {#if !istAussehen(f.art)}<div><Knopf art="still" disabled={laeuft} onclick={() => setze(f, () => null)}>Aus der Liste nehmen …</Knopf></div>{/if}
            </div>
          {/if}
        </li>
      {:else}<li class="leer leise">Noch nichts da.</li>{/each}
    </ul>
    {/each}
  {:else if person}
    <Auswahl beschriftung="Spieler" bind:wert={() => person.konto, (v) => (wer = v)} moeglichkeiten={spieler.map((s) => ({ wert: s.konto, anzeige: s.name }))} />
    {#each ALLE_ARTEN as a (a.art)}
      {@const hier = alle.filter((f) => f.art === a.art)}
      <section aria-label={a.name}>
        <h2>{a.name}</h2>
        <ul class={a.art}>
          {#each hier as f (f.id)}
            <li><button type="button" class="karte" aria-pressed={gilt(f, person.konto)} disabled={laeuft || f.alle} onclick={() => setze(f, (x) => mitSpieler(x, person.konto, !gilt(f, person.konto)))}><Freigabebild {...f} art={f.art} hintergrund={hintergrundVon(f)} /><strong>{gilt(f, person.konto) ? "✓ " : ""}{nameVon(f)}</strong><small>{f.alle ? "Für alle freigegeben" : gilt(f, person.konto) ? "Freigegeben" : "Nicht freigegeben"}</small></button></li>
          {:else}<li class="leer leise">Noch nichts da.</li>{/each}
        </ul>
      </section>
    {/each}
  {:else}<p class="leise">Noch keine Spieler mit Konto.</p>{/if}
{/if}

{#if frage}
  {@const q = frage}
  <Fenster titel={q.ganz ? "Aus der Liste nehmen" : "Freigabe entziehen"} onschliessen={() => (frage = null)}>
    {#if q.namen.length && (q.f.art === "menue" || q.f.art === "design")}<p>{einsVon(q.f)} „{nameVon(q.f)}“ verschwindet beim nächsten Abgleich bei {q.namen.join(", ")}. Wer es davon gerade benutzt, weiß die App nicht. {q.f.art === "design" ? "Dort gilt dann „Dunkel“." : "Dort erscheinen dann die übrigen Hintergründe."}</p>
    {:else if q.ids.length > 1 && q.namen.length}<p>{q.namen.join(", ")} {q.namen.length === 1 ? "benutzt" : "benutzen"} gerade einen Rahmen aus dem Set „{q.f.set || "Ohne Set"}“. Danach steht das Profilbild dort ohne Rahmen. Bild und Ausschnitt bleiben.</p>
    {:else if q.namen.length}<p>{q.namen.join(", ")} {q.namen.length === 1 ? "benutzt" : "benutzen"} gerade: {einsVon(q.f)} „{nameVon(q.f)}“. {q.f.art === "rahmen" ? "Danach steht das Profilbild dort ohne Rahmen. Bild und Ausschnitt bleiben." : "Danach steht dort wieder das Übliche."}</p>{/if}
    {#if q.ganz}<p>{q.f.artikel ? "Der Artikel und sein Bild bleiben im Wiki." : "Um es zurückzuholen, legst du das Bild wieder von deinem PC dazu und gibst es neu frei."}</p>{/if}
    {#snippet fuss()}<Knopf art="gefahr" onclick={() => { const { ids, tu, ganz } = q; frage = null; void schreibe(ids, tu, ganz); }}>{q.ganz ? "Aus der Liste nehmen" : "Entziehen"}</Knopf><Knopf onclick={() => (frage = null)}>Behalten</Knopf>{/snippet}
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
  ul.rahmen,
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
  .rahmen li.offen,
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
  .set {
    display: grid;
    gap: var(--abstand-1);
    width: min(20rem, 100%);
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .set input {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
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
