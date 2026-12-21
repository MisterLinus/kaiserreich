<script lang="ts">
  // „Von meinem anderen PC holen“ (Schritt 12f): Ein neuer PC oder Stick
  // holt mit Serveradresse und Admin-Passwort (oder einem Notfall-Code)
  // den Schlüssel vom Server, meldet sich an und lädt danach das ganze Wiki.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import { fehlertext, richteGeraetEin } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  let { fertig, zurueck }: { fertig: () => void; zurueck: () => void } = $props();

  const z = holeZustand();

  let adresse = $state("https://kaiserreich-pen-and-paper.de");
  let art = $state<"passwort" | "code">("passwort");
  let eingabe = $state("");
  let code = $state("");
  let neues = $state("");
  let nochmal = $state("");
  let fehler = $state<string | null>(null);
  let beschaeftigt = $state(false);

  const passt = $derived(adresse.trim() !== "" && eingabe.trim() !== "" && (art === "passwort" || (neues.length >= 8 && neues === nochmal)));

  async function los(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    if (!passt) return;
    beschaeftigt = true;
    fehler = null;
    try {
      const antwort = await richteGeraetEin(adresse, eingabe, code.trim() || null, art === "code" ? neues : null);
      eingabe = neues = nochmal = code = "";
      await z.nachAnmeldung(antwort);
      fertig();
    } catch (e) {
      fehler = fehlertext(e);
    } finally {
      beschaeftigt = false;
    }
  }
</script>

<Karte titel="Von meinem anderen PC holen">
  <p>
    Hast du Kaiserreich schon auf einem anderen PC eingerichtet und dort den Abgleich mit deinen Geräten laufen, holt sich dieser PC alles von dort: Admin-Passwort,
    Server und das ganze Wiki.
  </p>
  <p class="leise klein">Deine Daten liegen in {z.ort?.pfad}. Der Ordner muss noch leer sein. Einen anderen Ort wählst du vorher im Schritt „Datenordner“.</p>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <form onsubmit={los} class="formular">
    <Textfeld beschriftung="Serveradresse" bind:wert={adresse} autocomplete="off" />
    <div class="reihe">
      <Knopf art={art === "passwort" ? "haupt" : "still"} onclick={() => (art = "passwort")}>Mit Admin-Passwort</Knopf>
      <Knopf art={art === "code" ? "haupt" : "still"} onclick={() => (art = "code")}>Mit Notfall-Code</Knopf>
    </div>
    {#if art === "passwort"}
      <Textfeld beschriftung="Admin-Passwort" type="password" bind:wert={eingabe} autocomplete="current-password" />
    {:else}
      <Textfeld beschriftung="Notfall-Code" bind:wert={eingabe} autocomplete="off" />
      <Textfeld beschriftung="Neues Admin-Passwort (mindestens 8 Zeichen)" type="password" bind:wert={neues} autocomplete="new-password" />
      <Textfeld beschriftung="Neues Passwort wiederholen" type="password" bind:wert={nochmal} autocomplete="new-password" />
      {#if nochmal !== "" && neues !== nochmal}<p class="klein fehlertext">Die beiden Passwörter sind nicht gleich.</p>{/if}
      <p class="leise klein">Das neue Passwort gilt erst auf diesem Gerät. Auf deinen anderen Geräten bleibt das bisherige, bis du es dort auch änderst.</p>
    {/if}
    <Textfeld beschriftung="Code der Authenticator-App (nur falls eingerichtet)" bind:wert={code} autocomplete="one-time-code" />
    <div class="reihe">
      <Knopf art="haupt" type="submit" disabled={beschaeftigt || !passt}>{beschaeftigt ? "Wird geholt …" : "Holen und anmelden"}</Knopf>
      <Knopf art="still" onclick={zurueck} disabled={beschaeftigt}>Zurück</Knopf>
    </div>
  </form>
  <p class="leise klein">Danach lädt die App das Wiki im Hintergrund. Oben siehst du, wie weit sie ist.</p>
</Karte>

<style>
  .formular {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
  }
  .fehlertext {
    color: var(--gefahr);
  }
</style>
