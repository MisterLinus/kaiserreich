<script lang="ts">
  // Der Abgleich nach einem erneuten Kanka-Import. Links stehen alle Artikel,
  // die sich in Kanka geändert haben, rechts beide Fassungen nebeneinander,
  // so wie sie im Artikel erscheinen. Je Artikel wählst du eine ganze
  // Fassung; danach kommt der nächste. Was du nicht entscheidest, bleibt in
  // der App-Fassung. Strg+Z nimmt die letzte Wahl zurück.
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import {
    dateiUrl,
    entscheideImAbgleich,
    fehlertext,
    ladeKankaabgleich,
    ladePruefliste,
    nimmKankaZurueck,
    type Ansicht,
    type Kankaabgleich,
    type Prueffall,
  } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();

  let liste = $state<Prueffall[]>([]);
  let geladen = $state(false);
  /** So viele standen beim Öffnen auf der Liste; daraus wird der Zähler. */
  let anfangs = $state(0);
  let gewaehlt = $state<string | null>(null);
  let abgleich = $state<Kankaabgleich | null>(null);
  let fehler = $state<string | null>(null);
  let beschaeftigt = $state(false);

  async function ladeListe() {
    try {
      liste = await ladePruefliste(bereich);
      if (!geladen) anfangs = liste.length;
      geladen = true;
      if (!gewaehlt || !liste.some((f) => f.kennung === gewaehlt)) gewaehlt = liste[0]?.kennung ?? null;
    } catch (e) {
      fehler = fehlertext(e);
    }
  }

  $effect(() => {
    void bereich;
    ladeListe();
  });

  $effect(() => {
    const kennung = gewaehlt;
    abgleich = null;
    if (!kennung) return;
    ladeKankaabgleich(bereich, kennung)
      .then((a) => {
        if (gewaehlt === kennung) abgleich = a;
      })
      .catch((e) => (fehler = fehlertext(e)));
  });

  const entschieden = $derived(Math.max(0, anfangs - liste.length));
  const fall = $derived(liste.find((f) => f.kennung === gewaehlt) ?? null);

  async function entscheide(uebernehmen: boolean) {
    if (!fall || beschaeftigt) return;
    const f = fall;
    const stelle = liste.findIndex((x) => x.kennung === f.kennung);
    beschaeftigt = true;
    fehler = null;
    try {
      const { liste: rest, ruecknahme } = await entscheideImAbgleich(bereich, f.kennung, uebernehmen);
      liste = rest;
      gewaehlt = rest[Math.min(stelle, rest.length - 1)]?.kennung ?? null;
      const was = f.art === "entfernung" ? (uebernehmen ? "in den Papierkorb gelegt" : "behalten") : uebernehmen ? "aus Kanka übernommen" : "in der App-Fassung behalten";
      let letzte = ruecknahme;
      z.verlauf.merke({
        name: `Kanka-Abgleich: „${f.titel}“ ${was}`,
        zurueck: async () => {
          liste = await nimmKankaZurueck(bereich, letzte);
          gewaehlt = f.kennung;
        },
        wieder: async () => {
          const neu = await entscheideImAbgleich(bereich, f.kennung, uebernehmen);
          letzte = neu.ruecknahme;
          liste = neu.liste;
          gewaehlt = neu.liste[Math.min(stelle, neu.liste.length - 1)]?.kennung ?? null;
        },
      });
    } catch (e) {
      fehler = fehlertext(e);
    } finally {
      beschaeftigt = false;
    }
  }

  // Was sich unterscheidet, wird in beiden Spalten markiert.
  const feldtext = (a: Ansicht, kennung: string) =>
    a.felder
      .find((f) => f.kennung === kennung)
      ?.werte.map((w) => [w.text, w.rolle, w.ehemalig ? "ehemalig" : "", w.zeit, w.nur_spielleitung ? "geheim" : ""].join("|"))
      .join(";") ?? "";
  const beziehungstext = (a: Ansicht) => a.beziehungen.map((b) => [b.art, b.name, b.ziel.kennung, b.zeit, b.nur_spielleitung].join("|")).join(";");
  const zeittext = (a: Ansicht) => a.zeit.map((t) => `${t.art} ${t.text}`).join(";");
  const absatztexte = (a: Ansicht | null) => new Set((a?.absaetze ?? []).map((x) => `${x.nur_spielleitung}|${x.html}`));
</script>

<article class="abgleich">
  <header>
    <h1>Kanka-Abgleich</h1>
    {#if geladen}
      <p class="zaehler" data-testid="abgleich-zaehler">{entschieden} von {anfangs} entschieden</p>
    {/if}
  </header>
  <p class="leise">
    Diese Artikel haben sich in Kanka geändert oder sind dort entfernt. Je Artikel wählst du eine ganze Fassung. Was du nicht entscheidest, bleibt in
    der App-Fassung und steht beim nächsten Öffnen wieder hier. Übernimmst du die Kanka-Fassung, bleiben deine eigenen Angaben trotzdem: geheime
    Absätze, Schlagworte, Tags, Stand, Kartenverweise und Bildausschnitt. Artikel, die in beiden Fassungen gleich sind, erscheinen hier nicht. Strg+Z
    nimmt die letzte Wahl zurück.
  </p>
  {#if fehler}
    <Hinweis art="fehler">{fehler}</Hinweis>
  {/if}

  {#if geladen && liste.length === 0}
    <Hinweis art="erfolg">Alles entschieden. Es wartet kein Artikel mehr auf den Abgleich.</Hinweis>
  {:else if geladen}
    <div class="raster">
      <ul class="liste" aria-label="Artikel zum Abgleich">
        {#each liste as f (f.kennung)}
          <li>
            <button type="button" class:gewaehlt={f.kennung === gewaehlt} aria-current={f.kennung === gewaehlt} onclick={() => (gewaehlt = f.kennung)}>
              <strong>{f.titel}</strong>
              <span class="klein leise">{f.kategorie}{f.art === "entfernung" ? " · in Kanka entfernt" : ""}</span>
              <span class="marken">
                {#each f.unterschiede ?? [] as u (u)}<span class="marke">{u}</span>{/each}
                {#if f.hier_geaendert}<span class="marke hier" title="Auch in der App geändert, seit er zuletzt aus Kanka kam">auch hier geändert</span>{/if}
              </span>
            </button>
          </li>
        {/each}
      </ul>

      <section class="vergleich" aria-label="Beide Fassungen">
        {#if fall && abgleich && abgleich.fall.kennung === fall.kennung}
          {@const app = abgleich.app}
          {@const kanka = abgleich.kanka}
          {@const inApp = absatztexte(app)}
          {@const inKanka = absatztexte(kanka)}
          <div class="spalten">
            {#each [{ name: "In der App", a: app, anderer: kanka, andere: inKanka }, { name: fall.art === "entfernung" ? "In Kanka" : "Aus Kanka (so stünde es da)", a: kanka, anderer: app, andere: inApp }] as seite (seite.name)}
              <div class="fassung" data-testid={seite.a === app ? "fassung-app" : "fassung-kanka"}>
                <p class="klein"><strong>{seite.name}</strong></p>
                {#if !seite.a}
                  <p class="leise">{seite.a === app ? "Diesen Artikel gibt es in der App nicht mehr." : "In Kanka entfernt."}</p>
                {:else}
                  {@const a = seite.a}
                  {@const b = seite.anderer}
                  <h2 class:anders={!!b && b.titel !== a.titel}>{a.titel}</h2>
                  {#if a.nur_spielleitung}<p class="klein geheim">Nur für die Spielleitung</p>{/if}
                  {#if a.bild}
                    <img class="bild" class:anders={!!b && b.bild !== a.bild} src={dateiUrl(a.bild, 480)} alt={`Bild: ${a.titel}`} />
                  {/if}
                  {#if a.zeit.length > 0}
                    <ul class="zeit" class:anders={!!b && zeittext(b) !== zeittext(a)}>
                      {#each a.zeit as t, i (i)}<li><span class="leise">{t.art}</span> {t.text}</li>{/each}
                    </ul>
                  {/if}
                  {#if a.felder.length > 0}
                    <dl class="felder">
                      {#each a.felder as f (f.kennung)}
                        <div class:anders={!!b && feldtext(b, f.kennung) !== feldtext(a, f.kennung)}>
                          <dt>{f.name}</dt>
                          <dd>{f.werte.map((w) => w.text + (w.rolle ? ` (${w.rolle})` : "") + (w.ehemalig ? " (ehemalig)" : "") + (w.zeit ? `, ${w.zeit}` : "")).join(", ")}</dd>
                        </div>
                      {/each}
                    </dl>
                  {/if}
                  {#if a.beziehungen.length > 0}
                    <ul class="beziehungen" class:anders={!!b && beziehungstext(b) !== beziehungstext(a)}>
                      {#each a.beziehungen as r, i (i)}<li>{r.name ?? r.art}: {r.ziel.titel}{r.nur_spielleitung ? " (geheim)" : ""}</li>{/each}
                    </ul>
                  {/if}
                  <div class="text">
                    {#each a.absaetze as x, i (i)}
                      <div class="absatz" class:geheimabsatz={x.nur_spielleitung} class:anders={!!b && !seite.andere.has(`${x.nur_spielleitung}|${x.html}`)} data-anders={!!b && !seite.andere.has(`${x.nur_spielleitung}|${x.html}`)}>
                        <!-- eslint-disable-next-line svelte/no-at-html-tags -- das HTML kommt bereinigt aus dem Kern -->
                        {@html x.html}
                      </div>
                    {/each}
                  </div>
                {/if}
              </div>
            {/each}
          </div>
          <div class="wahl">
            <Knopf art="haupt" disabled={beschaeftigt} onclick={() => entscheide(false)}>{fall.art === "entfernung" ? "Artikel behalten" : "App-Fassung behalten"}</Knopf>
            <Knopf art="neben" disabled={beschaeftigt} onclick={() => entscheide(true)}>{fall.art === "entfernung" ? "In den Papierkorb" : "Kanka-Fassung übernehmen"}</Knopf>
          </div>
          <p class="leise klein">Markiert ist, was sich zwischen den Fassungen unterscheidet.</p>
        {:else if fall}
          <p class="leise">Die Fassungen werden geladen …</p>
        {/if}
      </section>
    </div>
  {/if}
</article>

<style>
  .abgleich {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  header {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--abstand-3);
  }
  h1 {
    margin: 0;
  }
  .zaehler {
    margin: 0;
    font-variant-numeric: tabular-nums;
  }
  .raster {
    display: grid;
    grid-template-columns: minmax(14rem, 18rem) 1fr;
    gap: var(--abstand-3);
    align-items: start;
  }
  .liste {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    max-height: 75vh;
    overflow: auto;
  }
  .liste button {
    width: 100%;
    text-align: left;
    display: flex;
    flex-direction: column;
    gap: 0.15rem;
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .liste button.gewaehlt {
    border-color: var(--akzent);
    background: color-mix(in srgb, var(--akzent) 10%, transparent);
  }
  .marken {
    display: flex;
    flex-wrap: wrap;
    gap: 0.25rem;
  }
  .marke {
    font-size: 0.75em;
    padding: 0 0.4em;
    border-radius: var(--ecke-1);
    border: var(--rahmen) solid var(--rand);
  }
  .marke.hier {
    border-color: var(--akzent);
  }
  .spalten {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(18rem, 1fr));
    gap: var(--abstand-3);
  }
  .fassung {
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    padding: var(--abstand-3);
    max-height: 70vh;
    overflow: auto;
  }
  .fassung h2 {
    margin-top: 0;
  }
  .bild {
    max-width: 100%;
    max-height: 14rem;
    object-fit: contain;
  }
  .felder {
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
  }
  .felder div {
    display: grid;
    grid-template-columns: 9rem 1fr;
    gap: var(--abstand-2);
  }
  .felder dt {
    opacity: 0.8;
  }
  .felder dd {
    margin: 0;
  }
  .zeit,
  .beziehungen {
    margin: 0;
    padding-left: 1.1rem;
  }
  .geheim,
  .geheimabsatz {
    border-left: 3px solid var(--gefahr);
    padding-left: var(--abstand-2);
  }
  .anders {
    background: color-mix(in srgb, var(--akzent) 22%, transparent);
  }
  .wahl {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    margin-top: var(--abstand-3);
  }
</style>
