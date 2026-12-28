<script lang="ts">
  // Die Testansicht (0.4.5, E-043): Die Spielleitung sieht neue Ideen an
  // Beispieldaten, hält fest, was ihr auffällt, und entscheidet. Übernommen
  // wird nichts von selbst.
  import BausteineKarte from "../ansichten/BausteineKarte.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { fehlertext, ladeVersuche, speichereVersuch, type Versuch, type Versuche } from "../lib/kern";
  import type { Namensfassung } from "../lib/historik";
  import { beispielbaum, ENTSCHEIDUNGEN, VERSUCHE, versuchAlsText, type Versuchsplan } from "../lib/versuche";
  import { holeZustand } from "../lib/zustand.svelte";
  import Historikseite from "./Historikseite.svelte";

  const z = holeZustand();
  const beispiel = beispielbaum();
  let stand = $state<Versuche | null>(null);
  let fehler = $state<string | null>(null);

  $effect(() => {
    if (!z.darfVerwalten) return;
    ladeVersuche()
      .then((v) => (stand = v))
      .catch((f) => (fehler = fehlertext(f)));
  });

  const von = (plan: Versuchsplan): Versuch => stand?.[plan.id] ?? {};
  const fassungVon = (plan: Versuchsplan) => plan.fassungen.find((f) => f.id === von(plan).fassung) ?? plan.fassungen[0];

  async function halteFest(plan: Versuchsplan, felder: Partial<Versuch>) {
    const neu = { ...$state.snapshot(von(plan)), ...felder } as Versuch;
    stand = { ...stand, [plan.id]: neu };
    try {
      await speichereVersuch(plan.id, neu);
    } catch (f) {
      z.melde(`Das ließ sich nicht speichern: ${fehlertext(f)}`, null, "fehler");
    }
  }

  async function kopiere(plan: Versuchsplan) {
    try {
      await navigator.clipboard.writeText(versuchAlsText(plan, von(plan)));
      z.melde("Als Text kopiert. Du kannst ihn Claude schicken.");
    } catch {
      z.melde("Der Text ließ sich nicht kopieren.", null, "fehler");
    }
  }
</script>

<h1>Testansicht</h1>
{#if !z.darfVerwalten}
  <Hinweis art="warnung">Die Testansicht gibt es nur für die Spielleitung.</Hinweis>
{:else}
  <p class="leise">Neue Ideen an erfundenen Beispieldaten. Dein Wiki bleibt unberührt, und nichts wird von selbst übernommen.</p>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#if stand}
    {#each VERSUCHE as plan (plan.id)}
      {@const fassung = fassungVon(plan)}
      <Karte titel={plan.titel}>
        <p><strong>{plan.frage}</strong></p>
        <div class="reihe" role="group" aria-label="Fassung">
          {#each plan.fassungen as f (f.id)}
            <Knopf art={f.id === fassung.id ? "haupt" : "neben"} aria-pressed={f.id === fassung.id} onclick={() => void halteFest(plan, { fassung: f.id })}>{f.name}</Knopf>
          {/each}
        </div>
        <p class="leise">{fassung.text}</p>
        {#if plan.id === "namen-kurzer-balken"}
          <Historikseite bereich="testansicht" kennung={plan.id} probe={beispiel} fassung={fassung.id as Namensfassung} />
        {/if}
        <label class="spalte">
          <span>Was fällt dir auf?</span>
          <textarea rows="3" maxlength="4000" value={von(plan).beobachtung ?? ""} onchange={(e) => void halteFest(plan, { beobachtung: e.currentTarget.value })}></textarea>
        </label>
        <div class="reihe" role="group" aria-label="Entscheidung">
          {#each ENTSCHEIDUNGEN as x (x.wert)}
            {@const an = von(plan).entscheidung === x.wert}
            <Knopf art={an ? "haupt" : "neben"} aria-pressed={an} onclick={() => void halteFest(plan, { entscheidung: an ? null : x.wert })}>{x.name}</Knopf>
          {/each}
          <Knopf art="still" onclick={() => void kopiere(plan)}>Als Text kopieren</Knopf>
        </div>
      </Karte>
    {/each}
  {/if}
  <BausteineKarte />
{/if}

<style>
  h1,
  p {
    margin: 0;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .spalte {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  textarea {
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    resize: vertical;
  }
</style>
