<script lang="ts">
  // Fünf Speicherplätze: den jetzigen Stand ablegen und später wieder laden.
  // Ohne Angabe geht es um die Einstellungen der App, mit "bereich" um den
  // Stand eines Arbeitsbereichs.
  import { ladeFassungsumfang } from "../lib/kern";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import {
    fehlertext,
    ladeBereichsplaetze,
    ladeBereichVonPlatz,
    ladeSpeicherplaetze,
    ladeVonPlatz,
    leereBereichsplatz,
    leerePlatz,
    speichereAufPlatz,
    speichereBereichAufPlatz,
    type Bereichsplaetze,
    type Platzbereich,
    type Speicherplatz,
  } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich }: { bereich?: { id: string; name: string } } = $props();
  const z = holeZustand();
  const meine = (alle: Bereichsplaetze[]) => alle.find((b) => b.id === bereich?.id)?.plaetze ?? [];
  /** Was sich beim Laden der Einstellungen einzeln wählen lässt (0.4.5). */
  const BEREICHE: { wert: Platzbereich; name: string }[] = [
    { wert: "aussehen", name: "Aussehen und Gestaltung" },
    { wert: "hauptmenue", name: "Hauptmenü" },
    { wert: "bildschirmschoner", name: "Bildschirmschoner" },
    { wert: "hotkeys", name: "Tastenkürzel" },
    { wert: "fenster", name: "Fenster" },
    { wert: "uebriges", name: "Alles Übrige, etwa Startseite, Hinweise, Updates und Abgleich" },
  ];
  const ALLE = BEREICHE.map((b) => b.wert);
  let gewaehlt = $state<Platzbereich[]>([...ALLE]);
  // Die vier Handgriffe, je nachdem, worum es geht.
  const kern = $derived(
    bereich
      ? {
          lade: () => ladeBereichsplaetze().then(meine),
          speichere: (platz: number, name: string) => speichereBereichAufPlatz(bereich.id, platz, name).then(meine),
          leere: (platz: number) => leereBereichsplatz(bereich.id, platz).then(meine),
          ladeVon: async (platz: number) => {
            await ladeBereichVonPlatz(bereich.id, platz);
            await z.ladeBereiche();
            await z.ladeMenue().catch(() => {});
          },
          gespeichert: (platz: number) => `Der jetzige Stand von „${bereich.name}“ liegt auf Speicherplatz ${platz}.`,
        }
      : {
          lade: ladeSpeicherplaetze,
          speichere: speichereAufPlatz,
          leere: leerePlatz,
          ladeVon: (platz: number) => (gewaehlt.length === ALLE.length ? ladeVonPlatz(platz) : ladeVonPlatz(platz, $state.snapshot(gewaehlt))),
          gespeichert: (platz: number) => `Die jetzigen Einstellungen liegen auf Speicherplatz ${platz}.`,
        },
  );

  let plaetze = $state<Speicherplatz[]>([]);
  let namen = $state<Record<number, string>>({ 1: "", 2: "", 3: "", 4: "", 5: "" });
  let meldung = $state<{ art: "erfolg" | "fehler"; text: string } | null>(null);
  /** Platz, bei dem gerade nachgefragt wird, und wofür. */
  let frage = $state<{ platz: number; was: "ersetzen" | "leeren" | "laden" } | null>(null);
  let beschaeftigt = $state(false);

  $effect(() => {
    void z.gesichertesStand;
    kern
      .lade()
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
    tue(() => kern.speichere(p.platz, name), kern.gespeichert(p.platz)).then(() => (namen[p.platz] = ""));
  }

  function fragLaden(p: Speicherplatz) {
    gewaehlt = [...ALLE];
    frage = { platz: p.platz, was: "laden" };
  }

  function lade(p: Speicherplatz) {
    // Die Rückfrage lässt sich in den Einstellungen unter „Sicherung und Daten“ abschalten.
    if (z.rueckfrageLaden && !(frage?.platz === p.platz && frage.was === "laden")) {
      fragLaden(p);
      return;
    }
    const alles = bereich || frage?.platz !== p.platz || gewaehlt.length === ALLE.length;
    if (frage?.platz !== p.platz) gewaehlt = [...ALLE];
    tue(() => kern.ladeVon(p.platz), alles ? `„${p.name}“ ist geladen.` : `Aus „${p.name}“ sind die gewählten Bereiche geladen.`);
  }

  function leere(p: Speicherplatz) {
    if (!(frage?.platz === p.platz && frage.was === "leeren")) {
      frage = { platz: p.platz, was: "leeren" };
      return;
    }
    tue(() => kern.leere(p.platz), `Speicherplatz ${p.platz} ist leer.`);
  }
  // Frühere Artikelfassungen (0.6.13): nur wie viele und wie groß. Für Spieler lehnt der Kern ab.
  let fassungen = $state<{ anzahl: number; bytes: number; warnen: boolean } | null>(null);
  ladeFassungsumfang().then((f) => (fassungen = f), () => {});
</script>

<Karte gross titel={bereich ? `Speicherplätze von „${bereich.name}“` : "Speicherplätze für Einstellungen"}>
  {#if bereich}
    <p class="leise">
      Lege den jetzigen Stand dieses Arbeitsbereichs auf einem von fünf Plätzen ab, etwa vor einem großen Umbau, und lade ihn später wieder.
      Gespeichert werden alle Texte und die Einstellungen des Arbeitsbereichs. Bilder, Musik und Videos bleiben beim Laden, wie sie sind.
      Vor dem Laden sichert die App den jetzigen Stand.
    </p>
  {:else}
    <p class="leise">
      Lege den jetzigen Stand deiner Einstellungen auf einem von fünf Plätzen ab und lade ihn später wieder, etwa einen für den Spielabend
      am Beamer und einen fürs Schreiben. Gespeichert werden Aussehen, Hauptmenü, Bildschirmschoner, Tastenkürzel und die Darstellung des
      Fensters. Platz und Größe der Fenster bleiben beim Laden, wie sie sind.
    </p>
  {/if}
  <ol>
    {#each plaetze as p (p.platz)}
      {@const fragtHier = frage?.platz === p.platz ? frage.was : null}
      <li data-testid={bereich ? `bereichsplatz-${bereich.id}-${p.platz}` : `speicherplatz-${p.platz}`}>
        <div class="kopf">
          <strong>{p.platz}. {p.name ?? (p.problem ? "Nicht lesbar" : "Leer")}</strong>
          {#if p.gespeichert}<span class="leise klein">gespeichert am {wann(p.gespeichert)}</span>{/if}
        </div>
        {#if p.problem}
          <Hinweis art="warnung">{p.problem}</Hinweis>
        {/if}
        <div class="reihe">
          <div class="name">
            <Textfeld beschriftung={bereich ? `Name für Platz ${p.platz} von ${bereich.name}` : `Name für Platz ${p.platz}`} bind:wert={namen[p.platz]} placeholder={p.name ?? (bereich ? "z. B. Vor dem Umbau" : "z. B. Spielabend")} maxlength={60} />
          </div>
          <Knopf onclick={() => speichere(p)} disabled={beschaeftigt}>
            {fragtHier === "ersetzen" ? "Wirklich ersetzen" : p.name ? "Mit jetzigem Stand ersetzen" : "Hier speichern"}
          </Knopf>
          {#if p.name && !p.problem}
            <Knopf art="haupt" onclick={() => lade(p)} disabled={beschaeftigt || (fragtHier === "laden" && gewaehlt.length === 0)}>{fragtHier === "laden" ? "Wirklich laden" : "Laden"}</Knopf>
            {#if !bereich && !z.rueckfrageLaden && fragtHier !== "laden"}<Knopf art="still" onclick={() => fragLaden(p)} disabled={beschaeftigt}>Auswählen, was gilt …</Knopf>{/if}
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
        {#if fragtHier === "laden"}
          <p class="klein" role="status">
            {bereich ? "Der jetzige Stand dieses Arbeitsbereichs wird ersetzt. Vorher sichert die App alles." : gewaehlt.length === ALLE.length ? "Die jetzigen Einstellungen werden ersetzt." : "Ersetzt wird nur, was angehakt ist. Der Rest bleibt, wie er ist."}
          </p>
          {#if !bereich}
            <fieldset>
              <legend>Diese Bereiche laden</legend>
              {#each BEREICHE as b (b.wert)}
                <label><input type="checkbox" value={b.wert} bind:group={gewaehlt} /> {b.name}</label>
              {/each}
            </fieldset>
          {/if}
        {/if}
      </li>
    {/each}
  </ol>
  {#if meldung}
    <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
  {/if}
  {#if fassungen?.anzahl}<p class="klein">{fassungen.anzahl.toLocaleString("de-DE")} frühere Artikelfassungen liegen im Datenordner und belegen {(fassungen.bytes / 1048576).toLocaleString("de-DE", { maximumFractionDigits: 1 })} MB. Ansehen lassen sie sich noch nicht.</p>{#if fassungen.warnen}<Hinweis art="warnung">Die früheren Artikelfassungen belegen mehr als 1 GB.</Hinweis>{/if}{/if}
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
  fieldset {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    margin: 0;
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
</style>
