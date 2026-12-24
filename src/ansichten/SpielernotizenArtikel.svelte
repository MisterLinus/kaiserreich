<script lang="ts">
  // „Notizen der Spieler“ im Artikel (Schritt 12e), nur für die Spielleitung:
  // was Spieler zu diesem Artikel ohne „Nur für mich“ geschrieben haben.
  // Antworten kommen mit den Chaträumen.
  import Notiztext from "./Notiztext.svelte";
  import { hoere, ladeCloudkonten, ladeKonten, type Spielercloud } from "../lib/kern";

  /** `frueher`: Kennungen von Artikeln, die in diesem aufgegangen sind. */
  type Props = { bereich: string; kennung: string; frueher?: string[] };
  let { bereich, kennung, frueher = [] }: Props = $props();

  let cloud = $state<Record<string, Spielercloud>>({});
  let namen = $state<Record<string, string>>({});

  $effect(() => {
    Promise.resolve(ladeCloudkonten(false))
      .then((c) => c && (cloud = c.konten))
      .catch(() => {});
    Promise.resolve(ladeKonten())
      .then((s) => s && (namen = Object.fromEntries(s.konten.map((k) => [k.kennung, k.anzeigename]))))
      .catch(() => {});
    let vorbei = false;
    let loese: (() => void) | undefined;
    Promise.resolve(hoere<Record<string, Spielercloud>>("cloudkonten", (n) => (cloud = n.inhalt)))
      .then((f) => (vorbei ? f?.() : (loese = f)))
      .catch(() => {});
    return () => {
      vorbei = true;
      loese?.();
    };
  });

  const notizen = $derived(
    Object.entries(cloud)
      .flatMap(([konto, c]) => c.notizen.filter((n) => n.bereich === bereich && (n.notiz.artikel === kennung || frueher.includes(n.notiz.artikel ?? ""))).map((n) => ({ konto, notiz: n.notiz })))
      .sort((a, b) => b.notiz.geaendert.localeCompare(a.notiz.geaendert)),
  );
  const zeit = (iso: string) => new Date(iso).toLocaleString("de-DE", { dateStyle: "medium", timeStyle: "short" });
</script>

{#if notizen.length > 0}
  <section class="spielernotizen" aria-labelledby="spielernotizen-titel" data-testid="notizen-der-spieler">
    <h2 id="spielernotizen-titel">Notizen der Spieler</h2>
    <ul>
      {#each notizen as { konto, notiz } (`${konto}-${notiz.id}`)}
        <li>
          <span class="kopf"><strong>{namen[konto] ?? "Ein Spieler"}</strong> <span class="leise klein">{zeit(notiz.geaendert)}</span></span>
          <span class="text"><Notiztext {bereich} text={notiz.text} /></span>
        </li>
      {/each}
    </ul>
  </section>
{/if}

<style>
  .spielernotizen {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    margin-top: var(--abstand-6);
    padding: var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    font-size: var(--text-normal);
  }
  h2 {
    margin: 0;
    font-family: var(--schrift-titel);
    font-size: var(--text-gross);
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  li {
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
    padding-left: var(--abstand-3);
    border-left: 3px solid var(--akzent);
  }
  .text {
    white-space: pre-wrap;
  }
</style>
