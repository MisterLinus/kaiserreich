<script lang="ts">
  // Die Seite eines Arbeitsbereichs. Das Wiki folgt in Phase 2; schon jetzt
  // stehen hier seine eigenen Einstellungen und seine Hintergründe für das
  // Hauptmenü.
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import EffektEditor from "../ansichten/EffektEditor.svelte";
  import { fehlertext, fuegeMenueHintergruendeHinzu, type Art } from "../lib/kern";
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
  const eigene = $derived(z.menue?.hintergruende.filter((h) => h.bereich === bereich?.name) ?? []);
  const anzahl = $derived(eigene.length);
  const dateiname = (pfad: string) => pfad.split(/[\\/]/).pop() ?? pfad;
  /** Das Bild, dessen Effekte gerade eingerichtet werden. */
  let effektbild = $state<string | null>(null);
  const bearbeitet = $derived(eigene.find((h) => h.pfad === effektbild) ?? null);
  let ordnerhinweis = $state<string | null>(null);
  let fragtLoeschen = $state(false);
  const zeigtHintergruende = $derived(bereich?.einstellungen?.menue_hintergruende ?? true);

  let meldung = $state<{ art: "erfolg" | "fehler"; text: string } | null>(null);
  let einstellmeldung = $state<{ art: "erfolg" | "fehler"; text: string } | null>(null);

  // Name und Art werden erst mit „Speichern“ übernommen.
  let name = $state("");
  let art = $state<Art>("welt");
  $effect(() => {
    name = bereich?.name ?? "";
    art = bereich?.art ?? "welt";
  });
  const geaendert = $derived(!!bereich && (name.trim() !== bereich.name || art !== bereich.art));

  async function aendere(neu: { menue_hintergruende?: boolean }, erfolg: string) {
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

  async function entferne(pfad: string) {
    try {
      await z.loescheBild(pfad, "hauptmenue");
      meldung = { art: "erfolg", text: `„${dateiname(pfad)}“ liegt jetzt im Papierkorb.` };
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    }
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

  async function hinzufuegen() {
    if (!bereich?.id) return;
    try {
      const neu = await fuegeMenueHintergruendeHinzu(bereich.id);
      await z.ladeMenue();
      meldung = neu > 0 ? { art: "erfolg", text: neu === 1 ? "Ein Hintergrund ist dazugekommen." : `${neu} Hintergründe sind dazugekommen.` } : null;
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    }
  }
</script>

{#if bereich}
  <h2>{bereich.name}</h2>
  <Karte titel={ARTEN.find((a) => a.wert === bereich.art)?.anzeige ?? "Arbeitsbereich"}>
    <p>Dieser Arbeitsbereich ist angelegt und noch leer.</p>
    <p class="leise">Artikel, Kategorien und die Suche kommen mit dem Wiki in Phase 2 dazu.</p>
    <p class="leise klein">Ordner „{bereich.ordner}“</p>
  </Karte>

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
      <Schalter
        beschriftung="Hintergründe dieses Arbeitsbereichs im Hauptmenü zeigen"
        an={zeigtHintergruende}
        onchange={(an) => aendere({ menue_hintergruende: an }, an ? "Die Hintergründe erscheinen wieder im Hauptmenü." : "Die Hintergründe bleiben dem Hauptmenü fern.")}
      />
      {#if einstellmeldung}
        <Hinweis art={einstellmeldung.art}>{einstellmeldung.text}</Hinweis>
      {/if}
    </Karte>
  {/if}

  <Karte titel="Hintergründe im Hauptmenü">
    <p data-testid="bereich-hintergruende">
      {!zeigtHintergruende
        ? "Die Hintergründe dieses Arbeitsbereichs sind für das Hauptmenü abgeschaltet."
        : anzahl === 0
          ? "Dieser Arbeitsbereich hat noch keine eigenen Hintergründe."
          : anzahl === 1
            ? "Ein Hintergrund dieses Arbeitsbereichs erscheint im Hauptmenü."
            : `${anzahl} Hintergründe dieses Arbeitsbereichs erscheinen im Hauptmenü.`}
    </p>
    {#if eigene.length > 0}
      <ul data-testid="bereich-hintergrundliste">
        {#each eigene as h (h.pfad)}
          <li>
            <span>{dateiname(h.pfad)}</span>
            <span class="knoepfe">
              {#if h.art === "bild"}
                <Knopf art="still" aria-label={`Effekte für ${dateiname(h.pfad)} einrichten`} onclick={() => (effektbild = h.pfad)}>
                  {(h.effekte?.length ?? 0) > 0 ? `Effekte (${h.effekte?.length})` : "Effekte …"}
                </Knopf>
              {/if}
              <Knopf art="still" aria-label={`${dateiname(h.pfad)} entfernen`} onclick={() => entferne(h.pfad)}>Entfernen</Knopf>
            </span>
          </li>
        {/each}
      </ul>
    {/if}
    {#if bearbeitet}
      <EffektEditor bild={bearbeitet} onschliessen={() => (effektbild = null)} />
    {/if}
    <p class="leise">
      Bilder und Videos werden in den Unterordner „hauptmenue“ dieses Arbeitsbereichs kopiert; die Ursprungsdateien bleiben, wo sie sind.
      Liegt neben einem Bild eine Effektdatei (Bildname mit dem Zusatz „.effekte.toml“), kommt sie mit. Entferntes liegt im Papierkorb.
    </p>
    <div><Knopf onclick={hinzufuegen}>Bilder oder Videos hinzufügen …</Knopf></div>
    {#if meldung}
      <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
    {/if}
  </Karte>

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
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-3);
    padding: 0 var(--abstand-3);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
    overflow-wrap: anywhere;
  }
  .knoepfe {
    display: flex;
    gap: var(--abstand-2);
  }
</style>
