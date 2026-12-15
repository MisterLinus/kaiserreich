<script lang="ts">
  // Die Musik des Hauptmenüs. Sie lebt außerhalb des Menüs, damit sie
  // weiterläuft, wenn man vom Menü in die Einstellungen geht. Öffnet man
  // danach eine andere Seite, hält sie an; zurück im Menü spielt sie weiter.
  import { dateiUrl } from "../lib/kern";
  import { EINSTELLUNGEN } from "../lib/seiten";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const einstellung = $derived(z.menue?.einstellung);
  const stuecke = $derived(z.menue?.musik ?? []);
  let stueck = $state(0);
  let spieler = $state<HTMLAudioElement | null>(null);

  // Ob man vom Menü aus in die Einstellungen gegangen ist, ohne Umweg.
  let mitgenommen = $state(true);
  $effect(() => {
    if (z.ansicht === "menue") mitgenommen = true;
    else if (z.flaeche.aktiveSeite !== EINSTELLUNGEN) mitgenommen = false;
  });
  const hoerbar = $derived(z.ansicht === "menue" || (mitgenommen && z.flaeche.aktiveSeite === EINSTELLUNGEN));

  function spiele() {
    if (!spieler) return;
    spieler.volume = Math.min(100, Math.max(0, einstellung?.lautstaerke ?? 40)) / 100;
    // Der Bildschirmschoner läuft ohne Ton.
    if (einstellung?.musik && hoerbar && !z.schonerAktiv) {
      // Verweigert der eingebaute Browser den Start ohne Klick, beginnt die
      // Musik mit dem ersten Klick ins Menü.
      Promise.resolve(spieler.play?.()).catch(() => {});
    } else {
      spieler.pause?.();
    }
  }

  $effect(() => {
    void [einstellung?.musik, einstellung?.lautstaerke, stueck, spieler, z.schonerAktiv, hoerbar];
    spiele();
  });
  $effect(() => {
    z.musikStart = () => !z.musikLaeuft && spiele();
    return () => (z.musikStart = null);
  });
</script>

{#if stuecke.length > 0}
  <!-- svelte-ignore a11y_media_has_caption -->
  <audio
    bind:this={spieler}
    src={dateiUrl(stuecke[stueck % stuecke.length])}
    loop={stuecke.length === 1}
    onplaying={() => (z.musikLaeuft = true)}
    onpause={() => (z.musikLaeuft = false)}
    onended={() => (stueck = (stueck + 1) % stuecke.length)}
  ></audio>
{/if}
