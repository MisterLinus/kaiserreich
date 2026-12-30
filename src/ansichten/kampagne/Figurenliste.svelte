<script lang="ts">
  // Vertreter einer Fraktion oder Figuren ohne eine (0.6.19). Name, Rolle und
  // Bild deckt die Spielleitung einzeln auf, am Anfang sieht sie nur sie selbst.
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { SICHTBAR } from "../../lib/kampagne";
  import { kampagnen } from "../../lib/kampagnen.svelte";
  import { fehlertext, waehleKampagnendatei, type Kampagne, type Sichtbar, type Vertreter } from "../../lib/kern";
  import { neueFigur } from "../../lib/machtapparat";
  import { reihe } from "../../lib/mappen";
  import { seitenblick } from "../../lib/seitenblick.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Artikelwahl from "../Artikelwahl.svelte";
  import Langtext from "../bogen/Langtext.svelte";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";
  import Reihenknoepfe from "../Reihenknoepfe.svelte";

  type Props = { kampagne: Kampagne; figuren: Vertreter[]; /** Ohne Fraktion gibt es keine Zugeordneten. */ ohne?: boolean; onaendern: (tu: (l: Vertreter[]) => Vertreter[], was: string) => Promise<boolean> };
  let { kampagne: k, figuren, ohne = false, onaendern }: Props = $props();
  const z = holeZustand();
  const welt = $derived(z.bereiche?.find((x) => x.art === "welt" && x.id)?.id);
  const sichten = $derived(ohne ? SICHTBAR.filter((s) => s.wert !== "zugeordnet") : SICHTBAR);
  let fehler = $state<string | null>(null);
  $effect(() => {
    for (const v of figuren) kampagnen.hole(k.id, v.bild);
  });
  const setze = (id: string, neu: Partial<Vertreter>, was: string) => onaendern((l) => l.map((v) => (v.id === id ? { ...v, ...neu } : v)), was);
  async function waehleBild(id: string) {
    fehler = null;
    try {
      const name = await waehleKampagnendatei(k.id, "portraet");
      if (name) await setze(id, { bild: name }, "Bild gewählt");
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  const FELDER = [["name_sicht", "Name"], ["rolle_sicht", "Rolle"], ["bild_sicht", "Bild"]] as const;
  /** Was die Spieler gerade sehen, in einem Satz. */
  const stand = (v: Vertreter) => {
    const offen = [v.name && v.name_sicht && "den Namen", v.rolle && v.name && v.name_sicht && v.rolle_sicht && "die Rolle", v.bild && v.bild_sicht && "das Bild"].filter(Boolean);
    return offen.length ? `Aufgedeckt: ${offen.join(", ")}` : "Nur du weißt davon";
  };
</script>

{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
<ul>
  {#each figuren as v (v.id)}
    <li>
      <div class="kopf">
        {#if kampagnen.datei(k.id, v.bild)}<img src={kampagnen.datei(k.id, v.bild)} alt={`Bild: ${v.name || "ohne Namen"}`} />{/if}
        <div class="felder">
          <Schreibfeld einzeilig beschriftung="Name" text={v.name ?? ""} onfertig={(t) => setze(v.id, { name: t.trim() }, "Name geändert")} />
          <Schreibfeld einzeilig beschriftung="Rolle" text={v.rolle ?? ""} onfertig={(t) => setze(v.id, { rolle: t.trim() }, "Rolle geändert")} />
          <p class="leise">{stand(v)}</p>
        </div>
        <Reihenknoepfe liste={figuren.map((x) => x.id)} eintrag={v.id} name={v.name ?? ""} onvor={(vor) => void onaendern((l) => reihe(l, v.id, vor ?? null), "Reihenfolge geändert")} />
      </div>
      <div class="zeile">
        <Knopf onclick={() => waehleBild(v.id)}>{v.bild ? "Anderes Bild" : "Bild auswählen"}</Knopf>
        {#if v.bild}<Knopf art="still" onclick={() => setze(v.id, { bild: "" }, "Bild entfernt")}>Bild entfernen</Knopf>{/if}
        {#if v.artikel}<Knopf onclick={() => seitenblick.zeige(v.artikel!)}>Artikel lesen</Knopf><Knopf art="still" onclick={() => setze(v.id, { artikel: "" }, "Verweis gelöst")}>Verweis lösen</Knopf>
        {:else if welt}<Artikelwahl bereich={welt} beschriftung={`Wikiartikel zu ${v.name || "dieser Figur"}`} platzhalter="Wikiartikel dazu …" onwahl={(a) => void setze(v.id, { artikel: `${welt}/${a.kennung}` }, "Artikel verbunden")} />{/if}
      </div>
      <div class="zeile">
        {#each FELDER as [feld, wort] (feld)}<Auswahl nebenbei beschriftung={`${wort} sichtbar für`} aria-label={`Wer sieht: ${wort} von ${v.name || "dieser Figur"}`} moeglichkeiten={sichten} bind:wert={() => v[feld] ?? "", (s) => void setze(v.id, { [feld]: s as Sichtbar }, "Sichtbarkeit geändert")} />{/each}
      </div>
      {#if v.rolle_sicht && !v.name_sicht}<p class="leise">Die Rolle erscheint erst, wenn auch der Name aufgedeckt ist.</p>{/if}
      <details><summary>Volk und Notiz, nur für dich</summary>
        <Schreibfeld einzeilig beschriftung="Volk" text={v.volk ?? ""} onfertig={(t) => setze(v.id, { volk: t.trim() }, "Volk geändert")} />
        <Langtext text={v.notiz ?? ""} beschriftung={`Notiz zu ${v.name || "dieser Figur"}`} onfertig={(t) => setze(v.id, { notiz: t }, "Notiz geändert")} />
      </details>
      <div><Knopf art="still" aria-label={`${v.name || "Figur"} löschen`} onclick={() => void onaendern((l) => l.filter((x) => x.id !== v.id), `„${v.name}“ gelöscht`).then((ok) => ok && z.melde(`„${v.name}“ ist gelöscht. Strg+Z holt die Figur zurück.`))}>Löschen</Knopf></div>
    </li>
  {:else}<li class="leise">Noch niemand eingetragen.</li>{/each}
</ul>
<div><Knopf onclick={() => onaendern((l) => [...l, neueFigur(ohne ? "Neue Figur" : "Neuer Vertreter")], "Figur angelegt")}>+ {ohne ? "Figur" : "Vertreter"}</Knopf></div>

<style>
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li,
  .felder,
  details {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    min-width: 0;
  }
  li {
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--k-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .kopf {
    display: flex;
    align-items: flex-start;
    gap: var(--abstand-3);
  }
  .felder {
    flex: 1;
  }
  .kopf img {
    width: 7rem;
    aspect-ratio: 3 / 4;
    object-fit: cover;
    object-position: center top;
    border-radius: var(--ecke-1);
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--abstand-2) var(--abstand-3);
  }
  p {
    margin: 0;
  }
  summary {
    min-height: var(--ziel);
    line-height: var(--ziel);
    cursor: pointer;
  }
</style>
