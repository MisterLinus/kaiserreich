<script lang="ts">
  // Der Austausch mit einem Kampagnenprojekt (0.6.9): den Stand als Dateien
  // ablegen und eine Lieferung von dort einlesen.
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import type { Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import { fehlertext, hakeLieferungAb, hoere, ladeKampagnentexte, liesLieferung, schalteKampagnentexte, sieheLieferung, type Kampagnentextstand, type Lieferung as Gelesen } from "../../lib/kern";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Lieferung from "./Lieferung.svelte";

  let { blatt }: { blatt: Kampagnenblatt } = $props();
  const z = holeZustand();
  const id = $derived(blatt.kampagne!.id);
  let stand = $state.raw<Kampagnentextstand | null>(null);
  const an = $derived(!!stand?.kampagnen.includes(id));
  const geschuetzt = $derived(z.schutz?.eingerichtet === true);
  let fragt = $state(false);
  let passwort = $state("");
  let laeuft = $state(false);
  let fehler = $state<string | null>(null);
  let gelesen = $state.raw<Gelesen | null>(null);
  const lade = () => void ladeKampagnentexte().then((s) => (stand = s ?? null), (e) => (fehler = fehlertext(e)));
  $effect(() => {
    lade();
    let vorbei = false;
    let ab: (() => void) | undefined;
    Promise.resolve(hoere("kampagnentexte", lade)).then((f) => (vorbei ? f?.() : (ab = f)), () => {});
    return () => ((vorbei = true), ab?.());
  });
  async function tu(was: () => Promise<unknown>) {
    laeuft = true;
    fehler = null;
    try {
      await was();
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
  }
  const schalte = (ein: boolean) =>
    tu(async () => {
      const p = passwort;
      passwort = "";
      const ordner = stand?.ordner;
      const [neu, eigene] = await schalteKampagnentexte(id, ein, ein ? p || null : null);
      stand = neu;
      fragt = false;
      if (!ein) z.melde(eigene ? `Die Texte der App sind entfernt. Eigene Dateien von dir liegen noch in ${ordner}.` : "Die Texte dieser Kampagne sind entfernt.");
    });
  const lies = () => tu(async () => (gelesen = await liesLieferung(id)));
  const sieh = (ordner: string) => tu(async () => (gelesen = await sieheLieferung(id, ordner)));
  const hakeAb = (ordner: string) => tu(async () => (stand = await hakeLieferungAb(ordner)));
  // Der Text, den ein Kampagnenprojekt als Anweisung bekommt.
  const anweisung = $derived(
    `Der Ordner „${stand?.ordner ?? "Kampagnen-Texte"}“ ist dein Austausch mit der Kaiserreich-App.\n` +
      "1. Lies zuerst LIESMICH.md und dann den Unterordner der Kampagne. Dort steht der aktuelle Stand, auch Werkzeuge und alle Werte der Charaktere. Ändere dort nichts: Diese Dateien schreibt nur die App.\n" +
      "2. Vorschläge legst du als eigenen Ordner unter „Eingang“ ab, mit denselben Formularen. Es genügt, was sich ändern soll. Lass jede kennung unverändert und übernimm die Zeile fassung aus kampagne.yaml.\n" +
      "3. Die App meldet der Spielleitung die neue Lieferung, zeigt Vorher und Nachher und übernimmt nur, was sie anhakt. Gelöscht wird dabei nie etwas.\n" +
      "4. Der Ordner enthält Geheimes. Gib nichts daraus an Spieler weiter.",
  );
  let kopiert = $state(false);
  const kopiere = () => void navigator.clipboard?.writeText(anweisung).then(() => (kopiert = true), () => (fehler = "Das Kopieren hat nicht geklappt. Markiere den Text und kopiere ihn von Hand."));
</script>

{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
<h4>Kampagnen-Texte</h4>
<p>Legt diese Kampagne als lesbare Dateien neben deinen Datenordner, damit ein Claude-Projekt sie auslesen kann. Enthalten ist alles, auch Geheimes. Kontonamen der Spieler stehen nicht darin.</p>
{#if stand}
  <p><strong>{an ? "Eingeschaltet." : "Ausgeschaltet."}</strong> <span class="leise">{an ? "Ordner:" : "Er läge hier:"}</span> <code>{stand.ordner}</code></p>
  {#if stand.problem}<Hinweis art="fehler">{stand.problem}</Hinweis>{/if}
  {#if stand.cloud}<Hinweis art="warnung">Dieser Ort sieht nach einem Ordner aus, der sich von selbst ins Internet hochlädt. Dann lägen auch deine Geheimnisse dort.</Hinweis>{/if}
  {#if fragt}
    <Hinweis art="warnung" ruhig>Die Texte liegen danach unverschlüsselt auf diesem PC. An Server, Spieler, andere PCs und Sicherungen geht nichts davon.</Hinweis>
    {#if geschuetzt}<Textfeld beschriftung="Admin-Passwort zur Bestätigung" type="password" bind:wert={passwort} autocomplete="current-password" />{/if}
    <div class="zeile"><Knopf art="haupt" disabled={laeuft || (geschuetzt && !passwort)} onclick={() => schalte(true)}>Einschalten</Knopf><Knopf art="still" onclick={() => ((fragt = false), (passwort = ""))}>Abbrechen</Knopf></div>
  {:else if an}<div><Knopf disabled={laeuft} onclick={() => schalte(false)}>Ausschalten und entfernen</Knopf></div>
  {:else}<div><Knopf onclick={() => (fragt = true)}>Einschalten …</Knopf></div>{/if}
{/if}
{#if an && stand?.eingang?.length}
  <h4>Neue Lieferung</h4>
  <Hinweis ruhig>Im Ordner „Eingang“ liegt etwas Neues vom Kampagnenprojekt. Übernommen wird nichts, bevor du es angesehen und angehakt hast.</Hinweis>
  {#each stand.eingang as e (e.ordner)}
    <div class="zeile"><strong>{e.name}</strong><Knopf art="haupt" disabled={laeuft} aria-label={`Lieferung „${e.name}“ ansehen`} onclick={() => sieh(e.ordner)}>Ansehen</Knopf><Knopf art="still" disabled={laeuft} aria-label={`Lieferung „${e.name}“ abhaken`} onclick={() => hakeAb(e.ordner)}>Abhaken, nichts übernehmen</Knopf></div>
  {/each}
{/if}
{#if an}
  <h4>Anweisung für das Kampagnenprojekt</h4>
  <p>Kopiere diesen Text einmal in die Anweisungen deines Claude-Projekts. Danach liest es den Stand selbst und legt Vorschläge in den Ordner „Eingang“.</p>
  <pre class="anweisung">{anweisung}</pre>
  <div><Knopf onclick={kopiere}>{kopiert ? "Kopiert" : "Text kopieren"}</Knopf></div>
{/if}
<h4>Lieferung einlesen</h4>
<p>Liegt die Lieferung woanders als im Eingang, wählst du ihren Ordner hier selbst. Du siehst zuerst, was neu ist und was sich ändert, und hakst an, was hineinkommt.</p>
<div><Knopf disabled={laeuft} onclick={lies}>Ordner auswählen</Knopf></div>
{#if gelesen}<Lieferung lieferung={gelesen} onschliessen={() => (gelesen = null)} />{/if}

<style>
  h4,
  p {
    margin: 0;
  }
  h4 {
    font-size: 1.15rem;
  }
  code {
    overflow-wrap: anywhere;
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .anweisung {
    margin: 0;
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    font: inherit;
    font-size: var(--text-klein);
  }
</style>
