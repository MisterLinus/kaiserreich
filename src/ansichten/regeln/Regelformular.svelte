<script lang="ts">
  // Einen Eintrag anlegen oder ändern (0.6.1). „In den Entwurf“ merkt ihn nur
  // vor. Für die Charaktere gilt er erst nach dem Prüfen und Übernehmen.
  import { getContext, onDestroy, setContext, untrack } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import { fehlertext, type Regeleintrag } from "../../lib/kern";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { AKTIONSARTEN, BEGRENZT, BEZUG, entruempelt, hatTeil } from "../../lib/regelwerk";
  import { ungespeichert } from "../../lib/ungespeichert.svelte";
  import Formel from "./Formel.svelte";
  import Wirkungen from "./Wirkungen.svelte";
  import Zahlfeld from "./Zahlfeld.svelte";

  let { eintrag, onfertig }: { eintrag: Regeleintrag; onfertig: () => void } = $props();
  const falsche = new SvelteSet<string>();
  setContext("falscheZahlen", falsche);

  const abschrift = () => $state.snapshot(eintrag) as Regeleintrag;
  let e = $state<Regeleintrag>(untrack(abschrift));
  // Felder als Liste, damit man auch die Überschrift ändern kann.
  let felder = $state(untrack(() => Object.entries(eintrag.felder ?? {}).map(([name, text]) => ({ name, text }))));
  let namen = $state(untrack(() => (eintrag.andere_namen ?? []).join(", ")));
  let offen = $state(untrack(() => (eintrag.offen ?? []).join("\n")));
  let fehler = $state<string | null>(null);
  let speichert = $state(false);

  const teile = (text: string, trenner: RegExp) => text.split(trenner).map((t) => t.trim()).filter(Boolean);
  const fertig = $derived(
    entruempelt({
      ...($state.snapshot(e) as Regeleintrag),
      name: e.name.trim(),
      felder: Object.fromEntries(felder.filter((f) => f.name.trim() && f.text.trim()).map((f) => [f.name.trim(), f.text])),
      andere_namen: teile(namen, /,/),
      offen: teile(offen, /\n/),
    }),
  );
  /** Gleich, egal in welcher Reihenfolge die Angaben stehen. */
  const abdruck = (x: unknown): string => (Array.isArray(x) ? `[${x.map(abdruck)}]` : x && typeof x === "object" ? `{${Object.entries(x).filter(([, w]) => w !== undefined).sort(([a], [b]) => (a < b ? -1 : 1)).map(([k, w]) => `${k}:${abdruck(w)}`)}}` : JSON.stringify(x));
  const vorher = untrack(() => abdruck(entruempelt(abschrift())));
  const neu = untrack(() => !buch.finde(eintrag.id));
  const geaendert = $derived(neu ? !!fertig.name || Object.keys(fertig).length > 3 : abdruck(fertig) !== vorher || falsche.size > 0);

  const gruppen = $derived([...new Set(buch.eintraege.filter((x) => x.liste === e.liste).map((x) => x.gruppe ?? ""))].filter(Boolean));
  // Diese Gruppen rechnen mit, deshalb nur zur Auswahl.
  const festeGruppe = $derived(e.liste === "probe" ? buch.eintraege.filter((x) => x.liste === "probengruppe") : null);
  const feldnamen = $derived([...new Set(buch.eintraege.filter((x) => x.liste === e.liste).flatMap((x) => Object.keys(x.felder ?? {})))]);
  const bezug = $derived(BEZUG[e.liste]);
  const bezugswahl = $derived(buch.eintraege.filter((x) => (bezug?.listen ?? []).includes(x.liste) && !(e.liste !== "kombination" && e.bezug?.includes(x.id))));
  const quellen = $derived([{ wert: "level", anzeige: "Level" }, ...buch.eintraege.filter((x) => ["grundwert", "wert", "probe"].includes(x.liste)).map((x) => (x.liste === "probe" ? { wert: `probe:${x.id}`, anzeige: `Punkte in ${x.name}` } : { wert: x.id, anzeige: x.name }))]);
  const vorraete = $derived(buch.eintraege.filter((x) => x.liste === "vorrat"));
  const elemente = $derived(buch.eintraege.filter((x) => x.liste === "element"));
  const schalte = (liste: string[] | undefined, wert: string) => (liste?.includes(wert) ? liste.filter((x) => x !== wert) : [...(liste ?? []), wert]);

  async function speichere(): Promise<boolean> {
    if (!fertig.name || falsche.size) {
      fehler = !fertig.name ? "Der Name fehlt." : "Eine der Zahlen lässt sich nicht lesen. Sie ist rot umrandet.";
      return false;
    }
    speichert = true;
    try {
      await buch.aendere(fertig);
      return true;
    } catch (f) {
      fehler = fehlertext(f);
      return false;
    } finally {
      speichert = false;
    }
  }
  const tab = getContext<number | undefined>("tab") ?? 0;
  let geschlossen = false;
  onDestroy(ungespeichert.melde(tab, { name: () => `Regel „${e.name || "ohne Namen"}“`, offen: () => !geschlossen && geaendert, sichere: speichere }));
  function schliesse() {
    geschlossen = true;
    onfertig();
  }
</script>

<form
  class="formular"
  onsubmit={async (x) => {
    x.preventDefault();
    if (await speichere()) schliesse();
  }}
>
  <label><span>Name</span><input type="text" bind:value={e.name} maxlength="120" /></label>
  {#if festeGruppe}
    <label><span>Gruppe</span>
      <select value={e.gruppe ?? ""} onchange={(x) => (e.gruppe = x.currentTarget.value)}>
        <option value="">Bitte wählen</option>
        {#each festeGruppe as g (g.id)}<option value={g.id}>{g.name}</option>{/each}
      </select>
    </label>
  {:else if gruppen.length || e.gruppe}
    <label><span>Gruppe</span><input type="text" value={e.gruppe ?? ""} oninput={(x) => (e.gruppe = x.currentTarget.value)} list="regelgruppen" maxlength="80" /></label>
    <datalist id="regelgruppen">{#each gruppen as g (g)}<option value={g}></option>{/each}</datalist>
  {/if}
  <label><span>Kurztext, wie er auf dem Bogen steht</span><textarea rows="3" value={e.text ?? ""} oninput={(x) => (e.text = x.currentTarget.value)}></textarea></label>
  <label><span>Ausführliche Erklärung</span><textarea rows="4" value={e.erklaerung ?? ""} oninput={(x) => (e.erklaerung = x.currentTarget.value)}></textarea></label>

  {#if hatTeil(e, "bezug")}
    <fieldset>
      <legend>{bezug?.titel ?? "Gehört zu"}</legend>
      <div class="reihe">
        {#each e.bezug ?? [] as id, i (i)}
          <span class="marke">{buch.finde(id)?.name ?? id}<button type="button" aria-label={`${buch.finde(id)?.name ?? id} entfernen`} onclick={() => (e.bezug = e.bezug?.filter((_, j) => j !== i))}>×</button></span>
        {/each}
        {#if (e.bezug?.length ?? 0) < (bezug?.hoechstens ?? Infinity)}
          <!-- Proben würfeln manchmal zweimal auf denselben Wert, deshalb bleibt dort alles wählbar. -->
          <select
            aria-label="Hinzufügen"
            value=""
            onchange={(x) => {
              if (x.currentTarget.value) e.bezug = [...(e.bezug ?? []), x.currentTarget.value];
              x.currentTarget.value = "";
            }}
          >
            <option value="">Hinzufügen …</option>
            {#each e.liste === "probe" ? buch.eintraege.filter((x) => x.liste === "grundwert") : bezugswahl as x (x.id)}<option value={x.id}>{x.name}</option>{/each}
          </select>
        {/if}
      </div>
    </fieldset>
  {/if}

  {#if hatTeil(e, "aktionen")}
    <fieldset>
      <legend>Aktionsart</legend>
      <div class="reihe">
        {#each AKTIONSARTEN as a (a.wert)}
          <label class="haken"><input type="checkbox" checked={e.aktionsarten?.includes(a.wert) ?? false} onchange={() => (e.aktionsarten = schalte(e.aktionsarten, a.wert))} />{a.anzeige}</label>
        {/each}
      </div>
    </fieldset>
    <fieldset>
      <legend>Begrenzung und Kosten</legend>
      {#each e.begrenzungen ?? [] as b, i (i)}
        <div class="reihe">
          <input type="number" min="1" max="99" aria-label="Wie oft" value={b.anzahl ?? 1} oninput={(x) => (e.begrenzungen![i] = { ...b, anzahl: Math.max(1, Math.trunc(Number(x.currentTarget.value) || 1)) })} />
          <select aria-label="Zeitraum" value={b.je ?? "kampf"} onchange={(x) => (e.begrenzungen![i] = { ...b, je: x.currentTarget.value })}>{#each BEGRENZT as z (z.wert)}<option value={z.wert}>{z.anzeige}</option>{/each}</select>
          <Knopf art="still" onclick={() => (e.begrenzungen = e.begrenzungen?.filter((_, j) => j !== i))}>Entfernen</Knopf>
        </div>
      {/each}
      {#each e.kosten ?? [] as k, i (i)}
        <div class="reihe">
          <Zahlfeld name="Kosten" bind:wert={() => k.menge, (menge) => (e.kosten![i] = { ...k, menge: menge ?? 0 })} />
          <select aria-label="Vorrat" value={k.vorrat ?? ""} onchange={(x) => (e.kosten![i] = { ...k, vorrat: x.currentTarget.value })}>{#each vorraete as v (v.id)}<option value={v.id}>{v.name}</option>{/each}</select>
          <Knopf art="still" onclick={() => (e.kosten = e.kosten?.filter((_, j) => j !== i))}>Entfernen</Knopf>
        </div>
      {/each}
      <div class="reihe">
        <Knopf onclick={() => (e.begrenzungen = [...(e.begrenzungen ?? []), { je: "kampf", anzahl: 1 }])}>Begrenzung hinzufügen</Knopf>
        {#if vorraete.length}<Knopf onclick={() => (e.kosten = [...(e.kosten ?? []), { vorrat: vorraete[0].id, menge: 1 }])}>Kosten hinzufügen</Knopf>{/if}
      </div>
    </fieldset>
  {/if}
  {#if hatTeil(e, "element") && (elemente.length || e.element)}
    <label><span>Element</span>
      <select value={e.element ?? ""} onchange={(x) => (e.element = x.currentTarget.value)}>
        <option value="">keins</option>
        {#each elemente as x (x.id)}<option value={x.id}>{x.name}</option>{/each}
      </select>
    </label>
  {/if}

  <fieldset>
    <legend>Weitere Angaben</legend>
    {#each felder as f, i (i)}
      <div class="feld">
        <input type="text" aria-label="Überschrift" placeholder="Überschrift" bind:value={f.name} list="regelfelder" maxlength="80" />
        <textarea rows="2" aria-label={f.name || "Text"} bind:value={f.text}></textarea>
        <Knopf art="still" aria-label={`Angabe ${f.name} entfernen`} onclick={() => (felder = felder.filter((_, j) => j !== i))}>Entfernen</Knopf>
      </div>
    {/each}
    <datalist id="regelfelder">{#each feldnamen as n (n)}<option value={n}></option>{/each}</datalist>
    <div class="reihe"><Knopf onclick={() => (felder = [...felder, { name: "", text: "" }])}>Angabe hinzufügen</Knopf></div>
  </fieldset>

  {#if hatTeil(e, "formel")}
    <fieldset><legend>Formel</legend><Formel bind:glieder={() => e.formel ?? [], (formel) => (e.formel = formel)} {quellen} /></fieldset>
  {/if}
  {#if hatTeil(e, "deckel")}
    <div class="reihe">
      <label><span>Höchstwert (leer: keiner)</span><Zahlfeld name="Höchstwert" leer bind:wert={() => e.deckel, (deckel) => (e.deckel = deckel)} /></label>
      <label><span>Runden</span>
        <select value={e.runden ?? ""} onchange={(x) => (e.runden = x.currentTarget.value)}>
          <option value="">ab der Hälfte auf</option><option value="ab">immer ab</option><option value="auf">immer auf</option>
          {#if e.runden && !["ab", "auf"].includes(e.runden)}<option value={e.runden}>ab der Hälfte auf</option>{/if}
        </select>
      </label>
    </div>
  {/if}
  {#if hatTeil(e, "tabelle")}
    <fieldset>
      <legend>Tabelle</legend>
      {#each e.tabelle ?? [] as t, i (i)}
        <div class="reihe">
          <label class="haken">Ab <Zahlfeld name={`Zeile ${i + 1}, ab`} bind:wert={() => t.ab, (ab) => (e.tabelle![i] = { ...t, ab: ab ?? 0 })} /></label>
          <label class="haken">gilt <Zahlfeld name={`Zeile ${i + 1}, Wert`} bind:wert={() => t.wert, (wert) => (e.tabelle![i] = { ...t, wert: wert ?? 0 })} /></label>
          <Knopf art="still" onclick={() => (e.tabelle = e.tabelle?.filter((_, j) => j !== i))}>Entfernen</Knopf>
        </div>
      {/each}
      <div class="reihe"><Knopf onclick={() => (e.tabelle = [...(e.tabelle ?? []), { ab: 0, wert: 0 }])}>Zeile hinzufügen</Knopf></div>
    </fieldset>
  {/if}
  {#if hatTeil(e, "wirkungen")}
    <fieldset class="ohne"><legend>Damit rechnet die App</legend><Wirkungen bind:wirkungen={() => e.wirkungen ?? [], (wirkungen) => (e.wirkungen = wirkungen)} /></fieldset>
  {/if}

  <label><span>Andere Schreibweisen, mit Komma getrennt</span><input type="text" bind:value={namen} /></label>
  <label><span>Noch ungeklärt, eine Zeile je Punkt</span><textarea rows="2" bind:value={offen}></textarea></label>
  <Schalter beschriftung="Nicht mehr wählbar, bleibt aber in vorhandenen Bögen" bind:an={() => e.nicht_waehlbar === true, (an) => (e.nicht_waehlbar = an)} />
  <Schalter beschriftung="Muss noch gegengelesen werden" bind:an={() => e.gegenlesen === true, (an) => (e.gegenlesen = an)} />

  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <div class="reihe unten">
    <Knopf art="haupt" type="submit" disabled={!geaendert || speichert}>In den Entwurf</Knopf>
    <Knopf onclick={schliesse}>{geaendert ? "Verwerfen" : "Schließen"}</Knopf>
    <span class="leise">Gilt erst, wenn du den Entwurf prüfst und übernimmst.</span>
  </div>
</form>

<style>
  .formular {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
  }
  .formular :global(label:not(.schalter, .haken)) {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .formular :global(:is(input:not([type="checkbox"]), select, textarea)) {
    min-height: var(--ziel);
    max-width: 100%;
    padding: var(--abstand-1) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
  }
  textarea {
    width: 100%;
    resize: vertical;
    line-height: var(--zeilenhoehe);
  }
  fieldset {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: 0;
    padding: var(--abstand-2) var(--abstand-3) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .ohne {
    padding: var(--abstand-2) 0 0;
    border: 0;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-4);
  }
  .haken {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
  }
  .feld {
    display: grid;
    grid-template-columns: minmax(8rem, 14rem) 1fr auto;
    align-items: start;
    gap: var(--abstand-2);
  }
  .marke {
    display: inline-flex;
    align-items: center;
    padding-left: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-2);
  }
  .marke button {
    min-width: 2.25rem;
    min-height: 2.25rem;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  input[type="number"] {
    width: 5rem;
  }
  .unten {
    position: sticky;
    bottom: 0;
    padding: var(--abstand-3) 0;
    background: var(--flaeche-1);
    border-top: var(--rahmen) solid var(--rand);
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
