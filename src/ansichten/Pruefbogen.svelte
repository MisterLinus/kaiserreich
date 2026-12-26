<script lang="ts">
  // Was an einem eingelesenen Bogen noch zu klären ist (0.6.6). Bei Zaubern und
  // Kampfkünsten lässt sich das Vermutete gleich hier ändern.
  import { untrack } from "svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import { Bogenblatt } from "../lib/bogenblatt.svelte";
  import { ELEMENTTEXT, nimmFaehigkeit, setzeFaehigkeit } from "../lib/faehigkeit";
  import type { Bogen, Bogenfaehigkeit, Bogenpruefpunkt } from "../lib/kern";
  import { regelbuch as buch } from "../lib/regelbuch.svelte";
  import { AKTIONSARTEN, liesZahl, zahl } from "../lib/regelwerk";
  import { bogenseite } from "../lib/seiten";
  import { holeZustand } from "../lib/zustand.svelte";

  let { id, name, onfertig }: { id: string; name: string; onfertig: () => void } = $props();
  const z = holeZustand();
  const blatt = new Bogenblatt(untrack(() => id), (s) => z.verlauf?.merke(s));
  $effect(() => blatt.oeffne());
  const liste = $derived(blatt.bogen?.pruefliste ?? []);
  const faehigkeit = (p: Bogenpruefpunkt) => blatt.bogen?.faehigkeiten?.find((f) => f.id === p.zu);
  const elemente = $derived([{ wert: "", anzeige: "Keins" }, ...buch.eintraege.filter((e) => e.liste === "element").map((e) => ({ wert: e.id, anzeige: (e.bezug?.length ? "\u2003" : "") + e.name }))]);

  type Entwurf = { art?: string; element?: string; wort?: string; menge?: string };
  let entwuerfe = $state<Record<string, Entwurf>>({});
  const setze = (p: Bogenpruefpunkt, e: Entwurf) => (entwuerfe[p.id] = { ...entwuerfe[p.id], ...e });
  const stand = (p: Bogenpruefpunkt, f: Bogenfaehigkeit): Required<Entwurf> => ({
    art: f.aktionsarten?.[0] ?? "",
    element: f.element ?? "",
    wort: f.felder?.[ELEMENTTEXT] ?? "",
    menge: f.kosten?.length ? zahl(f.kosten[0].menge) : "",
    ...entwuerfe[p.id],
  });
  /** Trägt ein, was in der Zeile steht. Ohne Änderung bleibt die Fähigkeit, wie sie ist. */
  function eingetragen(b: Bogen, p: Bogenpruefpunkt): Bogen {
    const f = b.faehigkeiten?.find((x) => x.id === p.zu);
    if (!f || !entwuerfe[p.id]) return b;
    const s = stand(p, f);
    const menge = liesZahl(s.menge);
    const felder = { ...f.felder, [ELEMENTTEXT]: buch.finde(s.element)?.felder?.Freitext ? s.wort.trim() : "" };
    return setzeFaehigkeit(b, {
      ...f,
      aktionsarten: s.art ? [s.art, ...(f.aktionsarten?.slice(1) ?? [])] : [],
      element: s.element,
      kosten: menge === null ? [] : [{ vorrat: f.kosten?.[0]?.vorrat ?? "mana", menge }, ...(f.kosten?.slice(1) ?? [])],
      felder: Object.fromEntries(Object.entries(felder).filter(([, w]) => w)),
    });
  }
  const falsch = (p: Bogenpruefpunkt) => !!entwuerfe[p.id]?.menge?.trim() && liesZahl(entwuerfe[p.id].menge!) === null;
  async function erledige(punkte: Bogenpruefpunkt[], wort: string, wie: (b: Bogen, p: Bogenpruefpunkt) => Bogen = eingetragen) {
    const ids = new Set(punkte.map((p) => p.id));
    const ok = await blatt.aendere((b) => {
      const neu = punkte.reduce(wie, b);
      return { ...neu, pruefliste: (neu.pruefliste ?? []).filter((p) => !ids.has(p.id)) };
    }, wort);
    if (ok && !blatt.bogen?.pruefliste?.length) onfertig();
  }
</script>

<section aria-label={name || "Ohne Namen"}>
  <header>
    <h2>{name || "Ohne Namen"}</h2>
    <span class="leise">{liste.length === 1 ? "noch ein Punkt" : `noch ${liste.length} Punkte`}</span>
    <span class="platz"></span>
    <Knopf art="still" onclick={() => z.flaeche.zeige(bogenseite(id))}>Zum Bogen</Knopf>
    {#if liste.length > 1}<Knopf disabled={blatt.schreibt > 0 || liste.some(falsch)} title="Übernimmt jede Zeile so, wie sie gerade dasteht. Strg+Z nimmt es zurück." onclick={() => erledige(liste, `Alle Punkte von „${name}“ erledigt`)}>Alle passen so</Knopf>{/if}
  </header>
  {#if blatt.fehler}<Hinweis art="fehler">{blatt.fehler}</Hinweis>{/if}
  <ul>
    {#each liste as p (p.id)}
      {@const f = faehigkeit(p)}
      <li>
        <div class="was">
          <strong>{p.name}</strong> <span class="leise">{[p.gruppe, p.feld && `Feld ${p.feld}`].filter(Boolean).join(", ")}</span>
          <p>{p.frage}</p>
          {#if f?.text}<p class="leise text">{f.text}</p>{/if}
        </div>
        {#if f}
          {@const s = stand(p, f)}
          <div class="felder">
            <Auswahl nebenbei beschriftung="Aktionsart" bind:wert={() => s.art, (art) => setze(p, { art })} moeglichkeiten={[{ wert: "", anzeige: "Keine" }, ...AKTIONSARTEN]} />
            {#if f.art === "zauber"}
              <Auswahl nebenbei beschriftung="Element" bind:wert={() => s.element, (element) => setze(p, { element })} moeglichkeiten={elemente} />
              {#if buch.finde(s.element)?.felder?.Freitext}<Textfeld beschriftung="Welches" bind:wert={() => s.wort, (wort) => setze(p, { wort })} maxlength={60} />{/if}
              <div class="schmal"><Textfeld beschriftung={buch.finde(f.kosten?.[0]?.vorrat ?? "mana")?.name ?? "Kosten"} bind:wert={() => s.menge, (menge) => setze(p, { menge })} inputmode="numeric" /></div>
            {/if}
          </div>
        {/if}
        <div class="knoepfe">
          {#if falsch(p)}<span class="leise" role="status">„{entwuerfe[p.id].menge}“ ist keine Zahl.</span>{/if}
          <Knopf art="haupt" disabled={blatt.schreibt > 0 || falsch(p)} aria-label={`${p.name}: ${f ? "passt so" : "erledigt"}`} onclick={() => erledige([p], `„${p.name}“ geprüft`)}>{f ? "Passt so" : "Erledigt"}</Knopf>
          {#if f}<Knopf art="still" disabled={blatt.schreibt > 0} aria-label={`${p.name} vom Bogen nehmen`} onclick={() => erledige([p], `„${p.name}“ weggenommen`, (b) => nimmFaehigkeit(b, f.id))}>Vom Bogen nehmen</Knopf>{/if}
        </div>
      </li>
    {/each}
  </ul>
</section>

<style>
  section,
  ul {
    display: grid;
    gap: var(--abstand-2);
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--abstand-2);
    border-bottom: var(--rahmen) solid var(--rand);
  }
  h2,
  p,
  ul {
    margin: 0;
  }
  .platz {
    flex: 1;
  }
  ul {
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .text {
    white-space: pre-line;
    font-size: var(--text-klein);
  }
  .felder,
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2) var(--abstand-3);
  }
  @media (min-width: 80rem) {
    li {
      grid-template-columns: minmax(0, 1fr) auto 17rem;
      align-items: center;
    }
    .knoepfe {
      grid-column: 3;
    }
  }
  .schmal {
    width: 7rem;
  }
</style>
