<script lang="ts">
  // Speicherplätze für die eigene Anordnung (0.6.11): zehn je Konto, für alle
  // seine Charaktere. Was sie sich merken, steht in `lib/bogenplaetze.ts`.
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { lies, mitPlatz, NAME_MAX, PLAETZE, wendeAn } from "../../lib/bogenplaetze";
  import { fehlertext } from "../../lib/kern";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Fenster from "./Fenster.svelte";

  let { blatt, onschliessen }: { blatt: Bogenblatt; onschliessen: () => void } = $props();
  const z = holeZustand();
  const plaetze = $derived(z.bogenplaetze);
  let name = $state("");
  let fehler = $state<string | null>(null);
  let arbeitet = $state(false);
  /** Was gerade nachfragt: überschreiben, löschen oder umbenennen an dieser Stelle. */
  let frage = $state<{ art: "ueber" | "weg" | "name"; stelle: number } | null>(null);
  let neuerName = $state("");
  const vergeben = (n: string, ausser = -1) => plaetze.some((p, i) => i !== ausser && p.name.toLocaleLowerCase("de") === n.trim().toLocaleLowerCase("de"));

  async function schreibe(neu: { name: string; inhalt: string }[], gut: string) {
    fehler = null;
    arbeitet = true;
    try {
      await z.speichereBogenplaetze(neu);
      z.melde(gut);
      frage = null;
    } catch (e) {
      fehler = fehlertext(e);
    } finally {
      arbeitet = false;
    }
  }
  const speichere = () => blatt.bogen && schreibe(mitPlatz(plaetze, name, blatt.bogen), `Anordnung „${name.trim()}“ gespeichert.`).then(() => !fehler && (name = ""));
  const ueberschreibe = (i: number) => blatt.bogen && schreibe(mitPlatz(plaetze, plaetze[i].name, blatt.bogen, i), `„${plaetze[i].name}“ überschrieben.`);
  const loesche = (i: number) => schreibe(plaetze.filter((_, j) => j !== i), `„${plaetze[i].name}“ gelöscht.`);
  const benenne = (i: number) => schreibe(plaetze.map((p, j) => (j === i ? { ...p, name: neuerName.trim().slice(0, NAME_MAX) } : p)), "Umbenannt.");
  async function wende(i: number) {
    const inhalt = lies(plaetze[i]);
    if (!inhalt) return void (fehler = `„${plaetze[i].name}“ lässt sich nicht lesen.`);
    let dazu: string[] = [];
    const ok = await blatt.aendere((x) => {
      const e = wendeAn(x, inhalt);
      dazu = e.neu;
      return e.bogen;
    }, `Anordnung „${plaetze[i].name}“ angewendet`);
    if (!ok) return void (fehler = blatt.fehler);
    z.melde(dazu.length ? `Angewendet. Neu angelegt: ${dazu.join(", ")}. Strg+Z nimmt es zurück.` : "Angewendet. Strg+Z nimmt es zurück.");
    onschliessen();
  }
</script>

<Fenster titel="Speicherplätze für die Anordnung" {onschliessen}>
  <p class="leise">
    Ein Speicherplatz merkt sich, wo alles steht, dazu deine eigenen Kacheln mit ihrem Aufbau und angepinnte Wikiartikel. Er gilt für alle deine Charaktere. Zählerstände, Haken und Notizen merkt er sich nicht, und beim Anwenden wird am Bogen
    nichts gelöscht.
  </p>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <ul>
    {#each plaetze as p, i (i)}
      <li>
        {#if frage?.stelle === i && frage.art === "name"}
          <form onsubmit={(e) => (e.preventDefault(), neuerName.trim() && !vergeben(neuerName, i) && benenne(i))}>
            <Textfeld beschriftung="Neuer Name" bind:wert={neuerName} maxlength={NAME_MAX} autofocus />
            <Knopf art="haupt" type="submit" disabled={arbeitet || !neuerName.trim() || vergeben(neuerName, i)}>Umbenennen</Knopf>
            <Knopf art="still" onclick={() => (frage = null)}>Abbrechen</Knopf>
            {#if vergeben(neuerName, i)}<span class="leise">Den Namen gibt es schon.</span>{/if}
          </form>
        {:else}
          <strong>{p.name}</strong>
          <span class="knoepfe">
            <Knopf art="haupt" aria-label={`${p.name} anwenden`} disabled={arbeitet} onclick={() => wende(i)}>Anwenden</Knopf>
            <Knopf aria-label={`${p.name} überschreiben`} disabled={arbeitet} onclick={() => (frage = { art: "ueber", stelle: i })}>Überschreiben</Knopf>
            <Knopf art="still" aria-label={`${p.name} umbenennen`} disabled={arbeitet} onclick={() => ((neuerName = p.name), (frage = { art: "name", stelle: i }))}>Umbenennen</Knopf>
            <Knopf art="still" aria-label={`${p.name} löschen`} disabled={arbeitet} onclick={() => (frage = { art: "weg", stelle: i })}>Löschen</Knopf>
          </span>
          {#if frage?.stelle === i}
            <p class="frage" role="alert">
              {frage.art === "ueber" ? `„${p.name}“ mit der Anordnung dieses Bogens überschreiben?` : `„${p.name}“ löschen? Die Bögen, auf die er angewendet wurde, bleiben, wie sie sind.`}
              <Knopf art={frage.art === "weg" ? "gefahr" : "haupt"} disabled={arbeitet} onclick={() => (frage!.art === "ueber" ? ueberschreibe(i) : loesche(i))}>{frage.art === "ueber" ? "Überschreiben" : "Löschen"}</Knopf>
              <Knopf art="still" onclick={() => (frage = null)}>Doch nicht</Knopf>
            </p>
          {/if}
        {/if}
      </li>
    {:else}
      <li class="leise">Noch kein Speicherplatz. Stell den Bogen so auf, wie du ihn magst, und speichere ihn hier.</li>
    {/each}
  </ul>
  {#if plaetze.length < PLAETZE}
    <form class="neu" onsubmit={(e) => (e.preventDefault(), name.trim() && !vergeben(name) && speichere())}>
      <Textfeld beschriftung="Name für die jetzige Anordnung" bind:wert={name} maxlength={NAME_MAX} placeholder="etwa Kampf oder Stadtabend" />
      <Knopf art="haupt" type="submit" disabled={arbeitet || !name.trim() || vergeben(name)}>Speichern</Knopf>
      {#if vergeben(name)}<span class="leise">Den Namen gibt es schon. Nimm „Überschreiben“ an dem Platz.</span>{/if}
    </form>
  {:else}
    <p class="leise">Alle {PLAETZE} Plätze sind belegt. Überschreibe oder lösche einen.</p>
  {/if}
  <p class="leise klein">{plaetze.length} von {PLAETZE} belegt</p>
  {#snippet fuss()}<Knopf onclick={onschliessen}>Schließen</Knopf>{/snippet}
</Fenster>

<style>
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
    padding: var(--abstand-2) 0;
    border-top: var(--rahmen) solid var(--rand);
  }
  li strong {
    flex: 1;
    min-width: 8rem;
  }
  .knoepfe,
  form {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2);
  }
  .frage {
    flex-basis: 100%;
    margin: 0;
  }
  .neu {
    margin-top: var(--abstand-3);
  }
  p {
    margin: 0 0 var(--abstand-2);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
