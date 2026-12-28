<script lang="ts">
  // Eigene Formeln (0.6.11): Faktor mal Wert und feste Zahlen, mehr nicht. Die
  // Formel gilt statt der Rechnung der Regeln und nennt sich überall selbst.
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { formelquellen, formelziele, nimmFormel, schalteFormel, setzeFormel, zielname } from "../../lib/formeln";
  import type { Bogenformel, Regelglied } from "../../lib/kern";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { formelsatz } from "../../lib/regelwerk";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Formel from "../regeln/Formel.svelte";

  let { blatt }: { blatt: Bogenblatt } = $props();
  const z = holeZustand();
  const b = $derived(blatt.bogen!);
  const r = $derived(blatt.rechnung);
  const alle = $derived((b.formeln ?? []).filter((f) => f.glieder?.length));
  const ziele = $derived(r ? formelziele(b, r, buch.finde) : []);
  const gruppen = $derived([...new Set(ziele.map((x) => x.gruppe))]);
  const quellen = $derived(formelquellen(buch.eintraege));
  const name = (f: Bogenformel) => zielname(f.ziel, b, r, buch.finde);
  const fehler = (f: Bogenformel) => r?.formelfehler?.find((x) => x.id === f.id)?.text;
  const ergebnis = (f: Bogenformel) => r?.werte.find((w) => w.id === f.ziel)?.zahl ?? r?.eigene?.find((w) => w.id === f.ziel)?.zahl;

  let offen = $state<{ id?: string; ziel: string; grund: string; glieder: Regelglied[] } | null>(null);
  const belegt = $derived(!!offen && alle.some((f) => f.ziel === offen!.ziel && f.id !== offen!.id));
  const bereit = $derived(!!offen?.ziel && !!offen.grund.trim() && offen.glieder.length > 0 && !belegt);
  const beginne = (f?: Bogenformel) => (offen = f ? { id: f.id, ziel: f.ziel ?? "", grund: f.grund ?? "", glieder: structuredClone($state.snapshot(f.glieder ?? [])) } : { ziel: "", grund: "", glieder: [{ faktor: 1 }] });
  async function sichere(e: SubmitEvent) {
    e.preventDefault();
    if (!offen || !bereit) return;
    const s = $state.snapshot(offen);
    if (await blatt.aendere((x) => setzeFormel(x, s, z.darfRegeln ? "spielleitung" : ""), `Eigene Formel „${s.grund.trim()}“ ${s.id ? "geändert" : "eingetragen"}`)) offen = null;
  }
</script>

<h3>Eigene Formeln</h3>
{#each alle as f (f.id)}
  <article class:aus={f.ruht}>
    <div class="was">
      <strong>{name(f)}</strong>{#if f.ruht}<span class="leise"> (ausgeschaltet)</span>{/if}
      <p>= {formelsatz(f.glieder, buch.finde)}{#if !f.ruht && !fehler(f) && ergebnis(f) !== undefined}<span class="leise">, gerade {ergebnis(f)}</span>{/if}</p>
      <p class="leise">{f.grund || "Ohne Grund"}</p>
      {#if !f.ruht && fehler(f)}<Hinweis art="fehler" ruhig>Diese Formel rechnet nicht und gilt deshalb nicht. {fehler(f)}</Hinweis>{/if}
    </div>
    <div class="knoepfe">
      <Knopf art="still" aria-label={`Formel für ${name(f)} ${f.ruht ? "einschalten" : "ausschalten"}`} onclick={() => blatt.aendere((x) => schalteFormel(x, f.id, !f.ruht), `Eigene Formel ${f.ruht ? "eingeschaltet" : "ausgeschaltet"}`)}>{f.ruht ? "Einschalten" : "Ausschalten"}</Knopf>
      <Knopf art="still" aria-label={`Formel für ${name(f)} ändern`} onclick={() => beginne(f)}>Ändern</Knopf>
      <Knopf art="still" aria-label={`Formel für ${name(f)} wegnehmen`} onclick={async () => { if ((await blatt.aendere((x) => nimmFormel(x, f.id), "Eigene Formel weggenommen")) && offen?.id === f.id) offen = null; }}>Wegnehmen</Knopf>
    </div>
  </article>
{:else}
  {#if !offen}<p class="leise">Rechnet dein Charakter etwas anders als die Regeln, etwa die Attacke einer besonderen Waffe oder den Höchstwert eines Zählers nach dem Level? Dann leg dafür eine eigene Formel an.</p>{/if}
{/each}

{#if offen}
  <form onsubmit={sichere} aria-label={offen.id ? "Eigene Formel ändern" : "Neue eigene Formel"}>
    <Hinweis art="warnung" ruhig>Eine eigene Formel ersetzt für diesen Wert die Rechnung der Regeln. Boni und Besonderheiten kommen wie sonst dazu. {z.darfRegeln ? "" : "Deine Spielleitung sieht sie."}</Hinweis>
    <label class="auswahl"><span>Was soll anders rechnen?</span>
      <select bind:value={offen.ziel}>
        <option value="">Aussuchen …</option>
        {#each gruppen as g (g)}<optgroup label={g}>{#each ziele.filter((x) => x.gruppe === g) as x (x.id)}<option value={x.id}>{x.name}</option>{/each}</optgroup>{/each}
      </select>
    </label>
    {#if belegt}<p class="leise">Dafür gibt es schon eine eigene Formel. Ändere sie oben.</p>{/if}
    <Textfeld beschriftung="Begründung (nötig)" bind:wert={offen.grund} maxlength={200} placeholder="Leichte Klinge, zählt auf Geschick" />
    <fieldset><legend>Formel</legend><Formel bind:glieder={offen.glieder} {quellen} /></fieldset>
    {#if offen.glieder.length}<p class="leise">= {formelsatz(offen.glieder, buch.finde)}</p>{/if}
    <div class="knoepfe">
      <Knopf art="haupt" type="submit" disabled={!bereit}>{offen.id ? "Speichern" : "Eintragen"}</Knopf>
      <Knopf art="still" onclick={() => (offen = null)}>Abbrechen</Knopf>
    </div>
  </form>
{:else}
  <div><Knopf onclick={() => beginne()}>Neue Formel</Knopf></div>
{/if}

<style>
  h3 {
    margin: var(--abstand-4) 0 var(--abstand-1);
    font-size: var(--text-gross);
  }
  article {
    display: flex;
    flex-wrap: wrap;
    align-items: start;
    justify-content: space-between;
    gap: var(--abstand-2);
    padding: var(--abstand-2) 0;
    border-top: var(--rahmen) solid var(--rand);
  }
  article.aus .was {
    opacity: 0.6;
  }
  .was {
    flex: 1;
    min-width: 12rem;
  }
  p {
    margin: 0;
  }
  form {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin-top: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  fieldset {
    margin: 0;
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .auswahl {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  select {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
  }
</style>
