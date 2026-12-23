<script lang="ts">
  // Das Archiv der Entscheidungen (0.5.0, Schritt 5): suchen, bearbeiten,
  // aufheben. Gelöscht wird nie. Spieler sehen es in keinem Fall.
  import { tick, untrack } from "svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { fehlertext, ladeKientscheidungen, speichereKientscheidung, type Kientscheidung, type Kientscheidungsliste, type Kientwurf } from "../../lib/kern";
  import { artikelseite, kiseite } from "../../lib/wiki.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import { zeitpunkt } from "../../testversion/texte";
  import Entscheidungsformular, { Angefangen, angefangene } from "./Entscheidungsformular.svelte";
  import { gemerkt } from "./entwurf.svelte";
  import { geheZu, lausche } from "./texte";
  import { beimZurueckkommen } from "./zurueck.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();

  let liste = $state.raw<Kientscheidungsliste | null>(null);
  let fehler = $state<string | null>(null);
  let laeuft = $state<string | null>(null);
  let zeilenfehler = $state.raw<{ id: string; text: string } | null>(null);
  const suche = $derived(gemerkt.get(`${bereich}:archiv`) ?? "");
  let seite = $state<HTMLElement>();
  let runde = 0;

  async function lade(b: string) {
    const meine = ++runde;
    try {
      const neu = await ladeKientscheidungen(b);
      if (meine === runde) [liste, fehler] = [neu, null];
    } catch (f) {
      if (meine === runde) fehler = fehlertext(f);
    }
  }
  $effect(() => {
    const b = bereich;
    untrack(() => {
      liste = null;
      zeilenfehler = null;
      void lade(b);
    });
    return lausche((n) => {
      if (n.bereich === b) void lade(b);
    });
  });
  // Artikel können inzwischen anders heißen.
  beimZurueckkommen(() => void lade(bereich));

  const schluessel = (id: string) => `${bereich}:archiv:${id}`;
  const klein = (t: string) => t.toLocaleLowerCase("de-DE");
  /** Jedes gesuchte Wort muss vorkommen. Was gerade bearbeitet wird, bleibt stehen. */
  const passt = (e: Kientscheidung) => {
    const alles = klein([e.thema, e.entscheidung, e.begruendung, e.weltjahr ?? "", ...e.artikel.map((k) => liste?.titel[k] ?? "")].join("\n"));
    return angefangene.has(schluessel(e.id)) || klein(suche).split(/\s+/).every((w) => alles.includes(w));
  };
  const treffer = $derived((liste?.eintraege ?? []).filter(passt));
  const gruppen = $derived([
    { id: "gilt", titel: "Gilt", eintraege: treffer.filter((e) => e.status === "gilt") },
    { id: "aufgehoben", titel: "Aufgehoben", eintraege: treffer.filter((e) => e.status !== "gilt") },
  ]);

  async function fokus(id: string, was = "") {
    await tick();
    seite?.querySelector<HTMLElement>(`[data-eintrag="${id}"] ${was}`)?.focus();
  }
  function bearbeite(e: Kientscheidung) {
    zeilenfehler = null;
    const artikel = e.artikel.map((kennung) => ({ kennung, titel: liste?.titel[kennung] ?? null }));
    angefangene.set(schluessel(e.id), new Angefangen({ thema: e.thema, entscheidung: e.entscheidung, artikel }, null, e));
    void fokus(e.id, "textarea");
  }
  function schliesse(id: string) {
    zeilenfehler = null;
    angefangene.delete(schluessel(id));
    void fokus(id);
  }
  async function speichere(e: Kientscheidung, entwurf: Kientwurf, meldung: string) {
    if (laeuft) return false;
    const b = bereich;
    laeuft = e.id;
    zeilenfehler = null;
    try {
      await speichereKientscheidung(b, entwurf);
      z.melde(meldung);
    } catch (f) {
      zeilenfehler = { id: e.id, text: fehlertext(f) };
      // Vielleicht ist die Liste veraltet.
      if (b === bereich) void lade(b);
      return false;
    } finally {
      laeuft = null;
    }
    if (b === bereich) await lade(b);
    return true;
  }
  async function sichere(e: Kientscheidung, a: Angefangen) {
    const k = schluessel(e.id);
    // Wurde der Eintrag inzwischen anderswo geändert, steht das schon darüber.
    if (!(await speichere(e, a.entwurf(e.status, e.aus, e.geaendert), "Entscheidung gespeichert."))) return;
    angefangene.delete(k);
    void fokus(e.id);
  }
  async function schalte(e: Kientscheidung) {
    const gilt = e.status === "gilt";
    const { id, thema, entscheidung, begruendung, weltjahr, artikel, sicht, aus } = e;
    const entwurf: Kientwurf = { id, thema, entscheidung, begruendung, weltjahr, artikel, sicht, aus, fassung: e.geaendert, status: gilt ? "aufgehoben" : "gilt" };
    if (await speichere(e, entwurf, gilt ? "Aufgehoben. Sie geht mit keinem Auftrag mehr mit." : "Die Entscheidung gilt wieder.")) void fokus(id);
  }
</script>

<div data-welt={bereich} bind:this={seite} class="seite">
  <h1>KI-Entscheidungen</h1>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#if liste?.unlesbar.length}<Hinweis art="warnung" ruhig>Diese Einträge lassen sich nicht lesen: {liste.unlesbar.join(", ")}</Hinweis>{/if}
  {#if liste?.eintraege.length}
    <p class="leise">Was hier gilt, geht mit, wenn ein Auftrag einen der genannten Artikel enthält. Spieler sehen das Archiv nie.</p>
    <Textfeld beschriftung="Suchen" type="search" autocomplete="off" bind:wert={() => suche, (t) => gemerkt.set(`${bereich}:archiv`, t)} />
    {#each gruppen as g (g.id)}
      {#if g.eintraege.length}
        <section aria-labelledby={`kiarchiv-${g.id}`}>
          <h2 id={`kiarchiv-${g.id}`}>{g.titel}</h2>
          <ul>
            {#each g.eintraege as e (e.id)}
              {@const a = angefangene.get(schluessel(e.id))}
              <li data-eintrag={e.id} tabindex="-1">
                {#if a}
                  {#if a.fassung !== e.geaendert}<Hinweis art="warnung" ruhig>Dieser Eintrag wurde inzwischen anderswo geändert. Speicherst du, gilt dein Text.</Hinweis>{/if}
                  <Entscheidungsformular {bereich} {a} laeuft={laeuft === e.id} onspeichern={() => void sichere(e, a)} onabbrechen={() => schliesse(e.id)} />
                {:else}
                  <div class="reihe">
                    <h3>{e.thema}</h3>
                    <span class="marke">{e.sicht === "alle" ? "Öffentlich bekannt" : "Geheim"}</span>
                  </div>
                  <p class="text">{e.entscheidung}</p>
                  {#if e.begruendung}<p class="text leise">Begründung: {e.begruendung}</p>{/if}
                  {#if e.artikel.length}
                    <p>
                      Artikel:
                      {#each e.artikel as k, i (k)}{i ? ", " : ""}{#if liste.titel[k]}<a href="#{artikelseite(bereich, k)}" data-artikel={k} onclick={(ev) => geheZu(z, bereich, k, ev)}>{liste.titel[k]}</a>{:else}Gelöschter Artikel{/if}{/each}
                    </p>
                  {:else}
                    <p>Ohne Artikel geht diese Entscheidung nie mit.</p>
                  {/if}
                  <p class="leise">
                    {e.weltjahr !== null ? `Weltjahr ${e.weltjahr}. ` : ""}Zuletzt geändert am {zeitpunkt(e.geaendert)}.
                    {#if e.aus}{@const bericht = kiseite(bereich, `bericht-${e.aus.akte}`)}<a href="#{bericht}" data-seite={bericht} onclick={(ev) => (ev.preventDefault(), z.flaeche.zeige(bericht))}>Zum Bericht</a>{/if}
                  </p>
                  <div class="reihe">
                    <Knopf disabled={laeuft !== null} onclick={() => bearbeite(e)} aria-label={`„${e.thema}“ bearbeiten`}>Bearbeiten</Knopf>
                    <Knopf art="still" disabled={laeuft !== null} onclick={() => void schalte(e)} aria-label={`„${e.thema}“ ${e.status === "gilt" ? "aufheben" : "wieder gelten lassen"}`}>{e.status === "gilt" ? "Aufheben" : "Wieder gelten lassen"}</Knopf>
                  </div>
                {/if}
                {#if zeilenfehler?.id === e.id}<Hinweis art="fehler">{zeilenfehler.text}</Hinweis>{/if}
              </li>
            {/each}
          </ul>
        </section>
      {/if}
    {/each}
    {#if !treffer.length}<p role="status">Keine Entscheidung passt zu deiner Suche.</p>{/if}
  {:else if liste && !liste.unlesbar.length}
    <p>Noch gibt es keine Entscheidung. Sie entsteht, wenn du einen Fund mit „Das ist beabsichtigt“ oder „Als endgültige Entscheidung speichern“ ablehnst.</p>
  {:else if !liste && !fehler}
    <p role="status">Das Archiv wird geladen …</p>
  {/if}
</div>

<style>
  .seite,
  section,
  ul,
  li {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    gap: var(--abstand-2);
    padding: var(--abstand-3) var(--abstand-4);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
  }
  h3,
  p {
    margin: 0;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  .text {
    white-space: pre-line;
    overflow-wrap: anywhere;
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .marke {
    padding: 0 var(--abstand-2);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-3);
    font-size: var(--text-klein);
  }
</style>
