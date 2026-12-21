<script lang="ts">
  // Tastenkürzel ansehen und ändern. „Ändern“ wartet auf den nächsten
  // Tastendruck; Esc bricht ab. Jede Seite kann eine eigene Taste bekommen,
  // zum Beispiel eine F-Taste.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { alleSeiten } from "../lib/seiten";
  import { BEFEHLE, belegtVon, mitTaste, pruefeTaste, SCHREIBBEFEHLE, seitenbefehl, tasteAus, tasteFuer, type Befehl } from "../lib/tasten";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const allgemein = $derived([...BEFEHLE, ...alleSeiten(z.bereiche).map((s) => seitenbefehl(s.seite, s.titel))]);
  const befehle = $derived<Befehl[]>([...allgemein, ...SCHREIBBEFEHLE]);
  const gruppen = $derived(
    (["Schreiben", "Bearbeiten", "Tabs", "Ansicht", "Seiten"] as const).map((name) => ({ name, befehle: befehle.filter((b) => b.gruppe === name) })),
  );

  /** Der Befehl, der gerade auf einen Tastendruck wartet. */
  let wartet = $state<string | null>(null);
  let hinweis = $state<string | null>(null);

  function beginne(befehl: Befehl) {
    wartet = befehl.id;
    hinweis = null;
    z.nimmtTasteAuf = true;
  }

  function beende() {
    wartet = null;
    z.nimmtTasteAuf = false;
  }

  function setze(befehl: Befehl, taste: string) {
    hinweis = null;
    return z.speichereKuerzel(mitTaste(z.kuerzel, befehl, taste));
  }

  function taste(ereignis: KeyboardEvent) {
    const befehl = befehle.find((b) => b.id === wartet);
    if (!befehl) return;
    ereignis.preventDefault();
    ereignis.stopPropagation();
    if (ereignis.key === "Escape") return beende();
    const gedrueckt = tasteAus(ereignis);
    if (!gedrueckt) return;
    const grund = pruefeTaste(gedrueckt);
    // Schreibkürzel gelten nur im Editor und dürfen dieselbe Taste haben wie ein
    // allgemeines Kürzel (Strg+B); untereinander müssen sie verschieden sein.
    const anderer = belegtVon(gedrueckt, befehl.id, befehl.gruppe === "Schreiben" ? SCHREIBBEFEHLE : allgemein, z.kuerzel);
    if (grund) {
      hinweis = grund;
    } else if (anderer) {
      hinweis = `${gedrueckt} ist schon für „${anderer.name}“ vergeben.`;
    } else {
      beende();
      setze(befehl, gedrueckt);
    }
  }

  $effect(() => {
    if (!wartet) return;
    window.addEventListener("keydown", taste, true);
    return () => window.removeEventListener("keydown", taste, true);
  });
  // Wird die Karte geschlossen, während sie wartet, gibt sie die Tasten frei.
  $effect(() => () => {
    z.nimmtTasteAuf = false;
  });
</script>

<Karte titel="Tastenkürzel">
  <p class="leise">
    Jeder Befehl kann eine eigene Taste bekommen: Strg oder Alt mit einer weiteren Taste, oder eine F-Taste. Unter „Seiten“
    legst du fest, welche Taste welche Seite öffnet.
  </p>
  {#if hinweis}
    <Hinweis art="warnung">{hinweis}</Hinweis>
  {/if}
  {#if z.meldung}
    <Hinweis art="fehler">{z.meldung}</Hinweis>
  {/if}

  {#each gruppen as gruppe (gruppe.name)}
    <section aria-label={gruppe.name}>
      <h3>{gruppe.name}</h3>
      {#if gruppe.name === "Schreiben"}<p class="leise klein">Gilt nur beim Schreiben im Editor und geht dort den übrigen Kürzeln vor.</p>{/if}
      <ul>
        {#each gruppe.befehle as befehl (befehl.id)}
          {@const aktuell = tasteFuer(befehl, z.kuerzel)}
          <li data-testid={`kuerzel-${befehl.id}`}>
            <span class="name">{befehl.name}</span>
            {#if wartet === befehl.id}
              <span class="wartet" role="status">Drücke jetzt die Taste … (Esc bricht ab)</span>
              <Knopf art="still" onclick={beende}>Abbrechen</Knopf>
            {:else}
              {#if aktuell}<kbd>{aktuell}</kbd>{:else}<span class="leise klein">keine Taste</span>{/if}
              <Knopf art="still" aria-label={`Taste für „${befehl.name}“ ändern`} onclick={() => beginne(befehl)}>Ändern</Knopf>
              {#if aktuell}
                <Knopf art="still" aria-label={`Taste für „${befehl.name}“ entfernen`} onclick={() => setze(befehl, "")}>Entfernen</Knopf>
              {/if}
              {#if aktuell !== befehl.vorgabe}
                <Knopf art="still" aria-label={`Taste für „${befehl.name}“ zurücksetzen`} onclick={() => setze(befehl, befehl.vorgabe)}>
                  Zurücksetzen
                </Knopf>
              {/if}
            {/if}
          </li>
        {/each}
      </ul>
    </section>
  {/each}
</Karte>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1) var(--abstand-2);
    padding: var(--abstand-1) var(--abstand-3);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
  }
  .name {
    flex: 1 1 12rem;
  }
  kbd {
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    font-family: var(--schrift-code);
    font-size: var(--text-klein);
    white-space: nowrap;
  }
  .wartet {
    color: var(--akzent-text);
  }
</style>
