<script lang="ts">
  // Mit wem ein Ordner der Lese-Ecke geteilt ist (0.6.5), nur für die
  // Spielleitung. Sagt gleich, was dabei geheim bleibt, und bietet an, es
  // freizugeben; von selbst wird nichts sichtbar.
  import Knopf from "../design/Knopf.svelte";
  import { freigabeliste, ladeFreigabeliste } from "../lib/freigaben.svelte";
  import { fehlertext, setzeSichten, type Kurz, type Leseordner, type Teilen } from "../lib/kern";
  import { ladeLeseecke } from "../lib/leseecke.svelte";
  import { bekommen, dazu, istGeteilt, nochGeheim } from "../lib/teilen";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich, ordner, artikel, onteilen }: { bereich: string; ordner: Leseordner; artikel: Kurz[]; onteilen: (t: Teilen | null) => void } = $props();
  const z = holeZustand();
  $effect(() => void ladeFreigabeliste());

  const t = $derived<Teilen>(ordner.teilen ?? {});
  const spieler = $derived(freigabeliste.spieler.filter((s) => !s.leitung));
  const geheim = $derived(nochGeheim(t, artikel, spieler));
  const betroffen = $derived(artikel.filter((a) => geheim.some((g) => g.artikel.some((x) => x.kennung === a.kennung))));
  const setze = (n: Partial<Teilen>) => onteilen({ ...$state.snapshot(t), ...n });
  function schalte(art: "spieler" | "gruppen", k: string, an: boolean) {
    const ohne = (t[art] ?? []).filter((x) => x !== k);
    setze({ [art]: an ? [...ohne, k] : ohne });
  }

  let arbeitet = $state(false);
  async function gibFrei() {
    const neu = betroffen.map((a): [string, ReturnType<typeof dazu>] => [a.kennung, dazu(a, t)]);
    const n = neu.length === 1 ? `„${betroffen[0].titel}“` : `${neu.length} Artikel`;
    arbeitet = true;
    try {
      const alt = await setzeSichten(bereich, neu);
      const nach = () => void ladeLeseecke(bereich).catch(() => {});
      z.verlauf.merke({
        name: `Freigabe für ${n} gesetzt`,
        zurueck: async () => (await setzeSichten(bereich, alt), nach()),
        wieder: async () => (await setzeSichten(bereich, neu), nach()),
      });
      z.melde(`${n} ${neu.length === 1 ? "ist" : "sind"} jetzt freigegeben. Geheime Absätze darin bleiben geheim. Strg+Z nimmt es zurück.`);
      nach();
    } catch (e) {
      z.melde(fehlertext(e), null, "fehler");
    } finally {
      arbeitet = false;
    }
  }
</script>

<section aria-label={`„${ordner.name}“ teilen`}>
  <p class="leise klein">Wer ihn bekommt, findet ihn in seiner Lese-Ecke unter „Von der Spielleitung“ und kann ihn nur lesen. Teilen macht nichts Geheimes sichtbar. Deine Notizen, Spitznamen und Unterordner gehen nicht mit.</p>
  <div class="wer">
    <label><input type="checkbox" checked={!!t.alle} onchange={(e) => setze({ alle: e.currentTarget.checked })} /> Alle Spieler</label>
    {#each spieler as s (s.kennung)}
      <label><input type="checkbox" disabled={!!t.alle} checked={!!t.alle || !!t.spieler?.includes(s.kennung)} onchange={(e) => schalte("spieler", s.kennung, e.currentTarget.checked)} /> {s.name}</label>
    {/each}
    {#each freigabeliste.gruppen as g (g.kennung)}
      <label><input type="checkbox" disabled={!!t.alle} checked={!!t.alle || !!t.gruppen?.includes(g.kennung)} onchange={(e) => schalte("gruppen", g.kennung, e.currentTarget.checked)} /> Gruppe {g.name}</label>
    {/each}
  </div>
  {#if freigabeliste.geladen && !spieler.length}<p class="leise klein">Noch hat kein Spieler ein Konto. Der Ordner kommt an, sobald es eines gibt.</p>{/if}
  <label class="name">Name bei den Spielern
    <input value={t.name ?? ""} maxlength="80" placeholder={ordner.name} onchange={(e) => setze({ name: e.currentTarget.value.trim() })} />
  </label>
  {#if istGeteilt(t)}
    {#each geheim as g (g.name)}
      <p class="klein">{g.artikel.length === 1 ? "1 Artikel ist" : `${g.artikel.length} Artikel sind`} für {g.name} noch geheim: {g.artikel.slice(0, 6).map((a) => a.titel).join(", ")}{g.artikel.length > 6 ? " …" : ""}</p>
    {/each}
    {#if betroffen.length}
      <p class="klein">Wer sie nicht sehen darf, erfährt nichts von ihnen. Sie erscheinen von selbst, sobald du sie freigibst.</p>
      <div><Knopf art="neben" disabled={arbeitet} onclick={gibFrei}>{betroffen.length === 1 ? "Diesen Artikel" : `Diese ${betroffen.length} Artikel`} für {t.alle ? "alle Spieler" : "die Gewählten"} freigeben</Knopf></div>
    {:else if artikel.length && bekommen(t, spieler).length}
      <p class="leise klein">Alle Artikel darin sind für sie sichtbar.</p>
    {/if}
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
  }
  p {
    margin: 0;
  }
  .wer {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-4);
  }
  .name {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  .name input {
    flex: 1;
    max-width: 24rem;
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
