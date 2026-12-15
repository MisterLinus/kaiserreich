<script lang="ts">
  // Die Seite eines Arbeitsbereichs. Das Wiki folgt in Phase 2; schon jetzt
  // stehen hier seine eigenen Einstellungen. Die Hintergründe des
  // Hauptmenüs gehören keinem Bereich mehr, sie stehen in den Einstellungen.
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import KankaKarte from "../ansichten/KankaKarte.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import { fehlertext, type Art } from "../lib/kern";
  import { bereichVon, GESICHERTES } from "../lib/seiten";
  import { holeZustand } from "../lib/zustand.svelte";

  let { seite }: { seite: string } = $props();
  const z = holeZustand();
  const ARTEN: { wert: Art; anzeige: string }[] = [
    { wert: "welt", anzeige: "Welt" },
    { wert: "kampagne", anzeige: "Kampagne" },
    { wert: "schreibprojekt", anzeige: "Schreibprojekt" },
  ];
  const bereich = $derived(bereichVon(seite, z.bereiche));
  let ordnerhinweis = $state<string | null>(null);
  let fragtLoeschen = $state(false);
  let einstellmeldung = $state<{ art: "erfolg" | "fehler"; text: string } | null>(null);

  // Name und Art werden erst mit „Speichern“ übernommen.
  let name = $state("");
  let art = $state<Art>("welt");
  $effect(() => {
    name = bereich?.name ?? "";
    art = bereich?.art ?? "welt";
  });
  const geaendert = $derived(!!bereich && (name.trim() !== bereich.name || art !== bereich.art));

  async function aendere(neu: Record<string, unknown>, erfolg: string) {
    if (!bereich?.id || !bereich.einstellungen) return;
    try {
      const geaendert = await z.aendereBereich(bereich, name, art, { ...bereich.einstellungen, ...neu });
      ordnerhinweis = geaendert?.ordner_hinweis ?? null;
      einstellmeldung = ordnerhinweis ? null : { art: "erfolg", text: erfolg };
    } catch (e) {
      einstellmeldung = { art: "fehler", text: fehlertext(e) };
    }
  }

  function speichere(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    aendere({}, "Name und Art sind gespeichert.");
  }

  async function loesche() {
    if (!bereich) return;
    if (!fragtLoeschen) {
      fragtLoeschen = true;
      return;
    }
    fragtLoeschen = false;
    try {
      await z.loescheBereich(bereich);
      // Der Tab des gelöschten Bereichs schließt sich.
      z.flaeche.schliesse();
    } catch (e) {
      einstellmeldung = { art: "fehler", text: fehlertext(e) };
    }
  }

</script>

{#if bereich}
  <h2>{bereich.name}</h2>
  <Karte titel={ARTEN.find((a) => a.wert === bereich.art)?.anzeige ?? "Arbeitsbereich"}>
    <p class="leise">Die Artikel lassen sich bald hier lesen: Ansicht, Kategorien und Suche kommen mit den nächsten Schritten des Wikis.</p>
    <p class="leise klein">Ordner „{bereich.ordner}“</p>
  </Karte>

  {#if bereich.id}
    <KankaKarte bereich={bereich.id} />
  {/if}

  {#if bereich.einstellungen}
    <Karte titel="Einstellungen dieses Arbeitsbereichs">
      <form onsubmit={speichere}>
        <div class="breit">
          <Textfeld beschriftung="Name des Arbeitsbereichs" bind:wert={name} maxlength={100} required />
        </div>
        <Auswahl beschriftung="Art des Arbeitsbereichs" bind:wert={art} moeglichkeiten={ARTEN} />
        <Knopf type="submit" disabled={!geaendert || name.trim() === ""}>Speichern</Knopf>
      </form>
      <p class="leise klein">Der Ordner des Arbeitsbereichs wird gleich mit umbenannt.</p>
      {#if bereich.ordner_passt === false}
        <Hinweis art="warnung">
          Der Ordner trägt noch den alten Namen „{bereich.ordner}“.
          {ordnerhinweis ? `Er ließ sich gerade nicht umbenennen: ${ordnerhinweis}` : ""}
          Die App findet den Arbeitsbereich trotzdem, weil sie ihn an seiner Kennung erkennt.
        </Hinweis>
        <div><Knopf onclick={() => aendere({}, "Der Ordner heißt jetzt wie der Arbeitsbereich.")}>Ordner jetzt umbenennen</Knopf></div>
      {/if}
      {#if einstellmeldung}
        <Hinweis art={einstellmeldung.art}>{einstellmeldung.text}</Hinweis>
      {/if}
    </Karte>
  {/if}


  <Karte titel="Speichern und Löschen">
    <p class="leise">Dieser Arbeitsbereich hat fünf eigene Speicherplätze. Du findest sie unter „Gesichertes“.</p>
    <div><Knopf art="still" onclick={() => z.flaeche.zeige(GESICHERTES)}>Zu „Gesichertes“</Knopf></div>
    <p class="leise">Ein gelöschter Arbeitsbereich liegt im Papierkorb und lässt sich von dort jederzeit zurückholen.</p>
    <div class="reihe">
      <Knopf art={fragtLoeschen ? "gefahr" : "neben"} onclick={loesche}>
        {fragtLoeschen ? "Wirklich in den Papierkorb legen" : "Arbeitsbereich löschen"}
      </Knopf>
      {#if fragtLoeschen}
        <Knopf art="still" onclick={() => (fragtLoeschen = false)}>Abbrechen</Knopf>
      {/if}
    </div>
  </Karte>
{:else}
  <Hinweis art="warnung">Diesen Arbeitsbereich gibt es nicht (mehr). Vielleicht liegt er im Papierkorb.</Hinweis>
{/if}

<style>
  form {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-3);
  }
  .breit {
    flex: 1 1 14rem;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
</style>
