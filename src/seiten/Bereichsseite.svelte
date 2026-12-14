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
  import { aendereArbeitsbereich, fehlertext, fuegeMenueHintergruendeHinzu, type Art } from "../lib/kern";
  import { bereichVon } from "../lib/seiten";
  import { holeZustand } from "../lib/zustand.svelte";

  let { seite }: { seite: string } = $props();
  const z = holeZustand();
  const ARTEN: { wert: Art; anzeige: string }[] = [
    { wert: "welt", anzeige: "Welt" },
    { wert: "kampagne", anzeige: "Kampagne" },
    { wert: "schreibprojekt", anzeige: "Schreibprojekt" },
  ];
  const bereich = $derived(bereichVon(seite, z.bereiche));
  const anzahl = $derived(z.menue?.hintergruende.filter((h) => h.bereich === bereich?.name).length ?? 0);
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
      await aendereArbeitsbereich(bereich.id, name, art, { ...bereich.einstellungen, ...neu });
      await z.ladeBereiche();
      await z.ladeMenue().catch(() => {});
      einstellmeldung = { art: "erfolg", text: erfolg };
    } catch (e) {
      einstellmeldung = { art: "fehler", text: fehlertext(e) };
    }
  }

  function speichere(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    aendere({}, "Name und Art sind gespeichert.");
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
      <p class="leise klein">Der Ordner behält seinen Namen. Die App findet den Arbeitsbereich über seine Kennung.</p>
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
    <p class="leise">
      Bilder und Videos werden in den Unterordner „hauptmenue“ dieses Arbeitsbereichs kopiert; die Ursprungsdateien bleiben, wo sie sind.
      Zum Entfernen löschst du die Datei dort.
    </p>
    <div><Knopf onclick={hinzufuegen}>Bilder oder Videos hinzufügen …</Knopf></div>
    {#if meldung}
      <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
    {/if}
  </Karte>
{:else}
  <Hinweis art="warnung">Diesen Arbeitsbereich gibt es nicht (mehr).</Hinweis>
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
</style>
