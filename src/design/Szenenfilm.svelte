<script lang="ts" module>
  // Lange Fassungen, die auf diesem PC nicht starten wollten. Bis zum
  // nächsten Start der App versucht sie niemand noch einmal.
  const gescheitert = new Set<string>();
</script>

<script lang="ts">
  // Die lange Fassung eines Hintergrundvideos (0.5.4): der Film, darüber
  // Mappe, Gesichter und Wetter, dazu ihr eigener Ton. Alles liegt in einem
  // Rahmen, der das Fenster füllt; so sitzt es bei jeder Fensterform richtig.
  // Beim Verlassen enden Film und Ton.
  import { onMount, untrack } from "svelte";
  import { dateiUrl, type Langfassung, type Videofassung } from "../lib/kern";
  import { ausschnitt, dunkel, Ereignislauf, mappenlage, Mappenlauf, ruht, szeneBrauchbar } from "../lib/szene/ablauf";
  import { Filmklang } from "../lib/szene/klang";
  import { MAPPE, Mappenbild } from "../lib/szene/mappenbild";
  import { Nachtbild } from "../lib/szene/nachtbild";

  type Props = {
    lang: Langfassung;
    fassung?: Videofassung;
    /** Lautstärke von 0 bis 1. 0: ohne Ton. */
    ton?: number;
    /** Hält Film und Ton an, etwa unter dem Bildschirmschoner. */
    angehalten?: boolean;
    /** Zeigt die Mappe groß zum Lesen. */
    lesen?: boolean;
    /** Der Film ist einmal ganz durchgelaufen. */
    onrunde?: () => void;
    /** Er ließ sich nicht starten. */
    onscheitern?: () => void;
    /** Ob ihr eigener Ton zu hören ist. */
    ontonlage?: (laeuft: boolean) => void;
  };
  let { lang, fassung = "1080p", ton = 0, angehalten = false, lesen = false, onrunde, onscheitern, ontonlage }: Props = $props();

  /** So lange darf der Film brauchen, bis das erste Bild da ist. */
  const GEDULD = 20_000;

  // Einmal gelesen: Lädt das Menü seine Angaben neu, soll der Film nicht von vorn beginnen.
  const szene = untrack(() => (szeneBrauchbar(lang.szene) ? lang.szene : null));
  const im = (datei: string) => dateiUrl(`${lang.ordner}\\${datei}`);

  let runde = $state(0);
  const quelle = $derived.by(() => {
    void runde;
    return (fassung === "4k" && lang.vierk ? [lang.vierk, lang.film] : [lang.film]).find((p) => !gescheitert.has(p)) ?? null;
  });
  $effect(() => {
    if (!quelle) onscheitern?.();
  });

  let breite = $state(0);
  let hoehe = $state(0);
  const rahmen = $derived(ausschnitt(breite, hoehe));
  let film = $state<HTMLVideoElement | null>(null);
  let mappe = $state<HTMLCanvasElement | null>(null);
  let ebene = $state<HTMLCanvasElement | null>(null);
  let geladen = $state(false);
  let verdeckt = $state(typeof document !== "undefined" && document.hidden);

  // Kein Zustand für Svelte: Das alles läuft je Bild des Films.
  let zeit = 0;
  let mappenbild: Mappenbild | null = null;
  let nachtbild: Nachtbild | null = null;
  let mappenlauf: Mappenlauf | null = null;
  let gesichter: Ereignislauf | null = null;
  let wetter: Ereignislauf | null = null;
  let klang: Filmklang | null = null;
  let hoerbar = false;

  const zufall = (von: number, spanne: number) => () => von + Math.random() * spanne;

  // Bilder laden und die Blätter vorzeichnen. Fehlt etwas, läuft der Film ohne das.
  onMount(() => {
    if (!szene) return;
    const s = szene;
    let weg = false;
    const lade = async (dateien: string[]) => {
      const bilder = dateien.map((d) => {
        const b = new Image();
        // Ohne das gälte die Zeichenfläche als fremd.
        b.crossOrigin = "anonymous";
        b.src = im(d);
        return b;
      });
      await Promise.all(bilder.map((b) => b.decode()));
      return bilder;
    };
    (async () => {
      if (s.mappe) {
        try {
          const boegen = await lade(s.mappe.bilder);
          if (weg) return;
          mappenbild = new Mappenbild(s.mappe.blaetter, boegen);
          mappenlauf = new Mappenlauf(s.mappe.blaetter);
          mappenlauf.halte(lesen);
        } catch {
          mappenbild = null;
        }
      }
      let bogen: HTMLImageElement | null = null;
      try {
        if (s.gesichter) [bogen] = await lade([s.gesichter.bild]);
        if (weg) return;
        nachtbild = new Nachtbild(s, bogen);
        if (s.gesichter && bogen) gesichter = new Ereignislauf(s.gesichter.liste, (i) => (s.gesichter!.liste[i].augen === undefined ? 3.6 : 5.5), zufall(6, 13), 3.5);
        if (s.wetter) wetter = new Ereignislauf(s.wetter, (i) => s.wetter![i].dauer, zufall(2, 7), 1.2);
      } catch {
        nachtbild = null;
      }
      if (!weg) geladen = true;
    })();
    return () => (weg = true);
  });

  function male() {
    const s = szene;
    if (!s) return;
    const d = dunkel(s, zeit);
    if (mappe && mappenbild && mappenlauf) {
      if (lesen) mappe.style.transform = "translate(-50%, -50%)";
      else {
        const l = mappenlage(zeit, s.dauer);
        const f = rahmen.breite / 1672;
        // Nicht runden: Sonst springt die Mappe bei der langsamen Fahrt.
        mappe.style.transform = `translate3d(calc(-50% + ${l.x * f}px), calc(-50% + ${l.y * f}px), 0) scale(${l.massstab})`;
      }
      mappenbild.male(mappe, mappenlauf, lesen ? null : d);
    }
    if (ebene && nachtbild) {
      const g = gesichter?.lauf ?? null;
      const w = wetter?.lauf ?? null;
      nachtbild.male(ebene, zeit, d, lesen || g === null ? null : [gesichter!.stelle, g], lesen || w === null ? null : [wetter!.stelle, w]);
    }
  }

  function bild(jetzt: number) {
    const s = szene;
    const dauer = s?.dauer ?? film?.duration ?? 0;
    let schritt = jetzt - zeit;
    zeit = jetzt;
    if (dauer > 0 && schritt < 1 - dauer) {
      schritt += dauer;
      onrunde?.();
    }
    const vor = schritt > 0 && schritt < 1 ? schritt : 0;
    if (s) {
      const d = dunkel(s, zeit);
      const ruhe = ruht(s, zeit) || lesen;
      if (mappenlauf?.rueckeVor(vor)) {
        klang?.geraeusch(s.mappe!.papier, 1);
        klang?.geraeusch(s.mappe!.blaetter[mappenlauf.naechste!].klang, 1 - 0.67 * d, 0.87);
      }
      const g = gesichter?.rueckeVor(vor, ruhe) ?? null;
      if (g !== null) klang?.geraeusch(s.gesichter!.klang, 0.62 * (1 - 0.77 * d), 0.33);
      const w = wetter?.rueckeVor(vor, ruhe) ?? null;
      if (w !== null) klang?.geraeusch(s.wetter![w].klang, 0.62 * (1 - 0.77 * d), s.wetter![w].vorlauf ?? 0);
    }
    klang?.folge();
    melde();
    male();
  }

  function melde() {
    const jetzt = klang?.laeuft ?? false;
    if (jetzt !== hoerbar) ontonlage?.((hoerbar = jetzt));
  }

  // Der Film mit seiner Uhr und seinem Ton. Endet mit dem Element.
  $effect(() => {
    const v = film as HTMLVideoElement | null;
    const pfad = quelle;
    if (!v || !pfad) return;
    zeit = 0;
    const gibAuf = () => {
      gescheitert.add(pfad);
      runde++;
    };
    let uhr: ReturnType<typeof setTimeout> | undefined = setTimeout(gibAuf, GEDULD);
    const ruhe = () => clearTimeout(uhr);
    const fehler = () => v.hasAttribute("src") && gibAuf();
    const still = () => {
      klang?.halt();
      melde();
    };
    v.addEventListener("loadeddata", ruhe);
    v.addEventListener("error", fehler);
    v.addEventListener("pause", still);
    v.addEventListener("waiting", still);
    let griff = 0;
    let zuEnde = false;
    const mitBildern = typeof v.requestVideoFrameCallback === "function";
    const naechstes = () => {
      if (zuEnde) return;
      griff = mitBildern
        ? v.requestVideoFrameCallback((_, info) => (bild(info.mediaTime), naechstes()))
        : requestAnimationFrame(() => (v.currentTime !== zeit && bild(v.currentTime), naechstes()));
    };
    naechstes();
    const s = szene;
    if (s?.spuren?.length) {
      const geraeusche = [s.mappe?.papier, ...(s.mappe?.blaetter ?? []).map((b) => b.klang), s.gesichter?.klang, ...(s.wetter ?? []).map((w) => w.klang)];
      klang = new Filmklang(v, s.dauer, { spuren: s.spuren, geraeusche: geraeusche.filter((g): g is string => !!g) }, im);
    }
    return () => {
      zuEnde = true;
      clearTimeout(uhr);
      uhr = undefined;
      if (mitBildern) v.cancelVideoFrameCallback(griff);
      else cancelAnimationFrame(griff);
      for (const [art, was] of [["loadeddata", ruhe], ["error", fehler], ["pause", still], ["waiting", still]] as const) v.removeEventListener(art, was);
      klang?.schliesse();
      klang = null;
      melde();
      v.pause();
      v.removeAttribute("src");
      v.load();
    };
  });

  $effect(() => {
    void film;
    klang?.lautstaerke(angehalten ? 0 : ton);
    melde();
  });
  $effect(() => {
    if (!film) return;
    if (angehalten || verdeckt) film.pause();
    else Promise.resolve(film.play?.()).catch(() => {});
  });
  $effect(() => {
    mappenlauf?.halte(lesen);
    void [geladen, rahmen, mappe, ebene, mappenbreite, ebenenbreite];
    male();
  });

  // Die Zeichenflächen sind so fein wie der Bildschirm, aber nicht feiner als nötig.
  const dichte = () => (typeof devicePixelRatio === "number" ? devicePixelRatio : 1);
  const leseweite = $derived(Math.min(0.92 * breite, (0.86 * hoehe * MAPPE.breite) / MAPPE.hoehe));
  const mappenbreite = $derived(Math.min(MAPPE.breite, Math.max(180, Math.round((lesen ? leseweite : rahmen.breite * 0.19) * dichte()))));
  const ebenenbreite = $derived(Math.min(2560, Math.max(640, Math.ceil((rahmen.breite * dichte() * 1.35) / 16) * 16)));
</script>

<svelte:document onvisibilitychange={() => (verdeckt = document.hidden)} />
<svelte:window onpointerdown={() => klang?.wecke()} onkeydown={() => klang?.wecke()} />

<div class="huelle" bind:clientWidth={breite} bind:clientHeight={hoehe}>
  <div class="rahmen" class:lesen data-testid="szenenrahmen" style:width={`${rahmen.breite}px`} style:height={`${rahmen.hoehe}px`} style:left={`${rahmen.links}px`} style:top={`${rahmen.oben}px`}>
    {#if quelle}
      {#key quelle}
        <video bind:this={film} src={dateiUrl(quelle)} autoplay muted loop playsinline></video>
      {/key}
    {/if}
    {#if szene?.gesichter || szene?.wetter}
      <canvas class="ebene" bind:this={ebene} width={ebenenbreite} height={Math.round((ebenenbreite * 9) / 16)}></canvas>
    {/if}
    {#if szene?.mappe}
      <canvas
        class="mappe"
        data-testid="mappe"
        bind:this={mappe}
        width={mappenbreite}
        height={Math.round((mappenbreite * MAPPE.hoehe) / MAPPE.breite)}
        style:width={lesen ? `${leseweite}px` : "14%"}
      ></canvas>
    {/if}
  </div>
</div>

<style>
  .huelle {
    position: relative;
    width: 100%;
    height: 100%;
    overflow: hidden;
  }
  .rahmen,
  video,
  .ebene {
    position: absolute;
  }
  video,
  .ebene {
    inset: 0;
    display: block;
    width: 100%;
    height: 100%;
  }
  .mappe {
    position: absolute;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    filter: brightness(0.63) saturate(0.86);
    will-change: transform;
  }
  .lesen .mappe {
    filter: none;
  }
  .lesen video {
    filter: blur(7px) brightness(0.35);
    transform: scale(1.05);
  }
</style>
