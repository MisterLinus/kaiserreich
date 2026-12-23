<script lang="ts">
  // Ein Profil: was es kann, Modell, Verwandte, Aufträge und Vorlagen (0.5.0,
  // Schritt 6), dazu seine Figur (Schritt 7). Was ein Auftrag darf, bestimmt nie das Profil, sondern der Kern.
  import { getContext, onMount, tick, untrack } from "svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Regler from "../../design/Regler.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import {
    entferneKiprofil, entferneKivorlage, fehlertext, ladeKiprofile, ladeKistand, ladeKivorlagen, speichereKiprofil, speichereKivorlage,
    type Kimodell, type Kiprofilanzeige, type Kivorlage, type Kivorlagenliste, type Kiwunsch,
  } from "../../lib/kern";
  import { ungespeichert } from "../../lib/ungespeichert.svelte";
  import { kiseite, profilnamen } from "../../lib/wiki.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Rueckfrage from "../Rueckfrage.svelte";
  import Auftragsdialog from "./Auftragsdialog.svelte";
  import Figur from "./Figur.svelte";
  import { frischesProfil, fuehreZusammen } from "./profilstand";
  import { ARTEN, modellname } from "./texte";
  import { beimZurueckkommen } from "./zurueck.svelte";

  let { bereich, id }: { bereich: string; id: string } = $props();
  const z = holeZustand();

  let anzeige = $state.raw<Kiprofilanzeige | null>(null);
  let gibtsNicht = $state(false);
  let modelle = $state.raw<Kimodell[]>([]);
  let vorlagen = $state.raw<Kivorlagenliste | null>(null);
  let ladefehler = $state<string | null>(null);
  let vorlagenfehler = $state<string | null>(null);
  /** Steht dort, wo gedrückt wurde: bei den Einstellungen, am Formular oder bei der Vorlage mit dieser Kennung. */
  let fehler = $state.raw<{ wo: string; text: string } | null>(null);
  let seite = $state<HTMLElement>();
  let laeuft = $state(false);
  let runde = 0;

  let name = $state("");
  let modell = $state("");
  let verwandte = $state(15);
  /** Eine neue Vorlage hat noch keine Kennung. */
  let formular = $state<{ id: string | null; name: string; text: string } | null>(null);

  let frage = $state.raw<"profil" | "formular" | Kivorlage | null>(null);
  let auftrag = $state.raw<Partial<Kiwunsch> | null>(null);
  let figur = $state<ReturnType<typeof Figur>>();
  /** Nach dem Zurücksetzen beginnt auch das Formular der Figur neu. */
  let figurrunde = $state(0);

  const p = $derived(anzeige?.profil);
  // Für den Tab.
  $effect(() => {
    if (p) profilnamen[p.id] = p.name;
  });
  const geaendert = $derived(!!p && (name !== p.name || modell !== p.modell || verwandte !== p.verwandte));
  const meine = $derived((vorlagen?.vorlagen ?? []).filter((v) => v.profil === id));
  const formularOffen = $derived.by(() => {
    if (!formular) return false;
    const f = formular;
    const alt = meine.find((v) => v.id === f.id);
    return f.name !== (alt?.name ?? "") || f.text !== (alt?.text ?? "");
  });
  const ohneArtikel = $derived((p?.funktionen ?? []).filter((a) => a === "bauauftrag" || a === "eigener"));
  const amArtikel = $derived((p?.funktionen ?? []).some((a) => a !== "bauauftrag" && a !== "korrektur"));

  const einstellungen = (x: Kiprofilanzeige["profil"]) => ({ name: x.name, modell: x.modell, verwandte: x.verwandte });
  function zeige(neu: Kiprofilanzeige) {
    anzeige = neu;
    ({ name, modell, verwandte } = neu.profil);
  }
  /** Was bei den Einstellungen gerade eingetippt ist, bleibt stehen. Der Rest gilt, wie er jetzt ist. */
  function uebernimm(neu: Kiprofilanzeige) {
    const jetzt = einstellungen(neu.profil);
    ({ name, modell, verwandte } = p ? fuehreZusammen(einstellungen(p), { name, modell, verwandte }, jetzt) : jetzt);
    anzeige = neu;
  }
  async function lade() {
    const [dies, gesucht] = [++runde, id];
    void ladeKivorlagen()
      .then((v) => dies === runde && ([vorlagen, vorlagenfehler] = [v, null]))
      .catch((f) => dies === runde && (vorlagenfehler = fehlertext(f)));
    try {
      const { profile } = await ladeKiprofile();
      if (dies !== runde) return;
      ladefehler = null;
      const neu = profile.find((x) => x.profil.id === gesucht);
      gibtsNicht = !neu;
      if (neu) uebernimm(neu);
      else anzeige = null;
    } catch (f) {
      if (dies === runde) ladefehler = fehlertext(f);
    }
  }
  $effect(() => {
    void id;
    untrack(() => {
      [anzeige, formular, fehler, gibtsNicht] = [null, null, null, false];
      void lade();
    });
  });
  beimZurueckkommen(() => void lade());
  // Ohne die Liste bleibt das Modell, wie es ist.
  onMount(() => void ladeKistand().then((s) => (modelle = s.modelle)).catch(() => {}));

  const modellwahl = $derived.by(() => {
    const alle = modelle.map((m) => ({ wert: m.id, anzeige: m.name }));
    return !modell || alle.some((m) => m.wert === modell) ? alle : [{ wert: modell, anzeige: modellname(modell) }, ...alle];
  });

  /** Führt etwas aus und liefert, ob es geklappt hat. */
  async function tu(wo: string, was: () => Promise<void>): Promise<boolean> {
    if (laeuft) return false;
    laeuft = true;
    fehler = null;
    try {
      await was();
      return true;
    } catch (f) {
      fehler = { wo, text: fehlertext(f) };
      return false;
    } finally {
      laeuft = false;
    }
  }
  /** Der gedrückte Knopf ist oft gleich weg oder gesperrt. */
  async function fokus(ziel: string) {
    await tick();
    seite?.querySelector<HTMLElement>(ziel)?.focus();
  }
  function schreibeVorlage(neu: typeof formular) {
    [formular, fehler] = [neu, null];
    void fokus(neu ? "form input" : ".neu button");
  }
  const speichere = () =>
    tu("einstellungen", async () => {
      if (!p || !name.trim()) throw "Das Profil braucht einen Namen.";
      const frisch = await frischesProfil(p.id);
      runde++;
      zeige(await speichereKiprofil({ ...frisch, ...fuehreZusammen(einstellungen(p), { name: name.trim(), modell, verwandte }, einstellungen(frisch)) }));
      z.melde("Das Profil ist gespeichert.");
    });
  const speichereVorlage = () =>
    tu("formular", async () => {
      if (!formular?.name.trim() || !formular.text.trim()) throw "Eine Vorlage braucht einen Namen und einen Text.";
      const { id: k, ...rest } = formular;
      const alt = meine.find((v) => v.id === k);
      runde++;
      vorlagen = await speichereKivorlage({ ...(alt ?? {}), name: rest.name.trim(), text: rest.text.trim(), profil: id });
      formular = null;
      z.melde("Die Vorlage ist gespeichert.");
    });
  function entferne() {
    const [was, standard] = [frage, anzeige?.standard];
    frage = null;
    if (!was || was === "formular") return schreibeVorlage(null);
    void tu(was === "profil" ? "einstellungen" : was.id, async () => {
      runde++;
      if (was !== "profil") {
        vorlagen = await entferneKivorlage(was.id);
        if (formular?.id === was.id) formular = null;
        return;
      }
      const neu = (await entferneKiprofil(id)).profile.find((x) => x.profil.id === id);
      if (standard && neu) {
        zeige(neu);
        figurrunde++;
        z.melde("Das Profil ist wieder, wie es mitgeliefert wurde.");
      } else {
        anzeige = null;
        formular = null;
        gibtsNicht = true;
        z.melde("Das Profil ist gelöscht.");
        z.flaeche.zeige(kiseite(bereich));
      }
    }).then(() => fokus(was === "profil" ? "#kieinstellungen" : "#kivorlagen"));
  }

  // Beim Schließen des Tabs oder Fensters fragt die App nach Ungespeichertem.
  onMount(() =>
    ungespeichert.melde(getContext<number>("tab") ?? 0, {
      name: () => `das Profil „${p?.name ?? id}“`,
      offen: () => geaendert || formularOffen || !!figur?.offen(),
      sichere: async () => (!geaendert || (await speichere())) && (!figur?.offen() || (await figur.speichere())) && (!formularOffen || (await speichereVorlage())),
    }),
  );
</script>

{#snippet meldung(wo: string)}{#if fehler?.wo === wo}<Hinweis art="fehler">{fehler.text}</Hinweis>{/if}{/snippet}

<div class="seite" bind:this={seite}>
<div class="kopf">
  <h1>KI-Profil{p ? ` „${p.name}“` : ""}</h1>
  <Knopf art="still" data-seite={kiseite(bereich)} onclick={() => z.flaeche.zeige(kiseite(bereich))}>Alle Profile</Knopf>
</div>

{#if ladefehler}<Hinweis art="fehler">{ladefehler}</Hinweis>{/if}
{#if gibtsNicht}<Hinweis art="warnung" ruhig>Dieses Profil gibt es nicht (mehr), oder seine Datei lässt sich nicht lesen.</Hinweis>{/if}
{#if anzeige && p}
  <section aria-labelledby="kiauftraggeben">
    <h2 id="kiauftraggeben">Auftrag</h2>
    {#if p.beschreibung}<p class="text">{p.beschreibung}</p>{/if}
    <p>Kann: {p.funktionen.map((a) => ARTEN[a]).join(", ")}</p>
    {#if amArtikel}<p class="leise">Geht es um einen Artikel, gibst du den Auftrag auf seiner Seite: im Menü „…“ mit „KI-Auftrag …“.</p>{/if}
    {#if ohneArtikel.length}
      <div><Knopf art="haupt" disabled={geaendert || laeuft} onclick={() => (auftrag = { profil: id })}>Auftrag geben</Knopf></div>
      {#if geaendert}<p class="leise">Speichere zuerst das Profil.</p>{/if}
    {/if}
  </section>

  <section aria-labelledby="kieinstellungen">
    <h2 id="kieinstellungen" tabindex="-1">Einstellungen</h2>
    <Textfeld beschriftung="Name" bind:wert={name} disabled={laeuft} />
    <Auswahl beschriftung="Modell" bind:wert={modell} moeglichkeiten={modellwahl} disabled={laeuft} nebenbei />
    <Regler beschriftung="Verwandte Artikel, höchstens" wert={verwandte} min={0} max={15} onchange={(n) => (verwandte = n)} />
    {@render meldung("einstellungen")}
    <div class="reihe speichern">
      <Knopf art={geaendert ? "haupt" : "neben"} disabled={!geaendert || !name.trim() || laeuft} onclick={async () => fokus((await speichere()) ? "#kieinstellungen" : ".speichern button")}>Speichern</Knopf>
      {#if geaendert}<Knopf art="still" disabled={laeuft} onclick={() => (anzeige && zeige(anzeige), (fehler = null), void fokus("#kieinstellungen"))}>Verwerfen</Knopf>{/if}
      {#if anzeige.standard}
        {#if anzeige.geaendert}<Knopf art="still" disabled={laeuft} onclick={() => (frage = "profil")}>Auf Standard zurücksetzen</Knopf>{/if}
      {:else}
        <Knopf art="still" disabled={laeuft} onclick={() => (frage = "profil")}>Profil löschen</Knopf>
      {/if}
    </div>
  </section>

  {#if p.funktionen.includes("eigener")}
    <section aria-labelledby="kivorlagen">
      <h2 id="kivorlagen" tabindex="-1">Vorlagen</h2>
      <p class="leise">Gespeicherte eigene Aufträge. Limits und der Schutz für Geheimes gelten für sie wie für jeden Auftrag.</p>
      {#if vorlagenfehler}<Hinweis art="fehler">{vorlagenfehler}</Hinweis>{/if}
      {#if vorlagen?.unlesbar.length}<Hinweis art="warnung" ruhig>Diese Vorlagen lassen sich nicht lesen: {vorlagen.unlesbar.join(", ")}</Hinweis>{/if}
      {#if meine.length}
        <ul>
          {#each meine as v (v.id)}
            <li>
              <strong>{v.name}</strong>
              <p class="text">{v.text}</p>
              <div class="reihe">
                <Knopf disabled={geaendert || laeuft} aria-label={`Auftrag mit „${v.name}“ geben`} onclick={() => (auftrag = { profil: id, text: v.text })}>Auftrag geben</Knopf>
                <Knopf art="still" disabled={laeuft || formularOffen} aria-label={`„${v.name}“ bearbeiten`} onclick={() => schreibeVorlage({ id: v.id, name: v.name, text: v.text })}>Bearbeiten</Knopf>
                <Knopf art="still" disabled={laeuft} aria-label={`„${v.name}“ löschen`} onclick={() => (frage = v)}>Löschen</Knopf>
              </div>
              {@render meldung(v.id)}
            </li>
          {/each}
        </ul>
      {:else if vorlagen}
        <p>Noch gibt es keine Vorlage.</p>
      {/if}
      {#if formular}
        <form aria-label={formular.id ? "Vorlage bearbeiten" : "Neue Vorlage"} onsubmit={async (e) => (e.preventDefault(), fokus((await speichereVorlage()) ? ".neu button" : "form [type=submit]"))}>
          <Textfeld beschriftung="Name der Vorlage" bind:wert={formular.name} disabled={laeuft} />
          <label class="feld">
            <span>Was soll Claude tun?</span>
            <textarea rows="4" bind:value={formular.text} readonly={laeuft}></textarea>
          </label>
          {@render meldung("formular")}
          <div class="reihe">
            <Knopf type="submit" art="haupt" disabled={laeuft || !formular.name.trim() || !formular.text.trim()}>Vorlage speichern</Knopf>
            <Knopf art="still" disabled={laeuft} onclick={() => (formularOffen ? (frage = "formular") : schreibeVorlage(null))}>Verwerfen</Knopf>
          </div>
        </form>
      {:else if vorlagen}
        <div class="neu"><Knopf disabled={laeuft} onclick={() => schreibeVorlage({ id: null, name: "", text: "" })}>Neue Vorlage</Knopf></div>
      {/if}
    </section>
  {/if}

  {#key figurrunde}<Figur bind:this={figur} {anzeige} {laeuft} {tu} {meldung} onneu={(neu) => (runde++, uebernimm(neu))} />{/key}
{:else if !gibtsNicht && !ladefehler}
  <p role="status">Das Profil wird geladen …</p>
{/if}
</div>

{#if auftrag}<Auftragsdialog {bereich} wunsch={auftrag} onschliessen={() => ((auftrag = null), void lade())} />{/if}
{#if frage === "profil"}
  {@const bilder = anzeige?.portraet_pfad || anzeige?.hintergrund_pfad ? " Die Bilder der Figur löscht die App mit." : ""}
  {#if anzeige?.standard}
    <Rueckfrage titel="Auf Standard zurücksetzen?" text={`Danach ist das Profil samt Figur wieder, wie die App es mitliefert. Deine Änderungen daran sind weg, Vorlagen und Berichte bleiben.${bilder}`} knopf="Zurücksetzen" gefahr onja={entferne} onnein={() => (frage = null)} />
  {:else}
    <Rueckfrage titel={`„${p?.name ?? id}“ löschen?`} text={`Das Profil ist danach weg, und seine Vorlagen sind nicht mehr zu sehen. Seine Berichte bleiben.${bilder}`} knopf="Löschen" gefahr onja={entferne} onnein={() => (frage = null)} />
  {/if}
{:else if frage === "formular"}
  <Rueckfrage titel="Angefangene Vorlage verwerfen?" text="Was du an dieser Vorlage geschrieben hast, ist danach weg." knopf="Verwerfen" gefahr onja={entferne} onnein={() => (frage = null)} />
{:else if frage}
  <Rueckfrage titel={`Vorlage „${frage.name}“ löschen?`} text="Der gespeicherte Text ist danach weg." knopf="Löschen" gefahr onja={entferne} onnein={() => (frage = null)} />
{/if}

<style>
  .kopf,
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .kopf {
    justify-content: space-between;
  }
  /* Nur zum Suchen darin, die Anordnung bleibt die der Seite. */
  .seite {
    display: contents;
  }
  section,
  form,
  li {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  p {
    margin: 0;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  li,
  form {
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .text {
    white-space: pre-line;
    overflow-wrap: anywhere;
  }
  .feld {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .feld,
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  textarea {
    width: 100%;
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
    resize: vertical;
  }
</style>
