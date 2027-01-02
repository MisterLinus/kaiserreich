<script lang="ts">
  // Alle Spieler (0.6.13). Jeder kommt von hier zu Profil und Friedhof. Die
  // Spielleitung sieht zusätzlich Zahlen, Bögen und den Aktionsverlauf.
  import Freigaben from "../ansichten/welt/Freigaben.svelte";
  import Siegel from "../ansichten/welt/Siegel.svelte";
  import Profilbild from "../ansichten/welt/Profilbild.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { bogenliste as alle } from "../lib/bogenliste.svelte";
  import { fehlertext, ladeSpieleruebersicht, type Spieleruebersicht } from "../lib/kern";
  import { AKTEN, bogenseite, friedhofseite, profilseite } from "../lib/seiten";
  import { LEITUNG, spielerwelt as welt } from "../lib/spielerwelt.svelte";
  import { holeZustand } from "../lib/zustand.svelte";
  import { untrack } from "svelte";

  const z = holeZustand();
  $effect(() => welt.oeffne());
  $effect(() => alle.oeffne(untrack(() => z.darfRegeln)));
  let reiter = $state<"alle" | "freigaben">("alle");
  const freigaben = $derived(z.darfRegeln && reiter === "freigaben");
  let offen = $state<string | null>(null);
  let blick = $state.raw<Spieleruebersicht | null>(null);
  let fehler = $state<string | null>(null);
  async function klappe(konto: string) {
    if (offen === konto) return void (offen = null);
    [offen, blick, fehler] = [konto, null, null];
    try {
      const b = await ladeSpieleruebersicht(konto);
      if (offen === konto) blick = b;
    } catch (e) {
      if (offen === konto) fehler = fehlertext(e);
    }
  }
  /** Die Spielleitung steht für sich, und nur wenn sie ihr Profil eingerichtet hat (0.6.27). */
  const leitung = $derived.by(() => {
    const l = welt.stand?.leitung;
    const p = l?.profil;
    return l && p && (p.bild || p.bilddatei || p.banner || p.seitenbild || p.zitat || p.notiz || p.angepinnt.length || p.besondere.length) ? l : null;
  });
  const TAT: Record<string, string> = { bogen: "Bogen geändert", aufstieg: "Aufgestiegen", buch: "Im Buch geschrieben", blog: "Im Blog geschrieben", platz: "Platz in einer Kampagne", blume: "Blume am Grab", profil: "Profil geändert", angelegt: "Charakter angelegt" };
  const wann = (ms: number) => new Date(ms).toLocaleString("de-DE", { dateStyle: "short", timeStyle: "short" });
  const zeit = (s: number) => (s >= 3600 ? `${Math.floor(s / 3600)} h ${Math.floor((s % 3600) / 60)} min` : `${Math.floor(s / 60)} min`);
</script>

<div class="seite">
  <header><h1>Spieler</h1>{#if z.darfRegeln}<Knopf onclick={() => z.flaeche.zeige(AKTEN)}>Akten</Knopf>{/if}</header>
  {#if z.darfRegeln}
    <div class="zeile" role="tablist" aria-label="Spieler">
      {#each [["alle", "Alle Spieler"], ["freigaben", "Freigaben"]] as const as [id, titel] (id)}<button type="button" role="tab" class="tab" aria-selected={reiter === id} onclick={() => (reiter = id)}>{titel}</button>{/each}
    </div>
  {/if}
  {#if welt.fehler}<Hinweis art="fehler">{welt.fehler}</Hinweis>{/if}
  {#if freigaben}<Freigaben />{:else}
  {#if !welt.stand}<p class="leise">Wird geladen …</p>{:else if !welt.stand.spieler.length}<p class="leise">Noch keine Spieler.</p>{/if}
  {#if welt.stand?.nachrufe?.length}
    <section aria-label="Gefallene Mitspieler"><h2>Aus deinen Kampagnen gefallen</h2>
      {#each welt.stand.nachrufe.slice(0, 5) as n (n.id)}<button type="button" class="bogen" onclick={() => z.flaeche.zeige(friedhofseite(n.konto))}>{n.name}<small>{new Date(n.am).toLocaleDateString("de-DE")}</small></button>{/each}
    </section>
  {/if}
  <ul>
    {#if leitung}
      <li>
        <div class="zeile">
          <Profilbild s={leitung} groesse={72} />
          <span class="name"><strong>{leitung.name}</strong>{#if leitung.name !== "Spielleitung"}<small>Spielleitung</small>{/if}</span>
          <Knopf onclick={() => z.flaeche.zeige(profilseite(LEITUNG))}>Profil</Knopf>
        </div>
      </li>
    {/if}
    {#each welt.stand?.spieler ?? [] as s (s.konto)}
      <li>
        <div class="zeile">
          <Profilbild {s} groesse={72} />
          <span class="name"><strong>{s.name} <Siegel konto={s.konto} /></strong><small>{s.lebende.length} lebend, {s.graeber.length} gefallen{s.ohne_konto ? ", ohne Konto, nur du siehst es" : ""}</small></span>
          {#if !s.ohne_konto}<Knopf onclick={() => z.flaeche.zeige(profilseite(s.konto))}>Profil</Knopf>{/if}
          <Knopf onclick={() => z.flaeche.zeige(friedhofseite(s.konto))}>Friedhof</Knopf>
          {#if z.darfRegeln && !s.ohne_konto}<Knopf art="still" aria-expanded={offen === s.konto} onclick={() => klappe(s.konto)}>{offen === s.konto ? "Zuklappen" : "Was war los?"}</Knopf>{/if}
        </div>
        {#if z.darfRegeln && offen === s.konto}
          <div class="blick">
            {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{:else if !blick}<p class="leise">Wird geladen …</p>{:else}
              <h2>Statistik</h2>
              {#if blick.problem}<p class="leise">Die Zahlen fehlen gerade: {blick.problem}</p>
              {:else if blick.jahre.length}
                <div class="rollt"><table><thead><tr><th>Jahr</th><th>Aktive Zeit</th><th>Lesungen</th><th>Artikel</th><th>Notizen</th><th>Längste Folge</th></tr></thead><tbody>
                  {#each blick.jahre as j (j.jahr)}<tr><td>{j.jahr}</td><td>{zeit(j.sekunden)}</td><td>{j.lesungen}</td><td>{j.gelesene_artikel}</td><td>{j.notizen}</td><td>{j.laengste_streak} {j.laengste_streak === 1 ? "Tag" : "Tage"}</td></tr>{/each}
                </tbody></table></div>
              {:else}<p class="leise">Noch keine Zahlen.</p>{/if}
              <h2>Bögen</h2>
              {#each (alle.karten ?? []).filter((k) => k.besitzer === s.konto) as k (k.id)}
                <button type="button" class="bogen" onclick={() => z.flaeche.zeige(bogenseite(k.id))}>{k.name || "Ohne Namen"}<small>Level {k.level}{k.zustand === "gefallen" ? ", gefallen" : k.zustand === "ruhestand" ? ", im Ruhestand" : ""}{k.art === "baukasten" ? ", Baukasten" : ""}</small></button>
              {:else}<p class="leise">Keine Bögen.</p>{/each}
              <h2>Aktionsverlauf</h2>
              {#if blick.aktionen.length}
                <ol>{#each blick.aktionen as a, i (i)}<li><time>{wann(a.am)}</time><span>{TAT[a.art] ?? a.art}{a.name && a.art !== "profil" ? `: ${a.name}` : ""}</span>{#if a.anzahl > 1}<small>{a.anzahl} Stellen an diesem Tag</small>{/if}</li>{/each}</ol>
              {:else}<p class="leise">Noch nichts aufgezeichnet.</p>{/if}
            {/if}
          </div>
        {/if}
      </li>
    {/each}
  </ul>
  {/if}
</div>

<style>
  .seite {
    display: grid;
    gap: var(--abstand-3);
    padding: var(--abstand-4);
  }
  header,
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
  h2 {
    margin: 0;
  }
  ul,
  ol {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: var(--abstand-2);
  }
  /* Genug Luft für Rahmen, die über das Bild hinausstehen. */
  ul > li {
    padding: var(--abstand-5) var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .tab {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: 0;
    border-bottom: 3px solid transparent;
    background: none;
    color: inherit;
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .tab[aria-selected="true"] {
    border-bottom-color: var(--akzent-text);
  }
  li > .zeile {
    gap: var(--abstand-2) var(--abstand-4);
  }
  .name {
    flex: 1;
    min-width: 9rem;
    display: grid;
  }
  small,
  .leise,
  time {
    margin: 0;
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .blick {
    display: grid;
    gap: var(--abstand-2);
    padding: var(--abstand-3) 0 0;
  }
  ol {
    max-height: 24rem;
    overflow-y: auto;
  }
  ol li {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .bogen {
    display: flex;
    gap: var(--abstand-2);
    padding: var(--abstand-1) 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .rollt {
    overflow-x: auto;
  }
  th,
  td {
    padding: var(--abstand-1) var(--abstand-2);
    text-align: left;
  }
</style>
