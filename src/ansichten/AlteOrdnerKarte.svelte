<script lang="ts">
  // 0.5.2: Ordner mit Artikeln, die kein Arbeitsbereich zeigt. Sie blieben
  // früher liegen, wenn ein PC umbenannte, während ein anderer schrieb. Erst
  // die Vorschau, dann übernimmt ein Klick sie in einen Arbeitsbereich.
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { fehlertext, ladeAlteOrdner, pruefeAltenOrdner, uebernimmAltenOrdner, type AlterOrdner, type Ordneruebernahme } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const ziele = $derived(z.bereiche.filter((b) => b.id).map((b) => ({ wert: b.id!, anzeige: b.name })));

  let ordner = $state<AlterOrdner[]>([]);
  let gewaehlt = $state<Record<string, string>>({});
  let vorschau = $state<{ ordner: string; bereich: string; was: Ordneruebernahme } | null>(null);
  let fertig = $state<string | null>(null);
  let fehler = $state<string | null>(null);
  let beschaeftigt = $state(false);

  async function lade() {
    ordner = (await ladeAlteOrdner()) ?? [];
    for (const o of ordner) gewaehlt[o.ordner] ??= o.vorschlag ?? "";
  }

  $effect(() => {
    lade().catch((e) => (fehler = fehlertext(e)));
  });

  async function tu(arbeit: () => Promise<void>) {
    fehler = null;
    beschaeftigt = true;
    try {
      await arbeit();
    } catch (e) {
      fehler = fehlertext(e);
    } finally {
      beschaeftigt = false;
    }
  }

  const pruefe = (o: AlterOrdner) =>
    tu(async () => {
      const bereich = gewaehlt[o.ordner];
      vorschau = { ordner: o.ordner, bereich, was: await pruefeAltenOrdner(o.ordner, bereich) };
    });

  const uebernimm = (v: { ordner: string; bereich: string }) =>
    tu(async () => {
      await uebernimmAltenOrdner(v.ordner, v.bereich);
      fertig = `„${v.ordner}“ ist übernommen.`;
      vorschau = null;
      await lade();
    });

  const zeilen = (u: Ordneruebernahme) =>
    [
      [u.neu, "neue Artikel kommen hinzu"],
      [u.neuer, "Artikel sind im alten Ordner neuer und gelten dann"],
      [u.aelter, "Artikel sind im Arbeitsbereich neuer und bleiben"],
      [u.gleich, "Artikel sind gleich"],
      [u.andere, "andere Dateien kommen hinzu"],
    ].filter(([zahl]) => zahl) as [number, string][];
</script>

{#if ordner.length > 0 || fertig || fehler}
  <Karte titel="Alte Ordner">
    {#if ordner.length > 0}
      <p class="leise klein">
        In diesen Ordnern liegen Artikel, die zu keinem Arbeitsbereich mehr gehören, meist nach einem Umbenennen auf einem anderen PC. Wähle, wohin sie
        sollen. Vorher legt die App eine Sicherung an.
      </p>
      <ul data-testid="alte-ordner">
        {#each ordner as o (o.ordner)}
          <li>
            <div class="zeile">
              <strong>{o.ordner}</strong>
              <span class="leise klein">{o.artikel === 1 ? "ein Artikel" : `${o.artikel} Artikel`}</span>
              <span class="platz"></span>
              <Auswahl
                nebenbei
                beschriftung="Arbeitsbereich"
                bind:wert={gewaehlt[o.ordner]}
                moeglichkeiten={[{ wert: "", anzeige: "Bitte wählen" }, ...ziele]}
                onchange={() => (vorschau = null)}
              />
              <Knopf art="still" onclick={() => pruefe(o)} disabled={beschaeftigt || !gewaehlt[o.ordner]}>Vorschau</Knopf>
            </div>
            {#if vorschau?.ordner === o.ordner}
              {@const v = vorschau}
              <ul class="klein" data-testid="alter-ordner-vorschau">
                {#each zeilen(v.was) as [zahl, text] (text)}<li>{zahl}: {text}</li>{/each}
              </ul>
              {#if v.was.neuer + v.was.aelter > 0}
                <p class="leise klein">Die ältere Fassung liegt danach unter „Ältere Fassungen von deinen Geräten“. Es gilt die engere Sichtbarkeit beider.</p>
              {/if}
              <Knopf onclick={() => uebernimm(v)} disabled={beschaeftigt}>Übernehmen</Knopf>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
    {#if fertig}<Hinweis>{fertig}</Hinweis>{/if}
    {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  </Karte>
{/if}

<style>
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2);
  }
  .platz {
    flex: 1;
  }
</style>
