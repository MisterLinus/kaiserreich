<script lang="ts">
  // Dauerhafte Effekte, zweite Formen und Pfade (0.6.7). Alle drei sind
  // Zeilen, die wirken, solange sie eingeschaltet oder geschafft sind.
  import Knopf from "../../../design/Knopf.svelte";
  import { zielVon } from "../../../lib/besonderheit";
  import { abweichungssatz } from "../../../lib/bogen";
  import type { Bogenblatt } from "../../../lib/bogenblatt.svelte";
  import type { Bogenseite, Bogenstufe } from "../../../lib/kern";
  import { aendereSeite, SPIELLEITUNG } from "../../../lib/mappen";
  import { regelbuch as buch } from "../../../lib/regelbuch.svelte";
  import { verwandle, verwandlungen } from "../../../lib/faehigkeit";
  import { begrenzt, nameVon, zahl } from "../../../lib/regelwerk";
  import { holeZustand } from "../../../lib/zustand.svelte";
  import Reihenknoepfe from "../../Reihenknoepfe.svelte";
  import { reihe } from "../../../lib/mappen";
  import Stufenfenster from "./Stufenfenster.svelte";

  let { blatt, seite }: { blatt: Bogenblatt; seite: Bogenseite } = $props();
  const z = holeZustand();
  const alle = $derived(seite.stufen ?? []);
  const art = $derived(seite.art ?? "effekte");
  const naechste = $derived(alle.findIndex((s) => !s.geschafft));
  // Ein Pfad verrät einem Spieler nur, was er erreicht hat und was als Nächstes kommt.
  const gezeigt = $derived(art === "pfad" && !z.darfRegeln ? alle.filter((s, i) => s.geschafft || i === naechste) : alle);
  const fremd = $derived(!!blatt.bogen?.besitzer && blatt.bogen.besitzer !== SPIELLEITUNG);
  let offen = $state<{ stufe: Bogenstufe | null } | null>(null);
  const setze = (wie: (s: Bogenstufe[]) => Bogenstufe[], was: string) => blatt.aendere((b) => aendereSeite(b, seite.id, { stufen: wie(b.seiten?.find((s) => s.id === seite.id)?.stufen ?? []) }), was);
  const satz = (s: Bogenstufe) => `„${s.titel}“ ${s.geschafft ? "ausgeschaltet" : "eingeschaltet"}`;
  const leben = () => blatt.offen?.kampf.staende.find((x) => x.id === "leben")?.aktuell;
  const schalte = (s: Bogenstufe) => (art === "form" ? blatt.aendere((b) => verwandle(b, seite.id, s.id, leben()), satz(s)) : setze((l) => l.map((x) => (x.id === s.id ? { ...x, geschafft: !s.geschafft } : x)), satz(s)));
  /** Wie oft die Verwandlung schon dran war. */
  const grenzen = (s: Bogenstufe) => (art === "form" && blatt.bogen ? verwandlungen(blatt.bogen, s) : []);
  const verbraucht = (s: Bogenstufe) => !s.geschafft && grenzen(s).some((g) => g.benutzt >= g.anzahl);
  /** Was nur eine Form kann (0.6.22). */
  const sonst = (s: Bogenstufe) =>
    art !== "form" ? "" : [s.deckel_plus ? `Obergrenze der Kampfwerte +${s.deckel_plus}` : "", s.kosten_mal ? `Kosten in Mana × ${zahl(s.kosten_mal)}` : "", s.leben_dazu ? `Leben +${s.leben_dazu} beim Verwandeln` : "", s.nach_schlaf_voll?.length ? `nach dem Schlaf voll: ${s.nach_schlaf_voll.map((v) => nameVon(v, buch.finde)).join(", ")}` : "", ...grenzen(s).map((g) => `${begrenzt(g)}, benutzt: ${g.benutzt}`)].filter(Boolean).join(" · ");
  const WORT: Record<string, [string, string, string, string]> = {
    effekte: ["Effekt eintragen", "Einschalten", "Ausschalten", "Noch kein Effekt."],
    form: ["Form eintragen", "Verwandeln", "Zurückverwandeln", "Noch keine Form."],
    pfad: ["Stufe eintragen", "Geschafft", "Doch nicht geschafft", "Noch keine Stufe."],
  };
  const wort = $derived(WORT[art] ?? WORT.effekte);
  const aenderungen = (s: Bogenstufe) => (s.wirkung ?? []).map((a) => `${zielVon(a.ziel, blatt.rechnung, buch.finde)} ${abweichungssatz(a)}`).join(" · ");
</script>

<ul>
  {#each gezeigt as s (s.id)}
    <li class:an={s.geschafft}>
      <div class="was">
        <strong>{s.titel || "Ohne Namen"}</strong>
        {#if s.geschafft}<span class="marke">{art === "pfad" ? "geschafft" : "gilt"}</span>{/if}
        {#if s.verdeckt}<span class="marke">noch geheim</span>{/if}
        {#if s.anforderung}<span class="leise zeile">{art === "pfad" ? "Dafür: " : ""}{s.anforderung}</span>{/if}
        {#if s.geschafft || art !== "pfad" || z.darfRegeln}
          {#if aenderungen(s)}<span class="zeile">{aenderungen(s)}</span>{/if}
          {#if sonst(s)}<span class="zeile">{sonst(s)}</span>{/if}
          {#if s.faehigkeiten?.length}<span class="zeile">Im Kampf: {s.faehigkeiten.map((f) => f.name).join(", ")}</span>{/if}
          {#if s.text}<span class="leise zeile">{s.text}</span>{/if}
        {/if}
      </div>
      <div class="knoepfe">
        <Knopf aria-label={`${s.titel}: ${s.geschafft ? wort[2] : wort[1]}`} onclick={() => schalte(s)}>{s.geschafft ? wort[2] : verbraucht(s) ? "Trotzdem verwandeln" : wort[1]}</Knopf>
        <Knopf art="still" aria-label={`„${s.titel}“ ändern`} onclick={() => (offen = { stufe: s })}>Ändern</Knopf>
        {#if gezeigt.length > 1}<Reihenknoepfe liste={gezeigt.map((x) => x.id)} eintrag={s.id} name={s.titel ?? ""} onvor={(vor) => setze((l) => reihe(l, s.id, vor), "Reihenfolge geändert")} />{/if}
      </div>
    </li>
  {:else}<li class="leise">{wort[3]}</li>{/each}
</ul>
<div><Knopf onclick={() => (offen = { stufe: null })}>{wort[0]}</Knopf></div>
{#if offen}
  <Stufenfenster
    {blatt}
    {art}
    stufe={offen.stufe}
    verbergbar={z.darfRegeln && fremd}
    onsichere={(s) => setze((l) => (l.some((x) => x.id === s.id) ? l.map((x) => (x.id === s.id ? s : x)) : [...l, s]), `„${s.titel}“ ${offen?.stufe ? "geändert" : "eingetragen"}`)}
    onweg={async () => { const s = offen!.stufe!; if (await setze((l) => l.filter((x) => x.id !== s.id), `„${s.titel}“ weggenommen`)) offen = null; }}
    onschliessen={() => (offen = null)}
  />
{/if}

<style>
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: start;
    justify-content: space-between;
    gap: var(--abstand-1) var(--abstand-2);
    padding: var(--abstand-1);
    border-top: var(--rahmen) solid var(--rand);
  }
  .an {
    background: color-mix(in oklab, var(--bogen-messing-hell) 14%, transparent);
  }
  .was {
    flex: 1 1 12rem;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .zeile {
    display: block;
    font-size: var(--text-klein);
    white-space: pre-line;
  }
  .marke {
    margin-left: var(--abstand-1);
    padding: 0 0.4em;
    border: var(--rahmen) solid var(--bogen-linie);
    border-radius: var(--ecke-1);
    font-size: var(--text-klein);
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1);
  }
</style>
