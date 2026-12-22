<script lang="ts">
  // Das kleine Feld neben einem Balken im Historikbaum (Umbau in 0.4.4):
  // benennen, verknüpfen, Zeit eintragen. Alles Weitere steht zugeklappt
  // darunter. Es verdeckt den Baum nicht, der Balken bleibt zu sehen.
  import { onMount } from "svelte";
  import Artikelwahl from "./Artikelwahl.svelte";
  import Freigabewahl from "../design/Freigabewahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { alsFreigabe, ausFreigabe } from "../lib/freigaben.svelte";
  import { MONATSFARBEN } from "../lib/kalenderansicht";
  import type { Historikbalken, Historikzeile, Kurz } from "../lib/kern";

  type Props = {
    bereich: string;
    balken: Historikbalken;
    roh: Historikzeile;
    /** Balken, unter die sich dieser hängen lässt. */
    oberzeilen: Historikbalken[];
    /** Gerade angelegt: Der Name bekommt gleich den Fokus. */
    neu: boolean;
    onaendern: (name: string, felder: Partial<Historikzeile>) => void;
    /** Setzt die Zeit aus zwei Texten; wirft, was daran nicht stimmt. */
    onzeit: (von: string, bis: string) => Promise<string | null>;
    onverknuepfe: (a: Kurz) => void;
    onloese: () => void;
    onzeitvomartikel: () => void;
    onartikelanpassen: () => void;
    onoeffne: (e: MouseEvent) => void;
    onplatz: () => void;
    onentferne: () => void;
    onschliesse: () => void;
  };
  let { bereich, balken, roh, oberzeilen, neu, onaendern, onzeit, onverknuepfe, onloese, onzeitvomartikel, onartikelanpassen, onoeffne, onplatz, onentferne, onschliesse }: Props = $props();

  let namensfeld = $state<HTMLInputElement | null>(null);
  let wechseln = $state(false);
  let zeitVon = $state("");
  let zeitBis = $state("");
  let zeitFehler = $state<string | null>(null);

  onMount(() => {
    if (neu) namensfeld?.focus();
  });

  // Vorbelegt mit dem, was der Balken jetzt zeigt.
  $effect(() => {
    const t = balken.zeit_text;
    const m = /^(.*) bis (.*)$/.exec(t);
    zeitVon = m ? m[1] : t.startsWith("seit ") ? t.slice(5) : "";
    zeitBis = m ? m[2] : t.startsWith("bis ") ? t.slice(4) : "";
    zeitFehler = null;
  });

  const artikelHatZeit = $derived(balken.artikel_von !== null || balken.artikel_bis !== null);
  const weichtAb = $derived(!!balken.artikel && !balken.fehlt && (balken.artikel_von !== balken.von || balken.artikel_bis !== balken.bis));
  const geheim = $derived(!!roh.sicht && roh.sicht !== "alle");
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section
  class="feld"
  aria-label="Balken {balken.titel}"
  onkeydown={(e) => {
    e.stopPropagation();
    if (e.key === "Escape" && !e.defaultPrevented) onschliesse();
  }}
>
  <div class="reihe kopfzeile">
    <strong>{balken.artikel ? balken.titel : "Balken"}</strong>
    <Knopf art="still" aria-label="Feld schließen" onclick={onschliesse}>×</Knopf>
  </div>

  {#if balken.artikel && !wechseln}
    <div class="reihe">
      <Knopf art="neben" onclick={onoeffne}>Artikel öffnen</Knopf>
      <Knopf art="still" onclick={() => (wechseln = true)}>Wechseln</Knopf>
      <Knopf art="still" onclick={onloese}>Lösen</Knopf>
    </div>
  {:else}
    {#if !balken.artikel}
      <label class="angabe">
        <span>Name</span>
        <input bind:this={namensfeld} value={roh.name ?? ""} aria-label="Name des Balkens" placeholder="Name tippen …" onchange={(e) => onaendern("Balken benannt", { name: e.currentTarget.value })} onkeydown={(e) => e.key === "Enter" && e.currentTarget.blur()} />
      </label>
    {/if}
    {#if balken.fehlt}
      <p class="klein">Der verknüpfte Artikel liegt im Papierkorb oder fehlt. <button type="button" class="verweis" onclick={onloese}>Verknüpfung lösen</button></p>
    {/if}
    <div class="angabe">
      <span>{balken.artikel ? "Stattdessen verknüpfen mit" : "Oder mit einem Artikel verknüpfen (jede Kategorie)"}</span>
      <Artikelwahl {bereich} beschriftung="Artikel für den Balken" onwahl={(a) => ((wechseln = false), onverknuepfe(a))} />
    </div>
  {/if}

  <form class="reihe zeit" onsubmit={async (e) => (e.preventDefault(), (zeitFehler = await onzeit(zeitVon, zeitBis)))}>
    <label class="angabe"><span>Von</span><input bind:value={zeitVon} aria-label="Beginn" placeholder="etwa 788" /></label>
    <label class="angabe"><span>Bis</span><input bind:value={zeitBis} aria-label="Ende" placeholder="läuft noch" /></label>
    <Knopf art="neben" type="submit">Setzen</Knopf>
  </form>
  {#if zeitFehler}<Hinweis art="fehler">{zeitFehler}</Hinweis>{/if}
  {#if weichtAb}
    <div class="reihe">
      {#if artikelHatZeit}<Knopf art="still" onclick={onzeitvomartikel}>Zeit vom Artikel nehmen</Knopf>{/if}
      {#if balken.von !== null}<Knopf art="still" title="Gibt dem Artikel die Zeit dieses Balkens. Strg+Z nimmt es zurück." onclick={onartikelanpassen}>Artikel anpassen</Knopf>{/if}
    </div>
  {/if}

  <details>
    <summary>Weitere Artikel{balken.eintraege.length ? ` (${balken.eintraege.length})` : ""}</summary>
    <div class="spalte">
      <p class="klein">Kriege, Ereignisse, Geburten und Tode erscheinen als Zeichen auf dem Balken. Artikel ohne Zeit stehen nur hier.</p>
      <ul>
        {#each balken.eintraege as a (a.kennung)}
          {@const marke = balken.marken.find((m) => m.kennung === a.kennung)}
          <li>
            <span>{a.titel}{marke ? ` · ${marke.text}` : " · nicht auf dem Strahl"}</span>
            <Knopf art="still" aria-label="{a.titel} lösen" onclick={() => onaendern("Zuordnung gelöst", { eintraege: (roh.eintraege ?? []).filter((k) => k !== a.kennung) })}>Lösen</Knopf>
          </li>
        {/each}
      </ul>
      <Artikelwahl
        {bereich}
        beschriftung="Weiteren Artikel zuordnen"
        ohne={roh.eintraege ?? []}
        ohneText="schon zugeordnet"
        onwahl={(a) => onaendern(`„${a.titel}“ zugeordnet`, { eintraege: [...(roh.eintraege ?? []), a.kennung] })}
      />
    </div>
  </details>

  <details>
    <summary>Mehr</summary>
    <div class="spalte">
      <label class="angabe">
        <span>Hängt unter</span>
        <select value={roh.unter ?? ""} aria-label="Hängt unter" onchange={(e) => onaendern("Balken eingeordnet", { unter: e.currentTarget.value || null })}>
          <option value="">Keinem anderen Balken</option>
          {#each oberzeilen as o (o.id)}<option value={o.id}>{o.titel}</option>{/each}
        </select>
      </label>
      <label class="angabe">
        <span>Farbe</span>
        <select value={roh.farbe ?? ""} aria-label="Farbe des Balkens" onchange={(e) => onaendern("Farbe geändert", { farbe: e.currentTarget.value || null })}>
          <option value="">Von selbst</option>
          {#each MONATSFARBEN as f (f.wert)}<option value={f.wert}>{f.name}</option>{/each}
        </select>
      </label>
      <label class="haken">
        <input type="checkbox" checked={geheim} onchange={(e) => onaendern(e.currentTarget.checked ? "Balken geheim" : "Balken für alle", { sicht: e.currentTarget.checked ? "spielleiter" : null })} />
        Nur für die Spielleitung
      </label>
      <Freigabewahl {geheim} freigabe={alsFreigabe(roh.sicht)} beschriftung="Den Balken trotzdem sehen" onaendern={(f) => onaendern("Freigabe des Balkens geändert", { sicht: ausFreigabe(f) })} />
      <Knopf art="still" onclick={onplatz}>Darüber eine Reihe frei machen</Knopf>
    </div>
  </details>
  <Knopf art="still" onclick={onentferne}>Balken entfernen</Knopf>
</section>

<style>
  .feld {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--akzent);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
    cursor: auto;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
    align-items: center;
  }
  .kopfzeile {
    flex-wrap: nowrap;
    justify-content: space-between;
  }
  .kopfzeile strong {
    overflow: hidden;
    font-family: var(--schrift-titel);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .zeit {
    align-items: flex-end;
  }
  /* Ein ganzes Datum passt hinein; ist es eng, rutschen die Felder untereinander. */
  .zeit .angabe {
    flex: 1 1 9.5rem;
  }
  .angabe {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .angabe > span {
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  input:not([type="checkbox"]),
  select {
    width: 100%;
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  summary {
    padding: var(--abstand-1) 0;
    font-weight: 600;
    cursor: pointer;
  }
  .spalte {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  p,
  ul {
    margin: 0;
    padding: 0;
  }
  ul {
    list-style: none;
  }
  li {
    display: flex;
    gap: var(--abstand-2);
    align-items: center;
    justify-content: space-between;
  }
  .haken {
    display: inline-flex;
    gap: var(--abstand-2);
    align-items: center;
  }
  .verweis {
    padding: 0;
    border: none;
    background: none;
    color: var(--akzent-stark);
    font: inherit;
    text-decoration: underline;
    cursor: pointer;
  }
</style>
