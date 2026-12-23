<script lang="ts">
  // Der Bereich „KI“ eines Arbeitsbereichs (0.5.0, ab Schritt 3). Er steht in
  // keiner Liste ansteuerbarer Seiten und prüft selbst, wer ihn sehen darf:
  // Ein wiederhergestellter Tab käme sonst auch bei Spielern an.
  import Auftraege from "../ansichten/ki/Auftraege.svelte";
  import Bericht from "../ansichten/ki/Bericht.svelte";
  import Bildangaben from "../ansichten/ki/Bildangaben.svelte";
  import Entscheidungen from "../ansichten/ki/Entscheidungen.svelte";
  import Posteingang from "../ansichten/ki/Posteingang.svelte";
  import Profil from "../ansichten/ki/Profil.svelte";
  import Uebersicht from "../ansichten/ki/Uebersicht.svelte";
  import Verlauf from "../ansichten/ki/Verlauf.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich, unter }: { bereich: string; unter: string | null } = $props();
  const z = holeZustand();
</script>

{#if !z.mitKi}
  <Hinweis art="info" ruhig>Diese Seite gibt es nur für die Spielleitung.</Hinweis>
{:else if unter === null}
  <Uebersicht {bereich} />
{:else if unter === "auftraege"}
  <Auftraege {bereich} />
{:else if unter === "posteingang"}
  <Posteingang {bereich} />
{:else if unter === "entscheidungen"}
  <Entscheidungen {bereich} />
{:else if unter === "verlauf"}
  <Verlauf {bereich} />
{:else if unter === "bildangaben"}
  <Bildangaben {bereich} />
{:else if unter.startsWith("profil-")}
  <Profil {bereich} id={unter.slice("profil-".length)} />
{:else if unter.startsWith("bericht-")}
  <Bericht {bereich} id={unter.slice("bericht-".length)} />
{:else}
  <Hinweis art="warnung">Diese Seite gibt es nicht (mehr).</Hinweis>
{/if}
