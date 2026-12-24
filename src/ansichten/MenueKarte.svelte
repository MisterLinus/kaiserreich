<script lang="ts">
  // Einstellungen des Hauptmenüs: Wechsel der Hintergründe und die Musik.
  import Auswahl from "../design/Auswahl.svelte";
  import Karte from "../design/Karte.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Regler from "../design/Regler.svelte";
  import Schalter from "../design/Schalter.svelte";
  import { fehlertext, wuenscheLang, type Menueeinstellung, type Menuehintergrund, type Videofassung } from "../lib/kern";
  import { hintergrundname, zeigtLang } from "../lib/menue";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const e = $derived(z.menue?.einstellung);

  const TAKTE = [5, 10, 15, 20, 30, 60, 120].map((wert) => ({ wert, anzeige: `${wert} Sekunden` }));
  /** Die Liste samt einem selbst eingetragenen Wert, falls er nicht darin steht. */
  const mit = (liste: { wert: number; anzeige: string }[], wert: number, einheit: string) =>
    liste.some((l) => l.wert === wert) ? liste : [...liste, { wert, anzeige: `${wert} ${einheit}` }].sort((a, b) => a.wert - b.wert);

  type Musikort = "menue" | "wiki" | "beide" | "nirgends";
  const MUSIKORTE: { wert: Musikort; anzeige: string }[] = [
    { wert: "menue", anzeige: "Nur im Hauptmenü" },
    { wert: "wiki", anzeige: "Nur im Wiki" },
    { wert: "beide", anzeige: "Im Hauptmenü und im Wiki" },
    { wert: "nirgends", anzeige: "Nirgends" },
  ];
  const MUSIK: Record<Musikort, Partial<Menueeinstellung>> = {
    menue: { musik: true, musik_wiki: false },
    wiki: { musik: false, musik_wiki: true },
    beide: { musik: true, musik_wiki: true },
    nirgends: { musik: false, musik_wiki: false },
  };
  const musikort = $derived<Musikort>(e?.musik ? (e.musik_wiki ? "beide" : "menue") : e?.musik_wiki ? "wiki" : "nirgends");

  // 4K steht nur zur Wahl, wo es eine solche Fassung gibt. Spieler bekommen keine.
  const FASSUNGEN: { wert: Videofassung; anzeige: string }[] = [
    { wert: "4k", anzeige: "4K, wo vorhanden" },
    { wert: "1080p", anzeige: "1080p" },
    { wert: "standbild", anzeige: "Nur als Standbild" },
  ];
  const mitVideo = $derived((z.menue?.alle ?? []).some((h) => h.art === "video"));
  const fassungen = $derived(FASSUNGEN.filter((f) => f.wert !== "4k" || e?.fassung === "4k" || (z.menue?.alle ?? []).some((h) => h.vierk)));

  // Lange Fassungen (0.5.4): Man wählt sie statt der kurzen. Ein Spieler lädt sie erst dann.
  const mitLang = $derived((z.menue?.alle ?? []).filter((h) => h.an && (h.lang || h.lang_angebot)));
  let laedt = $state<string | null>(null);
  let problem = $state<string | null>(null);
  const megabyte = (n: number) => `${Math.max(1, Math.round(n / 1_000_000)).toLocaleString("de-DE")} MB`;
  const titel = (h: Menuehintergrund) => hintergrundname(h.pfad).replace(/\.[^.]+$/, "");
  const merke = (name: string, lang: boolean) => {
    const bisher = (e?.lang ?? []).filter((n) => n !== name);
    return aendere({ lang: lang ? [...bisher, name] : bisher });
  };
  async function waehleFassung(h: Menuehintergrund, lang: boolean) {
    const name = hintergrundname(h.pfad);
    problem = null;
    try {
      if (lang && !h.lang) {
        laedt = name;
        await wuenscheLang(name, true);
      }
      await merke(name, lang);
    } catch (fehler) {
      problem = fehlertext(fehler);
    } finally {
      laedt = null;
    }
  }
  async function entferne(h: Menuehintergrund) {
    const name = hintergrundname(h.pfad);
    problem = null;
    try {
      await merke(name, false);
      await wuenscheLang(name, false);
    } catch (fehler) {
      problem = fehlertext(fehler);
    }
  }

  const aendere = (neu: Partial<Menueeinstellung>) => e && z.speichereMenue({ ...e, ...neu });
</script>

<Karte titel="Hauptmenü">
  {#if e && z.menue}
    <Schalter beschriftung="Hintergründe wechseln" an={e.wechsel} onchange={(an) => aendere({ wechsel: an })} />
    <Auswahl
      beschriftung="Wechsel alle"
      wert={e.takt}
      moeglichkeiten={mit(TAKTE, e.takt, "Sekunden")}
      onchange={(ereignis) => aendere({ takt: Number(ereignis.currentTarget.value) })}
    />
    <p class="leise">Im Sparmodus bleibt es bei einem ruhigen Bild. Die Hintergründe selbst verwaltest du weiter unten.</p>
    {#if mitVideo}
      <Auswahl
        beschriftung="Videos zeigen"
        wert={e.fassung ?? "1080p"}
        moeglichkeiten={fassungen}
        onchange={(ereignis) => aendere({ fassung: ereignis.currentTarget.value as Videofassung })}
      />
      <p class="leise klein">Gilt nur für diesen PC. Startet eine Fassung nicht, nimmt die App die nächstkleinere und zuletzt das Standbild.</p>
    {/if}
    {#each mitLang as h (h.pfad)}
      {@const name = hintergrundname(h.pfad)}
      <Auswahl
        beschriftung={`„${titel(h)}“ zeigen`}
        wert={laedt === name || zeigtLang(h, e.lang) ? "lang" : "kurz"}
        disabled={laedt !== null}
        moeglichkeiten={[
          { wert: "kurz", anzeige: "Kurze Fassung, die Menümusik läuft weiter" },
          { wert: "lang", anzeige: h.lang ? "Lange Fassung mit eigener Musik" : `Lange Fassung mit eigener Musik, lädt ${megabyte(h.lang_angebot ?? 0)}` },
        ]}
        onchange={(ereignis) => waehleFassung(h, ereignis.currentTarget.value === "lang")}
      />
      {#if laedt === name}
        <p class="leise klein" role="status">Die lange Fassung wird geladen. Das kann einige Minuten dauern, du kannst weiterarbeiten.</p>
      {:else if h.lang && h.lang_angebot}
        <div><Knopf art="still" onclick={() => entferne(h)}>Lange Fassung von diesem PC entfernen</Knopf></div>
      {/if}
    {/each}
    {#if mitLang.length > 0}
      <p class="leise klein">Diese Wahl gilt nur für diesen PC. Der Ton der langen Fassung folgt „Musik läuft“ und der Lautstärke unten.</p>
    {/if}
    {#if problem}<Hinweis art="fehler">{problem}</Hinweis>{/if}
    <Schalter beschriftung="Bewegte Effekte über den Hintergründen" an={e.effekte !== false} onchange={(an) => aendere({ effekte: an })} />
    <p class="leise klein">
      Nebel, Funken, Blitze und Ähnliches, die über einem Bild laufen. Du richtest sie weiter unten je Bild ein. Im Sparmodus ruhen sie
      immer.
    </p>

    <Auswahl
      beschriftung="Musik läuft"
      wert={musikort}
      moeglichkeiten={MUSIKORTE}
      onchange={(ereignis) => aendere(MUSIK[ereignis.currentTarget.value as Musikort])}
    />
    <Regler beschriftung="Lautstärke" wert={e.lautstaerke} einheit="%" onchange={(wert) => aendere({ lautstaerke: wert })} />
    <p class="leise">
      {z.menue.musik.length === 0
        ? "Noch keine Musik hinterlegt."
        : `${z.menue.musik.length} ${z.menue.musik.length === 1 ? "Musikstück" : "Musikstücke"} hinterlegt.`}
      Musikdateien gehören in diesen Ordner:
    </p>
    <p class="klein"><code>{z.menue.musik_ordner}</code></p>
  {:else}
    <p class="leise">Die Einstellungen des Hauptmenüs ließen sich nicht laden.</p>
  {/if}
</Karte>
