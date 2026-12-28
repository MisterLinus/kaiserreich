<script lang="ts">
  // Das Fenster zu „Zu Kampagne hinzufügen“ (0.6.8), nur für die Spielleitung.
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { neuerBlock } from "../lib/kampagne";
  import { kampagnen, Kampagnenblatt } from "../lib/kampagnen.svelte";
  import type { Bogenseite } from "../lib/kern";
  import { artikelzeile } from "../lib/mappen";
  import { zuKampagne } from "../lib/zucharakter.svelte";
  import { holeZustand } from "../lib/zustand.svelte";
  import Fenster from "./bogen/Fenster.svelte";

  const z = holeZustand();
  const auftrag = zuKampagne.auftrag!;
  $effect(() => kampagnen.oeffne());
  const alle = $derived(kampagnen.stand?.kampagnen ?? []);
  let gewaehlt = $state("");
  const k = $derived(alle.find((x) => x.id === gewaehlt) ?? alle.find((x) => x.stand !== "beendet") ?? alle[0] ?? null);
  /** `seite` ist ein Block für die Spieler, sonst die Kennung eines Ordners der Notizen. */
  let wohin = $state("");
  const ordner = $derived(k?.mappen ?? []);
  const ziel = (kennung: string) => `${auftrag.bereich}/${kennung}`;
  const platz = $derived(wohin === "seite" || ordner.some((m) => m.id === wohin) ? wohin : "");
  const da = $derived((a: { kennung: string }) => (platz === "seite" ? (k?.bloecke ?? []).some((b) => b.ziel === ziel(a.kennung)) : (k?.seiten ?? []).some((s) => s.ziel === ziel(a.kennung) && (s.mappe ?? "") === platz)));
  const neue = $derived(auftrag.artikel.filter((a) => !da(a)));
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  async function lege() {
    if (!k) return;
    laeuft = true;
    const blatt = new Kampagnenblatt(k.id, (s) => z.verlauf?.merke(s));
    blatt.nimm(k);
    const was = neue.length === 1 ? `„${neue[0].titel}“` : `${neue.length} Artikel`;
    const [name, dazu, wo] = [k.name || "der Kampagne", neue, platz];
    const ok = await blatt.aendere(
      (x) => (wo === "seite" ? { ...x, bloecke: [...(x.bloecke ?? []), ...dazu.map((a) => ({ ...neuerBlock("artikel"), titel: a.titel, ziel: ziel(a.kennung) }))] } : { ...x, seiten: [...(x.seiten ?? []), ...dazu.map((a): Bogenseite => artikelzeile(ziel(a.kennung), a.titel, wo, ""))] }),
      `${was} zu ${name} gelegt`,
    );
    laeuft = false;
    if (!ok) return void (fehler = blatt.fehler);
    z.melde(`${was} ${dazu.length === 1 ? "liegt" : "liegen"} jetzt bei ${name}.`);
    auftrag.onfertig?.();
    zuKampagne.schliesse();
  }
</script>

<Fenster titel="Zu Kampagne hinzufügen" onschliessen={() => zuKampagne.schliesse()}>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <p>{auftrag.artikel.length === 1 ? `„${auftrag.artikel[0].titel}“` : `${auftrag.artikel.length} Artikel`} als Verweis ablegen. Der Artikel selbst bleibt im Wiki.</p>
  {#if k}
    <Auswahl nebenbei beschriftung="Kampagne" moeglichkeiten={alle.map((x) => ({ wert: x.id, anzeige: x.name || "Ohne Namen" }))} bind:wert={() => k.id, (x) => (gewaehlt = x)} />
    <Auswahl nebenbei beschriftung="Wohin" moeglichkeiten={[{ wert: "", anzeige: "Meine Notizen, ohne Ordner" }, ...ordner.map((m) => ({ wert: m.id, anzeige: `Meine Notizen: ${m.titel || "Ohne Namen"}` })), { wert: "seite", anzeige: "Seite für die Spieler" }]} bind:wert={() => platz, (x) => (wohin = x)} />
    {#if platz === "seite"}<p class="leise">Ein geheimer Artikel bleibt geheim: Den Block sehen nur Spieler, die ihn im Wiki lesen dürfen.</p>{/if}
    {#if neue.length < auftrag.artikel.length}<p class="leise">{neue.length ? `${auftrag.artikel.length - neue.length} davon liegen schon dort.` : "Liegt schon dort."}</p>{/if}
  {:else if kampagnen.stand}<p>Es gibt noch keine Kampagne. Leg zuerst unter „Pen &amp; Paper“, „Kampagnen“ eine an.</p>{/if}
  {#snippet fuss()}
    <Knopf art="haupt" disabled={!k || laeuft || !neue.length} onclick={lege}>Hinzufügen</Knopf>
    <Knopf art="still" onclick={() => zuKampagne.schliesse()}>Abbrechen</Knopf>
  {/snippet}
</Fenster>
