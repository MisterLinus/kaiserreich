<script lang="ts">
  // Sagt der Spielleitung, dass ihre Regeldatei älter ist als die App (0.6.4).
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { fehlertext } from "../../lib/kern";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { regelnVeraltet } from "../../lib/regelwerk";
  import { REGELVERWALTUNG } from "../../lib/seiten";
  import { holeZustand } from "../../lib/zustand.svelte";
  let { seite }: { seite: string } = $props();
  const z = holeZustand();
  $effect(() => buch.oeffne());
  const alt = $derived(regelnVeraltet(buch.stand?.eintraege ?? []));
  const imEntwurf = $derived(alt && !regelnVeraltet(buch.eintraege));
  let fehler = $state("");
  async function lies() {
    fehler = "";
    try {
      if (await buch.ausDatei()) z.flaeche.zeige(REGELVERWALTUNG);
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
</script>

{#if alt && !(imEntwurf && seite === REGELVERWALTUNG)}
  <Hinweis art="warnung" ruhig>
    {#if imEntwurf}
      Die neue Regeldatei ist eingelesen, gilt aber erst, wenn du sie prüfst und übernimmst.
      <Knopf art="still" onclick={() => z.flaeche.zeige(REGELVERWALTUNG)}>Zu „Regeln ändern“</Knopf>
    {:else}
      Deine Regeln sind älter als diese App. Es geht nichts kaputt, aber Neues wie die Farben der Werte fehlt. Lies die Regeldatei ein, die bei dieser Version dabei war.
      <Knopf art="still" onclick={lies}>Regeldatei einlesen</Knopf>
    {/if}
    {#if fehler}<br />{fehler}{/if}
  </Hinweis>
{/if}
