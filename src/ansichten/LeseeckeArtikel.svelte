<script lang="ts" module>
  const OFFEN = "kaiserreich.leseecke-im-lesemodus";
  /** Ob sie im Lesemodus aufgeklappt ist. Das gilt für jeden Artikel, auch nach dem Neustart. */
  const lesemodus = $state({ offen: liesOffen() });
  function liesOffen() {
    try {
      return globalThis.localStorage?.getItem(OFFEN) === "ja";
    } catch {
      return false;
    }
  }
</script>

<script lang="ts">
  // „Meine Lese-Ecke“ unter einem Artikel: Ordner, Spitznamen und die
  // eigenen Notizen. Alles gehört dem Nutzer und liegt getrennt vom Artikel. Jede
  // Änderung wird sofort gespeichert; Strg+Z nimmt sie zurück.
  import Knopf from "../design/Knopf.svelte";
  import Notiztext from "./Notiztext.svelte";
  import Textverweis from "./Textverweis.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { type LeseEcke } from "../lib/kern";
  import { ladeLeseecke, leseecken, merkeAenderung, mitNotiz } from "../lib/leseecke.svelte";
  import { findeOrdner, legeArtikel, mitNeuemOrdner, nimmArtikel } from "../lib/leseordner";
  import { Notizfeld } from "../lib/notizfeld.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  /** `frueher`: Kennungen von Artikeln, die in diesem aufgegangen sind. */
  let { bereich, kennung, frueher = [], titel, knapp = false }: { bereich: string; kennung: string; frueher?: string[]; titel: string; knapp?: boolean } = $props();
  const z = holeZustand();

  $effect(() => {
    if (!leseecken[bereich]) ladeLeseecke(bereich).catch(() => {});
  });

  const ecke = $derived(leseecken[bereich]);
  const ordner = $derived(ecke?.ordner ?? []);
  const notizen = $derived((ecke?.notiz ?? []).filter((n) => n.artikel === kennung || frueher.includes(n.artikel ?? "")).sort((a, b) => b.geaendert.localeCompare(a.geaendert)));
  const spitznamen = $derived(ecke?.spitznamen?.[kennung] ?? []);

  const feld = new Notizfeld("Deine Notiz zu einem Artikel");
  let spitzText = $state("");
  let neuerOrdner = $state("");
  // Das Feld übernimmt den gespeicherten Stand, wenn er sich ändert.
  $effect(() => {
    spitzText = spitznamen.join(", ");
  });

  /** Liefert, ob das Speichern geklappt hat. */
  const aendere = (name: string, aendern: (e: LeseEcke) => LeseEcke, meldung?: string, welt = bereich) => merkeAenderung(z, welt, name, aendern, meldung);

  const schalteOrdner = (name: string, rein: boolean) =>
    void aendere(rein ? `In Ordner „${name}“ gelegt` : `Aus Ordner „${name}“ entfernt`, (e) => (rein ? legeArtikel(e, kennung, null, name) : nimmArtikel(e, kennung, name)));

  function legeOrdnerAn(ev: SubmitEvent) {
    ev.preventDefault();
    const name = neuerOrdner.trim();
    if (!name) return;
    neuerOrdner = "";
    const schon = findeOrdner(ordner, name);
    void aendere(schon ? `In Ordner „${schon.name}“ gelegt` : `Ordner „${name}“ angelegt`, (e) => mitNeuemOrdner(e, name, null, [kennung]), `„${titel}“ liegt jetzt im ${schon ? "" : "neuen "}Ordner „${schon?.name ?? name}“.`);
  }

  function speichereSpitznamen() {
    const namen = spitzText
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean);
    if (namen.join(", ") === spitznamen.join(", ")) return;
    void aendere("Spitznamen geändert", (e) => ({ ...e, spitznamen: { ...(e.spitznamen ?? {}), [kennung]: namen } }));
  }

  // Im Lesemodus nur eine Zeile (0.6.17). Eine angefangene Notiz hält sie offen.
  const zu = $derived(knapp && !lesemodus.offen && !feld.offen);
  function klappe() {
    lesemodus.offen = zu;
    try {
      localStorage.setItem(OFFEN, lesemodus.offen ? "ja" : "nein");
    } catch {
      // Ohne Speicher gilt es bis zum Neustart.
    }
  }

  let schreibkasten = $state<HTMLTextAreaElement | null>(null);
  function oeffne(id: string) {
    const n = notizen.find((x) => x.id === id);
    // Gespeichert wird vielleicht erst, wenn hier schon die nächste Seite steht.
    const [welt, artikel] = [bereich, kennung];
    void feld.oeffne(id, { text: n?.text, fuerAdmin: n?.fuer_admin }, (id) => {
      const neu = { id, artikel, text: feld.text, fuer_admin: feld.fuerAdmin, geaendert: new Date().toISOString() };
      return aendere(id ? "Notiz geändert" : "Notiz angelegt", (e) => mitNotiz(e, neu), undefined, welt);
    });
  }

  function loescheNotiz(id: string) {
    void aendere("Notiz gelöscht", (e) => ({ ...e, notiz: (e.notiz ?? []).filter((n) => n.id !== id) }), "Die Notiz ist gelöscht. Strg+Z holt sie zurück.");
  }
</script>

<section class="lesecke" class:zu aria-labelledby="lesecke-titel">
  <h2 id="lesecke-titel">
    {#if knapp}
      <button type="button" class="klappe" aria-expanded={!zu} disabled={!!feld.offen} title={feld.offen ? "Erst die angefangene Notiz speichern oder abbrechen" : undefined} onclick={klappe}><Zeichen name="buch" /> Meine Lese-Ecke{#if zu && notizen.length}<span class="leise klein">{notizen.length === 1 ? "1 Notiz" : `${notizen.length} Notizen`}</span>{/if}<span aria-hidden="true">{zu ? "▸" : "▾"}</span></button>
    {:else}<Zeichen name="buch" /> Meine Lese-Ecke{/if}
  </h2>
  {#if !zu}
  <p class="leise klein">Nur für dich. Kein Import ändert etwas daran; mit der persönlichen Cloud ist sie auf all deinen Geräten gleich.</p>

  <div class="feld">
    <span class="beschriftung">Ordner</span>
    <div class="ordner">
      {#each ordner as o (o.name)}
        {@const drin = o.artikel.includes(kennung)}
        <button type="button" class="marke" class:drin aria-pressed={drin} onclick={() => schalteOrdner(o.name, !drin)}>
          {o.name}{#if o.voruebergehend}<span class="leise"> · vorübergehend</span>{/if}
        </button>
      {/each}
      <form class="neu" onsubmit={legeOrdnerAn}>
        <input bind:value={neuerOrdner} aria-label="Neuer Ordner" placeholder="Neuer Ordner" />
        <Knopf art="still" type="submit" disabled={!neuerOrdner.trim()}><Zeichen name="plus" /> Anlegen</Knopf>
      </form>
    </div>
  </div>

  <label class="feld">
    <span class="beschriftung">Meine Spitznamen, mit Komma getrennt</span>
    <input bind:value={spitzText} onblur={speichereSpitznamen} onkeydown={(e) => e.key === "Enter" && speichereSpitznamen()} placeholder="Die Suche findet den Artikel auch darüber" />
  </label>

  {#snippet schreibfeld()}
    <form class="schreiben" onsubmit={(ev) => (ev.preventDefault(), void feld.speichere())}>
      <textarea bind:this={schreibkasten} bind:value={feld.text} readonly={feld.speichert} rows="4" aria-label="Meine Notiz" placeholder="Eigene Gedanken zu diesem Artikel"></textarea>
      <Textverweis {bereich} feld={schreibkasten} text={feld.text} ontext={(t) => (feld.text = t)} />
      <div class="reihe">
        {#if z.schutz?.spieler}<label class="haken"><input type="checkbox" checked={!feld.fuerAdmin} onchange={(e) => (feld.fuerAdmin = !e.currentTarget.checked)} /> Nur für mich</label>{/if}
        <Knopf art="neben" type="submit" disabled={!feld.text.trim() || feld.speichert}>Notiz speichern</Knopf>
        <Knopf art="still" onclick={() => feld.schliesse()}>Abbrechen</Knopf>
      </div>
      {#if feld.fuerAdmin && z.schutz?.spieler}<p class="leise klein">Die Spielleitung sieht diese Notiz spätestens eine Minute nach dem Speichern, solange deine persönliche Cloud an ist.</p>{/if}
    </form>
  {/snippet}

  <div class="feld">
    <div class="reihe">
      <span class="beschriftung">Meine Notizen{notizen.length ? ` · ${notizen.length}` : ""}</span>
      {#if feld.offen !== "neu"}<Knopf art="still" onclick={() => oeffne("neu")}><Zeichen name="plus" /> Neue Notiz</Knopf>{/if}
    </div>
    {#if feld.offen === "neu"}{@render schreibfeld()}{/if}
    <ul class="notizen">
      {#each notizen as n (n.id)}
        <li>
          {#if feld.offen === n.id}
            {@render schreibfeld()}
          {:else}
            <p class="notiztext"><Notiztext {bereich} text={n.text} artikel={leseecken[bereich]?.artikel} /></p>
            <div class="reihe klein">
              <span class="leise">{new Date(n.geaendert).toLocaleDateString("de-DE")}{n.fuer_admin ? " · auch für die Spielleitung" : " · nur für mich"}</span>
              <Knopf art="still" onclick={() => oeffne(n.id)}>Ändern</Knopf>
              <Knopf art="still" onclick={() => loescheNotiz(n.id)}>Löschen</Knopf>
            </div>
          {/if}
        </li>
      {/each}
    </ul>
  </div>
  {/if}
</section>

<style>
  .lesecke {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    margin-top: var(--abstand-6);
    padding: var(--abstand-4);
    border: var(--rahmen) dashed var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    font-size: var(--text-normal);
  }
  .lesecke.zu {
    padding: var(--abstand-1) var(--abstand-3);
  }
  .klappe {
    display: flex;
    gap: var(--abstand-2);
    align-items: center;
    width: 100%;
    min-height: var(--ziel);
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .klappe:disabled {
    cursor: default;
  }
  .zu .klappe {
    font-size: var(--text-normal);
  }
  h2 {
    display: flex;
    gap: var(--abstand-2);
    align-items: center;
    margin: 0;
    font-family: var(--schrift-titel);
    font-size: var(--text-gross);
  }
  p {
    margin: 0;
  }
  .feld {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .beschriftung {
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .ordner,
  .reihe,
  .neu {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: center;
  }
  .marke {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    background: none;
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  .marke.drin {
    border-color: var(--akzent);
    background: var(--flaeche-2);
    font-weight: 600;
  }
  input:not([type="checkbox"]),
  textarea {
    min-height: var(--ziel);
    padding: var(--abstand-1) var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  textarea {
    resize: vertical;
  }
  .schreiben {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .notizen {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .notizen li {
    padding-left: var(--abstand-3);
    border-left: var(--rahmen) solid var(--rand);
  }
  .notiztext {
    white-space: pre-wrap;
  }
  .haken {
    display: inline-flex;
    gap: var(--abstand-1);
    align-items: center;
    cursor: pointer;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
