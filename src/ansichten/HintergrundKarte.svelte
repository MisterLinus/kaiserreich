<script lang="ts">
  // Die Hintergründe des Hauptmenüs verwalten: hinzufügen, ordnen, an und
  // aus, Markierung, Effekte und entfernen. Sie gehören keinem
  // Arbeitsbereich, sondern dem Datenordner.
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import { dateiUrl, entferneLang, entferneStandbild, entferneVierk, fehlertext, fuegeMenueHintergruendeHinzu, waehleLang, waehleStandbild, waehleVierk, type Menuehintergrund } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";
  import EffektEditor from "./EffektEditor.svelte";

  const z = holeZustand();
  const e = $derived(z.menue?.einstellung);
  const alle = $derived(z.menue?.alle ?? []);
  const dateiname = (pfad: string) => pfad.split(/[\\/]/).pop() ?? pfad;
  const vergleich = (text: string) => text.trim().toLocaleLowerCase("de");

  /** Alle Markierungen, die vorkommen, für den Filter. */
  const markierungen = $derived.by(() => {
    const gesehen = new Map<string, string>();
    for (const h of alle) if (h.markierung.trim()) gesehen.set(vergleich(h.markierung), h.markierung.trim());
    const filter = e?.markierung?.trim();
    if (filter && !gesehen.has(vergleich(filter))) gesehen.set(vergleich(filter), filter);
    return [...gesehen.values()].sort((a, b) => a.localeCompare(b, "de"));
  });
  const filterwahl = $derived([{ wert: "", anzeige: "Alle eingeschalteten Hintergründe" }, ...markierungen.map((m) => ({ wert: m, anzeige: `Nur „${m}“` }))]);
  const gezeigt = $derived(z.menue?.hintergruende.length ?? 0);

  let effektbild = $state<string | null>(null);
  const bearbeitet = $derived(alle.find((h) => h.pfad === effektbild) ?? null);
  let meldung = $state<{ art: "erfolg" | "fehler"; text: string } | null>(null);

  async function ordne(neu: Menuehintergrund[], erfolg?: string) {
    try {
      await z.ordneHintergruende(neu.map((h) => ({ datei: dateiname(h.pfad), an: h.an, markierung: h.markierung, ...(h.spieler ? { spieler: true } : {}) })));
      meldung = erfolg ? { art: "erfolg", text: erfolg } : null;
    } catch (fehler) {
      meldung = { art: "fehler", text: fehlertext(fehler) };
    }
  }
  function schiebe(stelle: number, um: number) {
    const ziel = stelle + um;
    if (ziel < 0 || ziel >= alle.length) return;
    const neu = [...alle];
    [neu[stelle], neu[ziel]] = [neu[ziel], neu[stelle]];
    ordne(neu);
  }
  function schalte(stelle: number, an: boolean) {
    ordne(alle.map((h, i) => (i === stelle ? { ...h, an } : h)));
  }
  /** Ob Spieler ein Video bekommen. Ohne Freischaltung sehen sie sein Standbild (0.5.3). */
  function gibFrei(stelle: number, spieler: boolean) {
    const h = alle[stelle];
    ordne(
      alle.map((x, i) => (i === stelle ? { ...x, spieler } : x)),
      spieler ? `Spieler bekommen „${dateiname(h.pfad)}“ mit dem nächsten Senden${h.groesse ? `. Jeder lädt dafür ${megabyte(h.groesse)}` : ""}.` : `Spieler sehen von „${dateiname(h.pfad)}“ nur noch das Standbild.`,
    );
  }
  const megabyte = (n: number) => `${Math.max(1, Math.round(n / 1_000_000)).toLocaleString("de-DE")} MB`;
  function markiere(stelle: number, text: string) {
    if (text.trim() === alle[stelle]?.markierung) return;
    ordne(alle.map((h, i) => (i === stelle ? { ...h, markierung: text.trim() } : h)));
  }

  async function hinzufuegen() {
    try {
      const neu = await fuegeMenueHintergruendeHinzu(e?.markierung?.trim() || undefined);
      await z.ladeMenue();
      meldung = neu > 0 ? { art: "erfolg", text: neu === 1 ? "Ein Hintergrund ist dazugekommen." : `${neu} Hintergründe sind dazugekommen.` } : null;
    } catch (fehler) {
      meldung = { art: "fehler", text: fehlertext(fehler) };
    }
  }
  async function standbild(h: Menuehintergrund, weg = false) {
    try {
      if (weg) await entferneStandbild(h.pfad);
      else if (!(await waehleStandbild(h.pfad))) return;
      await z.ladeMenue();
      meldung = { art: "erfolg", text: weg ? "Das Standbild liegt jetzt im Papierkorb." : `„${dateiname(h.pfad)}“ hat jetzt ein Standbild.` };
    } catch (fehler) {
      meldung = { art: "fehler", text: fehlertext(fehler) };
    }
  }
  async function vierk(h: Menuehintergrund, weg = false) {
    try {
      if (weg) await entferneVierk(h.pfad);
      else if (!(await waehleVierk(h.pfad))) return;
      await z.ladeMenue();
      meldung = { art: "erfolg", text: weg ? "Die 4K-Fassung liegt jetzt im Papierkorb." : `„${dateiname(h.pfad)}“ hat jetzt eine 4K-Fassung.` };
    } catch (fehler) {
      meldung = { art: "fehler", text: fehlertext(fehler) };
    }
  }
  async function lang(h: Menuehintergrund, weg = false) {
    try {
      if (weg) await entferneLang(h.pfad);
      else {
        meldung = { art: "erfolg", text: "Die Dateien der interaktiven Fassung werden kopiert. Das kann einen Moment dauern." };
        if (!(await waehleLang(h.pfad))) return void (meldung = null);
      }
      await z.ladeMenue();
      meldung = { art: "erfolg", text: weg ? "Die interaktive Fassung liegt jetzt im Papierkorb." : `„${dateiname(h.pfad)}“ hat jetzt eine interaktive Fassung. Du wählst sie oben beim Hauptmenü unter „Interaktiv“.` };
    } catch (fehler) {
      meldung = { art: "fehler", text: fehlertext(fehler) };
    }
  }
  async function entferne(pfad: string) {
    try {
      if (effektbild === pfad) effektbild = null;
      await z.loescheBild(pfad, "hauptmenue");
      meldung = { art: "erfolg", text: `„${dateiname(pfad)}“ liegt jetzt im Papierkorb.` };
    } catch (fehler) {
      meldung = { art: "fehler", text: fehlertext(fehler) };
    }
  }
</script>

<Karte titel="Hintergründe des Hauptmenüs">
  {#if e && z.menue}
    <p class="leise" data-testid="menue-hintergruende">
      {alle.length === 0
        ? "Noch keine Hintergründe."
        : `${alle.length} ${alle.length === 1 ? "Hintergrund" : "Hintergründe"}, davon ${gezeigt === 1 ? "erscheint einer" : `erscheinen ${gezeigt}`} im Hauptmenü.`}
      Sie gehören keinem Arbeitsbereich, sondern dem ganzen Datenordner.
    </p>
    <Auswahl
      beschriftung="Das Hauptmenü zeigt"
      wert={e.markierung ?? ""}
      moeglichkeiten={filterwahl}
      onchange={(ereignis) => z.speichereMenue({ ...e, markierung: ereignis.currentTarget.value })}
    />
    <Schalter beschriftung="Zufällige Reihenfolge" an={e.zufaellig === true} onchange={(an) => z.speichereMenue({ ...e, zufaellig: an })} />
    <p class="leise klein">
      {e.zufaellig
        ? "Die App mischt die Hintergründe bei jedem Start neu und bleibt bis zum nächsten Start bei dieser Reihenfolge. Die Liste unten gilt dann nicht."
        : "Die Hintergründe erscheinen in der Reihenfolge der Liste unten."}
    </p>

    {#if alle.length > 0}
      <ol data-testid="hintergrundliste">
        {#each alle as h, i (h.pfad)}
          <li class:aus={!h.an}>
            <span class="vorschau">
              {#if h.art === "bild"}<img src={dateiUrl(h.pfad)} alt="" loading="lazy" />{:else}
                {#if h.standbild}<img src={dateiUrl(h.standbild)} alt="" loading="lazy" />{/if}
                <span class="video" class:auf={!!h.standbild}>Video</span>
              {/if}
            </span>
            <span class="angaben">
              <span class="name">{dateiname(h.pfad)}</span>
              <input
                type="text"
                class="markierung"
                maxlength="60"
                placeholder="Markierung, etwa eine Kampagne"
                aria-label={`Markierung von ${dateiname(h.pfad)}`}
                value={h.markierung}
                onchange={(ev) => markiere(i, ev.currentTarget.value)}
              />
            </span>
            <span class="knoepfe">
              <label class="haken">
                <input type="checkbox" checked={h.an} aria-label={`${dateiname(h.pfad)} im Hauptmenü zeigen`} onchange={(ev) => schalte(i, ev.currentTarget.checked)} />
                <span>An</span>
              </label>
              <Knopf art="still" aria-label={`${dateiname(h.pfad)} nach oben`} disabled={i === 0} onclick={() => schiebe(i, -1)}>↑</Knopf>
              <Knopf art="still" aria-label={`${dateiname(h.pfad)} nach unten`} disabled={i === alle.length - 1} onclick={() => schiebe(i, 1)}>↓</Knopf>
              {#if h.art === "bild"}
                <Knopf art="still" aria-label={`Effekte für ${dateiname(h.pfad)} einrichten`} onclick={() => (effektbild = effektbild === h.pfad ? null : h.pfad)}>
                  {(h.effekte?.length ?? 0) > 0 ? `Effekte (${h.effekte?.length})` : "Effekte …"}
                </Knopf>
              {:else}
                <Knopf art="still" aria-label={`Standbild für ${dateiname(h.pfad)} ${h.standbild ? "tauschen" : "wählen"}`} onclick={() => standbild(h)}>
                  {h.standbild ? "Standbild tauschen …" : "Standbild wählen …"}
                </Knopf>
                {#if h.standbild}
                  <Knopf art="still" aria-label={`Standbild von ${dateiname(h.pfad)} entfernen`} onclick={() => standbild(h, true)}>Standbild entfernen</Knopf>
                {/if}
                <Knopf art="still" aria-label={`4K-Fassung für ${dateiname(h.pfad)} ${h.vierk ? "tauschen" : "wählen"}`} onclick={() => vierk(h)}>
                  {h.vierk ? "4K tauschen …" : "4K wählen …"}
                </Knopf>
                {#if h.vierk}
                  <Knopf art="still" aria-label={`4K-Fassung von ${dateiname(h.pfad)} entfernen`} onclick={() => vierk(h, true)}>4K entfernen</Knopf>
                {/if}
                <Knopf art="still" aria-label={`Interaktive Fassung für ${dateiname(h.pfad)} ${h.lang ? "tauschen" : "wählen"}`} onclick={() => lang(h)}>
                  {h.lang ? `Interaktive Fassung (${megabyte(h.lang.groesse)}) tauschen …` : "Interaktive Fassung wählen …"}
                </Knopf>
                {#if h.lang}
                  <Knopf art="still" aria-label={`Interaktive Fassung von ${dateiname(h.pfad)} entfernen`} onclick={() => lang(h, true)}>Interaktive Fassung entfernen</Knopf>
                {/if}
                <label class="haken">
                  <input type="checkbox" checked={h.spieler === true} aria-label={`Spieler bekommen das Video ${dateiname(h.pfad)}`} onchange={(ev) => gibFrei(i, ev.currentTarget.checked)} />
                  <span>Video für Spieler</span>
                </label>
              {/if}
              <Knopf art="still" aria-label={`${dateiname(h.pfad)} entfernen`} onclick={() => entferne(h.pfad)}>Entfernen</Knopf>
            </span>
          </li>
        {/each}
      </ol>
    {/if}
    {#if bearbeitet}
      <EffektEditor bild={bearbeitet} onschliessen={() => (effektbild = null)} />
    {/if}

    <div><Knopf onclick={hinzufuegen}>Bilder oder Videos hinzufügen …</Knopf></div>
    <p class="leise klein">
      Bilder und Videos werden in diesen Ordner kopiert; die Ursprungsdateien bleiben, wo sie sind. Liegt neben einem Bild eine Effektdatei
      (Bildname mit dem Zusatz „.effekte.toml“), kommt sie mit. Ist oben eine Markierung gewählt, bekommen neue Hintergründe sie gleich.
      Entferntes liegt im Papierkorb.
    </p>
    <p class="leise klein">
      Ein Video sehen Spieler nur, wenn du „Video für Spieler“ ankreuzt. Sonst bekommen sie sein Standbild, und auch die Bewegung „Aus“ zeigt nur
      dieses Bild. Ohne Standbild fehlt der Hintergrund dort. Eine 4K-Fassung bleibt immer bei dir. Welche Fassung dieser PC zeigt, steht oben
      beim Hauptmenü.
    </p>
    <p class="leise klein">
      Eine interaktive Fassung ist ein Ordner mit „film.mp4“ und allem, was dazugehört. Sie bringt eigene Musik mit und läuft nur, wo jemand sie
      oben als Art wählt. Spieler laden sie erst dann.
    </p>
    <p class="klein"><code>{z.menue.ordner}</code></p>
  {:else}
    <p class="leise">Die Hintergründe ließen sich nicht laden.</p>
  {/if}
  {#if meldung}
    <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
  {/if}
</Karte>

<style>
  ol {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-3);
    padding: var(--abstand-2);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
  }
  li.aus .vorschau,
  li.aus .name {
    opacity: 0.5;
  }
  .vorschau {
    display: grid;
    place-items: center;
    width: 6rem;
    aspect-ratio: 16 / 9;
    overflow: hidden;
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
  }
  .vorschau img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .video {
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  /* Mit Standbild steht das Wort klein in der Ecke. */
  .vorschau > :global(*) {
    grid-area: 1 / 1;
  }
  .video.auf {
    place-self: end start;
    padding: 0 var(--abstand-1);
    background: var(--flaeche-0);
  }
  .angaben {
    display: flex;
    flex: 1 1 12rem;
    flex-direction: column;
    gap: var(--abstand-1);
    min-width: 0;
  }
  .name {
    overflow-wrap: anywhere;
  }
  .markierung {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-klein);
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1);
  }
  .haken {
    display: flex;
    align-items: center;
    gap: var(--abstand-1);
    min-height: var(--ziel);
    padding-right: var(--abstand-2);
  }
  code {
    overflow-wrap: anywhere;
  }
</style>
