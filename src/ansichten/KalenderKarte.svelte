<script lang="ts">
  // Kalender eines Arbeitsbereichs: Standardkalender, Anzeige und die
  // Gegenwart der Welt. Steht in den Wiki-Einstellungen und im
  // Einrichtungsassistenten (Schritt 15).
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { fehlertext, legeKalenderAn, type Wikieinstellungen } from "../lib/kern";
  import { aendereWiki, kalenderseite, ladeUebersicht, uebersichten, wikieinstellungenVon } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  /** `anlegen`: Knopf für einen neuen Kalender (öffnet ihn gleich in einem Tab). */
  let { bereich: id, anlegen = true }: { bereich: string; anlegen?: boolean } = $props();
  const z = holeZustand();
  const bereich = $derived(z.bereiche.find((b) => b.id === id) ?? null);
  const einst = $derived(wikieinstellungenVon(bereich));
  const uebersicht = $derived(uebersichten[id]);
  let fehler = $state<string | null>(null);

  $effect(() => {
    if (!uebersichten[id]) ladeUebersicht(id).catch(() => {});
  });

  const kalender = $derived.by(() => {
    const liste = uebersicht?.kalender ?? [];
    const meist = liste[0]?.titel;
    return [{ wert: "", anzeige: meist ? `Der meistgenutzte (jetzt: ${meist})` : "Der meistgenutzte" }, ...liste.map((k) => ({ wert: k.kennung, anzeige: k.titel }))];
  });

  async function setze(aenderung: Partial<Wikieinstellungen>) {
    if (!bereich) return;
    fehler = await aendereWiki(bereich, aenderung);
    if (!fehler && "standardkalender" in aenderung) ladeUebersicht(id).catch(() => {});
  }

  /** Gespeichert steht manches als 1252-03-32, gezeigt wird es wie überall: 32.3.1252. */
  const gegenwart = $derived.by(() => {
    const t = String(einst.gegenwart ?? "");
    const m = /^(-?\d+)-(\d{1,2})-(\d{1,2})$/.exec(t);
    return m ? `${Number(m[3])}.${Number(m[2])}.${Number(m[1])}` : t;
  });

  /** Lehnt die App die Gegenwart ab, springt das Feld auf den alten Wert zurück. */
  async function setzeGegenwart(feld: HTMLInputElement) {
    const vorher = gegenwart;
    const t = feld.value.trim();
    if (t && !/^\d{1,2}\.\d{1,2}\.-?\d+$/.test(t) && !/^-?\d+-\d{1,2}-\d{1,2}$/.test(t)) {
      fehler = "Die Gegenwart braucht einen vollen Tag, etwa 22.3.1252.";
      feld.value = vorher;
      return;
    }
    await setze({ gegenwart: t || null });
    if (fehler) feld.value = vorher;
  }

  let neuerName = $state("");
  async function legeAn() {
    const name = neuerName.trim();
    if (!name) return;
    try {
      const k = await legeKalenderAn(id, name);
      neuerName = "";
      ladeUebersicht(id).catch(() => {});
      z.flaeche.zeige(kalenderseite(id, k));
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
</script>

<Karte titel="Kalender">
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <div class="reihe">
    <Auswahl
      beschriftung="Standardkalender"
      wert={einst.standardkalender ?? ""}
      moeglichkeiten={kalender}
      onchange={(e) => setze({ standardkalender: (e.currentTarget as HTMLSelectElement).value || null })}
    />
    <Auswahl
      beschriftung="Daten zeigen in"
      wert={einst.anzeigekalender ?? ""}
      moeglichkeiten={[{ wert: "", anzeige: "Dem Kalender des Artikels" }, ...(uebersicht?.kalender ?? []).map((k) => ({ wert: k.kennung, anzeige: k.titel }))]}
      onchange={(e) => setze({ anzeigekalender: (e.currentTarget as HTMLSelectElement).value || null })}
    />
  </div>
  <p class="leise klein">Bei Daten im Standardkalender steht sein Name nicht eigens dabei. Ein Klick auf ein Datum zeigt es in allen Kalendern.</p>
  <label class="feld">
    <span>Gegenwart (Tag.Monat.Jahr)</span>
    <input
      type="text"
      placeholder="z. B. 22.3.1252"
      value={gegenwart}
      onchange={(e) => setzeGegenwart(e.currentTarget as HTMLInputElement)}
    />
  </label>
  <p class="leise klein">Die Gegenwart gilt im Standardkalender, davon zählt das Alter. Leer heißt: das Datum aus Kanka.</p>
  {#if anlegen && z.darfVerwalten}
    <div class="reihe">
      <label class="feld">
        <span>Neuer Kalender</span>
        <input type="text" placeholder="Name des Kalenders" bind:value={neuerName} onkeydown={(e) => e.key === "Enter" && legeAn()} />
      </label>
      <div class="unten"><Knopf onclick={legeAn} disabled={!neuerName.trim()}>Neuen Kalender anlegen</Knopf></div>
    </div>
  {/if}
</Karte>

<style>
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
  }
  .feld {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  /* Nur nebeneinander ist das eine Breite, untereinander wäre es eine Höhe. */
  .reihe > .feld {
    flex: 1 1 12rem;
  }
  .unten {
    align-self: flex-end;
  }
  .feld input {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
  }
</style>
