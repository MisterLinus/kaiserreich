<script lang="ts">
  // Kampagnenblatt, Name, Profil und Modell einer Gesprächsfigur (0.6.25).
  import { untrack } from "svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import { fehlertext, speichereKigespraechsblatt, speichereKigespraechsfigur, type Kigespraech, type Kigespraechsfigur } from "../../lib/kern";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";
  import { modellname } from "../ki/texte";

  let { kampagne, figur, blatt, modelle, onstand }: { kampagne: string; figur: Kigespraechsfigur; blatt: string; modelle: { id: string; name: string }[]; onstand: (s: Kigespraech, kampagne: string) => void } = $props();
  // Ein Feld sichert auch noch beim Verschwinden. Dann gilt, wofür es offen war,
  // und nicht die Figur, die inzwischen gewählt ist.
  const [hier, wer] = untrack(() => [kampagne, figur.id]);
  const sichere = async (was: Promise<Kigespraech>) => onstand(await was, hier);
  let fehler = $state<string | null>(null);
  const modellwahl = $derived.by(() => {
    const alle = modelle.map((m) => ({ wert: m.id, anzeige: m.name }));
    return alle.some((m) => m.wert === figur.modell) ? alle : [{ wert: figur.modell, anzeige: modellname(figur.modell) }, ...alle];
  });
  async function setze(neu: Partial<Pick<Kigespraechsfigur, "modell" | "liest">>) {
    fehler = null;
    try {
      await sichere(speichereKigespraechsfigur(hier, wer, neu));
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
</script>

<Schreibfeld beschriftung="Kampagnenblatt: was nur hier gilt" text={blatt} onfertig={(t) => sichere(speichereKigespraechsblatt(hier, wer, t))} />
<Schreibfeld einzeilig beschriftung="Name" text={figur.name} onfertig={(t) => sichere(speichereKigespraechsfigur(hier, wer, { name: t }))} />
<Schreibfeld beschriftung="Profil: wer die Figur ist und wie sie spricht" text={figur.profil} onfertig={(t) => sichere(speichereKigespraechsfigur(hier, wer, { profil: t }))} />
<Auswahl beschriftung="Modell" moeglichkeiten={modellwahl} bind:wert={() => figur.modell, (m) => void setze({ modell: m })} />
<Auswahl beschriftung="Was die Figur liest" moeglichkeiten={[{ wert: "", anzeige: "Alle Unterlagen der Kampagne" }, { wert: "gespielt", anzeige: "Nur Gespieltes und Tagebücher" }]} bind:wert={() => figur.liest, (l) => void setze({ liest: l })} />
<p class="leise">{figur.liest === "gespielt" ? `${figur.name} kennt das Kampagnenblatt, das eigene Profil, Zusammenfassungen und Ereignisse beendeter Sitzungen und alle Tagebücher dieser Kampagne. Geplantes, Protokolle, Notizen, Quests, Karten und das Wiki gehen nie mit. ${figur.name} erzählt, statt Auskunft zu geben.` : `${figur.name} gibt Auskunft aus allem, was in der Kampagne steht, auch aus deiner Vorbereitung und aus Geheimem.`}</p>
{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}

<style>
  .leise {
    margin: 0;
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
