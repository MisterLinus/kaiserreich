<script lang="ts">
  // Womit die App beginnt, und der Einrichtungsassistent.
  // Im Assistenten selbst (Schritt 15) steht nur die Startseite.
  import Auswahl from "../design/Auswahl.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { gruppenname, gruppenschritte, KATALOG } from "../lib/einrichtung/katalog";
  import type { Startseite } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  let { assistent = false }: { assistent?: boolean } = $props();
  const z = holeZustand();
  const rolle = $derived(z.rolle);
  // Nur Gruppen, in denen es für diese Rolle etwas einzurichten gibt.
  const gruppen = $derived(
    KATALOG.gruppen.filter((g) => gruppenschritte(rolle, {}, g.id).length > 0).map((g) => ({ wert: g.id, anzeige: gruppenname(g.id) })),
  );
  let gruppe = $state("sicherung");
  const STARTSEITEN: { wert: Startseite; anzeige: string }[] = [
    { wert: "hauptmenue", anzeige: "Hauptmenü" },
    { wert: "wiki", anzeige: "Dashboard des Wikis" },
    { wert: "leseecke", anzeige: "Lese-Ecke" },
    { wert: "tabs", anzeige: "Zuletzt offene Tabs" },
  ];
  const ERKLAERUNG: Record<Startseite, string> = {
    hauptmenue: "Die App beginnt mit dem Hauptmenü. Von dort geht es mit „Weiter“ zu deinen Tabs.",
    wiki: "Die App öffnet gleich das Dashboard deines Wikis. Gibt es mehrere Welten, die Übersicht.",
    leseecke: "Die App öffnet gleich die Lese-Ecke. Gibt es mehrere Welten, die große Lese-Ecke.",
    tabs: "Die App öffnet gleich die Tabs, die beim letzten Mal offen waren, wie „Weiter“ im Hauptmenü.",
  };
</script>

<Karte titel={assistent ? "Startseite" : "Start und Assistent"}>
  {#if z.hauptfenster}
    <Auswahl
      beschriftung="Beim Start öffnen"
      wert={z.startseite}
      moeglichkeiten={STARTSEITEN}
      onchange={(e) => z.setzeStartseite(e.currentTarget.value as Startseite)}
    />
    <p class="leise klein">{ERKLAERUNG[z.startseite]} Das Hauptmenü erreichst du jederzeit über die Seitenleiste.</p>
    {#if !assistent}
      <div><Knopf onclick={() => z.oeffneEinrichtung({ art: "neu" })}>Einrichtungsassistent erneut starten</Knopf></div>
      <p class="leise klein">
        Du wählst noch einmal Klein, Groß oder Vollständig. Was du schon eingestellt hast, bleibt; der Assistent setzt Empfehlungen nur bei
        Schritten, die du noch nie gesehen hast.
      </p>
      <div class="reihe">
        <Auswahl nebenbei beschriftung="Nur eine Gruppe einrichten" wert={gruppe} moeglichkeiten={gruppen} onchange={(e) => (gruppe = e.currentTarget.value)} />
        <div class="unten"><Knopf onclick={() => z.oeffneEinrichtung({ art: "gruppe", gruppe })}>Nur diese Gruppe</Knopf></div>
      </div>
    {/if}
  {:else}
    <p class="leise">Womit die App beginnt und den Einrichtungsassistenten stellst du im Hauptfenster ein.</p>
  {/if}
</Karte>

<style>
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--abstand-3);
  }
  .unten {
    align-self: flex-end;
  }
</style>
