<script lang="ts">
  // Einstellungen des Hauptmenüs: Wechsel der Hintergründe und die Musik.
  import Auswahl from "../design/Auswahl.svelte";
  import Karte from "../design/Karte.svelte";
  import Schalter from "../design/Schalter.svelte";
  import type { Menueeinstellung } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const e = $derived(z.menue?.einstellung);

  const TAKTE = [5, 10, 15, 20, 30, 60, 120].map((wert) => ({ wert, anzeige: `${wert} Sekunden` }));
  const LAUTSTAERKEN = [0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100].map((wert) => ({ wert, anzeige: `${wert} %` }));
  /** Die Liste samt einem selbst eingetragenen Wert, falls er nicht darin steht. */
  const mit = (liste: { wert: number; anzeige: string }[], wert: number, einheit: string) =>
    liste.some((l) => l.wert === wert) ? liste : [...liste, { wert, anzeige: `${wert} ${einheit}` }].sort((a, b) => a.wert - b.wert);

  const aendere = (neu: Partial<Menueeinstellung>) => e && z.speichereMenue({ ...e, ...neu });
</script>

<Karte titel="Hauptmenü">
  {#if e && z.menue}
    <Schalter beschriftung="Hintergründe wechseln" an={e.wechsel} onchange={(an) => aendere({ wechsel: an })} />
    <Auswahl
      beschriftung="Wechsel alle"
      wert={e.takt}
      moeglichkeiten={mit(TAKTE, e.takt, "Sekunden")}
      onchange={(ereignis) => aendere({ takt: Number(ereignis.currentTarget.value) })}
    />
    <p class="leise" data-testid="menue-hintergruende">
      {z.menue.hintergruende.length === 0
        ? "Noch keine eigenen Hintergründe. Du fügst sie auf der Seite eines Arbeitsbereichs hinzu."
        : `${z.menue.hintergruende.length} ${z.menue.hintergruende.length === 1 ? "Hintergrund" : "Hintergründe"} aus deinen Arbeitsbereichen.`}
      Im Sparmodus bleibt es bei einem ruhigen Bild.
    </p>
    <Schalter beschriftung="Bewegte Effekte über den Hintergründen" an={e.effekte !== false} onchange={(an) => aendere({ effekte: an })} />
    <p class="leise klein">
      Nebel, Funken, Blitze und Ähnliches, die über einem Bild laufen. Du richtest sie auf der Seite eines Arbeitsbereichs je Bild ein. Im
      Sparmodus ruhen sie immer.
    </p>

    <Schalter beschriftung="Musik im Hauptmenü" an={e.musik} onchange={(an) => aendere({ musik: an })} />
    <Auswahl
      beschriftung="Lautstärke"
      wert={e.lautstaerke}
      moeglichkeiten={mit(LAUTSTAERKEN, e.lautstaerke, "%")}
      onchange={(ereignis) => aendere({ lautstaerke: Number(ereignis.currentTarget.value) })}
    />
    <p class="leise">
      {z.menue.musik.length === 0
        ? "Noch keine Musik hinterlegt."
        : `${z.menue.musik.length} ${z.menue.musik.length === 1 ? "Musikstück" : "Musikstücke"} hinterlegt.`}
      Musikdateien gehören in diesen Ordner:
    </p>
    <p class="klein"><code>{z.menue.musik_ordner}</code></p>
  {:else}
    <p class="leise">Die Einstellungen des Hauptmenüs ließen sich nicht laden.</p>
  {/if}
</Karte>
