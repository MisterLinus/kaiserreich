<script lang="ts">
  // Schnellansicht (Schritt 12d+): Fährt die Maus über einen Artikel-Link im
  // Text, erscheint nach einer halben Sekunde ein kleines Fenster mit Titel,
  // Bild, Kategorie und den ersten Zeilen. Ein Klick darauf öffnet den
  // Artikel. Die Angaben kommen wie die Artikelseite vom Kern, für Spieler
  // also gefiltert; was ein Spieler nicht sehen darf, zeigt nichts an.
  // Seit 12e auch über Personen im Stammbaum und Einträgen im Historikbaum.
  import { dateiUrl, ladeArtikelansicht, type Ansicht } from "../lib/kern";
  import { artikelseite } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const PAUSE_MS = 500;
  const WEG_MS = 200;

  type Vorschau = { titel: string; kategorie: string | null; bild: string | null; text: string };
  type Ziel = { welt: string; kennung: string; link: HTMLElement };

  const z = holeZustand();
  /** Geladene Vorschauen je Welt und Artikel; `null`: nicht zu sehen. */
  const zwischenspeicher = new Map<string, Promise<Vorschau | null>>();

  let ziel = $state<Ziel | null>(null);
  let vorschau = $state<Vorschau | null>(null);
  let ort = $state<{ x: number; y: number; oben: boolean }>({ x: 0, y: 0, oben: false });
  let karte = $state<HTMLElement | null>(null);
  let uhr: ReturnType<typeof setTimeout> | undefined;
  let wegUhr: ReturnType<typeof setTimeout> | undefined;
  let nummer = 0;

  function auszug(a: Ansicht): string {
    const teile: string[] = [];
    for (const x of a.absaetze) {
      if (x.beitrag || x.liste) continue;
      const koerper = new DOMParser().parseFromString(x.html, "text/html").body;
      // Überschriften, Bilder und Trennlinien gehören nicht in den Auszug.
      koerper.querySelectorAll("h1, h2, h3, h4, h5, h6, hr, figure, img").forEach((n) => n.remove());
      const text = koerper.textContent?.replace(/\s+/g, " ").trim() ?? "";
      if (!text) continue;
      teile.push(text);
      if (teile.join(" ").length > 260) break;
    }
    const ganz = teile.join(" ");
    return ganz.length > 260 ? `${ganz.slice(0, 257).replace(/\s+\S*$/, "")} …` : ganz;
  }

  function lade(welt: string, kennung: string): Promise<Vorschau | null> {
    const schluessel = `${welt}:${kennung}`;
    let p = zwischenspeicher.get(schluessel);
    if (!p) {
      p = ladeArtikelansicht(welt, kennung)
        .then((a) => ({ titel: a.titel, kategorie: a.kategorie, bild: a.bild, text: auszug(a) }))
        .catch(() => null);
      zwischenspeicher.set(schluessel, p);
      // Nach einer Weile frisch holen: Der Artikel kann sich geändert haben.
      setTimeout(() => zwischenspeicher.delete(schluessel), 60_000);
    }
    return p;
  }

  /** Der Artikel-Link unter der Maus, wenn er eine Schnellansicht bekommt. */
  function linkAus(t: EventTarget | null): Ziel | null {
    const el = t as HTMLElement | null;
    if (!el?.closest || el.closest(".schnellansicht")) return null;
    const link = el.closest<HTMLElement>("a[data-artikel]");
    if (link) {
      if (link.classList.contains("fehlt") || link.classList.contains("im-papierkorb")) return null;
      const welt = link.closest<HTMLElement>("[data-welt]")?.dataset.welt;
      const kennung = link.dataset.artikel;
      return welt && kennung ? { welt, kennung, link } : null;
    }
    // Im Stamm- und Historikbaum: Personen und Einträge tragen ihre Seite.
    const knoten = el.closest<HTMLElement>('[data-seite^="artikel:"]');
    if (!knoten?.closest(".stammbaum, .historik")) return null;
    const teile = /^artikel:([^:]+):(.+)$/.exec(knoten.dataset.seite ?? "");
    return teile ? { welt: teile[1], kennung: teile[2], link: knoten } : null;
  }

  function schliesse() {
    clearTimeout(uhr);
    clearTimeout(wegUhr);
    nummer++;
    ziel = null;
    vorschau = null;
  }

  function platziere(link: HTMLElement) {
    const r = link.getBoundingClientRect();
    const breite = Math.min(352, window.innerWidth - 16);
    const x = Math.max(8, Math.min(r.left, window.innerWidth - breite - 8));
    const oben = r.bottom + 220 > window.innerHeight && r.top > 220;
    ort = { x, y: oben ? window.innerHeight - r.top + 6 : r.bottom + 6, oben };
  }

  function ueber(e: PointerEvent) {
    if (karte?.contains(e.target as Node)) {
      clearTimeout(wegUhr);
      return;
    }
    // Wer gerade zieht (etwa eine Person im Stammbaum), braucht keine Vorschau.
    if (e.buttons) return;
    const neu = linkAus(e.target);
    if (!neu) return;
    clearTimeout(wegUhr);
    if (ziel?.link === neu.link) return;
    schliesse();
    ziel = neu;
    const meine = nummer;
    uhr = setTimeout(async () => {
      const v = await lade(neu.welt, neu.kennung);
      if (meine !== nummer || !v || !neu.link.isConnected) return;
      platziere(neu.link);
      vorschau = v;
    }, PAUSE_MS);
  }

  function weg(e: PointerEvent) {
    if (!ziel) return;
    const nach = e.relatedTarget as Node | null;
    if (nach && (ziel.link.contains(nach) || karte?.contains(nach))) return;
    const von = e.target as Node;
    if (!ziel.link.contains(von) && !karte?.contains(von)) return;
    clearTimeout(uhr);
    clearTimeout(wegUhr);
    wegUhr = setTimeout(schliesse, WEG_MS);
  }

  function oeffne() {
    if (!ziel) return;
    const seite = artikelseite(ziel.welt, ziel.kennung);
    schliesse();
    if (z.ansicht === "arbeit") z.flaeche.zeige(seite);
    else z.oeffneSeite(seite);
  }

  $effect(() => {
    const zu = () => schliesse();
    document.addEventListener("pointerover", ueber);
    document.addEventListener("pointerout", weg);
    window.addEventListener("scroll", zu, true);
    window.addEventListener("keydown", zu, true);
    window.addEventListener("blur", zu);
    return () => {
      schliesse();
      document.removeEventListener("pointerover", ueber);
      document.removeEventListener("pointerout", weg);
      window.removeEventListener("scroll", zu, true);
      window.removeEventListener("keydown", zu, true);
      window.removeEventListener("blur", zu);
    };
  });
</script>

{#if vorschau}
  <div
    bind:this={karte}
    class="schnellansicht"
    style:left={`${ort.x}px`}
    style:top={ort.oben ? null : `${ort.y}px`}
    style:bottom={ort.oben ? `${ort.y}px` : null}
    data-testid="schnellansicht"
  >
    <button type="button" class="inhalt" onclick={oeffne} title="Artikel öffnen">
      {#if vorschau.bild}<img src={dateiUrl(vorschau.bild, 240)} alt="" />{/if}
      <span class="kopf">
        <strong>{vorschau.titel}</strong>
        {#if vorschau.kategorie}<span class="leise klein">{vorschau.kategorie}</span>{/if}
      </span>
      {#if vorschau.text}<span class="text">{vorschau.text}</span>{/if}
    </button>
  </div>
{/if}

<style>
  .schnellansicht {
    position: fixed;
    z-index: 50;
    width: min(22rem, calc(100vw - 1rem));
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
    overflow: hidden;
  }
  .inhalt {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: var(--abstand-2) var(--abstand-3);
    width: 100%;
    padding: var(--abstand-3);
    border: 0;
    background: none;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  img {
    grid-row: span 2;
    width: 4.5rem;
    height: 4.5rem;
    object-fit: cover;
    border-radius: var(--ecke-1);
  }
  .kopf {
    display: flex;
    flex-direction: column;
    gap: 0.1rem;
    min-width: 0;
  }
  .kopf strong {
    font-family: var(--schrift-titel);
    font-size: 1.1em;
  }
  .text {
    grid-column: 1 / -1;
    font-size: var(--text-klein);
    line-height: 1.45;
    color: var(--text-leise);
  }
  img + .kopf + .text {
    grid-column: 2;
  }
</style>
