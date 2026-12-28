<script lang="ts">
  // Fraktionen mit Zielen und Sympathien pflegen (0.6.8). Neben jeder Angabe
  // steht, wer sie sieht. Am Anfang ist das nur die Spielleitung.
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import { bogenliste } from "../../lib/bogenliste.svelte";
  import { aendere, lege, loescheFraktion, neueFraktion, neuesZiel, schalte, setzeSympathie, setzeZiel, SICHTBAR, sympathie, sympathiewort, zahlwort, zeilen, ZIELARTEN, ZIELSTAENDE } from "../../lib/kampagne";
  import { kampagnen, type Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import { fehlertext, waehleKampagnendatei, type Fraktion, type Sichtbar } from "../../lib/kern";
  import { reihe } from "../../lib/mappen";
  import { fraktionsverlauf, laufende } from "../../lib/sitzungen";
  import { seitenblick } from "../../lib/seitenblick.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Artikelwahl from "../Artikelwahl.svelte";
  import Langtext from "../bogen/Langtext.svelte";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";
  import Reihenknoepfe from "../Reihenknoepfe.svelte";

  let { blatt }: { blatt: Kampagnenblatt } = $props();
  const z = holeZustand();
  const k = $derived(blatt.kampagne!);
  const alle = $derived(zeilen(k, "fraktionen"));
  let gewaehlt = $state<string | null>(null);
  const f = $derived(alle.find((x) => x.id === gewaehlt) ?? alle[0] ?? null);
  const welt = $derived(z.bereiche?.find((x) => x.art === "welt" && x.id)?.id);
  const figuren = $derived((k.plaetze ?? []).flatMap((p) => (p.bogen ? [{ id: p.bogen, name: bogenliste.karten?.find((x) => x.id === p.bogen)?.name || "Ohne Namen" }] : [])));
  let fehler = $state<string | null>(null);
  $effect(() => {
    for (const x of alle) (kampagnen.hole(k.id, x.wappen), kampagnen.hole(k.id, x.portraet));
  });
  const setze = (neu: Partial<Fraktion>, was: string) => blatt.aendere((x) => aendere(x, "fraktionen", f!.id, neu), was);
  const mit = (id: string, tu: (x: Fraktion) => Fraktion, was: string) => blatt.aendere((x) => ({ ...x, fraktionen: zeilen(x, "fraktionen").map((y) => (y.id === id ? tu(y) : y)) }), was);
  async function neu() {
    const n = neueFraktion();
    if (await blatt.aendere((x) => lege(x, "fraktionen", n), "Fraktion angelegt")) gewaehlt = n.id;
  }
  async function waehleBild(art: "wappen" | "portraet") {
    fehler = null;
    // Wer inzwischen eine andere anklickt, gibt ihr nicht dieses Bild.
    const id = f!.id;
    try {
      const name = await waehleKampagnendatei(k.id, art);
      if (name) await mit(id, (x) => ({ ...x, [art]: name }), art === "wappen" ? "Wappen gewählt" : "Porträt gewählt");
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  const tag = (am: number | undefined) => new Date(am ?? 0).toLocaleDateString("de-DE", { dateStyle: "medium" });
</script>

{#snippet sicht(wert: Sichtbar | undefined, name: string, onwahl: (s: Sichtbar) => void)}
  <Auswahl nebenbei beschriftung="Sichtbar für" aria-label={`Wer sieht: ${name}`} moeglichkeiten={SICHTBAR} bind:wert={() => wert ?? "", (x) => onwahl(x)} />
{/snippet}

<Schalter beschriftung="Fraktionen in dieser Kampagne" bind:an={() => !!k.mit_fraktionen, (an) => void blatt.aendere((x) => ({ ...x, mit_fraktionen: an }), an ? "Fraktionen eingeblendet" : "Fraktionen ausgeblendet")} />
{#if !k.mit_fraktionen}
  <p class="leise">Ausgeblendet. {alle.length ? "Was du eingetragen hast, bleibt erhalten, und die Spieler sehen nichts davon." : "Schalte sie ein, wenn die Kampagne sie braucht."}</p>
{:else}
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <div class="aufbau">
    <nav aria-label="Fraktionen">
      {#each alle as x (x.id)}
        <div class="eintrag"><button type="button" style:--ton={x.farbe || "var(--k-ton)"} aria-current={f?.id === x.id ? "true" : undefined} onclick={() => (gewaehlt = x.id)}>{x.name || "Ohne Namen"}</button><Reihenknoepfe liste={alle.map((y) => y.id)} eintrag={x.id} name={x.name ?? ""} onvor={(v) => blatt.aendere((y) => ({ ...y, fraktionen: reihe(zeilen(y, "fraktionen"), x.id, v ?? null) }), "Fraktion verschoben")} /></div>
      {/each}
      <Knopf art="still" onclick={neu}>+ Fraktion anlegen</Knopf>
    </nav>
    {#if f}
      {#key f.id}
        {@const id = f.id}
        <div class="offen">
          <div class="zeile oben">
            {#if kampagnen.datei(k.id, f.wappen)}<img src={kampagnen.datei(k.id, f.wappen)} alt={`Wappen: ${f.name}`} />{/if}
            <div class="breit"><Schreibfeld einzeilig beschriftung="Name" text={f.name ?? ""} onfertig={(t) => setze({ name: t.trim() }, "Name geändert")} /></div>
            <label class="farbe">Farbe <input type="color" value={f.farbe || "#8a5a17"} onchange={(e) => void setze({ farbe: e.currentTarget.value }, "Farbe geändert")} /></label>
            <Knopf onclick={() => waehleBild("wappen")}>{f.wappen ? "Anderes Wappen" : "Wappen auswählen"}</Knopf>
          </div>
          <div class="angabe">
            {@render sicht(f.sicht, "die Fraktion", (s) => void setze({ sicht: s }, "Sichtbarkeit geändert"))}
            <p class="leise">{f.sicht ? "Name, Farbe und Wappen sind sichtbar. Alles andere gibst du einzeln frei." : "Die Spieler wissen nichts von dieser Fraktion, auch wenn du unten etwas freigibst."}</p>
            <Schalter beschriftung="Nur Stichpunkte zeigen" bind:an={() => !!f.stichpunkte, (an) => void setze({ stichpunkte: an }, "Darstellung geändert")} />
          </div>
          <Schalter beschriftung="Unterschreibt Blätter mit" bind:an={() => !!f.stimmt, (an) => void setze({ stimmt: an }, an ? `${f.name} stimmt mit` : `${f.name} stimmt nicht mehr mit`)} />

          <h4>Vertreter</h4>
          <div class="zeile oben">
            {#if kampagnen.datei(k.id, f.portraet)}<img class="portraet" src={kampagnen.datei(k.id, f.portraet)} alt={`Porträt: ${f.vertreter || f.name}`} />{/if}
            <div class="breit"><Schreibfeld einzeilig beschriftung="Wer für sie spricht" text={f.vertreter ?? ""} onfertig={(t) => setze({ vertreter: t.trim() }, "Vertreter geändert")} /></div>
            <Knopf onclick={() => waehleBild("portraet")}>{f.portraet ? "Anderes Porträt" : "Porträt auswählen"}</Knopf>
            {#if f.portraet}<Knopf art="still" onclick={() => setze({ portraet: "" }, "Porträt entfernt")}>Porträt entfernen</Knopf>{/if}
          </div>
          <div class="zeile">{@render sicht(f.vertreter_sicht, "der Name des Vertreters", (s) => void setze({ vertreter_sicht: s }, "Sichtbarkeit geändert"))}<span class="leise">der Name</span></div>
          <div class="zeile">{@render sicht(f.portraet_sicht, "das Porträt", (s) => void setze({ portraet_sicht: s }, "Sichtbarkeit geändert"))}<span class="leise">das Porträt</span></div>

          <h4>Beschreibung</h4>
          {@render sicht(f.text_sicht, "die Beschreibung", (s) => void setze({ text_sicht: s }, "Sichtbarkeit geändert"))}
          <Langtext text={f.text ?? ""} beschriftung="Beschreibung" onfertig={(t) => mit(id, (x) => ({ ...x, text: t }), "Beschreibung geändert")} />

          <h4>Wikiartikel</h4>
          <div class="zeile">
            {#if f.artikel}
              <Knopf onclick={() => seitenblick.zeige(f.artikel!)}>Artikel lesen</Knopf><Knopf art="still" onclick={() => setze({ artikel: "" }, "Verweis gelöst")}>Verweis lösen</Knopf>
              {@render sicht(f.artikel_sicht, "der Verweis", (s) => void setze({ artikel_sicht: s }, "Sichtbarkeit geändert"))}
            {:else if welt}<Artikelwahl bereich={welt} beschriftung="Artikel dieser Fraktion" onwahl={(a) => void setze({ artikel: `${welt}/${a.kennung}` }, "Artikel verbunden")} />{/if}
          </div>

          <h4>Zugeordnete Charaktere</h4>
          {#if figuren.length}
            <div class="zeile">
              {#each figuren as x (x.id)}<label class="haken"><input type="checkbox" checked={(f.charaktere ?? []).some((c) => c.id === x.id)} onchange={(e) => { const an = e.currentTarget.checked; void mit(id, (y) => ({ ...y, charaktere: schalte(y.charaktere, x.id, an) }), "Zuordnung geändert"); }} /> {x.name}</label>{/each}
            </div>
            {@render sicht(f.charaktere_sicht, "die Zuordnung", (s) => void setze({ charaktere_sicht: s }, "Sichtbarkeit geändert"))}
          {:else}<p class="leise">Noch sitzt niemand auf einem Platz.</p>{/if}

          <h4>Ziele</h4>
          <ul>
            {#each f.ziele ?? [] as g (g.id)}
              <li>
                <Schreibfeld einzeilig beschriftung={g.art === "neben" ? "Nebenziel" : "Hauptziel"} text={g.text ?? ""} onfertig={(t) => mit(id, (x) => setzeZiel(x, g.id, { text: t.trim() }), "Ziel geändert")} />
                <div class="zeile">
                  <Auswahl nebenbei beschriftung="Stand" moeglichkeiten={ZIELSTAENDE} bind:wert={() => g.stand || "offen", (s) => void mit(id, (x) => setzeZiel(x, g.id, { stand: s }, Date.now(), laufende(k)?.id), "Stand des Ziels geändert")} />
                  <Auswahl nebenbei beschriftung="Art" moeglichkeiten={ZIELARTEN} bind:wert={() => g.art || "haupt", (s) => void mit(id, (x) => setzeZiel(x, g.id, { art: s }), "Art des Ziels geändert")} />
                  {@render sicht(g.sicht, `Ziel ${g.text}`, (s) => void mit(id, (x) => setzeZiel(x, g.id, { sicht: s }), "Sichtbarkeit geändert"))}
                  <Knopf art="still" onclick={() => mit(id, (x) => ({ ...x, ziele: x.ziele?.filter((y) => y.id !== g.id) }), "Ziel entfernt")}>Entfernen</Knopf>
                </div>
                <details><summary>Woran ich es erkenne (nur für dich)</summary>
                  <Schreibfeld einzeilig beschriftung="Erreicht, wenn" text={g.erreicht_wenn ?? ""} onfertig={(t) => mit(id, (x) => setzeZiel(x, g.id, { erreicht_wenn: t.trim() }), "Notiz zum Ziel geändert")} />
                  <Schreibfeld einzeilig beschriftung="Teilweise erreicht, wenn" text={g.teilweise_wenn ?? ""} onfertig={(t) => mit(id, (x) => setzeZiel(x, g.id, { teilweise_wenn: t.trim() }), "Notiz zum Ziel geändert")} />
                </details>
              </li>
            {/each}
          </ul>
          <div class="zeile">{#each ZIELARTEN as a (a.wert)}<Knopf onclick={() => mit(id, (x) => ({ ...x, ziele: [...(x.ziele ?? []), neuesZiel(a.wert)] }), `${a.anzeige} angelegt`)}>+ {a.anzeige}</Knopf>{/each}</div>

          <h4>Sympathien</h4>
          <ul>
            {#each alle.filter((x) => x.id !== id) as x (x.id)}
              {@const s = sympathie(f, x.id)}
              {@const w = s.wert ?? 0}
              <li>
                <div class="zeile">
                  <span class="breit"><strong>{x.name || "Ohne Namen"}:</strong> {sympathiewort(w)}</span>
                  <span class="stufen" role="group" aria-label={`Sympathie zu ${x.name}`}>
                    <button type="button" disabled={w <= -3} aria-label="Eine Stufe schlechter" onclick={() => mit(id, (y) => setzeSympathie(y, x.id, { wert: Math.max(-3, (sympathie(y, x.id).wert ?? 0) - 1) }, Date.now(), laufende(k)?.id), "Sympathie gesenkt")}>−</button>
                    <output>{zahlwort(w)}</output>
                    <button type="button" disabled={w >= 3} aria-label="Eine Stufe besser" onclick={() => mit(id, (y) => setzeSympathie(y, x.id, { wert: Math.min(3, (sympathie(y, x.id).wert ?? 0) + 1) }, Date.now(), laufende(k)?.id), "Sympathie erhöht")}>+</button>
                  </span>
                </div>
                <details><summary>Grund, Sichtbarkeit und Verlauf{s.spruenge?.length ? ` (${s.spruenge.length})` : ""}</summary>
                  <Schreibfeld einzeilig beschriftung="Grund" text={s.grund ?? ""} onfertig={(t) => mit(id, (y) => setzeSympathie(y, x.id, { grund: t.trim() }), "Grund geändert")} />
                  {@render sicht(s.sicht, `Sympathie zu ${x.name}`, (v) => void mit(id, (y) => setzeSympathie(y, x.id, { sicht: v }), "Sichtbarkeit geändert"))}
                  {#each [...(s.spruenge ?? [])].reverse() as v (v.id)}<p class="leise">Bis {tag(v.am)}: {zahlwort(v.wert ?? 0)}{v.grund ? `, ${v.grund}` : ""}</p>{/each}
                </details>
              </li>
            {:else}<li class="leise">Dafür braucht es eine zweite Fraktion.</li>{/each}
          </ul>
          <h4>Von Sitzung zu Sitzung, nur für dich</h4>
          {#each fraktionsverlauf(k, id) as g (g.sitzung)}
            <div><strong>{g.titel}</strong><ul class="verlauf">{#each g.zeilen as v (v.id)}<li>{v.text}</li>{/each}</ul></div>
          {:else}<p class="leise">Hier sammelt sich, wann sich Sympathien und Ziele geändert haben.</p>{/each}
          <h4>Notiz, nur für dich</h4>
          <Langtext text={f.notiz ?? ""} beschriftung="Notiz" onfertig={(t) => mit(id, (x) => ({ ...x, notiz: t }), "Notiz geändert")} />
          <div><Knopf art="still" onclick={() => { const name = f.name; void blatt.aendere((x) => loescheFraktion(x, id), `„${name}“ gelöscht`).then((ok) => ok && z.melde(`„${name}“ ist gelöscht. Strg+Z holt sie zurück.`)); }}>Fraktion löschen</Knopf></div>
        </div>
      {/key}
    {/if}
  </div>
{/if}

<style>
  .aufbau {
    display: grid;
    grid-template-columns: minmax(12rem, 17rem) minmax(0, 1fr);
    gap: var(--abstand-5);
  }
  nav,
  .offen {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    min-width: 0;
  }
  .offen {
    gap: var(--abstand-3);
  }
  .offen > :global(.feld) {
    align-self: flex-start;
  }
  .eintrag {
    display: flex;
    align-items: center;
  }
  .eintrag button {
    flex: 1;
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: 0;
    border-left: 5px solid var(--ton);
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .eintrag button[aria-current] {
    background: color-mix(in oklab, var(--ton) 18%, transparent);
    font-weight: 600;
  }
  h4,
  p {
    margin: 0;
  }
  h4 {
    margin-top: var(--abstand-3);
    padding-top: var(--abstand-3);
    border-top: var(--rahmen) solid var(--k-linie);
    font-size: 1.15rem;
  }
  .zeile,
  .angabe {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .oben {
    align-items: flex-end;
  }
  .oben img {
    width: 4rem;
    height: 4rem;
    object-fit: contain;
  }
  .breit {
    flex: 1;
    min-width: 12rem;
  }
  .farbe,
  .haken {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
  }
  .farbe input {
    width: 3rem;
    height: var(--ziel);
    padding: 2px;
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--k-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .verlauf {
    margin-top: var(--abstand-1);
  }
  .verlauf li {
    padding: var(--abstand-1) var(--abstand-3);
  }
  .stufen {
    display: inline-flex;
    align-items: center;
  }
  .stufen button {
    width: var(--ziel);
    height: var(--ziel);
    border: var(--rahmen) solid var(--k-linie);
    border-radius: var(--ecke-1);
    background: none;
    color: inherit;
    font: inherit;
    padding: 0;
    font-size: 1.3rem;
    line-height: 1;
    cursor: pointer;
  }
  .stufen button:disabled {
    opacity: 0.4;
    cursor: default;
  }
  output {
    width: 3rem;
    text-align: center;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  details {
    padding-left: var(--abstand-2);
  }
  summary {
    min-height: var(--ziel);
    line-height: var(--ziel);
    cursor: pointer;
  }
  @media (max-width: 55rem) {
    .aufbau {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
