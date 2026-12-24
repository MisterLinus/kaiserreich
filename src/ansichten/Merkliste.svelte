<script lang="ts">
  // Wohin ein Artikel in der Lese-Ecke gehört: Favoriten, Ordner und eigene
  // Spitznamen. Steht hinter „Merken“ am Artikel und hinter den drei Punkten
  // jeder Kachel (0.5.1). Jede Wahl gilt sofort; Strg+Z nimmt sie zurück.
  import { onDestroy } from "svelte";
  import Knopf from "../design/Knopf.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { dieseAnmeldung } from "../lib/anmelderunde";
  import { ladeLeseecke, leseecken, merkeAenderung } from "../lib/leseecke.svelte";
  import { alsBaum, FAVORITEN, findeOrdner, legeArtikel, mitNeuemOrdner, nimmArtikel } from "../lib/leseordner";
  import { holeZustand } from "../lib/zustand.svelte";

  type Props = { bereich: string; kennung: string; favoriten?: boolean; ordner?: boolean; spitznamen?: boolean };
  let { bereich, kennung, favoriten = false, ordner = false, spitznamen = false }: Props = $props();
  const z = holeZustand();

  $effect(() => {
    if (!leseecken[bereich]) ladeLeseecke(bereich).catch(() => {});
  });
  const ecke = $derived(leseecken[bereich]);
  const baum = $derived(alsBaum(ecke?.ordner ?? []));

  let neu = $state("");
  const namen = $derived((ecke?.spitznamen?.[kennung] ?? []).join(", "));
  let spitzText = $state("");
  $effect(() => {
    spitzText = namen;
    zuletzt = null;
  });
  // Schließt sich das Menü, geht Getipptes nicht verloren, außer die Anmeldung hat gewechselt.
  const gilt = dieseAnmeldung();
  onDestroy(() => {
    if (spitznamen && gilt()) speichereSpitznamen();
  });

  const setze = (wo: string, an: boolean) => {
    const name = wo === FAVORITEN ? (an ? "Gemerkt" : "Nicht mehr gemerkt") : an ? `In Ordner „${wo}“ gelegt` : `Aus Ordner „${wo}“ entfernt`;
    return merkeAenderung(z, bereich, name, (e) => (an ? legeArtikel(e, kennung, null, wo) : nimmArtikel(e, kennung, wo)));
  };

  function legeAn(ev: SubmitEvent) {
    ev.preventDefault();
    const name = neu.trim();
    if (!name) return;
    neu = "";
    // Gibt es den Ordner schon, kommt der Artikel einfach hinein.
    const schon = findeOrdner(ecke?.ordner ?? [], name);
    void merkeAenderung(z, bereich, schon ? `In Ordner „${schon.name}“ gelegt` : `Ordner „${name}“ angelegt`, (e) => mitNeuemOrdner(e, name, null, [kennung]));
  }

  let zuletzt: string | null = null;
  function speichereSpitznamen() {
    const liste = spitzText.split(",").map((s) => s.trim()).filter(Boolean);
    const text = liste.join(", ");
    if (!ecke || text === namen || text === zuletzt) return;
    zuletzt = text;
    const k = kennung;
    void merkeAenderung(z, bereich, "Spitznamen geändert", (e) => ({ ...e, spitznamen: { ...(e.spitznamen ?? {}), [k]: liste } }), "Spitznamen gespeichert.");
  }
</script>

{#if favoriten}
  <label><input type="checkbox" checked={ecke?.favoriten?.includes(kennung) ?? false} onchange={(e) => setze(FAVORITEN, e.currentTarget.checked)} /> <Zeichen name="stern" /> Favoriten</label>
{/if}
{#if ordner}
  <div class="alle">
  {#each baum as { ordner: o, tiefe } (o.name)}
    <label style:padding-left={`${Math.min(tiefe, 5) * 0.9}rem`}><input type="checkbox" checked={o.artikel.includes(kennung)} onchange={(e) => setze(o.name, e.currentTarget.checked)} /> <Zeichen name="ordner" /> <span class="name">{o.name}</span></label>
  {/each}
  </div>
  <form onsubmit={legeAn}>
    <input type="text" bind:value={neu} aria-label="Neuer Ordner zum Merken" placeholder="Neuer Ordner …" />
    <Knopf art="still" type="submit" aria-label="Ordner anlegen und merken" disabled={!neu.trim()}><Zeichen name="plus" /></Knopf>
  </form>
{/if}
{#if spitznamen}
  <form class="spitz" onsubmit={(e) => (e.preventDefault(), speichereSpitznamen())}>
    <span class="klein leise">Spitznamen, nur für dich</span>
    <input type="text" bind:value={spitzText} onblur={speichereSpitznamen} aria-label="Eigene Spitznamen, mit Komma getrennt" placeholder="mit Komma getrennt" />
  </form>
{/if}

<style>
  /* Viele Ordner rollen für sich, damit das Übrige sichtbar bleibt. */
  .alle {
    max-height: 13rem;
    overflow-y: auto;
  }
  label {
    display: flex;
    gap: var(--abstand-2);
    align-items: center;
    min-height: var(--ziel);
    cursor: pointer;
  }
  .name {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  form {
    display: flex;
    gap: var(--abstand-1);
  }
  .spitz {
    flex-direction: column;
  }
  form input {
    flex: 1;
    min-width: 0;
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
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
