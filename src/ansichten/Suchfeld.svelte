<script lang="ts">
  // Das Suchfeld des Wikis, in der Seitenleiste und in der Schnellsuche
  // (Strg+K). Schon beim Tippen erscheinen Treffer, Titel zuerst. Pfeiltasten
  // wählen, Enter öffnet den gewählten Treffer, Strg+Enter in neuem Tab.
  // Daneben führt „Suche mit Filtern“ zur vollen Suchseite. Darunter wählt ein
  // Schalter „Nur Titel“ oder „Titel und Text“; die Wahl gilt überall.
  import Geheimtruhe from "./Geheimtruhe.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { ladeZuletztGelesen, LEERE_SUCHE, sucheImWiki, type Kurz, type Suchtreffer } from "../lib/kern";
  import { artikelseite, suchseite } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  type Props = {
    bereich: string;
    /** Wird nach dem Öffnen eines Treffers oder mit Esc gerufen. */
    onfertig?: () => void;
    /** Zeigt, solange nichts getippt ist, die zuletzt gelesenen Artikel (0.5.3). */
    mitZuletzt?: boolean;
  };
  let { bereich, onfertig, mitZuletzt = false }: Props = $props();

  const z = holeZustand();
  const ANZAHL = 8;
  const id = `suche-${Math.random().toString(36).slice(2, 8)}`;

  let text = $state("");
  let treffer = $state<Suchtreffer[]>([]);
  let gesamt = $state(0);
  let gewaehlt = $state(0);
  let offen = $state(false);
  let nummer = 0;

  type Eintrag = { bereich: string; artikel: Kurz; kategorie: string | null };
  let gelesen = $state<Eintrag[]>([]);
  $effect(() => {
    const b = bereich;
    gelesen = [];
    if (!mitZuletzt) return;
    let aktuell = true;
    Promise.resolve(ladeZuletztGelesen(b)).then(
      (l) => aktuell && (gelesen = (l ?? []).map((x) => ({ ...x, bereich: b })).filter((x) => artikelseite(b, x.artikel.kennung) !== z.flaeche.aktiveSeite).slice(0, ANZAHL)),
      () => {},
    );
    return () => (aktuell = false);
  });
  const leer = $derived(text.trim() === "");
  /** Was die Pfeiltasten durchgehen: Treffer oder, vor dem Tippen, zuletzt Gelesenes. */
  const auswahl = $derived<Eintrag[]>(leer ? gelesen : treffer);

  // Kurz nach dem letzten Tastendruck wird gesucht; ältere Antworten zählen nicht mehr.
  $effect(() => {
    const suche = text.trim();
    const b = bereich;
    const umfang = z.suchumfang;
    const meine = ++nummer;
    if (!suche) {
      treffer = [];
      gesamt = 0;
      gewaehlt = 0;
      return;
    }
    const warten = setTimeout(() => {
      sucheImWiki(b, { ...LEERE_SUCHE, text: suche, umfang, anzahl: ANZAHL }).then(
        (e) => {
          if (meine !== nummer) return;
          treffer = e.treffer;
          gesamt = e.gesamt;
          gewaehlt = 0;
        },
        () => {},
      );
    }, 120);
    return () => clearTimeout(warten);
  });

  function oeffne(t: Eintrag, neuerTab: boolean) {
    const seite = artikelseite(t.bereich, t.artikel.kennung);
    z.suchziel = "im_titel" in t && !t.im_titel && text.trim() ? { seite, text: text.trim() } : null;
    if (neuerTab) z.flaeche.oeffne(seite);
    else z.flaeche.zeige(seite);
    schliesse();
  }

  function mitFiltern() {
    z.flaeche.zeige(suchseite(bereich, text));
    schliesse();
  }

  function schliesse() {
    text = "";
    offen = false;
    onfertig?.();
  }

  function taste(e: KeyboardEvent) {
    if (e.key === "ArrowDown" && auswahl.length > 0) {
      e.preventDefault();
      offen = true;
      gewaehlt = (gewaehlt + 1) % auswahl.length;
    } else if (e.key === "ArrowUp" && auswahl.length > 0) {
      e.preventDefault();
      gewaehlt = (gewaehlt - 1 + auswahl.length) % auswahl.length;
    } else if (e.key === "Enter") {
      e.preventDefault();
      if (auswahl[gewaehlt]) oeffne(auswahl[gewaehlt], e.ctrlKey);
    } else if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      schliesse();
    }
  }

  const zeigen = $derived(offen && (!leer || gelesen.length > 0));
</script>

<div class="suchfeld">
  <div class="reihe">
    <input
      bind:value={text}
      type="search"
      role="combobox"
      aria-label="Im Wiki suchen"
      aria-expanded={zeigen}
      aria-controls={`${id}-liste`}
      aria-activedescendant={zeigen && auswahl[gewaehlt] ? `${id}-${gewaehlt}` : undefined}
      aria-autocomplete="list"
      placeholder="Suchen …"
      autocomplete="off"
      spellcheck="false"
      oninput={() => (offen = true)}
      onfocus={() => (offen = true)}
      onblur={() => setTimeout(() => (offen = false), 150)}
      onkeydown={taste}
    />
    <Knopf art="still" onclick={mitFiltern}>Suche mit Filtern</Knopf>
  </div>
  <div class="umfang" role="radiogroup" aria-label="Worin suchen">
    <label><input type="radio" name={`${id}-umfang`} bind:group={z.suchumfang} value="nur_titel" /> Nur Titel</label>
    <label><input type="radio" name={`${id}-umfang`} bind:group={z.suchumfang} value="titel_und_text" /> Titel und Text</label>
  </div>
  {#if zeigen}
    <ul class="treffer" id={`${id}-liste`} role="listbox" aria-label={leer ? "Zuletzt gelesen" : "Treffer"}>
      {#if leer}<li class="leer" role="presentation">Zuletzt gelesen</li>{/if}
      {#each auswahl as t, i (`${t.bereich}:${t.artikel.kennung}`)}
        <!-- Die Tastatur bedient die Liste über das Suchfeld (Pfeile, Enter). -->
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <li
          id={`${id}-${i}`}
          role="option"
          aria-selected={i === gewaehlt}
          data-seite={artikelseite(t.bereich, t.artikel.kennung)}
          onmousedown={(e) => e.preventDefault()}
          onclick={(e) => oeffne(t, e.ctrlKey)}
          onmouseenter={() => (gewaehlt = i)}
        >
          <span class="titel">{t.artikel.titel}<Geheimtruhe artikel={t.artikel} /></span>
          {#if t.kategorie}<span class="ort">{t.kategorie}{t.artikel.unter ? ` › ${t.artikel.unter}` : ""}</span>{/if}
          {#if t.artikel.nur_spielleitung || ("im_titel" in t && !t.im_titel && (t as Suchtreffer).ausschnitt_geheim)}
            <span class="geheim"><Zeichen name="schloss" /> Nur Spielleitung</span>
          {/if}
        </li>
      {:else}
        <li class="leer" role="presentation">Nichts gefunden.</li>
      {/each}
      {#if !leer && gesamt > treffer.length}
        <li class="mehr" role="presentation">
          <button type="button" onmousedown={(e) => e.preventDefault()} onclick={mitFiltern}>Alle {gesamt} Treffer zeigen</button>
        </li>
      {/if}
    </ul>
  {/if}
</div>

<style>
  .suchfeld {
    position: relative;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
    align-items: center;
  }
  .umfang {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1) var(--abstand-3);
    margin-top: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .umfang label {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-1);
    cursor: pointer;
  }
  .umfang input {
    accent-color: var(--akzent);
  }
  input[type="search"] {
    flex: 1 1 8rem;
    min-width: 0;
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
  }
  input[type="search"]::placeholder {
    color: var(--text-leise);
    opacity: 0.7;
  }
  .treffer {
    position: absolute;
    z-index: 20;
    top: calc(100% + var(--abstand-1));
    left: 0;
    right: 0;
    overflow-wrap: anywhere;
    max-height: 60vh;
    overflow-y: auto;
    margin: 0;
    padding: var(--abstand-1);
    list-style: none;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  li[role="option"] {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0 var(--abstand-2);
    padding: var(--abstand-2);
    border-radius: var(--ecke-1);
    cursor: pointer;
  }
  li[aria-selected="true"] {
    background: var(--flaeche-3);
    box-shadow: inset 3px 0 0 var(--akzent);
  }
  .titel {
    font-weight: 600;
  }
  .ort,
  .leer {
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .leer {
    padding: var(--abstand-2);
  }
  .geheim {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-1);
    font-size: 0.75rem;
    font-weight: 600;
    color: var(--warnung);
  }
  .mehr button {
    width: 100%;
    padding: var(--abstand-2);
    border: 0;
    background: none;
    color: var(--akzent-text);
    font: inherit;
    font-size: var(--text-klein);
    text-align: left;
    cursor: pointer;
  }
</style>
