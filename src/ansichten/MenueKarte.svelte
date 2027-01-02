<script lang="ts">
  // Einstellungen des Hauptmenüs: Wechsel der Hintergründe und die Musik.
  import Auswahl from "../design/Auswahl.svelte";
  import Karte from "../design/Karte.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Kachelwahl from "../design/Kachelwahl.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Regler from "../design/Regler.svelte";
  import Schalter from "../design/Schalter.svelte";
  import { fehlertext, wuenscheLang, type Menueeinstellung, type Menuehintergrund } from "../lib/kern";
  import { hintergrundart, hintergrundname, type Hintergrundart } from "../lib/menue";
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

  // Die vier Arten (0.6.27). 4K bleibt auf den PCs der Spielleitung.
  const art = $derived(hintergrundart(z.menue));
  const videos = $derived((z.menue?.alle ?? []).filter((h) => h.an && h.art === "video"));
  const mitLang = $derived(videos.filter((h) => h.lang || h.lang_angebot));
  const arten = $derived<{ wert: Hintergrundart; anzeige: string; erklaerung: string; gesperrt?: boolean }[]>([
    { wert: "standbild", anzeige: "Standbild", erklaerung: "Ruhige Bilder, keine Videos. Schont den PC am meisten." },
    { wert: "1080p", anzeige: "Schleife in 1080p", erklaerung: "Kurze Videos in Dauerschleife, dazu die normale Menümusik." },
    ...(z.rolle === "spieler"
      ? []
      : [
          videos.some((h) => h.vierk)
            ? { wert: "4k" as const, anzeige: "Schleife in 4K", erklaerung: "Dieselben Schleifen in voller Schärfe, wo es sie in 4K gibt." }
            : { wert: "4k" as const, anzeige: "Schleife in 4K", erklaerung: "Noch hat kein Video eine 4K-Fassung.", gesperrt: art !== "4k" },
        ]),
    mitLang.length > 0
      ? { wert: "interaktiv", anzeige: "Interaktiv", erklaerung: "Ein Hintergrund bleibt dauerhaft, mit eigener Musik, Geräuschen und versteckten Funktionen." }
      : { wert: "interaktiv", anzeige: "Interaktiv", erklaerung: "Noch gibt es hier keinen interaktiven Hintergrund.", gesperrt: true },
  ]);
  // Ein Spieler lädt eine interaktive Fassung erst, wenn er sie wählt.
  let laedt = $state<string | null>(null);
  let problem = $state<string | null>(null);
  const megabyte = (n: number) => `${Math.max(1, Math.round(n / 1_000_000)).toLocaleString("de-DE")} MB`;
  const titel = (h: Menuehintergrund) => hintergrundname(h.pfad).replace(/\.[^.]+$/, "");
  const geladen = $derived(mitLang.filter((h) => h.lang && h.lang_angebot));
  async function waehleInteraktiv(h: Menuehintergrund) {
    const name = hintergrundname(h.pfad);
    problem = null;
    try {
      if (!h.lang) {
        laedt = name;
        await wuenscheLang(name, true);
      }
      await aendere({ interaktiv: name });
    } catch (fehler) {
      problem = fehlertext(fehler);
    } finally {
      laedt = null;
    }
  }
  /** Gibt es mehrere, entscheidet beim Spieler erst die Auswahl darunter, was er lädt. */
  let waehlt = $state(false);
  function waehleArt(neu: Hintergrundart) {
    waehlt = false;
    if (neu !== "interaktiv") return void aendere({ interaktiv: "", fassung: neu });
    const bereit = mitLang.find((h) => h.lang);
    if (bereit) void waehleInteraktiv(bereit);
    else waehlt = true;
  }
  async function entferne(h: Menuehintergrund) {
    const name = hintergrundname(h.pfad);
    problem = null;
    try {
      if (e?.interaktiv === name) await aendere({ interaktiv: "" });
      await wuenscheLang(name, false);
    } catch (fehler) {
      problem = fehlertext(fehler);
    }
  }

  const aendere = (neu: Partial<Menueeinstellung>) => e && z.speichereMenue({ ...e, ...neu });
</script>

<Karte titel="Hauptmenü">
  {#if e && z.menue}
    {#if videos.length > 0 || art !== "1080p"}
      <Kachelwahl beschriftung="Art des Hintergrunds" wert={waehlt || laedt ? "interaktiv" : art} moeglichkeiten={arten} disabled={laedt !== null} onwahl={waehleArt} />
      <p class="leise klein">Gilt nur für diesen PC. Startet eine Art nicht, nimmt die App die nächstkleinere und zuletzt das Standbild.</p>
      {#if art === "interaktiv" || waehlt || laedt}
        <Auswahl
          beschriftung="Interaktiver Hintergrund"
          wert={laedt ?? (waehlt ? "" : (e.interaktiv ?? ""))}
          disabled={laedt !== null}
          moeglichkeiten={[
            ...(waehlt && !laedt ? [{ wert: "", anzeige: "Bitte wählen" }] : []),
            ...mitLang.map((h) => ({ wert: hintergrundname(h.pfad), anzeige: h.lang ? titel(h) : `${titel(h)}, lädt ${megabyte(h.lang_angebot ?? 0)}` })),
          ]}
          onchange={async (ereignis) => {
            const h = mitLang.find((m) => hintergrundname(m.pfad) === ereignis.currentTarget.value);
            if (h) await waehleInteraktiv(h);
            if (!problem) waehlt = false;
          }}
        />
        {#if laedt}
          <p class="leise klein" role="status">Der interaktive Hintergrund wird geladen. Das kann einige Minuten dauern, du kannst weiterarbeiten.</p>
        {:else}
          <p class="leise klein">Er bleibt stehen: Wechsel, Zufall und Markierung ruhen solange. Sein Ton folgt „Musik läuft“ und der Lautstärke unten.</p>
        {/if}
        {#if art === "interaktiv" && z.menue.alle.some((h) => h.lang?.vierk)}
          <Schalter beschriftung="Interaktiven Hintergrund in 4K zeigen, wo vorhanden" an={e.fassung === "4k"} onchange={(an) => aendere({ fassung: an ? "4k" : "1080p" })} />
        {/if}
      {/if}
      {#each geladen as h (h.pfad)}
        <div><Knopf art="still" disabled={laedt !== null} onclick={() => entferne(h)}>„{titel(h)}“ interaktiv von diesem PC entfernen</Knopf></div>
      {/each}
    {/if}
    <Schalter beschriftung="Hintergründe wechseln" an={e.wechsel} disabled={art === "interaktiv"} onchange={(an) => aendere({ wechsel: an })} />
    <Auswahl
      beschriftung="Wechsel alle"
      wert={e.takt}
      disabled={art === "interaktiv"}
      moeglichkeiten={mit(TAKTE, e.takt, "Sekunden")}
      onchange={(ereignis) => aendere({ takt: Number(ereignis.currentTarget.value) })}
    />
    <p class="leise">Im Sparmodus bleibt es bei einem ruhigen Bild.{z.rolle === "admin" ? " Die Hintergründe selbst verwaltest du weiter unten." : ""}</p>
    {#if problem}<Hinweis art="fehler">{problem}</Hinweis>{/if}
    <Schalter beschriftung="Bewegte Effekte über den Hintergründen" an={e.effekte !== false} onchange={(an) => aendere({ effekte: an })} />
    <p class="leise klein">
      Nebel, Funken, Blitze und Ähnliches, die über einem Bild laufen.{z.rolle === "admin" ? " Du richtest sie weiter unten je Bild ein." : ""} Im Sparmodus ruhen sie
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
