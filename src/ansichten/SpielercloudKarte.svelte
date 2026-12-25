<script lang="ts">
  import { lesbar } from "../lib/notiztext";
  // Feed und Notizen der Spieler (Schritt 12e). Der Feed zeigt nur, dass
  // etwas geschah, nie einen Inhalt. Die Notizen sind die, die ein Spieler
  // ohne „Nur für mich“ geschrieben hat; „Nur für mich“ kommt nie hierher.
  import Karte from "../design/Karte.svelte";
  import { ladeArtikelansicht, type Feedzeile, type Kontoansicht, type Spielercloud, type Spielernotiz } from "../lib/kern";
  import { artikelseite } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  type Props = { konten: Kontoansicht[]; cloud: Record<string, Spielercloud> };
  let { konten, cloud }: Props = $props();

  const z = holeZustand();
  const ZEILEN = 30;

  const name = (kennung: string) => konten.find((k) => k.kennung === kennung)?.anzeigename ?? "Ein gelöschtes Konto";
  const zeitform = new Intl.DateTimeFormat("de-DE", { dateStyle: "medium", timeStyle: "short" });
  const zeit = (sek: number) => zeitform.format(new Date(sek * 1000));

  function satz(z: Feedzeile): string {
    switch (z.art) {
      case "notiz":
        return (z.anzahl > 1 ? `hat ${z.anzahl} Notizen für dich geschrieben` : "hat eine Notiz für dich geschrieben");
      case "notiz_geaendert":
        return `hat eine Notiz für dich geändert`;
      case "anmeldung":
        return `hat sich angemeldet`;
      case "wiki":
        return `hat den neuen Wiki-Stand geholt`;
      default:
        return z.art;
    }
  }

  /** Dieselbe Nachricht desselben Spielers höchstens einmal je Stunde (0.5.8); neue Notizen immer. */
  const STUNDE = 3600;
  function selten<T extends { kennung: string; zeile: Feedzeile }>(neuesteZuerst: T[]): T[] {
    const gezeigt = new Map<string, number>();
    return neuesteZuerst.filter(({ kennung, zeile }) => {
      if (zeile.art === "notiz") return true;
      const s = `${kennung}-${zeile.art}`;
      if ((gezeigt.get(s) ?? Infinity) - zeile.zeit < STUNDE) return false;
      gezeigt.set(s, zeile.zeit);
      return true;
    });
  }

  const feed = $derived(
    selten(
    Object.entries(cloud)
      .flatMap(([kennung, c]) => c.feed.map((zeile) => ({ kennung, zeile })))
      .sort((a, b) => b.zeile.zeit - a.zeile.zeit),
    ).slice(0, ZEILEN),
  );
  const notizen = $derived(
    Object.entries(cloud)
      .flatMap(([kennung, c]) => c.notizen.map((n) => ({ kennung, n })))
      .sort((a, b) => b.n.notiz.geaendert.localeCompare(a.n.notiz.geaendert)),
  );
  const unlesbar = $derived(Object.entries(cloud).filter(([, c]) => c.unlesbar).map(([k]) => name(k)));

  /** Titel der Artikel, zu denen es Notizen gibt, einmal geholt. */
  let titel = $state<Record<string, string>>({});
  $effect(() => {
    for (const { n } of notizen) {
      const s = `${n.bereich}:${n.notiz.artikel}`;
      if (!n.notiz.artikel || s in titel) continue;
      titel[s] = "";
      Promise.resolve(ladeArtikelansicht(n.bereich, n.notiz.artikel))
        .then((a) => (titel[s] = a?.titel ?? ""))
        .catch(() => (titel[s] = ""));
    }
  });

  function oeffne(n: Spielernotiz) {
    if (n.notiz.artikel) z.flaeche.zeige(artikelseite(n.bereich, n.notiz.artikel));
  }
</script>

<Karte titel="Was deine Spieler tun">
  <p class="leise">
    Hier siehst du, wann sich jemand angemeldet, den neuen Wiki-Stand geholt oder dir eine Notiz geschrieben hat. Inhalte stehen im Feed nie,
    Notizen „Nur für mich“ kommen nie hierher.
  </p>
  {#if feed.length === 0}
    <p class="leise klein">Noch nichts.</p>
  {:else}
    <ul class="feed" data-testid="feed">
      {#each feed as { kennung, zeile } (`${kennung}-${zeile.zeit}-${zeile.art}`)}
        <li><strong>{name(kennung)}</strong> {satz(zeile)}, <span class="leise">{zeit(zeile.zeit)}</span></li>
      {/each}
    </ul>
  {/if}
</Karte>

<Karte titel="Notizen der Spieler an dich">
  {#if notizen.length === 0}
    <p class="leise">Noch keine. Schreibt ein Spieler eine Notiz ohne „Nur für mich“, steht sie spätestens eine Minute später hier und im Artikel.</p>
  {:else}
    <ul class="notizen" data-testid="spielernotizen">
      {#each notizen as { kennung, n } (`${kennung}-${n.bereich}-${n.notiz.id}`)}
        <li>
          <span class="kopf">
            <strong>{name(kennung)}</strong>
            {#if n.notiz.artikel}
              zu <button type="button" class="verweisknopf" data-seite={artikelseite(n.bereich, n.notiz.artikel)} onclick={() => oeffne(n)}
                >{titel[`${n.bereich}:${n.notiz.artikel}`] || "einem Artikel"}</button
              >
            {/if}
            <span class="leise klein">{zeit(Date.parse(n.notiz.geaendert) / 1000)}</span>
          </span>
          <span class="text">{lesbar(n.notiz.text)}</span>
        </li>
      {/each}
    </ul>
  {/if}
  {#if unlesbar.length > 0}
    <p class="leise klein">Nicht zu öffnen (wohl nach einem neuen Kontoschlüssel): {unlesbar.join(", ")}. Das gibt sich, sobald der Spieler sich wieder anmeldet.</p>
  {/if}
</Karte>

<style>
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .notizen li {
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
    padding: var(--abstand-2) var(--abstand-3);
    border-left: 3px solid var(--rand);
  }
  .kopf {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: baseline;
  }
  .text {
    white-space: pre-wrap;
  }
  .verweisknopf {
    padding: 0;
    border: 0;
    background: none;
    color: var(--akzent);
    font: inherit;
    text-decoration: underline;
    cursor: pointer;
  }
</style>
