<script lang="ts">
  // Eine einzelne Notiz eines Charakters in ihrem eigenen Tab (0.6.19). Gelesen
  // wird derselbe Bogen wie am Charakter: Was dort fehlt, fehlt auch hier.
  import { untrack } from "svelte";
  import Ordnereintrag from "../ansichten/bogen/Ordnereintrag.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { Bogenblatt } from "../lib/bogenblatt.svelte";
  import { bogenansicht as wie } from "../lib/bogenansicht.svelte";
  import { bogenliste } from "../lib/bogenliste.svelte";
  import { bogenordner } from "../lib/bogenordner.svelte";
  import { notiznamen } from "../lib/bogennamen.svelte";
  import { stilklasse } from "../lib/bogenstil";
  import { istNeu, KACHELSEITEN, merkeGesehen } from "../lib/mappen";
  import { bogenseite, notizseite } from "../lib/seiten";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bogen, notiz }: { bogen: string; notiz: string } = $props();
  const z = holeZustand();
  const blatt = new Bogenblatt(untrack(() => bogen), (s) => z.verlauf?.merke(s));
  $effect(() => blatt.oeffne());
  $effect(() => bogenliste.oeffne(z.darfRegeln));
  const b = $derived(blatt.bogen);
  const s = $derived(b?.seiten?.find((x) => x.id === notiz && x.art !== "artikel" && !KACHELSEITEN.includes(x.art ?? "")));
  // Der Tab heißt wie die Notiz. Ist sie weg, bleibt auch der Name nicht stehen.
  $effect(() => {
    const [schluessel, name] = [notizseite(bogen, notiz), s && (s.titel || "Ohne Titel")];
    if (name) notiznamen[schluessel] = name;
    else if (b || blatt.weg) delete notiznamen[schluessel];
  });
  $effect(() => {
    if (!b || !s || !istNeu(b, s, z.darfRegeln)) return;
    merkeGesehen(b, s.id);
    untrack(() => bogenordner.melde(b, z.darfRegeln));
  });
  function zumBogen() {
    if (s && b) bogenordner.zeige(bogen, b.mappen?.some((m) => m.id === s.mappe) ? s.mappe! : "", s.id);
    z.flaeche.zeige(bogenseite(bogen));
  }
</script>

<div class="bogenstil notiz {stilklasse(b?.stil)} {wie.groesse}">
  <div><Knopf art="still" onclick={zumBogen}>{b?.name ? `Zum Bogen von ${b.name}` : "Zum Bogen"}</Knopf></div>
  {#if blatt.fehler}<Hinweis art="fehler">{blatt.fehler}</Hinweis>{/if}
  {#if b && s}<Ordnereintrag {blatt} seite={s} titel={s.titel || "Ohne Titel"} eigenerTab />
  {:else if b}<p>Diese Notiz gibt es nicht mehr.</p>
  {:else if !blatt.fehler}<p class="leise">Wird geladen …</p>{/if}
</div>

<style>
  .notiz {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    max-width: 60em;
  }
</style>
