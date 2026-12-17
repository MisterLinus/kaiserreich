<script lang="ts">
  // Allgemeines: womit die App beginnt, und der Einrichtungsassistent.
  import Auswahl from "../design/Auswahl.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import type { Startseite } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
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

<Karte titel="Allgemeines">
  {#if z.hauptfenster}
    <Auswahl
      beschriftung="Beim Start öffnen"
      wert={z.startseite}
      moeglichkeiten={STARTSEITEN}
      onchange={(e) => z.setzeStartseite(e.currentTarget.value as Startseite)}
    />
    <p class="leise klein">{ERKLAERUNG[z.startseite]} Das Hauptmenü erreichst du jederzeit über die Seitenleiste.</p>
    <div><Knopf onclick={() => (z.einrichtung = true)}>Einrichtungsassistent erneut starten</Knopf></div>
    <p class="leise klein">Der Assistent führt noch einmal durch Datenordner, Aussehen und das Admin-Passwort. Er ändert nichts von selbst.</p>
  {:else}
    <p class="leise">Womit die App beginnt und den Einrichtungsassistenten stellst du im Hauptfenster ein.</p>
  {/if}
</Karte>
