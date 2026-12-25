<script lang="ts">
  // Offene und zurückgestellte Punkte aus allen Berichten (0.5.0, Schritt 5).
  // Was offen ist, sagt der Kern mit `punkte`, hier wird nichts gerechnet.
  import { tick, untrack } from "svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { fehlertext, ladeKiakte, ladeKiauftraege, type Kiaktenansicht, type Kiauftragsliste } from "../../lib/kern";
  import { kiseite } from "../../lib/wiki.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import { zeitpunkt } from "../../testversion/texte";
  import { angefangene, punktschluessel } from "./Entscheidungsformular.svelte";
  import { gemerkt } from "./entwurf.svelte";
  import Fund from "./Fund.svelte";
  import Profilkopf from "./Profilkopf.svelte";
  import { Profilliste } from "./profilliste.svelte";
  import { auftragsname, dateiname, lausche, modellname, RANG } from "./texte";
  import { beimZurueckkommen } from "./zurueck.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();
  type Filter = "offen" | "zurueckgestellt";

  const filter = $derived((gemerkt.get(`${bereich}:posteingang`) ?? "offen") as Filter);
  const filtere = (f: Filter) => gemerkt.set(`${bereich}:posteingang`, f);
  let liste = $state.raw<Kiauftragsliste | null>(null);
  let ansichten = $state.raw<Record<string, Kiaktenansicht>>({});
  let berichtfehler = $state.raw<Record<string, string>>({});
  let fehler = $state<string | null>(null);
  let laedt = $state(true);
  let runde = 0;
  const profile = new Profilliste();
  untrack(() => void profile.lade());
  /** Je Bericht: Eine ältere Antwort, die noch unterwegs ist, zählt nicht mehr. */
  let stand: Record<string, number> = {};
  let veraltet = new Set<string>();

  /** Lädt die Liste und dazu jeden Bericht, der fehlt oder veraltet ist. */
  async function lade(b: string, nur: string | null = null) {
    for (const id of nur ? [nur] : Object.keys(ansichten)) veraltet.add(id);
    const meine = ++runde;
    laedt = true;
    try {
      const neu = await ladeKiauftraege(b);
      if (meine !== runde) return;
      [liste, fehler] = [neu, null];
      // Einer nach dem anderen, der neueste zuerst. Was da ist, steht schon da.
      for (const { id, offen, zurueckgestellt } of neu.akten) {
        const da = ansichten[id];
        if (da ? !veraltet.has(id) : !offen && !zurueckgestellt && ![...angefangene.keys()].some((k) => k.startsWith(`${b}:${id}:`))) continue;
        await hole(b, id);
        if (meine !== runde) return;
      }
    } catch (f) {
      if (meine === runde) fehler = fehlertext(f);
    } finally {
      if (meine === runde) laedt = false;
    }
  }
  async function hole(b: string, id: string) {
    const meiner = (stand[id] = (stand[id] ?? 0) + 1);
    const gilt = () => b === bereich && stand[id] === meiner;
    veraltet.delete(id);
    try {
      const neu = await ladeKiakte(b, id);
      if (gilt()) await zeige(id, neu);
    } catch (f) {
      if (!gilt()) return;
      veraltet.add(id);
      berichtfehler = { ...berichtfehler, [id]: fehlertext(f) };
    }
  }
  $effect(() => {
    const b = bereich;
    untrack(() => {
      [liste, ansichten, berichtfehler, stand, veraltet] = [null, {}, {}, {}, new Set()];
      void lade(b);
    });
    return lausche((n) => {
      if (n.bereich === b) void lade(b, n.id);
    });
  });
  // Wer aus dem Editor in diesen Tab zurückkommt, sieht, was sich annehmen lässt.
  beimZurueckkommen(() => (void lade(bereich), void profile.lade()));

  let seite = $state<HTMLElement>();
  let titel = $state<HTMLElement>();
  /** Der Punkt, in dem der Fokus zuletzt war. */
  let zuletzt: HTMLElement | null = null;
  const punktzeilen = () => [...(seite?.querySelectorAll<HTMLElement>("[data-punkt]") ?? [])];

  /** Ist ein Punkt erledigt, verschwindet er. Der Fokus geht dann zum nächsten. */
  async function zeige(id: string, neu: Kiaktenansicht) {
    const platz = zuletzt ? punktzeilen().indexOf(zuletzt) : -1;
    ansichten = { ...ansichten, [id]: neu };
    const { [id]: _, ...rest } = berichtfehler;
    berichtfehler = rest;
    await tick();
    if (platz < 0 || zuletzt?.isConnected) return;
    zuletzt = null;
    const hier = document.activeElement;
    if (hier && hier !== document.body) return;
    const da = punktzeilen();
    (da[Math.min(platz, da.length - 1)] ?? titel)?.focus();
  }
  function uebernimm(id: string, neu: Kiaktenansicht) {
    stand[id] = (stand[id] ?? 0) + 1;
    void zeige(id, neu);
  }

  const zahl = (f: Filter) =>
    (liste?.akten ?? []).reduce((n, a) => n + (ansichten[a.id] ? (ansichten[a.id].punkte ?? []).filter((p) => p.bescheid === f).length : a[f]), 0);
  const zahlen = $derived({ offen: zahl("offen"), zurueckgestellt: zahl("zurueckgestellt") });

  type Punkt = NonNullable<Kiaktenansicht["punkte"]>[number];
  const vorschlaege = (a: Kiaktenansicht, p: Punkt) => (a.akte.bericht?.vorschlaege ?? []).filter((v) => (p.was === "fund" ? v.fund === p.nr : v.nr === p.nr));
  /** Wer hier noch eine Entscheidung schreibt, verliert sie nicht, wenn der Punkt nebenbei erledigt wird. */
  const angefangen = (a: Kiaktenansicht, p: Punkt) =>
    [p, ...vorschlaege(a, p).map((v) => ({ was: "vorschlag" as const, nr: v.nr }))].some(({ was, nr }) => angefangene.has(punktschluessel(bereich, { akte: a.akte.id, was, nr })));
  const zeigt = (a: Kiaktenansicht, p: Punkt) => p.bescheid === filter || (p.bescheid !== "offen" && p.bescheid !== "zurueckgestellt" && angefangen(a, p));
  /** Wie im Bericht: Widersprüche zuerst, was zu keinem Fund gehört, am Ende. */
  const rang = (a: Kiaktenansicht, p: Punkt) => {
    const stufe = p.was === "fund" && a.akte.bericht?.funde.find((f) => f.nr === p.nr)?.stufe;
    return stufe ? RANG[stufe] : 3;
  };

  /** Die Berichte mit dem, was der Filter zeigt. */
  const berichte = $derived(
    (liste?.akten ?? []).flatMap((zeile) => {
      const ansicht = ansichten[zeile.id];
      const punkte = (ansicht?.punkte ?? []).filter((p) => zeigt(ansicht, p)).sort((p, q) => rang(ansicht, p) - rang(ansicht, q));
      return punkte.length ? [{ zeile, ansicht, punkte }] : [];
    }),
  );
  const kaputte = $derived((liste?.akten ?? []).filter((a) => berichtfehler[a.id]));
</script>

{#snippet zumBericht(id: string, text: string)}{@const s = kiseite(bereich, `bericht-${id}`)}<a href="#{s}" data-seite={s} onclick={(e) => (e.preventDefault(), z.flaeche.zeige(s))}>{text}</a>{/snippet}

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="seite" bind:this={seite} onfocusin={(e) => (zuletzt = (e.target as HTMLElement).closest<HTMLElement>("[data-punkt]"))}>
  <h1 tabindex="-1" bind:this={titel}>KI-Posteingang</h1>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#if liste}
    <div class="reihe" role="group" aria-label="Was zu sehen ist">
      <Knopf art={filter === "offen" ? "neben" : "still"} aria-pressed={filter === "offen"} onclick={() => filtere("offen")}>Offen ({zahlen.offen})</Knopf>
      <Knopf art={filter === "zurueckgestellt" ? "neben" : "still"} aria-pressed={filter === "zurueckgestellt"} onclick={() => filtere("zurueckgestellt")}>Zurückgestellt ({zahlen.zurueckgestellt})</Knopf>
    </div>
    {#each kaputte as a, i (i)}<Hinweis art="fehler" ruhig>{auftragsname(a)} lässt sich nicht laden. {berichtfehler[a.id]}</Hinweis>{/each}
    {#each berichte as { zeile, ansicht, punkte } (zeile.id)}
      <section aria-labelledby={`kipost-${zeile.id}`}>
        <div class="auftrag"><Profilkopf von={profile.mit(zeile.profil)} /><h2 id={`kipost-${zeile.id}`}>{auftragsname(zeile)}</h2></div>
        <p class="leise">{zeile.profil_name}, {modellname(ansicht.akte.bericht?.modell ?? zeile.modell)}, {zeitpunkt(zeile.beendet ?? zeile.begonnen)}. {@render zumBericht(zeile.id, "Zum Bericht")}</p>
        {#each punkte as p (`${p.was}:${p.nr}`)}
          <div data-punkt tabindex="-1">
            {#if p.was === "bild"}
              {@const bild = ansicht.akte.bericht?.bilder.find((b) => b.nr === p.nr)}
              <p class="bild">Vorschlag zu {bild ? `„${dateiname(bild.pfad)}“` : "einem Bild"}. {@render zumBericht(zeile.id, "Im Bericht ansehen")}</p>
            {:else}
              <Fund
                {bereich}
                akte={ansicht.akte}
                fund={p.was === "fund" ? ansicht.akte.bericht?.funde.find((f) => f.nr === p.nr) : null}
                vorschlaege={vorschlaege(ansicht, p)}
                lagen={ansicht.lagen}
                neuschreiber={ansicht.neuschreiber}
                onansicht={(neu) => uebernimm(zeile.id, neu)}
                ongeaendert={() => void lade(bereich)}
              />
            {/if}
          </div>
        {/each}
      </section>
    {/each}
    {#if laedt && zahlen[filter] && !berichte.length}
      <p role="status">Die Berichte werden geladen …</p>
    {:else if !zahlen[filter] && !berichte.length}
      <p role="status">{filter === "offen" ? "Nichts offen." : "Nichts zurückgestellt."}</p>
    {/if}
    {#if liste.unlesbar.length}<Hinweis art="warnung" ruhig>Diese Berichte lassen sich nicht lesen: {liste.unlesbar.join(", ")}</Hinweis>{/if}
  {:else if !fehler}
    <p role="status">Der Posteingang wird geladen …</p>
  {/if}
</div>

<style>
  .seite,
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  h2,
  p {
    margin: 0;
  }
  .auftrag {
    display: flex;
    align-items: center;
    gap: var(--abstand-3);
  }
  /* Dieselbe Karte wie ein Fund. */
  .bild {
    padding: var(--abstand-3) var(--abstand-4);
    border-left: var(--abstand-1) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
    overflow-wrap: anywhere;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
