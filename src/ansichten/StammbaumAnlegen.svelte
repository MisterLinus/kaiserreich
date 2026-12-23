<script lang="ts">
  // Legt einen neuen Stammbaum an: Titel und Standardrahmen. Aus einer
  // Familie heraus stehen ihre Mitglieder zum Start darin.
  import { untrack } from "svelte";
  import { dialogfokus } from "../design/dialogfokus";
  import Knopf from "../design/Knopf.svelte";
  import { fehlertext, legeStammbaumAn } from "../lib/kern";
  import { STANDARDRAHMEN } from "../lib/rahmen";
  import Rahmenwahl from "./Rahmenwahl.svelte";
  import Rueckfrage from "./Rueckfrage.svelte";

  let {
    bereich,
    familie = null,
    vorschlag = "",
    onfertig,
    onabbrechen,
  }: {
    bereich: string;
    familie?: string | null;
    vorschlag?: string;
    onfertig: (kennung: string) => void;
    onabbrechen: () => void;
  } = $props();

  let titel = $state(untrack(() => vorschlag));
  let rahmen = $state(STANDARDRAHMEN);
  let fehler = $state<string | null>(null);
  let arbeitet = $state(false);
  let verwerfen = $state(false);
  /** Was schon eingegeben ist, geht nicht ohne Nachfrage verloren. */
  function schliesse() {
    if (arbeitet) return;
    if (titel.trim() !== vorschlag.trim() || rahmen !== STANDARDRAHMEN) verwerfen = true;
    else onabbrechen();
  }

  async function anlegen(e: SubmitEvent) {
    e.preventDefault();
    if (!titel.trim() || arbeitet) return;
    arbeitet = true;
    try {
      onfertig(await legeStammbaumAn(bereich, titel.trim(), rahmen, familie));
    } catch (f) {
      fehler = fehlertext(f);
    } finally {
      arbeitet = false;
    }
  }
</script>

<div class="hintergrund" use:dialogfokus={schliesse}>
  <div class="fenster" role="dialog" aria-modal="true" aria-labelledby="baum-neu-titel">
    <form onsubmit={anlegen}>
      <h2 id="baum-neu-titel">Neuer Stammbaum</h2>
      {#if familie}<p class="leise">Die Mitglieder der Familie stehen zum Start im Baum, noch ohne Linien.</p>{/if}
      <label class="zeile" data-zuerst>
        <span>Titel</span>
        <input bind:value={titel} />
      </label>
      <Rahmenwahl beschriftung="Standardrahmen für diesen Baum" wert={rahmen} onwahl={(r) => r && (rahmen = r)} />
      <p class="leise klein">Später lässt sich der Rahmen je Person ändern.</p>
      {#if fehler}<p class="fehler" role="alert">{fehler}</p>{/if}
      <div class="knoepfe">
        <Knopf art="still" onclick={schliesse}>Abbrechen</Knopf>
        <Knopf art="haupt" type="submit" disabled={!titel.trim() || arbeitet}>Anlegen</Knopf>
      </div>
    </form>
  </div>
</div>

{#if verwerfen}
  <Rueckfrage
    titel="Eingaben verwerfen?"
    text="Der neue Stammbaum ist noch nicht angelegt."
    knopf="Verwerfen"
    nein="Weiter bearbeiten"
    gefahr
    onja={onabbrechen}
    onnein={() => (verwerfen = false)}
  />
{/if}

<style>
  .hintergrund {
    position: fixed;
    inset: var(--testband) 0 0 0;
    z-index: 50;
    display: grid;
    place-items: center;
    padding: var(--abstand-4);
    background: color-mix(in srgb, var(--flaeche-0) 60%, transparent);
  }
  .fenster {
    width: min(42rem, 100%);
    max-height: 100%;
    overflow: auto;
    padding: var(--abstand-5);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  form {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  h2 {
    margin: 0;
    font-family: var(--schrift-titel);
  }
  p {
    margin: 0;
  }
  .zeile {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .zeile span {
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  input {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .knoepfe {
    display: flex;
    gap: var(--abstand-2);
    justify-content: flex-end;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
  .fehler {
    color: var(--warnung);
  }
</style>
