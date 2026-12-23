<script lang="ts">
  // Die Wiki-Statistiken eines Arbeitsbereichs (Phase 3, Schritt 13). Die
  // Seite besteht aus Kacheln; welche zu sehen sind und in welcher
  // Reihenfolge, legt „Kacheln anpassen“ fest (reist mit der persönlichen
  // Cloud). Ein Klick auf eine Zahl öffnet die Artikel dahinter. Spieler
  // bekommen die Zahlen ihrer eigenen Sicht und keine Werkstatt-Kacheln.
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import {
    fehlertext,
    ladeBildverwendungen,
    ladeStatistik,
    ladeStatistikliste,
    ladeStatistiktext,
    setzeStatistikkacheln,
    type Kurz,
    type Platz,
    type Statistik,
    type Statistikauswahl,
  } from "../lib/kern";
  import { KACHELN, anteil, dauer, mitVerborgenen, sichtbareKacheln, verschiebe, weitereKacheln, zahl } from "../lib/statistik";
  import { artikelseite, kategorieseite } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();

  let stat = $state<Statistik | null>(null);
  let fehler = $state<string | null>(null);
  let dauerMs = $state(0);
  let unbenutzteBilder = $state<number | null>(null);
  let anpassen = $state(false);
  let kopiert = $state(false);

  /** Die gerade geöffnete Liste hinter einer Zahl. */
  let liste = $state<{ titel: string; artikel: Kurz[] } | null>(null);

  const sl = $derived(stat?.spielleitung ?? false);
  const kacheln = $derived(sichtbareKacheln(z.statistikkacheln, sl));
  const weitere = $derived(weitereKacheln(kacheln, sl));
  const name = (id: string) => KACHELN.find((k) => k.id === id)?.name ?? id;

  async function lade() {
    const beginn = performance.now();
    try {
      stat = await ladeStatistik(bereich);
      fehler = null;
    } catch (f) {
      fehler = fehlertext(f);
    }
    dauerMs = Math.round(performance.now() - beginn);
    if (stat?.spielleitung && kacheln.includes("bilder")) {
      ladeBildverwendungen(bereich)
        .then((b) => (unbenutzteBilder = b.unbenutzt.length))
        .catch(() => (unbenutzteBilder = null));
    }
  }

  $effect(() => {
    void bereich;
    lade();
  });

  async function zeigeListe(titel: string, auswahl: Statistikauswahl) {
    try {
      liste = { titel, artikel: await ladeStatistikliste(bereich, auswahl) };
    } catch (f) {
      fehler = fehlertext(f);
    }
  }

  function oeffne(kennung: string, e?: MouseEvent) {
    const seite = artikelseite(bereich, kennung);
    if (e && (e.ctrlKey || e.button === 1)) z.flaeche.oeffne(seite);
    else z.flaeche.zeige(seite);
  }

  async function speichere(neu: string[] | null) {
    const vorher = z.statistikkacheln;
    const wert = neu === null ? null : mitVerborgenen(z.statistikkacheln, neu, sl);
    z.statistikkacheln = wert;
    try {
      const a = await setzeStatistikkacheln(wert);
      z.statistikkacheln = a.statistikkacheln ?? null;
    } catch (f) {
      z.statistikkacheln = vorher;
      fehler = fehlertext(f);
    }
  }

  async function kopiere() {
    try {
      await navigator.clipboard.writeText(await ladeStatistiktext(bereich));
      kopiert = true;
      setTimeout(() => (kopiert = false), 2500);
    } catch (f) {
      fehler = fehlertext(f);
    }
  }

  const datumform = new Intl.DateTimeFormat("de-DE", { dateStyle: "medium" });
  const wann = (sekunden: number) => datumform.format(new Date(sekunden * 1000));
  const monatform = new Intl.DateTimeFormat("de-DE", { month: "short", year: "2-digit" });
  const monat = (m: string) => {
    const [j, mo] = m.split("-").map(Number);
    return monatform.format(new Date(j, (mo ?? 1) - 1, 1));
  };
  const tagform = new Intl.DateTimeFormat("de-DE", { day: "2-digit", month: "2-digit" });
  const woche = (t: string) => {
    const [j, m, d] = t.split("-").map(Number);
    return tagform.format(new Date(j, (m ?? 1) - 1, d ?? 1));
  };
  const breite = (n: number, max: number) => `${max > 0 ? Math.max(2, Math.round((n / max) * 100)) : 0}%`;
</script>

<div class="statistik">
  <header>
    <div class="kopfbild">
      <h2>Statistiken</h2>
      <p class="klein">
        {#if sl}Alle Zahlen über diesen Arbeitsbereich, wie du ihn als Spielleitung siehst.{:else}Zahlen über das, was du in diesem Arbeitsbereich sehen kannst.{/if}
        {#if stat}<span data-testid="ladezeit">Berechnet in {dauerMs} ms.</span>{/if}
      </p>
    </div>
    <div class="knoepfe">
      {#if sl}<Knopf art="still" onclick={kopiere}>{kopiert ? "Kopiert" : "Als Text für die KI kopieren"}</Knopf>{/if}
      <Knopf art="still" aria-pressed={anpassen} onclick={() => (anpassen = !anpassen)}>Kacheln anpassen</Knopf>
    </div>
  </header>

  {#if fehler}<Hinweis art="warnung">{fehler}</Hinweis>{/if}

  {#if anpassen}
    <section class="anpassen" aria-label="Kacheln anpassen">
      <ol>
        {#each kacheln as id, i (id)}
          <li>
            <span>{name(id)}</span>
            <button type="button" aria-label="{name(id)} nach vorn" disabled={i === 0} onclick={() => speichere(verschiebe(kacheln, id, -1))}>▲</button>
            <button type="button" aria-label="{name(id)} nach hinten" disabled={i === kacheln.length - 1} onclick={() => speichere(verschiebe(kacheln, id, 1))}>▼</button>
            <button type="button" aria-label="{name(id)} ausblenden" onclick={() => speichere(kacheln.filter((k) => k !== id))}>×</button>
          </li>
        {/each}
      </ol>
      {#if weitere.length}
        <p class="leise klein">Dazuschalten:</p>
        <div class="reihe">
          {#each weitere as k (k.id)}
            <Knopf art="still" onclick={() => speichere([...kacheln, k.id])}>+ {k.name}</Knopf>
          {/each}
        </div>
      {/if}
      <div><Knopf art="still" onclick={() => speichere(null)}>Auf Standard setzen</Knopf></div>
    </section>
  {/if}

  {#if liste}
    <section class="liste" aria-label={liste.titel}>
      <header>
        <h3>{liste.titel} <span class="leise">({zahl(liste.artikel.length)})</span></h3>
        <button type="button" class="zu" aria-label="Liste schließen" onclick={() => (liste = null)}>×</button>
      </header>
      {#if liste.artikel.length}
        <ul>
          {#each liste.artikel as a (a.kennung)}
            <li><button type="button" class="verweis" onclick={(e) => oeffne(a.kennung, e)} onauxclick={(e) => e.button === 1 && oeffne(a.kennung, e)}>{a.titel}</button></li>
          {/each}
        </ul>
      {:else}
        <p class="leise">Keine Artikel.</p>
      {/if}
    </section>
  {/if}

  {#snippet rangliste(plaetze: Platz[], einheit: (p: Platz) => string)}
    {#if plaetze.length}
      <ol class="rang">
        {#each plaetze as p (p.kennung)}
          <li><button type="button" class="verweis" onclick={(e) => oeffne(p.kennung, e)}>{p.titel}</button><span class="leise">{einheit(p)}</span></li>
        {/each}
      </ol>
    {:else}
      <p class="leise">Noch nichts.</p>
    {/if}
  {/snippet}

  {#snippet zahlknopf(wert: number, titel: string, auswahl: Statistikauswahl)}
    <button type="button" class="zahl" disabled={wert === 0} title="Artikel zeigen" onclick={() => zeigeListe(titel, auswahl)}>{zahl(wert)}</button>
  {/snippet}

  {#if stat}
    {@const s = stat}
    <div class="kacheln">
      {#each kacheln as id (id)}
        <section class="kachel" class:breit={KACHELN.find((k) => k.id === id)?.breit} data-kachel={id} aria-label={name(id)}>
          <h3>{name(id)}</h3>
          {#if id === "kategorien"}
            {@const max = Math.max(1, ...s.kategorien.map((k) => k.anzahl))}
            <p class="gross">{zahl(s.artikel)} <span class="leise klein">Artikel</span></p>
            <!-- 0.4.1: Je Kategorie ein Block; die Blöcke stehen nebeneinander,
                 wenn die Seite breit genug ist. -->
            <ul class="kategorienraster">
              {#each s.kategorien as k (k.kennung)}
                <li>
                  <div class="balken-zeile">
                    <button type="button" class="verweis" onclick={() => z.flaeche.zeige(kategorieseite(bereich, k.kennung))}>{k.name}</button>
                    <span class="leiste"><span style:width={breite(k.anzahl, max)}></span></span>
                    <span class="wert">{zahl(k.anzahl)}</span>
                  </div>
                  {#if k.unter.length > 1}
                    <div class="unter">
                      {#each k.unter as u (u.name)}
                        <button type="button" class="verweis klein" onclick={() => z.flaeche.zeige(kategorieseite(bereich, k.kennung, u.name))}>{u.name} {zahl(u.anzahl)}</button>
                      {/each}
                    </div>
                  {/if}
                </li>
              {/each}
            </ul>
            {#if s.ohne_kategorie}<p class="leise klein">{zahl(s.ohne_kategorie)} ohne bekannte Kategorie</p>{/if}
          {:else if id === "woerter"}
            <p class="gross">{zahl(s.woerter)} <span class="leise klein">Wörter</span></p>
            <p class="leise klein">Im Schnitt {zahl(s.artikel ? Math.round(s.woerter / s.artikel) : 0)} je Artikel.</p>
            {@render rangliste(s.laengste, (p) => `${zahl(p.zahl)} Wörter`)}
          {:else if id === "meistverlinkt"}
            {#if s.verlinkungen !== undefined}
              <p class="gross">{zahl(s.verlinkungen)} <span class="leise klein">Verlinkungen</span></p>
              <p class="leise klein">Im Schnitt {(s.artikel ? s.verlinkungen / s.artikel : 0).toLocaleString("de-DE", { maximumFractionDigits: 1 })} je Artikel.</p>
            {/if}
            {@render rangliste(s.meistverlinkt, (p) => `${zahl(p.zahl)} ${p.zahl === 1 ? "Verlinkung" : "Verlinkungen"}`)}
          {:else if id === "verwaist" && s.werkstatt}
            <p class="gross">{@render zahlknopf(s.werkstatt.verwaist, "Verwaiste Artikel", { art: "verwaist" })} <span class="leise klein">von {zahl(s.artikel)}</span></p>
            <p class="leise klein">Auf diese Artikel verweist kein anderer, und sie hängen unter keinem anderen Artikel.</p>
          {:else if id === "zuletzt"}
            {@render rangliste(s.zuletzt, (p) => wann(p.zahl))}
          {:else if id === "meistgelesen"}
            {#if s.eigenes.meistgelesen.length}
              <ol class="rang">
                {#each s.eigenes.meistgelesen as g (g.kennung)}
                  <li><button type="button" class="verweis" onclick={(e) => oeffne(g.kennung, e)}>{g.titel}</button><span class="leise">{g.lesungen}× · {dauer(g.sekunden)}</span></li>
                {/each}
              </ol>
            {:else}
              <p class="leise">Noch nichts gelesen. Ein Artikel zählt, wenn er etwa 10 Sekunden offen und vorne ist.</p>
            {/if}
          {:else if id === "nutzung"}
            <dl class="paare">
              <div><dt>Heute</dt><dd>{dauer(s.eigenes.sekunden_heute)}</dd></div>
              <div><dt>Dieses Jahr</dt><dd>{dauer(s.eigenes.sekunden_jahr)}</dd></div>
              <div><dt>Insgesamt</dt><dd>{dauer(s.eigenes.sekunden_gesamt)}</dd></div>
              <div><dt>Längste Folge</dt><dd>{s.eigenes.laengste_streak} Tage</dd></div>
            </dl>
            <p class="leise klein">Gezählt wird nur, solange das Fenster der App vorne ist, über alle Arbeitsbereiche. Ein Tag zählt zur Folge ab 5 Minuten.</p>
          {:else if id === "bilder"}
            <p class="gross">{zahl(s.mit_bild)} <span class="leise klein">Artikel mit Bild ({anteil(s.mit_bild, s.artikel)})</span></p>
            {#if sl && unbenutzteBilder !== null}<p class="leise klein">{zahl(unbenutzteBilder)} Bilder im Medienordner werden nirgends benutzt.</p>{/if}
          {:else if id === "lebewesen"}
            <dl class="paare">
              <div><dt>Lebendig</dt><dd>{@render zahlknopf(s.lebewesen.lebendig, "Lebendige Lebewesen", { art: "lebendig" })}</dd></div>
              <div><dt>Tot</dt><dd>{@render zahlknopf(s.lebewesen.tot, "Tote Lebewesen", { art: "tot" })}</dd></div>
              <div><dt>Unbekannt</dt><dd>{@render zahlknopf(s.lebewesen.unbekannt, "Lebewesen ohne Angabe", { art: "unbekannt" })}</dd></div>
            </dl>
          {:else if id === "netz"}
            <dl class="paare">
              <div><dt>Ohne eigene Verweise</dt><dd>{@render zahlknopf(s.ohne_eigene_verweise, "Artikel ohne eigene Verweise", { art: "ohne-eigene-verweise" })}</dd></div>
              {#if s.werkstatt}
                <div><dt>Verweise ohne Ziel</dt><dd>{zahl(s.werkstatt.verweise_ohne_ziel)}</dd></div>
                <div><dt>Artikel mit solchen Verweisen</dt><dd>{@render zahlknopf(s.werkstatt.mit_toten_verweisen, "Artikel mit Verweisen ohne Ziel", { art: "mit-toten-verweisen" })}</dd></div>
              {/if}
            </dl>
          {:else if id === "zeit"}
            {@const max = Math.max(1, ...s.zeit.abschnitte.map((a) => a.anzahl))}
            <dl class="paare">
              <div><dt>Mit Weltdatum</dt><dd>{@render zahlknopf(s.zeit.mit, "Artikel mit Weltdatum", { art: "mit-zeit" })}</dd></div>
              <div><dt>Zeitlos</dt><dd>{@render zahlknopf(s.zeit.zeitlos, "Zeitlose Artikel", { art: "zeitlos" })}</dd></div>
              <div><dt>Ohne Angabe</dt><dd>{@render zahlknopf(s.zeit.ohne, "Artikel ohne Zeitangabe", { art: "ohne-zeit" })}</dd></div>
            </dl>
            {#if s.zeit.abschnitte.length}
              <ul class="balken">
                {#each s.zeit.abschnitte as a (a.name)}
                  <li>
                    <button type="button" class="verweis" onclick={() => zeigeListe(a.name, { art: "abschnitt", name: a.name })}>{a.name}</button>
                    <span class="leiste"><span style:width={breite(a.anzahl, max)}></span></span>
                    <span class="wert">{zahl(a.anzahl)}</span>
                  </li>
                {/each}
              </ul>
            {/if}
            {#if s.zeit.anderer_kalender}<p class="leise klein">{zahl(s.zeit.anderer_kalender)} Artikel rechnen in einem anderen Kalender und stehen in keinem Abschnitt.</p>{/if}
          {:else if id === "staende" && s.werkstatt}
            {@const w = s.werkstatt}
            {@const max = Math.max(1, w.ohne_stand, ...w.staende.map((p) => p.anzahl))}
            <ul class="balken">
              {#each w.staende as p (p.name)}
                <li>
                  <button type="button" class="verweis" onclick={() => zeigeListe(`Stand „${p.name}“`, { art: "stand", name: p.name })}>{p.name}</button>
                  <span class="leiste"><span style:width={breite(p.anzahl, max)}></span></span>
                  <span class="wert">{zahl(p.anzahl)} · {anteil(p.anzahl, s.artikel)}</span>
                </li>
              {/each}
              {#if w.ohne_stand}
                <li>
                  <button type="button" class="verweis" onclick={() => zeigeListe("Ohne Bearbeitungsstand", { art: "ohne-stand" })}>Ohne Stand</button>
                  <span class="leiste"><span style:width={breite(w.ohne_stand, max)}></span></span>
                  <span class="wert">{zahl(w.ohne_stand)} · {anteil(w.ohne_stand, s.artikel)}</span>
                </li>
              {/if}
            </ul>
          {:else if id === "geheim" && s.werkstatt}
            {@const g = s.werkstatt.geheim}
            <dl class="paare">
              <div><dt>Für alle</dt><dd>{@render zahlknopf(g.offen, "Für alle sichtbar", { art: "offen" })} <span class="leise">{anteil(g.offen, s.artikel)}</span></dd></div>
              <div><dt>Teils geheim</dt><dd>{@render zahlknopf(g.teils_geheim, "Teils geheim", { art: "teils-geheim" })}</dd></div>
              <div><dt>Nur für Einzelne</dt><dd>{@render zahlknopf(g.einzeln, "Nur für Einzelne", { art: "einzeln" })}</dd></div>
              <div><dt>Nur Spielleitung</dt><dd>{@render zahlknopf(g.nur_spielleitung, "Nur für die Spielleitung", { art: "nur-spielleitung" })}</dd></div>
            </dl>
          {:else if id === "verlauf" && s.werkstatt}
            {@const v = s.werkstatt.verlauf}
            {@const max = Math.max(1, ...v.map((p) => p.anzahl))}
            {#if v.length}
              <div class="saeulen" role="img" aria-label="Artikelzahl je Monat, von {v[0].anzahl} bis {v[v.length - 1].anzahl}">
                {#each v as p (p.monat)}
                  <span class="saeule" title="{monat(p.monat)}: {zahl(p.anzahl)}" style:height={breite(p.anzahl, max)}></span>
                {/each}
              </div>
              <p class="leise klein">{monat(v[0].monat)} bis {monat(v[v.length - 1].monat)}: von {zahl(v[0].anzahl)} auf {zahl(v[v.length - 1].anzahl)} Artikel. Nach dem Tag, an dem ein Artikel angelegt wurde; gelöschte fehlen.</p>
            {:else}
              <p class="leise">Noch keine Angaben.</p>
            {/if}
          {:else if id === "wochen" && s.werkstatt}
            {@const w = s.werkstatt.wochen}
            <table>
              <thead><tr><th>Woche ab</th><th>Neu</th><th>Geändert</th></tr></thead>
              <tbody>
                {#each w as x (x.beginn)}
                  <tr><td>{woche(x.beginn)}</td><td>{x.neu}</td><td>{x.geaendert}</td></tr>
                {/each}
              </tbody>
            </table>
            <p class="leise klein">„Geändert“ kennt nur die letzte Änderung eines Artikels.</p>
          {/if}
        </section>
      {:else}
        <p class="leise">Keine Kachel gewählt. Über „Kacheln anpassen“ kommen welche dazu.</p>
      {/each}
    </div>
  {:else if !fehler}
    <p class="leise">Die Zahlen werden berechnet …</p>
  {/if}
</div>

<style>
  .statistik {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: var(--abstand-3);
    flex-wrap: wrap;
  }
  h2 {
    margin: 0;
    font-family: var(--schrift-titel);
  }
  /* Das gemalte Kopfbild; die Schrift steht auf der ruhigen linken Hälfte. */
  .kopfbild {
    display: flex;
    flex: 1 0 100%;
    flex-direction: column;
    justify-content: center;
    gap: var(--abstand-2);
    min-height: 10rem;
    padding: var(--abstand-4) var(--abstand-5);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background:
      var(--kopfbild-schleier),
      url("../design/wiki/bilder/statistik-kopf.webp") 100% 55% / cover;
    color: var(--holz-text);
    text-shadow: var(--holz-schatten);
  }
  .kopfbild h2 {
    color: var(--holz-text);
  }
  .kopfbild p {
    max-width: min(28rem, 60%);
  }
  h3 {
    margin: 0;
    font-size: var(--text-gross, 1.1rem);
    font-family: var(--schrift-titel);
  }
  p {
    margin: 0;
  }
  .knoepfe,
  .reihe {
    display: flex;
    gap: var(--abstand-2);
    flex-wrap: wrap;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
  .kacheln {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(20rem, 1fr));
    gap: var(--abstand-4);
    align-items: start;
  }
  .kachel,
  .anpassen,
  .liste {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--verlauf-flaeche);
    box-shadow: var(--schatten-1);
  }
  .gross {
    font-size: 1.8rem;
    font-family: var(--schrift-titel);
  }
  .verweis {
    background: none;
    border: none;
    padding: 0;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
    text-decoration: underline;
    text-decoration-color: var(--rand);
  }
  .verweis:hover,
  .verweis:focus-visible {
    text-decoration-color: currentColor;
  }
  .zahl {
    font: inherit;
    color: inherit;
    background: none;
    border: none;
    padding: 0;
    cursor: pointer;
    text-decoration: underline dotted;
  }
  .zahl:disabled {
    cursor: default;
    text-decoration: none;
  }
  ol,
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .rang li {
    display: flex;
    justify-content: space-between;
    gap: var(--abstand-2);
  }
  .balken li {
    display: grid;
    grid-template-columns: minmax(6rem, 10rem) 1fr auto;
    align-items: center;
    gap: var(--abstand-2);
  }
  .kachel.breit {
    grid-column: 1 / -1;
  }
  .kategorienraster {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(22rem, 1fr));
    gap: var(--abstand-3) var(--abstand-5, 2rem);
  }
  .kategorienraster li {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .balken-zeile {
    display: grid;
    grid-template-columns: minmax(6rem, 10rem) 1fr auto;
    align-items: center;
    gap: var(--abstand-2);
  }
  .unter {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1) var(--abstand-3);
    padding-left: var(--abstand-3);
  }
  .leiste {
    height: 0.6rem;
    border-radius: 0.3rem;
    background: var(--rand);
    overflow: hidden;
  }
  .leiste span {
    display: block;
    height: 100%;
    background: var(--akzent);
  }
  .wert {
    font-variant-numeric: tabular-nums;
  }
  .paare {
    margin: 0;
    display: grid;
    grid-template-columns: 1fr auto;
    gap: var(--abstand-1) var(--abstand-3);
  }
  .paare div {
    display: contents;
  }
  .paare dd {
    margin: 0;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .saeulen {
    display: flex;
    align-items: flex-end;
    gap: 2px;
    height: 6rem;
  }
  .saeule {
    flex: 1;
    min-width: 2px;
    background: var(--akzent);
    border-radius: 2px 2px 0 0;
  }
  table {
    border-collapse: collapse;
    font-variant-numeric: tabular-nums;
  }
  th,
  td {
    text-align: left;
    padding: 0.15rem 0.6rem 0.15rem 0;
  }
  .anpassen li {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
  }
  .anpassen li span {
    flex: 1;
  }
  .anpassen button,
  .zu {
    min-width: var(--ziel);
    min-height: var(--ziel);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1, 4px);
    background: none;
    color: inherit;
    cursor: pointer;
  }
  .anpassen button:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .liste ul {
    max-height: 22rem;
    overflow: auto;
    columns: 2;
    display: block;
  }
  .liste li {
    margin-bottom: var(--abstand-1);
  }
</style>
