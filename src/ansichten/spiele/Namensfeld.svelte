<script lang="ts">
  // Ein Name aus einer Vorschlagsliste. Ein Vorschlag füllt nur das Feld;
  // erst „Raten“ kostet einen Versuch. Bis 0.6.23 Teil von Kaiserle.
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";

  type Vorschlag = { kennung: string; titel: string; typ?: string };
  let { beschriftung, platzhalter, suche: hole, onraten }: {
    beschriftung: string;
    platzhalter: string;
    suche: (text: string) => Promise<Vorschlag[]>;
    /** Liefert, warum es nicht ging, sonst `null`. */
    onraten: (kennung: string) => Promise<string | null>;
  } = $props();
  const uid = $props.id();

  let text = $state("");
  let wahl = $state<Vorschlag | null>(null);
  let vorschlaege = $state<Vorschlag[]>([]);
  let markiert = $state(-1);
  let laeuft = $state(false);
  let meldung = $state<string | null>(null);
  let feld: HTMLInputElement | undefined = $state();
  let anfrage = 0;

  async function suche() {
    wahl = null;
    meldung = null;
    const n = ++anfrage;
    const v = text.trim() ? await hole(text).catch(() => []) : [];
    if (n !== anfrage) return;
    vorschlaege = v ?? [];
    markiert = vorschlaege.length ? 0 : -1;
  }
  function schliesse() {
    anfrage++;
    vorschlaege = [];
    markiert = -1;
  }
  function nimm(v: Vorschlag) {
    wahl = v;
    text = v.titel;
    schliesse();
    feld?.focus();
  }
  async function raten() {
    if (!wahl || laeuft) return;
    laeuft = true;
    meldung = await onraten(wahl.kennung);
    laeuft = false;
    if (!meldung) {
      wahl = null;
      text = "";
      feld?.focus();
    }
  }
  function taste(e: KeyboardEvent) {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      if (!vorschlaege.length) return;
      e.preventDefault();
      markiert = (markiert + (e.key === "ArrowDown" ? 1 : -1) + vorschlaege.length) % vorschlaege.length;
      document.getElementById(`${uid}-v${markiert}`)?.scrollIntoView?.({ block: "nearest" });
    } else if (e.key === "Enter") {
      e.preventDefault();
      if (vorschlaege[markiert]) nimm(vorschlaege[markiert]);
      else raten();
    } else if (e.key === "Escape" && vorschlaege.length) {
      e.stopPropagation();
      schliesse();
    }
  }
</script>

<div class="eingabe">
  <div class="feld">
    <input
      bind:this={feld}
      bind:value={text}
      type="text"
      role="combobox"
      autocomplete="off"
      spellcheck="false"
      aria-label={beschriftung}
      aria-expanded={vorschlaege.length > 0}
      aria-controls={`${uid}-liste`}
      aria-activedescendant={markiert >= 0 ? `${uid}-v${markiert}` : undefined}
      placeholder={platzhalter}
      oninput={suche}
      onkeydown={taste}
      onblur={schliesse}
    />
    <ul id={`${uid}-liste`} role="listbox" aria-label="Vorschläge" hidden={vorschlaege.length === 0}>
      {#each vorschlaege as v, i (v.kennung)}
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <li id={`${uid}-v${i}`} role="option" aria-selected={i === markiert} onmousedown={(e) => e.preventDefault()} onclick={() => nimm(v)}>
          <span>{v.titel}</span>{#if v.typ}<span class="leise klein">{v.typ}</span>{/if}
        </li>
      {/each}
    </ul>
  </div>
  <Knopf art="haupt" disabled={!wahl || laeuft} onclick={raten}>Raten</Knopf>
</div>
{#if meldung}<Hinweis art="warnung">{meldung}</Hinweis>{/if}

<style>
  .eingabe {
    display: flex;
    gap: var(--abstand-2);
  }
  .feld {
    position: relative;
    flex: 1;
  }
  input {
    box-sizing: border-box;
    width: 100%;
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .feld ul {
    position: absolute;
    z-index: 5;
    inset: calc(100% + 2px) 0 auto;
    max-height: 17rem;
    margin: 0;
    padding: var(--abstand-1);
    overflow-y: auto;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
    list-style: none;
  }
  .feld li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 0 var(--abstand-3);
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border-radius: var(--ecke-1);
    cursor: pointer;
  }
  .feld li:hover {
    background: var(--flaeche-2);
  }
  .feld li[aria-selected="true"] {
    background: var(--flaeche-3);
  }
</style>
