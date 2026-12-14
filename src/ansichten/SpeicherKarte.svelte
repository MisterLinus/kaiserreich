<script lang="ts">
  // Fünf Speicherplätze für Einstellungen: den jetzigen Stand ablegen und
  // später wieder laden, um schnell zwischen Einrichtungen zu wechseln.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import { fehlertext, ladeSpeicherplaetze, ladeVonPlatz, leerePlatz, speichereAufPlatz, type Speicherplatz } from "../lib/kern";

  let plaetze = $state<Speicherplatz[]>([]);
  let namen = $state<Record<number, string>>({ 1: "", 2: "", 3: "", 4: "", 5: "" });
  let meldung = $state<{ art: "erfolg" | "fehler"; text: string } | null>(null);
  /** Platz, bei dem gerade nachgefragt wird, und wofür. */
  let frage = $state<{ platz: number; was: "ersetzen" | "leeren" } | null>(null);
  let beschaeftigt = $state(false);

  $effect(() => {
    ladeSpeicherplaetze()
      .then((liste) => (plaetze = liste))
      .catch((e) => (meldung = { art: "fehler", text: fehlertext(e) }));
  });

  const zeit = new Intl.DateTimeFormat("de-DE", { dateStyle: "medium", timeStyle: "short" });
  const wann = (text: string | null) => {
    const datum = text ? new Date(text) : null;
    return datum && !Number.isNaN(datum.getTime()) ? zeit.format(datum) : "";
  };

  async function tue(tat: () => Promise<Speicherplatz[] | void>, erfolg: string) {
    beschaeftigt = true;
    frage = null;
    try {
      const liste = await tat();
      if (liste) plaetze = liste;
      meldung = { art: "erfolg", text: erfolg };
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    } finally {
      beschaeftigt = false;
    }
  }

  function speichere(p: Speicherplatz) {
    // Ein belegter Platz wird erst nach Rückfrage ersetzt.
    if ((p.name || p.problem) && !(frage?.platz === p.platz && frage.was === "ersetzen")) {
      frage = { platz: p.platz, was: "ersetzen" };
      return;
    }
    const name = namen[p.platz]?.trim() || p.name || "";
    tue(() => speichereAufPlatz(p.platz, name), `Die jetzigen Einstellungen liegen auf Speicherplatz ${p.platz}.`).then(() => (namen[p.platz] = ""));
  }

  function leere(p: Speicherplatz) {
    if (!(frage?.platz === p.platz && frage.was === "leeren")) {
      frage = { platz: p.platz, was: "leeren" };
      return;
    }
    tue(() => leerePlatz(p.platz), `Speicherplatz ${p.platz} ist leer.`);
  }
</script>

<Karte titel="Speicherplätze für Einstellungen">
  <p class="leise">
    Lege den jetzigen Stand deiner Einstellungen auf einem von fünf Plätzen ab und lade ihn später wieder, etwa einen für den Spielabend
    am Beamer und einen fürs Schreiben. Gespeichert werden Aussehen, Hauptmenü, Hotkeys und die Darstellung des Fensters. Platz und Größe
    der Fenster bleiben beim Laden, wie sie sind.
  </p>
  <ol>
    {#each plaetze as p (p.platz)}
      {@const fragtHier = frage?.platz === p.platz ? frage.was : null}
      <li data-testid={`speicherplatz-${p.platz}`}>
        <div class="kopf">
          <strong>{p.platz}. {p.name ?? (p.problem ? "Nicht lesbar" : "Leer")}</strong>
          {#if p.gespeichert}<span class="leise klein">gespeichert am {wann(p.gespeichert)}</span>{/if}
        </div>
        {#if p.problem}
          <Hinweis art="warnung">{p.problem}</Hinweis>
        {/if}
        <div class="reihe">
          <div class="name">
            <Textfeld beschriftung={`Name für Platz ${p.platz}`} bind:wert={namen[p.platz]} placeholder={p.name ?? "z. B. Spielabend"} maxlength={60} />
          </div>
          <Knopf onclick={() => speichere(p)} disabled={beschaeftigt}>
            {fragtHier === "ersetzen" ? "Wirklich ersetzen" : p.name ? "Mit jetzigem Stand ersetzen" : "Hier speichern"}
          </Knopf>
          {#if p.name}
            <Knopf art="haupt" onclick={() => tue(() => ladeVonPlatz(p.platz), `„${p.name}“ ist geladen.`)} disabled={beschaeftigt}>Laden</Knopf>
          {/if}
          {#if p.name || p.problem}
            <Knopf art={fragtHier === "leeren" ? "gefahr" : "still"} onclick={() => leere(p)} disabled={beschaeftigt}>
              {fragtHier === "leeren" ? "Wirklich leeren" : "Leeren"}
            </Knopf>
          {/if}
          {#if fragtHier}
            <Knopf art="still" onclick={() => (frage = null)}>Abbrechen</Knopf>
          {/if}
        </div>
      </li>
    {/each}
  </ol>
  {#if meldung}
    <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
  {/if}
</Karte>

<style>
  ol {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  li {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3) var(--abstand-4);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
  }
  .kopf,
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .reihe {
    align-items: end;
  }
  .name {
    flex: 1 1 12rem;
  }
</style>
