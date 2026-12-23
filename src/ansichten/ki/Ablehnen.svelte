<script lang="ts">
  // Was die Spielleitung zu einem Fund oder Vorschlag sagt (0.5.0, Schritt 4):
  // „Ablehnen“ mit einem Grund, „Später“ oder doch wieder offen. Ändert nie
  // einen Artikel. Nur „Das ist beabsichtigt“ und „Als endgültige Entscheidung
  // speichern“ legen einen Eintrag im Archiv an (ab Schritt 5).
  import { tick, type Snippet } from "svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { fehlertext, ladeKientscheidungen, setzeKibescheid, type Kiaktenansicht, type Kibescheid, type Kientwurf, type Kipunkt } from "../../lib/kern";
  import { kiseite } from "../../lib/wiki.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Entscheidungsformular, { Angefangen, angefangene, punktschluessel, type Artikelname } from "./Entscheidungsformular.svelte";

  let { bereich, punkt, bescheid, wozu, vorlage, ganz = false, gesperrt = false, onansicht, vorne }: {
    bereich: string;
    punkt: Kipunkt;
    bescheid: Kibescheid;
    /** Für Vorleseprogramme: „Fund „Baujahr““. */
    wozu: string;
    /** Womit das Formular einer Entscheidung beginnt. */
    vorlage: { thema: string; erklaerung: string; artikel: Artikelname[] };
    /** Es geht um den ganzen Fund. Daneben stehen dieselben Knöpfe für seine Vorschläge. */
    ganz?: boolean;
    /** Gerade läuft etwas, das dazwischen nichts verträgt. */
    gesperrt?: boolean;
    onansicht: (neu: Kiaktenansicht, punkt: Kipunkt) => void;
    /** Knöpfe vor „Ablehnen“. Sie fehlen, sobald abgelehnt ist. */
    vorne?: Snippet;
  } = $props();
  const z = holeZustand();

  const GRUENDE: [Kibescheid, string][] = [
    ["beabsichtigt", "Das ist beabsichtigt"],
    ["falsch_verstanden", "Falsch verstanden"],
    ["aendere_selbst", "Ändere ich selbst"],
    ["nicht_wichtig", "Nicht wichtig"],
    ["entschieden", "Als endgültige Entscheidung speichern"],
  ];
  const WORT: Partial<Record<Kibescheid, string>> = { ...Object.fromEntries(GRUENDE), entschieden: "Als endgültige Entscheidung gespeichert" };
  const insArchiv = (b: Kibescheid) => b === "beabsichtigt" || b === "entschieden";
  const archiv = $derived(kiseite(bereich, "entscheidungen"));

  const schluessel = $derived(punktschluessel(bereich, punkt));
  /** Das offene Formular. Es übersteht den Wechsel zu einer anderen Seite. */
  const formular = $derived(angefangene.get(schluessel));

  let waehlt = $state(false);
  let laeuft = $state(false);
  let fehler = $state<string | null>(null);
  let leiste = $state<HTMLElement>();
  let platz = $state<HTMLElement>();

  /** Der gedrückte Knopf ist gleich weg, der Fokus soll es nicht sein. */
  async function fokus() {
    await tick();
    leiste?.querySelector<HTMLElement>("button")?.focus();
  }
  function zeige(an: boolean) {
    waehlt = an;
    void fokus();
  }
  async function waehle(grund: Kibescheid) {
    if (!insArchiv(grund)) return setze(grund);
    if (laeuft) return;
    laeuft = true;
    fehler = null;
    const [k, p, v] = [schluessel, punkt, vorlage];
    try {
      // Gilt zu dem Punkt schon eine Entscheidung, etwa nach „Wieder öffnen“ oder
      // einer zurückgespielten Sicherung, geht es mit ihr weiter.
      const { eintraege, titel } = await ladeKientscheidungen(bereich);
      const da = eintraege.find((e) => e.status === "gilt" && e.aus?.akte === p.akte && e.aus.was === p.was && e.aus.nr === p.nr);
      // Was gilt, wenn es nicht beabsichtigt ist, weiß nur die Spielleitung.
      const entscheidung = grund === "beabsichtigt" && v.erklaerung ? `Das ist beabsichtigt: ${v.erklaerung}` : "";
      const werte = da ? { ...da, artikel: da.artikel.map((kennung) => ({ kennung, titel: titel[kennung] ?? null })) } : { thema: v.thema, entscheidung, artikel: v.artikel };
      angefangene.set(k, new Angefangen(werte, grund, da));
    } catch (f) {
      fehler = fehlertext(f);
      return;
    } finally {
      laeuft = false;
    }
    await tick();
    platz?.querySelector("textarea")?.focus();
  }
  function schliesse() {
    fehler = null;
    angefangene.delete(schluessel);
    zeige(true);
  }
  async function setze(neu: Kibescheid, entwurf?: Kientwurf) {
    if (laeuft) return;
    laeuft = true;
    fehler = null;
    const [k, p, vorher, seite] = [schluessel, punkt, bescheid, archiv];
    try {
      const ansicht = entwurf ? await setzeKibescheid(bereich, punkt, neu, entwurf) : await setzeKibescheid(bereich, punkt, neu);
      waehlt = false;
      if (entwurf) angefangene.delete(k);
      const ansehen = { text: "Ansehen", tu: () => z.oeffneSeite(seite) };
      if (entwurf) z.melde("Die Entscheidung steht im Archiv.", ansehen);
      else if (insArchiv(vorher)) z.melde("Wieder offen. Die Entscheidung im Archiv gilt weiter.", ansehen, "info");
      onansicht(ansicht, p);
    } catch (f) {
      fehler = fehlertext(f);
    } finally {
      laeuft = false;
    }
    if (!fehler) void fokus();
  }
</script>

<div class="leiste" bind:this={leiste} role="group" aria-label={wozu}>
  {#if WORT[bescheid]}
    <span>Abgelehnt: {WORT[bescheid]}</span>
    {#if insArchiv(bescheid)}<Knopf art="still" data-seite={archiv} onclick={() => z.flaeche.zeige(archiv)}>Zum Archiv</Knopf>{/if}
    <Knopf art="still" disabled={laeuft} onclick={() => setze("offen")} aria-label={`${wozu} wieder öffnen`}>Wieder öffnen</Knopf>
  {:else if formular}
    {@const f = formular}
    <div class="platz" bind:this={platz}>
      <p>{f.grund === "beabsichtigt" ? "Das ist beabsichtigt" : "Als endgültige Entscheidung speichern"}</p>
      {#if f.id}<Hinweis art="info" ruhig>Zu diesem Punkt gilt schon eine Entscheidung im Archiv. Du änderst sie hier.</Hinweis>{/if}
      <Entscheidungsformular {bereich} a={f} {laeuft} onspeichern={() => void setze(f.grund ?? "entschieden", f.entwurf("gilt", punkt))} onabbrechen={schliesse} />
    </div>
  {:else if waehlt}
    <span>Warum?</span>
    <!-- Die Gründe stehen, wo eben noch „Ablehnen“ war: Der zweite Klick eines Doppelklicks zählt nicht. -->
    {#each GRUENDE as [grund, wort] (grund)}<Knopf disabled={laeuft} onclick={(e) => e.detail < 2 && waehle(grund)}>{wort}</Knopf>{/each}
    <Knopf art="still" disabled={laeuft} onclick={() => zeige(false)}>Abbrechen</Knopf>
  {:else}
    {@render vorne?.()}
    <div class="paar">
      <Knopf art="still" disabled={laeuft || gesperrt} onclick={() => zeige(true)} aria-label={`${wozu} ablehnen`}>{ganz ? "Fund ablehnen" : "Ablehnen"}</Knopf>
      {#if bescheid === "zurueckgestellt"}
        <span class="leise">Zurückgestellt</span>
        <Knopf art="still" disabled={laeuft || gesperrt} onclick={() => setze("offen")} aria-label={`${wozu} wieder öffnen`}>Wieder öffnen</Knopf>
      {:else}
        <Knopf art="still" disabled={laeuft || gesperrt} onclick={() => setze("zurueckgestellt")} aria-label={`${wozu} später entscheiden`}>{ganz ? "Fund später" : "Später"}</Knopf>
      {/if}
    </div>
  {/if}
</div>
{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}

<style>
  /* Ein Paar bricht nur gemeinsam um. */
  .leiste,
  .paar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  .platz {
    flex: 1 1 100%;
  }
  .platz p {
    margin: 0 0 var(--abstand-2);
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
