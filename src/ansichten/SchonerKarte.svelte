<script lang="ts">
  // Einstellungen des Bildschirmschoners und seine eigenen Bilder.
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import EffektEditor from "./EffektEditor.svelte";
  import { fehlertext, fuegeSchonerBilderHinzu, type Schonereinstellung } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const e = $derived(z.schoner?.einstellung);
  const eigene = $derived(z.schoner?.eigene ?? []);

  const MINUTEN = [1, 5, 10, 15, 30, 60].map((wert) => ({ wert, anzeige: wert === 1 ? "1 Minute" : `${wert} Minuten` }));
  const QUELLEN = [
    { wert: "hauptmenue", anzeige: "Hintergründe des Hauptmenüs" },
    { wert: "eigene", anzeige: "Eigene Bilder" },
  ];
  const mitWert = (wert: number) =>
    MINUTEN.some((m) => m.wert === wert) ? MINUTEN : [...MINUTEN, { wert, anzeige: `${wert} Minuten` }].sort((a, b) => a.wert - b.wert);

  /** Das Bild, dessen Effekte gerade eingerichtet werden. */
  let effektbild = $state<string | null>(null);
  const bearbeitet = $derived(eigene.find((b) => b.pfad === effektbild) ?? null);
  let meldung = $state<{ art: "erfolg" | "fehler"; text: string } | null>(null);
  const aendere = (neu: Partial<Schonereinstellung>) => e && z.speichereSchoner({ ...e, ...neu });
  const dateiname = (pfad: string) => pfad.split(/[\\/]/).pop() ?? pfad;

  async function hinzufuegen() {
    try {
      const vorher = eigene.length;
      z.schoner = await fuegeSchonerBilderHinzu();
      const neu = (z.schoner?.eigene.length ?? 0) - vorher;
      meldung = neu > 0 ? { art: "erfolg", text: neu === 1 ? "Ein Bild ist dazugekommen." : `${neu} Bilder sind dazugekommen.` } : null;
    } catch (fehler) {
      meldung = { art: "fehler", text: fehlertext(fehler) };
    }
  }

  async function entferne(pfad: string) {
    try {
      await z.loescheBild(pfad, "schoner");
      meldung = { art: "erfolg", text: `„${dateiname(pfad)}“ liegt jetzt im Papierkorb.` };
    } catch (fehler) {
      meldung = { art: "fehler", text: fehlertext(fehler) };
    }
  }
</script>

<Karte titel="Bildschirmschoner">
  {#if e}
    <p class="leise">
      Rührst du eine Weile weder Maus noch Tastatur, zeigt Kaiserreich Bilder im Wechsel, ohne Ton. Sie wechseln im selben Takt wie die
      Hintergründe des Hauptmenüs. Die erste Bewegung oder Taste beendet den Bildschirmschoner.
    </p>
    <Schalter beschriftung="Bildschirmschoner einschalten" an={e.an} onchange={(an) => aendere({ an })} />
    <Auswahl
      beschriftung="Erscheint nach"
      wert={e.minuten}
      moeglichkeiten={mitWert(e.minuten)}
      onchange={(ereignis) => aendere({ minuten: Number(ereignis.currentTarget.value) })}
    />
    <Auswahl
      beschriftung="Zeigt"
      wert={e.quelle}
      moeglichkeiten={QUELLEN}
      onchange={(ereignis) => aendere({ quelle: ereignis.currentTarget.value as Schonereinstellung["quelle"] })}
    />
    <Schalter beschriftung="Bewegte Effekte im Bildschirmschoner" an={e.effekte !== false} onchange={(an) => aendere({ effekte: an })} />
    {#if e.quelle === "eigene" && eigene.length === 0}
      <p class="leise klein">Solange du keine eigenen Bilder hinterlegt hast, zeigt er die Hintergründe des Hauptmenüs.</p>
    {/if}

    <h3>Eigene Bilder</h3>
    {#if eigene.length === 0}
      <p class="leise" data-testid="schoner-bilder">Noch keine eigenen Bilder.</p>
    {:else}
      <ul data-testid="schoner-bilder">
        {#each eigene as bild (bild.pfad)}
          <li>
            <span>{dateiname(bild.pfad)}</span>
            <span class="knoepfe">
              {#if bild.art === "bild"}
                <Knopf art="still" aria-label={`Effekte für ${dateiname(bild.pfad)} einrichten`} onclick={() => (effektbild = bild.pfad)}>
                  {(bild.effekte?.length ?? 0) > 0 ? `Effekte (${bild.effekte?.length})` : "Effekte …"}
                </Knopf>
              {/if}
              <Knopf art="still" aria-label={`${dateiname(bild.pfad)} entfernen`} onclick={() => entferne(bild.pfad)}>Entfernen</Knopf>
            </span>
          </li>
        {/each}
      </ul>
    {/if}
    {#if bearbeitet}
      <EffektEditor bild={bearbeitet} onschliessen={() => (effektbild = null)} />
    {/if}
    <p class="leise klein">Bilder und Videos werden in den Ordner „bildschirmschoner“ des Datenordners kopiert; die Ursprungsdateien bleiben, wo sie sind.</p>
    <div class="reihe">
      <Knopf onclick={hinzufuegen}>Bilder oder Videos hinzufügen …</Knopf>
      <Knopf art="still" onclick={() => (z.schonerAktiv = true)}>Jetzt ansehen</Knopf>
    </div>
  {:else}
    <p class="leise">Die Einstellungen des Bildschirmschoners ließen sich nicht laden.</p>
  {/if}
  {#if meldung}
    <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
  {/if}
</Karte>

<style>
  h3 {
    margin: var(--abstand-2) 0 0;
    font-size: var(--text-normal);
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
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-3);
    padding: 0 var(--abstand-3);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
    overflow-wrap: anywhere;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .knoepfe {
    display: flex;
    gap: var(--abstand-2);
  }
</style>
