<script lang="ts">
  // Ein Feld, in dem man einen Artikel per Titel sucht und wählt, etwa den
  // Oberartikel, eine Karte oder den Wert eines Verweis-Feldes.
  import Geheimtruhe from "./Geheimtruhe.svelte";
  import { LEERE_SUCHE, sucheImWiki, type Kurz } from "../lib/kern";

  type Props = {
    bereich: string;
    beschriftung: string;
    /** Nur Artikel dieser Kategorie anbieten. */
    kategorie?: string | null;
    /** Diese Kennungen nicht anbieten (etwa der Artikel selbst). */
    ohne?: string[];
    /** Statt sie wegzulassen, zeigen und so beschriften (etwa „steht schon im Baum“). */
    ohneText?: string | null;
    /** Wird ein so beschrifteter Treffer gewählt, kommt er hierher. */
    onohne?: (artikel: Kurz) => void;
    platzhalter?: string;
    /** Sucht anders als nach Artikeln dieses Bereichs (0.6.29). */
    suche?: (text: string) => Promise<Kurz[]>;
    onwahl: (artikel: Kurz) => void;
  };
  let { bereich, beschriftung, kategorie = null, ohne = [], ohneText = null, onohne, platzhalter = "Titel tippen …", suche: eigene, onwahl }: Props = $props();

  const id = `wahl-${Math.random().toString(36).slice(2, 8)}`;
  let text = $state("");
  let treffer = $state<Kurz[]>([]);
  let gewaehlt = $state(0);
  let offen = $state(false);
  let nummer = 0;

  $effect(() => {
    const suche = text.trim();
    const meine = ++nummer;
    if (!suche) {
      treffer = [];
      return;
    }
    const kat = kategorie;
    const weg = ohneText ? [] : ohne;
    const warten = setTimeout(() => {
      // Ausgeschlossene fallen erst danach heraus; damit trotzdem acht übrig
      // bleiben, holt die Suche entsprechend mehr.
      const gefunden = eigene ? eigene(suche) : sucheImWiki(bereich, { ...LEERE_SUCHE, text: suche, umfang: "nur_titel", kategorie: kat, anzahl: 8 + Math.min(weg.length, 200) }).then((e) => e.treffer.map((t) => t.artikel));
      gefunden.then(
        (alle) => {
          if (meine !== nummer) return;
          treffer = alle.filter((a) => !weg.includes(a.kennung)).slice(0, eigene ? undefined : 8);
          gewaehlt = 0;
        },
        () => {},
      );
    }, 120);
    return () => clearTimeout(warten);
  });

  function waehle(a: Kurz) {
    if (ohneText && ohne.includes(a.kennung)) {
      if (!onohne) return;
      onohne(a);
    } else onwahl(a);
    text = "";
    offen = false;
  }

  function taste(e: KeyboardEvent) {
    if (e.key === "ArrowDown" && treffer.length > 0) {
      e.preventDefault();
      offen = true;
      gewaehlt = (gewaehlt + 1) % treffer.length;
    } else if (e.key === "ArrowUp" && treffer.length > 0) {
      e.preventDefault();
      gewaehlt = (gewaehlt - 1 + treffer.length) % treffer.length;
    } else if (e.key === "Enter") {
      e.preventDefault();
      if (treffer[gewaehlt]) waehle(treffer[gewaehlt]);
    } else if (e.key === "Escape" && offen) {
      e.preventDefault();
      e.stopPropagation();
      offen = false;
    }
  }

  const zeigen = $derived(offen && text.trim() !== "");
</script>

<div class="wahl">
  <input
    bind:value={text}
    type="search"
    role="combobox"
    aria-label={beschriftung}
    aria-expanded={zeigen}
    aria-controls={`${id}-liste`}
    aria-activedescendant={zeigen && treffer[gewaehlt] ? `${id}-${gewaehlt}` : undefined}
    aria-autocomplete="list"
    placeholder={platzhalter}
    autocomplete="off"
    spellcheck="false"
    oninput={() => (offen = true)}
    onblur={() => setTimeout(() => (offen = false), 150)}
    onkeydown={taste}
  />
  {#if zeigen}
    <ul class="liste" id={`${id}-liste`} role="listbox" aria-label={`${beschriftung}: Vorschläge`}>
      {#each treffer as t, i (t.kennung)}
        <!-- Die Tastatur bedient die Liste über das Feld (Pfeile, Enter). -->
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <li id={`${id}-${i}`} role="option" aria-selected={i === gewaehlt} onmousedown={(e) => e.preventDefault()} onclick={() => waehle(t)} onmouseenter={() => (gewaehlt = i)}>
          <span class="titel">{t.titel}<Geheimtruhe artikel={t} /></span>
          {#if t.unter}<span class="ort">{t.unter}</span>{/if}
          {#if ohneText && ohne.includes(t.kennung)}<span class="ort vorhanden">{ohneText}</span>{/if}
        </li>
      {:else}
        <li class="leer" role="presentation">Nichts gefunden.</li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .wahl {
    position: relative;
    min-width: 10rem;
  }
  input {
    width: 100%;
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .liste {
    position: absolute;
    z-index: 20;
    top: calc(100% + var(--abstand-1));
    left: 0;
    right: 0;
    min-width: 14rem;
    max-height: 18rem;
    overflow-y: auto;
    margin: 0;
    padding: var(--abstand-1);
    list-style: none;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  /* Passt der Ort nicht daneben, rutscht er unter den Namen, statt ihn zu zerteilen. */
  li[role="option"] {
    display: flex;
    flex-wrap: wrap;
    gap: 0 var(--abstand-2);
    align-items: baseline;
    padding: var(--abstand-2);
    border-radius: var(--ecke-1);
    cursor: pointer;
  }
  li[aria-selected="true"] {
    background: var(--flaeche-3);
    box-shadow: inset 3px 0 0 var(--akzent);
  }
  .titel {
    max-width: 100%;
    font-weight: 600;
    overflow-wrap: break-word;
  }
  .ort,
  .leer {
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .leer {
    padding: var(--abstand-2);
  }
  .vorhanden {
    margin-left: auto;
    font-style: italic;
  }
</style>
