<script lang="ts">
  // Wahlen, die Volk, Klasse oder Skill offen lassen (0.6.2), etwa ein
  // Vorteil auf eine Probe nach Wahl.
  import Auswahl from "../../design/Auswahl.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { erlaubtAus, freieWahlen, freiname, nimmFrei, waehleFrei, wahltitel } from "../../lib/bogen";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { gruppenname } from "../../lib/regelwerk";

  let { blatt, arten }: { blatt: Bogenblatt; arten: string[] } = $props();
  const VORSATZ: Record<string, string> = { punkte: "wahlpunkte:" };
  const vorsatz = (art: string) => VORSATZ[art] ?? `${art}:`;
  const LISTE: Record<string, (e: { liste: string; gruppe?: string }) => boolean> = {
    vorteil: (e) => e.liste === "probe",
    punkte: (e) => e.liste === "probengruppe",
    kampfwert: (e) => e.liste === "wert" && e.gruppe === "kampfwert",
  };
  const moeglich = (art: string, nur?: string[]) => [
    { wert: "", anzeige: "Aussuchen …" },
    ...buch.eintraege.filter((e) => (LISTE[art] ?? ((x) => x.liste === "grundwert"))(e) && erlaubtAus(nur, e)).map((e) => ({ wert: e.id, anzeige: art === "vorteil" ? `${e.name} (${gruppenname(e.gruppe, buch.finde)})` : e.name })),
  ];
  /** Ein Teil der Wahlen kann auf Gruppen beschränkt sein: Sind die freien vergeben, bleiben nur diese (0.6.21). */
  function aus(w: { id: string; nur?: string[]; teils?: [string[], number] }): string[] | undefined {
    if (!w.teils || !blatt.bogen) return w.nur;
    const [nur, frei] = w.teils;
    const daneben = freieWahlen(blatt.bogen, vorsatz(w.id)).filter((f) => { const e = buch.finde(f.welches); return e && !erlaubtAus(nur, e); }).length;
    return daneben >= frei ? nur : undefined;
  }
  const wahlen = $derived((blatt.rechnung?.wahlen ?? []).filter((w) => arten.includes(w.id)));
  let wert = $state<Record<string, string>>({});
  async function nimm(art: string) {
    const was = wert[art];
    if (!was) return;
    wert[art] = "";
    await blatt.aendere((b) => waehleFrei(b, vorsatz(art) + was), freiname(vorsatz(art) + was, buch.finde));
  }
</script>

{#each wahlen as w (w.id)}
  <section aria-label={wahltitel(w.id)}>
    <h3>{wahltitel(w.id)}</h3>
    <p>
      {w.hat === 1 ? "Du darfst eines aussuchen." : `Du darfst ${w.hat} aussuchen.`}
      <span class="leise">{w.hat > w.ausgegeben ? `Noch ${w.hat - w.ausgegeben} frei.` : w.hat < w.ausgegeben ? `Das sind ${w.ausgegeben - w.hat} zu viel.` : "Alles vergeben."}</span>
      {#if w.hat > w.ausgegeben && aus(w)?.length}<span class="leise">Nur aus {aus(w)!.map((g) => gruppenname(g, buch.finde)).join(" oder ")}.</span>{/if}
    </p>
    <ul>
      {#each blatt.bogen ? freieWahlen(blatt.bogen, vorsatz(w.id)) : [] as f, i (i)}
        <li>
          {freiname(f.was, buch.finde)}{f.level ? ` (Level ${f.level})` : ""}
          <Knopf art="still" aria-label={`${freiname(f.was, buch.finde)} zurücknehmen`} onclick={() => blatt.aendere((b) => nimmFrei(b, f.was, f.level), `${freiname(f.was, buch.finde)} zurückgenommen`)}>Zurücknehmen</Knopf>
        </li>
      {/each}
    </ul>
    {#if w.hat > w.ausgegeben}
      <Auswahl beschriftung={`${wahltitel(w.id)} aussuchen`} bind:wert={() => wert[w.id] ?? "", (x) => ((wert[w.id] = x), void nimm(w.id))} moeglichkeiten={moeglich(w.id, aus(w))} />
    {/if}
  </section>
{/each}

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    max-width: 34rem;
  }
  h3,
  p {
    margin: 0;
  }
  h3 {
    font-size: var(--text-gross);
  }
  ul {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-2);
    border-bottom: var(--rahmen) solid var(--rand);
  }
</style>
