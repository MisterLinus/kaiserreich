<script lang="ts">
  // Ein Textfeld für Markdown im Editor. Es wächst mit dem Text, schlägt
  // nach „@“ Artikel zum Verlinken vor (auch „neu anlegen“ in jeder Kategorie
  // und Unter-Kategorie, scrollbar mit fünf sichtbaren Zeilen), nimmt Bilder
  // durch Einfügen oder Hineinziehen an und lässt sich von der Werkzeugleiste
  // formatieren.
  import { fehlertext, legeBildAb, LEERE_SUCHE, sucheImWiki, type Kurz, type Neuziel } from "../lib/kern";
  import { setzeMittig, zeilenbereich } from "../lib/mittig";
  import type { Format } from "../lib/tasten";
  import { holeZustand } from "../lib/zustand.svelte";

  type Props = {
    bereich: string;
    wert: string;
    beschriftung: string;
    /** Artikel, auf die der Text schon verweist; sie bekommen einen Hinweis. */
    verlinkt?: string[];
    /** Legt einen neuen Artikel mit diesem Titel am gewählten Ort an. */
    onneu?: (titel: string, ziel: Neuziel | null) => Promise<Kurz | null>;
    /** Die Orte zum Anlegen, der übliche zuerst. Ohne sie gibt es eine Zeile ohne Ort. */
    neuziele?: Neuziel[];
    onfokus?: () => void;
    onverlassen?: () => void;
    /** Eingefügter Text und seine formatierte Fassung (HTML); liefert, was stattdessen eingefügt wird, oder `null`. */
    oneinfuegen?: (text: string, html: string | null) => string | null;
    autofokus?: boolean;
    zeilen?: number;
    /** Ohne Bilder, etwa am Charakterbogen (0.6.5). */
    nurtext?: boolean;
  };
  let { bereich, wert = $bindable(), beschriftung, verlinkt = [], onneu, neuziele = [], onfokus, onverlassen, oneinfuegen, autofokus = false, zeilen = 3, nurtext = false }: Props = $props();

  const z = holeZustand();
  const STUFEN: Partial<Record<Format, number>> = { ueberschrift: 2, ueberschrift1: 2, ueberschrift2: 3, ueberschrift3: 4, normal: 0 };
  // Schreibkürzel (Strg+I, Strg+B …) kommen aus der App als Ereignis an das Feld (Schritt 12d+).
  $effect(() => {
    const f = feld;
    if (!f) return;
    const nimm = (e: Event) => formatiere((e as CustomEvent<Format>).detail);
    f.addEventListener("schreibbefehl", nimm);
    return () => f.removeEventListener("schreibbefehl", nimm);
  });
  const id = `schreib-${Math.random().toString(36).slice(2, 8)}`;
  let feld = $state<HTMLTextAreaElement | null>(null);

  // ---------- Höhe ----------

  function passeAn() {
    if (!feld) return;
    feld.style.height = "auto";
    feld.style.height = `${feld.scrollHeight + 2}px`;
  }
  $effect(() => {
    void wert;
    queueMicrotask(passeAn);
  });
  $effect(() => {
    if (autofokus && feld) {
      feld.focus();
      feld.setSelectionRange(feld.value.length, feld.value.length);
    }
  });

  // ---------- Text an der Schreibmarke ändern ----------

  /** Ersetzt den Bereich von..bis und setzt die Marke dahinter (oder markiert). */
  function ersetze(von: number, bis: number, neu: string, markiere: [number, number] | null = null) {
    wert = wert.slice(0, von) + neu + wert.slice(bis);
    queueMicrotask(() => {
      if (!feld) return;
      feld.focus();
      const [a, b] = markiere ?? [von + neu.length, von + neu.length];
      feld.setSelectionRange(a, b);
      passeAn();
    });
  }

  export function fuegeEin(text: string) {
    const a = feld?.selectionStart ?? wert.length;
    const b = feld?.selectionEnd ?? wert.length;
    ersetze(a, b, text);
  }

  export function fokus() {
    feld?.focus();
  }

  export function formatiere(art: Format) {
    const a = feld?.selectionStart ?? wert.length;
    const b = feld?.selectionEnd ?? wert.length;
    const markiert = wert.slice(a, b);
    if (art === "fett" || art === "kursiv") {
      const zeichen = art === "fett" ? "**" : "*";
      const innen = markiert || (art === "fett" ? "fett" : "kursiv");
      ersetze(a, b, `${zeichen}${innen}${zeichen}`, [a + zeichen.length, a + zeichen.length + innen.length]);
    } else if (art === "liste") {
      const anfang = wert.lastIndexOf("\n", a - 1) + 1;
      const neu = wert
        .slice(anfang, b)
        .split("\n")
        .map((z) => (z.startsWith("- ") ? z.slice(2) : "- " + z.replace(/^#+\s*/, "")))
        .join("\n");
      ersetze(anfang, b, neu);
    } else if (art === "gedicht" || art === "mittig") {
      const [von, bis] = zeilenbereich(wert, a, b);
      const neu = setzeMittig(wert.slice(von, bis), art);
      // Die Auswahl bleibt stehen, damit ein zweiter Klick sie zurücknimmt.
      ersetze(von, bis, neu, a === b ? null : [von, von + neu.length]);
    } else if (art in STUFEN) {
      // Überschrift 1 bis 3 sind „##“ bis „####“: Die oberste Stufe ist der Titel.
      // „ueberschrift“ allein schaltet Überschrift 1 an und aus.
      const anfang = wert.lastIndexOf("\n", a - 1) + 1;
      const stufe = STUFEN[art];
      const neu = wert
        .slice(anfang, b)
        .split("\n")
        .map((z) => {
          const ohne = z.replace(/^#{1,6}\s*/, "");
          if (art === "ueberschrift" && /^##\s/.test(z)) return ohne;
          return stufe ? `${"#".repeat(stufe)} ${ohne}` : ohne;
        })
        .join("\n");
      ersetze(anfang, b, neu);
    } else {
      const davor = a > 0 && !/\s/.test(wert[a - 1]) ? " " : "";
      ersetze(a, b, `${davor}@${markiert}`);
      queueMicrotask(pruefeAt);
    }
  }

  // ---------- @-Vorschläge ----------

  let at = $state<{ start: number; text: string } | null>(null);
  let treffer = $state<Kurz[]>([]);
  let gewaehlt = $state(0);
  let nummer = 0;

  /** Steht vor der Schreibmarke ein „@“ mit einem Suchwort? */
  function pruefeAt() {
    if (!feld) return;
    const marke = feld.selectionStart;
    if (marke !== feld.selectionEnd) {
      at = null;
      return;
    }
    const vorher = wert.slice(Math.max(0, marke - 60), marke);
    const fund = /(?:^|[\s(])@([^\s@\]\[()]{0,40}(?: [^\s@\]\[()]+){0,4})$/.exec(vorher);
    at = fund ? { start: marke - fund[1].length - 1, text: fund[1] } : null;
  }

  $effect(() => {
    const suche = at?.text.trim() ?? "";
    const meine = ++nummer;
    if (!at || !suche) {
      treffer = [];
      gewaehlt = 0;
      return;
    }
    const warten = setTimeout(() => {
      sucheImWiki(bereich, { ...LEERE_SUCHE, text: suche, umfang: "nur_titel", anzahl: 7 }).then(
        (e) => {
          if (meine !== nummer) return;
          treffer = e.treffer.map((t) => t.artikel);
          gewaehlt = 0;
        },
        () => {},
      );
    }, 100);
    return () => clearTimeout(warten);
  });

  type Wahl = { art: "artikel"; artikel: Kurz } | { art: "neu"; titel: string; ziel: Neuziel | null };
  /** Was in der Liste steht: Treffer und danach „neu anlegen“ je Ort. */
  const treffeWahl = $derived<Wahl[]>(treffer.map((artikel) => ({ art: "artikel" as const, artikel })));
  const neuWahl = $derived.by<Wahl[]>(() => {
    const titel = at?.text.trim();
    if (!onneu || !titel || treffer.some((t) => t.titel.toLowerCase() === titel.toLowerCase())) return [];
    return neuziele.length > 0 ? neuziele.map((ziel) => ({ art: "neu" as const, titel, ziel })) : [{ art: "neu" as const, titel, ziel: null }];
  });
  const auswahl = $derived<Wahl[]>([...treffeWahl, ...neuWahl]);

  // Die gewählte Zeile bleibt im sichtbaren Teil der Liste.
  $effect(() => {
    void gewaehlt;
    document.getElementById(`${id}-${gewaehlt}`)?.scrollIntoView?.({ block: "nearest" });
  });

  function verlinke(a: Kurz) {
    if (!at) return;
    const start = at.start;
    const ende = start + 1 + at.text.length;
    at = null;
    ersetze(start, ende, `[${a.titel}](artikel:${a.kennung})`);
  }

  async function nimm(i: number) {
    const w = auswahl[i];
    if (!w) return;
    if (w.art === "artikel") verlinke(w.artikel);
    else if (onneu) {
      const neu = await onneu(w.titel, w.ziel);
      if (neu) verlinke(neu);
    }
  }

  function taste(e: KeyboardEvent) {
    if (!at || auswahl.length === 0) return;
    if (e.key === "ArrowDown") {
      e.preventDefault();
      gewaehlt = (gewaehlt + 1) % auswahl.length;
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      gewaehlt = (gewaehlt - 1 + auswahl.length) % auswahl.length;
    } else if (e.key === "Enter" || e.key === "Tab") {
      e.preventDefault();
      void nimm(gewaehlt);
    } else if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      at = null;
    }
  }

  // ---------- Bilder ----------

  async function legeAb(dateien: File[]) {
    for (const datei of dateien) {
      try {
        const name = datei.name && datei.name !== "image.png" ? datei.name : `Bild.${datei.type.split("/")[1] || "png"}`;
        const pfad = await legeBildAb(bereich, name, datei);
        const alt = name.replace(/\.[^.]+$/, "");
        fuegeEin(`![${alt}](${pfad})`);
      } catch (f) {
        z.melde(`Das Bild ließ sich nicht einfügen: ${fehlertext(f)}`, null, "fehler");
      }
    }
  }

  const bilder = (liste: FileList | null | undefined) => (nurtext ? [] : [...(liste ?? [])]).filter((d) => d.type.startsWith("image/"));

  function einfuegen(e: ClipboardEvent) {
    const dateien = bilder(e.clipboardData?.files);
    if (dateien.length === 0) {
      const text = e.clipboardData?.getData("text/plain") ?? "";
      const html = e.clipboardData?.getData("text/html") || null;
      const neu = (text || html) && oneinfuegen ? oneinfuegen(text, html) : null;
      if (neu === null) return;
      e.preventDefault();
      fuegeEin(neu);
      return;
    }
    e.preventDefault();
    void legeAb(dateien);
  }

  function ablegen(e: DragEvent) {
    const dateien = bilder(e.dataTransfer?.files);
    if (dateien.length === 0) return;
    e.preventDefault();
    void legeAb(dateien);
  }

  const zeigen = $derived(at !== null && auswahl.length > 0);
</script>

<div class="schreibfeld">
  <textarea
    bind:this={feld}
    bind:value={wert}
    {id}
    aria-label={beschriftung}
    aria-controls={zeigen ? `${id}-liste` : undefined}
    aria-activedescendant={zeigen ? `${id}-${gewaehlt}` : undefined}
    rows={zeilen}
    spellcheck="true"
    lang="de"
    oninput={() => {
      passeAn();
      pruefeAt();
    }}
    onclick={pruefeAt}
    onkeyup={(e) => {
      if (e.key === "ArrowLeft" || e.key === "ArrowRight" || e.key === "Home" || e.key === "End") pruefeAt();
    }}
    onkeydown={taste}
    onfocus={() => onfokus?.()}
    onblur={() =>
      setTimeout(() => {
        at = null;
        if (document.activeElement !== feld) onverlassen?.();
      }, 150)}
    onpaste={einfuegen}
    ondragover={(e) => {
      if (e.dataTransfer?.types.includes("Files")) e.preventDefault();
    }}
    ondrop={ablegen}
  ></textarea>
  {#if zeigen}
    <ul class="vorschlaege" id={`${id}-liste`} role="listbox" aria-label="Artikel verlinken">
      {#each treffeWahl as w, i (w.art === "artikel" ? w.artikel.kennung : i)}
        {@render zeile(w, i)}
      {/each}
      {#if neuWahl.length > 0}
        <li role="presentation" class="gruppe">
          <ul class="neuliste" role="group" aria-label="Neu anlegen in">
            {#each neuWahl as w, j (w.art === "neu" ? `${w.ziel?.typ}/${w.ziel?.unter ?? ""}` : j)}
              {@render zeile(w, treffeWahl.length + j)}
            {/each}
          </ul>
        </li>
      {/if}
    </ul>
  {/if}
</div>

{#snippet zeile(w: Wahl, i: number)}
  <!-- Die Tastatur bedient die Liste über das Textfeld (Pfeile, Enter). -->
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <li id={`${id}-${i}`} role="option" aria-selected={i === gewaehlt} onmousedown={(e) => e.preventDefault()} onclick={() => nimm(i)} onmouseenter={() => (gewaehlt = i)}>
    {#if w.art === "artikel"}
      <span class="titel">{w.artikel.titel}</span>
      {#if w.artikel.unter}<span class="leise">{w.artikel.unter}</span>{/if}
      {#if verlinkt.includes(w.artikel.kennung)}<span class="schon">schon verlinkt</span>{/if}
    {:else if w.ziel}
      <span class="neu">„{w.titel}“</span>
      <span class="leise">neu in {w.ziel.name}</span>
    {:else}
      <span class="neu">„{w.titel}“ als neuen Artikel anlegen</span>
    {/if}
  </li>
{/snippet}

<style>
  .schreibfeld {
    position: relative;
  }
  textarea {
    display: block;
    width: 100%;
    min-height: 3.5rem;
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--akzent);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    line-height: 1.6;
    resize: none;
    overflow: hidden;
  }
  .vorschlaege {
    position: absolute;
    z-index: 30;
    left: var(--abstand-3);
    top: calc(100% + var(--abstand-1));
    min-width: 18rem;
    max-width: 30rem;
    margin: 0;
    padding: var(--abstand-1);
    list-style: none;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  li {
    display: flex;
    flex-wrap: wrap;
    gap: 0 var(--abstand-2);
    align-items: baseline;
    padding: var(--abstand-2);
    border-radius: var(--ecke-1);
    cursor: pointer;
  }
  li.gruppe {
    display: block;
    padding: 0;
    margin-top: var(--abstand-1);
    border-top: var(--rahmen) solid var(--rand);
    padding-top: var(--abstand-1);
    cursor: default;
  }
  /* Fünf Zeilen sind sichtbar, der Rest scrollt. */
  .neuliste {
    margin: 0;
    padding: 0;
    list-style: none;
    max-height: calc(5 * (1.6em + 2 * var(--abstand-2)));
    overflow-y: auto;
  }
  .neuliste li {
    flex-wrap: nowrap;
    line-height: 1.6;
    white-space: nowrap;
  }
  li[aria-selected="true"] {
    background: var(--flaeche-3);
    box-shadow: inset 3px 0 0 var(--akzent);
  }
  .titel {
    font-weight: 600;
  }
  .leise,
  .schon {
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .schon {
    color: var(--warnung);
  }
  .neu {
    color: var(--akzent-text);
  }
</style>
