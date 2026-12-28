<script lang="ts">
  // Ein Buch einer Kampagne (0.6.12): Der Spieler schreibt in die Register,
  // die die Spielleitung vorgesehen hat. Seine Einträge stehen an seinem
  // Bogen; die Spielleitung liest mit und ändert nichts.
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { neueZeile } from "../../lib/bogen";
  import { fehlertext, ladeBuch, loescheBucheintrag, speichereBucheintrag, type Bucheintrag, type Buchstand, type Werkzeug } from "../../lib/kern";
  import { feldwert, setzeFeld, versuchszahl } from "../../lib/werkzeug";

  /** `beginnt` öffnet gleich einen neuen Eintrag in diesem Register (0.6.13). */
  let { kampagne, werkzeug: w, beginnt = "" }: { kampagne: string; werkzeug: Werkzeug; beginnt?: string } = $props();
  let stand = $state.raw<Buchstand | null>(null);
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  /** Der Eintrag, der gerade geschrieben wird. */
  let offen = $state<Bucheintrag | null>(null);
  let fragt = $state<string | null>(null);
  const register = $derived(w.register ?? []);
  const darf = $derived(!!stand?.bogen);

  let runde = 0;
  async function lade() {
    const ich = ++runde;
    try {
      const s = await ladeBuch(kampagne, w.id);
      if (ich === runde) [stand, fehler] = [s, null];
    } catch (e) {
      if (ich === runde) fehler = fehlertext(e);
    }
  }
  $effect(() => {
    void [kampagne, w.id];
    void lade();
  });

  let begonnen = false;
  $effect(() => {
    if (!beginnt || begonnen || !darf) return;
    begonnen = true;
    beginne(beginnt);
  });

  const in_ = (r: string) => (stand?.eintraege ?? []).filter((e) => (e.register ?? "") === r);
  const beginne = (r: string) => (offen = { id: "", buch: `${kampagne}/${w.id}`, register: r, name: "", felder: [], versuche: [] });
  async function tu(was: () => Promise<unknown>) {
    [laeuft, fehler] = [true, null];
    try {
      await was();
      await lade();
      return true;
    } catch (e) {
      fehler = fehlertext(e);
      return false;
    } finally {
      laeuft = false;
    }
  }
  async function sichere(e: SubmitEvent) {
    e.preventDefault();
    if (!offen || !stand?.bogen) return;
    const eintrag = $state.snapshot(offen) as Bucheintrag;
    if (await tu(() => speichereBucheintrag(stand!.bogen, eintrag))) offen = null;
  }
  const versuch = (gut: boolean) => offen && (offen.versuche = [...(offen.versuche ?? []), { id: neueZeile(), am: new Date().toLocaleDateString("de-DE"), gut }]);
</script>

{#if fehler}<Hinweis art="fehler" ruhig>{fehler}</Hinweis>{/if}
{#if stand && !darf && !Object.keys(stand.von).length && !stand.eintraege.length}
  <p class="leise">Hier schreibt der Spieler, der in dieser Kampagne einen Platz hat. Noch steht nichts darin.</p>
{/if}

{#each register as r (r.id)}
  <section aria-label={r.id}>
    <h4>{r.id} <span class="leise">{in_(r.id).length}</span></h4>
    {#each in_(r.id) as e (e.id)}
      {#if offen?.id === e.id}
        {@render formular(r.id)}
      {:else}
        <article>
          <div class="kopf">
            <strong>{e.name || "Ohne Titel"}</strong>
            {#if !darf && stand?.von[e.id]}<span class="leise">von {stand.von[e.id]}</span>{/if}
          </div>
          <dl>
            {#each r.felder ?? [] as f (f.id)}
              {#if f.art === "versuche"}
                <dt>{f.id}</dt><dd>{versuchszahl(e).gut} gelungen, {versuchszahl(e).schlecht} misslungen</dd>
              {:else if feldwert(e, f.id)}
                <dt>{f.id}</dt><dd>{feldwert(e, f.id)}</dd>
              {/if}
            {/each}
          </dl>
          {#if darf}
            <div class="knoepfe">
              <Knopf art="still" aria-label={`„${e.name || "Ohne Titel"}“ ändern`} onclick={() => (offen = structuredClone($state.snapshot(e)) as Bucheintrag)}>Ändern</Knopf>
              {#if fragt === e.id}
                <Knopf art="gefahr" disabled={laeuft} onclick={() => tu(() => loescheBucheintrag(stand!.bogen, e.id)).then(() => (fragt = null))}>Wirklich löschen</Knopf>
                <Knopf art="still" onclick={() => (fragt = null)}>Abbrechen</Knopf>
              {:else}
                <Knopf art="still" aria-label={`„${e.name || "Ohne Titel"}“ löschen`} onclick={() => (fragt = e.id)}>Löschen</Knopf>
              {/if}
            </div>
          {/if}
        </article>
      {/if}
    {:else}
      {#if !(offen && !offen.id && offen.register === r.id)}<p class="leise">Noch kein Eintrag.</p>{/if}
    {/each}
    {#if offen && !offen.id && offen.register === r.id}
      {@render formular(r.id)}
    {:else if darf && !offen}
      <div><Knopf onclick={() => beginne(r.id)}>Neuer Eintrag in „{r.id}“</Knopf></div>
    {/if}
  </section>
{:else}
  <p class="leise">Dieses Buch hat noch keine Register.</p>
{/each}

{#snippet formular(r: string)}
  {#if offen}
    <form onsubmit={sichere} aria-label={offen.id ? "Eintrag ändern" : `Neuer Eintrag in „${r}“`}>
      <Textfeld beschriftung="Titel" bind:wert={() => offen!.name ?? "", (v) => (offen!.name = v)} maxlength={200} />
      {#each register.find((x) => x.id === r)?.felder ?? [] as f (f.id)}
        {#if f.art === "auswahl"}
          <Auswahl nebenbei beschriftung={f.id} bind:wert={() => feldwert(offen!, f.id), (v) => (offen = setzeFeld(offen!, f.id, v))} moeglichkeiten={[{ wert: "", anzeige: "Offen lassen" }, ...(f.wahl ?? []).map((x) => ({ wert: x.id, anzeige: x.id }))]} />
        {:else if f.art === "versuche"}
          <div class="versuche">
            <span>{f.id}: {versuchszahl(offen).gut} gelungen, {versuchszahl(offen).schlecht} misslungen</span>
            <Knopf onclick={() => versuch(true)}>Gelungen</Knopf>
            <Knopf onclick={() => versuch(false)}>Misslungen</Knopf>
            {#if offen.versuche?.length}<Knopf art="still" onclick={() => (offen!.versuche = offen!.versuche!.slice(0, -1))}>Letzten zurücknehmen</Knopf>{/if}
          </div>
        {:else if f.art === "lang"}
          <label class="lang"><span>{f.id}</span><textarea rows="4" value={feldwert(offen, f.id)} oninput={(e) => (offen = setzeFeld(offen!, f.id, e.currentTarget.value))}></textarea></label>
        {:else}
          <Textfeld beschriftung={f.id} bind:wert={() => feldwert(offen!, f.id), (v) => (offen = setzeFeld(offen!, f.id, v))} />
        {/if}
      {/each}
      <div class="knoepfe">
        <Knopf art="haupt" type="submit" disabled={laeuft || !offen.name?.trim()}>{offen.id ? "Speichern" : "Eintragen"}</Knopf>
        <Knopf art="still" onclick={() => (offen = null)}>Abbrechen</Knopf>
      </div>
    </form>
  {/if}
{/snippet}

<style>
  section,
  form,
  article {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  section + section {
    margin-top: var(--abstand-4);
  }
  h4,
  p,
  dl {
    margin: 0;
  }
  article,
  form {
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    overflow-wrap: anywhere;
  }
  .kopf,
  .knoepfe,
  .versuche {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: var(--abstand-1) var(--abstand-3);
  }
  dt {
    color: var(--text-leise);
  }
  dd {
    margin: 0;
    white-space: pre-wrap;
  }
  .lang {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .lang textarea {
    font: inherit;
    color: var(--text);
    background: var(--flaeche-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    padding: var(--abstand-2);
    resize: vertical;
  }
</style>
