<script lang="ts">
  // Der Kampagnenordner (0.6.9). Die Spielleitung legt hinein und gibt frei,
  // Spieler sehen nur Freigegebenes. Bilder und Text zeigt die App, PDF
  // öffnet das Programm des PCs.
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import { neueZeile } from "../../lib/bogen";
  import { bogenliste } from "../../lib/bogenliste.svelte";
  import { aendere, nimm, zeilen } from "../../lib/kampagne";
  import type { Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import { fehlertext, oeffneAblage, sichereAblage, waehleAblage, zeigeAblage, type Ablagedatei } from "../../lib/kern";
  import { groesse, nachOrdnern } from "../../lib/sitzungen";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Fenster from "../bogen/Fenster.svelte";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";
  import Blattzeichner from "./Blattzeichner.svelte";

  let { id, dateien, blatt = null }: { id: string; dateien: Ablagedatei[]; blatt?: Kampagnenblatt | null } = $props();
  const z = holeZustand();
  // Suche und Filter (0.6.16) ändern nur, was die Liste zeigt, nie eine Freigabe.
  let suche = $state("");
  let filter = $state<"" | "verborgen" | "frei">("");
  const gezeigt = $derived.by(() => {
    const wort = suche.trim().toLocaleLowerCase("de");
    if (!blatt) return dateien;
    return dateien.filter((d) => (!filter || !!d.frei === (filter === "frei")) && (!wort || `${d.name ?? ""} ${d.ordner ?? ""}`.toLocaleLowerCase("de").includes(wort)));
  });
  const ordner = $derived(nachOrdnern(gezeigt));
  let fehler = $state<string | null>(null);
  let abgelehnt = $state.raw<string[]>([]);
  let laeuft = $state(false);
  let offen = $state.raw<{ d: Ablagedatei; art: string; inhalt: string } | null>(null);
  let aendert = $state<string | null>(null);
  /** Die Charaktere der Kampagne: Eine Freigabe kann nur für einige von ihnen gelten (0.6.12). */
  const figuren = $derived((blatt?.kampagne?.plaetze ?? []).flatMap((p) => (p.bogen ? [{ id: p.bogen, name: bogenliste.karten?.find((x) => x.id === p.bogen)?.name || "Ohne Namen" }] : [])));
  /** Plätze (0.6.14): Die Freigabe gilt dem, der gerade dort sitzt, auch wenn noch niemand da ist. */
  const sitze = $derived((blatt?.kampagne?.plaetze ?? []).map((p, i) => ({ id: p.id, name: `wer auf „${blatt?.kampagne?.fraktionen?.find((f) => f.id === p.fraktion)?.name || p.name || `Platz ${i + 1}`}“ sitzt` })));
  const nurFuer = (d: Ablagedatei) => (d.fuer ?? []).map((n) => [...figuren, ...sitze].find((f) => f.id === n.id)?.name ?? "jemanden, der nicht mehr dabei ist");
  // Blättern und Vergrößern (0.6.12): Bilder eines Ordners liegen hintereinander.
  let zoom = $state(1);
  const istBild = (d: Ablagedatei) => !!d.datei && !/\.(pdf|txt|md)$/i.test(d.datei);
  const bilderNeben = (d: Ablagedatei) => dateien.filter((x) => (x.ordner ?? "") === (d.ordner ?? "") && istBild(x));
  const nachbar = (weiter: number) => {
    if (!offen) return null;
    const reihe = bilderNeben(offen.d);
    const i = reihe.findIndex((x) => x.id === offen!.d.id);
    return i < 0 ? null : (reihe[i + weiter] ?? null);
  };
  const blaettere = (weiter: number) => {
    const d = nachbar(weiter);
    if (d) void zeige(d);
  };
  function bildtaste(e: KeyboardEvent) {
    // In einem Feld auf dem Blatt gehören die Tasten dem Text.
    if (offen?.art !== "bild" || (e.target as HTMLElement | null)?.closest?.("textarea, input, select")) return;
    const tu: Record<string, () => void> = { ArrowLeft: () => blaettere(-1), ArrowRight: () => blaettere(1), "+": () => (zoom = Math.min(6, zoom * 1.25)), "-": () => (zoom = Math.max(1, zoom / 1.25)), "0": () => (zoom = 1) };
    if (tu[e.key]) {
      e.preventDefault();
      tu[e.key]();
    }
  }
  async function tu(was: () => Promise<unknown>) {
    laeuft = true;
    fehler = null;
    try {
      await was();
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
  }
  const lege = () =>
    tu(async () => {
      const neu = await waehleAblage(id);
      abgelehnt = neu.abgelehnt;
      if (neu.dateien.length) await blatt!.aendere((x) => ({ ...x, ablage: [...zeilen(x, "ablage"), ...neu.dateien.map((d) => ({ id: neueZeile(), ...d }))] }), "Dateien abgelegt");
    });
  const zeige = (d: Ablagedatei) =>
    tu(async () => {
      if (d.datei!.endsWith(".pdf")) return oeffneAblage(id, d.datei!);
      offen = { d, ...(await zeigeAblage(id, d.datei!)) };
      zoom = 1;
    });
  const sichere = (d: Ablagedatei) => tu(async () => (await sichereAblage(id, d.datei!, d.name ?? "Datei")) && z.melde("Die Kopie ist gespeichert."));
  const setze = (d: Ablagedatei, neu: Partial<Ablagedatei>, was: string) => blatt!.aendere((x) => aendere(x, "ablage", d.id, neu), was);
</script>

<svelte:window onkeydown={bildtaste} />

{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
{#each abgelehnt as a (a)}<Hinweis art="warnung">{a}</Hinweis>{/each}
{#if blatt}
  <div class="zeile"><Knopf art="haupt" disabled={laeuft} onclick={lege}>Dateien hineinlegen</Knopf><span class="leise">Bilder, PDF und Text, je höchstens 10 MB. Sichtbar werden sie erst, wenn du sie freigibst.</span></div>
  {#if dateien.length > 1}
    <div class="zeile finden">
      <label><span>Suchen</span><input type="search" bind:value={suche} placeholder="Name oder Ordner …" autocomplete="off" spellcheck="false" /></label>
      <Auswahl beschriftung="Zeigen" bind:wert={() => filter, (w) => (filter = w as typeof filter)} moeglichkeiten={[{ wert: "", anzeige: "alle" }, { wert: "verborgen", anzeige: "verborgen" }, { wert: "frei", anzeige: "freigegeben" }]} />
      <span class="leise" role="status">{gezeigt.length} von {dateien.length}</span>
    </div>
  {/if}
{/if}
{#each ordner as o (o.ordner)}
  <section>
    {#if o.ordner}<h4>{o.ordner}</h4>{/if}
    <ul>
      {#each o.dateien as d (d.id)}
        <li>
          {#if blatt}
            <Schalter beschriftung="Freigegeben" aria-label={`Freigegeben: ${d.name || "Datei"}`} bind:an={() => !!d.frei, (an) => void setze(d, { frei: an }, an ? "Datei freigegeben" : "Datei zurückgezogen")} />
          {/if}
          <span class="name"><strong>{d.name || "Datei"}</strong> <span class="leise">{groesse(d.groesse)}{d.beschreibbar ? ", zum Beschreiben" : ""}</span></span>
          <Knopf disabled={laeuft} aria-label={`Ansehen: ${d.name}`} onclick={() => zeige(d)}>{d.datei?.endsWith(".pdf") ? "Öffnen" : "Ansehen"}</Knopf>
          <Knopf art="still" disabled={laeuft} aria-label={`Kopie speichern: ${d.name}`} onclick={() => sichere(d)}>Kopie speichern</Knopf>
          {#if blatt}
            {#if d.frei && d.fuer?.length}<span class="leise">nur für {nurFuer(d).join(", ")}</span>{/if}
            <Knopf art="still" aria-expanded={aendert === d.id} onclick={() => (aendert = aendert === d.id ? null : d.id)}>{aendert === d.id ? "Fertig" : "Ändern"}</Knopf>
          {/if}
          {#if blatt && aendert === d.id}
            <div class="mehr">
              <Schreibfeld einzeilig beschriftung="Name" text={d.name ?? ""} onfertig={(t) => setze(d, { name: t.trim() }, "Datei umbenannt")} />
              <Schreibfeld einzeilig beschriftung="Ordner, freiwillig" text={d.ordner ?? ""} onfertig={(t) => setze(d, { ordner: t.trim() }, "Datei verschoben")} />
              {#if istBild(d)}<Schalter beschriftung="Spieler dürfen darauf zeichnen und schreiben" bind:an={() => !!d.beschreibbar, (an) => void setze(d, { beschreibbar: an }, an ? "Blatt zum Beschreiben freigegeben" : "Blatt nur noch zum Ansehen")} />{/if}
              {#if figuren.length || sitze.length}
                <fieldset class="fuer">
                  <legend>Freigabe gilt für</legend>
                  <label><input type="radio" name={`fuer-${d.id}`} checked={!d.fuer?.length} onchange={() => setze(d, { fuer: [] }, "Freigabe für alle")} /> alle, die dabei sind</label>
                  {#each [...sitze, ...figuren] as f (f.id)}
                    <label><input type="checkbox" checked={!!d.fuer?.some((n) => n.id === f.id)} onchange={(e) => {
                      const neu = e.currentTarget.checked ? [...(d.fuer ?? []), { id: f.id }] : (d.fuer ?? []).filter((n) => n.id !== f.id);
                      // Ohne Haken hieße die Liste „alle“: Dann lieber gar nicht mehr freigeben.
                      void setze(d, neu.length ? { fuer: neu } : { fuer: [{ id: f.id }], frei: false }, neu.length ? "Freigabe geändert" : "Datei zurückgezogen");
                    }} /> nur {f.name}</label>
                  {/each}
                </fieldset>
              {/if}
              <Knopf art="still" onclick={() => void blatt!.aendere((x) => nimm(x, "ablage", d.id), "Datei entfernt").then((ok) => ok && z.melde(`„${d.name}“ ist entfernt. Strg+Z holt sie zurück.`))}>Entfernen</Knopf>
            </div>
          {/if}
        </li>
      {/each}
    </ul>
  </section>
{:else}<p class="leise">{dateien.length ? "Dazu gibt es hier keine Datei." : "Noch keine Dateien."}</p>{/each}

{#if offen}
  <Fenster titel={offen.d.name || "Datei"} breit onschliessen={() => (offen = null)}>
    {#if offen.art === "bild"}
      <div class="zeile">
        <Knopf disabled={laeuft || !nachbar(-1)} onclick={() => blaettere(-1)}>Vorheriges</Knopf>
        <Knopf disabled={laeuft || !nachbar(1)} onclick={() => blaettere(1)}>Nächstes</Knopf>
        <Knopf art="still" disabled={zoom <= 1} onclick={() => (zoom = Math.max(1, zoom / 1.25))}>Kleiner</Knopf>
        <Knopf art="still" disabled={zoom >= 6} onclick={() => (zoom = Math.min(6, zoom * 1.25))}>Größer</Knopf>
        <Knopf art="still" disabled={zoom === 1} onclick={() => (zoom = 1)}>Einpassen</Knopf>
        <span class="leise">{Math.round(zoom * 100)} %, Bild {bilderNeben(offen.d).findIndex((x) => x.id === offen!.d.id) + 1} von {bilderNeben(offen.d).length}. Pfeiltasten blättern, Plus und Minus vergrößern.</span>
      </div>
      {#if offen.d.beschreibbar}{#key offen.d.id}<Blattzeichner kampagne={id} datei={offen.d.id} src={offen.inhalt} alt={offen.d.name ?? ""} {zoom} />{/key}
      {:else}<div class="lupe"><img src={offen.inhalt} alt={offen.d.name ?? ""} style:width={`${zoom * 100}%`} style:max-width="none" /></div>{/if}
    {:else}<pre>{offen.inhalt}</pre>{/if}
    {#snippet fuss()}<Knopf onclick={() => offen && sichere(offen.d)}>Kopie speichern</Knopf><Knopf art="still" onclick={() => (offen = null)}>Schließen</Knopf>{/snippet}
  </Fenster>
{/if}

<style>
  .zeile,
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  h4,
  p {
    margin: 0;
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: var(--abstand-2) 0 0;
    padding: 0;
    list-style: none;
  }
  li {
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--k-linie, var(--rand));
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .finden {
    align-items: end;
    margin-top: var(--abstand-2);
  }
  .finden label {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .finden input {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: inherit;
    font: inherit;
  }
  .name {
    flex: 1;
    min-width: 12rem;
    overflow-wrap: anywhere;
  }
  .mehr {
    display: grid;
    flex-basis: 100%;
    grid-template-columns: repeat(auto-fit, minmax(12rem, 1fr));
    align-items: end;
    gap: var(--abstand-3);
  }
  img {
    max-width: 100%;
  }
  pre {
    margin: 0;
    font: inherit;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .lupe {
    overflow: auto;
    max-height: 75vh;
  }
  .lupe img {
    display: block;
  }
  .fuer {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1) var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    padding: var(--abstand-2) var(--abstand-3);
    margin: 0;
  }
</style>
