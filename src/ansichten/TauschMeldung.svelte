<script lang="ts">
  // Beim Start: Kam ein Tausch nicht zu Ende (etwa ein Stromausfall mitten
  // im Zurückspielen einer Sicherung), fragt die App, was geschehen soll.
  // Sie tut nie selbst etwas, erst nach deiner Wahl.
  import { dialogfokus } from "../design/dialogfokus";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { fehlertext, ladeOffeneTausche, loeseTausch, type OffenerTausch } from "../lib/kern";

  let offen = $state<OffenerTausch[]>([]);
  let fehler = $state<string | null>(null);
  let arbeitet = $state(false);
  let erledigt = $state<string | null>(null);

  $effect(() => {
    Promise.resolve(ladeOffeneTausche())
      .then((liste) => (offen = liste ?? []))
      .catch(() => {});
  });

  const erster = $derived(offen[0] ?? null);

  async function loese(zurueck: boolean) {
    if (!erster || arbeitet) return;
    arbeitet = true;
    fehler = null;
    try {
      offen = await loeseTausch(erster.id, zurueck);
      erledigt = zurueck ? "Der vorige Stand ist wieder da." : "Der Tausch ist zu Ende geführt.";
    } catch (e) {
      fehler = fehlertext(e);
    } finally {
      arbeitet = false;
    }
  }
</script>

{#if erster}
  <!-- Hier muss gewählt werden: Esc schließt die Frage nicht. -->
  <div class="schleier" data-obenauf use:dialogfokus={() => {}}>
    <div class="fenster" role="alertdialog" aria-modal="true" aria-labelledby="tausch-titel" data-testid="tausch-meldung">
      <h2 id="tausch-titel">Unvollständiger Tausch gefunden</h2>
      <p>
        Beim letzten Mal wurde das Einspielen oder Zurückspielen von Daten unterbrochen, etwa durch einen Stromausfall. Ein Teil der Dateien ist schon
        ausgetauscht, ein Teil noch nicht. Bitte wähle, wie es weitergeht.
      </p>
      <ul class="klein">
        <li>{erster.verdraengt} Dateien des vorigen Stands liegen beiseite.</li>
        {#if erster.ausstehend > 0}<li>{erster.ausstehend} neue Dateien sind noch nicht an ihrem Platz.</li>{/if}
      </ul>
      {#if !erster.fortsetzbar}
        <p class="leise klein">Dieser Tausch stammt aus einer älteren Fassung der App. Er lässt sich nur zurückholen, nicht zu Ende führen.</p>
      {/if}
      {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
      <div class="reihe">
        <Knopf art="haupt" disabled={arbeitet} onclick={() => loese(true)}>Vorigen Stand zurückholen</Knopf>
        {#if erster.fortsetzbar}
          <Knopf art="neben" disabled={arbeitet} onclick={() => loese(false)}>Zu Ende führen</Knopf>
        {/if}
      </div>
    </div>
  </div>
{:else if erledigt}
  <div class="schleier" data-obenauf use:dialogfokus={() => (erledigt = null)}>
    <div class="fenster" role="dialog" aria-modal="true" aria-label="Tausch erledigt">
      <Hinweis art="erfolg">{erledigt} Starte die App bitte einmal neu, damit alles frisch eingelesen wird.</Hinweis>
      <div class="reihe"><Knopf onclick={() => (erledigt = null)}>Schließen</Knopf></div>
    </div>
  </div>
{/if}

<style>
  .schleier {
    position: fixed;
    inset: var(--testband) 0 0 0;
    z-index: 60;
    display: grid;
    place-items: center;
    background: color-mix(in srgb, black 45%, transparent);
  }
  .fenster {
    max-width: 34rem;
    margin: var(--abstand-3);
    padding: var(--abstand-4);
    border-radius: var(--ecke-2);
    border: var(--rahmen) solid var(--rand);
    background: var(--flaeche-1);
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  h2 {
    margin: 0;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
</style>
