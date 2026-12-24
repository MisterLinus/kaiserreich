<script lang="ts">
  // Was die KI diesen Monat gekostet hat, je Profil und Modell, was offen ist
  // und wie groß die Berichte sind (0.5.0, Schritt 5). Dazu alle Profile (Schritt 6)
  // mit ihren Figuren (Schritt 7).
  import { untrack } from "svelte";
  import Emblem from "../../design/Emblem.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { dateiUrl, fehlertext, holeKiprofilAusDatei, ladeKiprofile, ladeKiuebersicht, type Kiprofilliste, type Kiuebersicht } from "../../lib/kern";
  import { inDollar } from "../../lib/ki";
  import { figurname, grusslage, mimik, mitVorrat, spruch } from "../../lib/kifigur";
  import { kiseite } from "../../lib/wiki.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import { groesse } from "../../testversion/texte";
  import { lausche, mehrzahl, modellname } from "./texte";
  import { beimZurueckkommen } from "./zurueck.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();

  let stand = $state.raw<Kiuebersicht | null>(null);
  let fehler = $state<string | null>(null);
  let runde = 0;

  async function lade(b: string) {
    const meine = ++runde;
    try {
      const neu = await ladeKiuebersicht(b);
      if (meine === runde) [stand, fehler] = [neu, null];
    } catch (f) {
      if (meine === runde) fehler = fehlertext(f);
    }
  }
  let profile = $state.raw<Kiprofilliste | null>(null);
  let profilfehler = $state<string | null>(null);
  let holt = $state(false);
  let profilrunde = 0;
  /** Porträts, die sich nicht zeigen lassen. Dafür steht das Emblem. */
  let bildfehlt = $state.raw<string[]>([]);
  // Bleibt beim Neuladen gleich, sonst wechselte die Begrüßung beim Lesen.
  const stelle = `gruss-${Math.random()}`;
  const gruesst = grusslage();
  async function ladeProfile() {
    const meine = ++profilrunde;
    try {
      const neu = await ladeKiprofile();
      if (meine === profilrunde) [profile, profilfehler, bildfehlt] = [neu, null, []];
    } catch (f) {
      if (meine === profilrunde) profilfehler = `Die Profile lassen sich nicht laden. ${fehlertext(f)}`;
    }
  }
  async function ausDatei() {
    if (holt) return;
    holt = true;
    profilfehler = null;
    const seite = (id: string) => kiseite(bereich, `profil-${id}`);
    try {
      const neu = await holeKiprofilAusDatei();
      if (!neu) return;
      z.melde(`Das Profil „${neu.profil.name}“ ist da.`, { text: "Ansehen", tu: () => z.oeffneSeite(seite(neu.profil.id)) });
      void ladeProfile();
    } catch (f) {
      profilfehler = fehlertext(f);
    } finally {
      holt = false;
    }
  }
  untrack(() => void ladeProfile());

  $effect(() => {
    const b = bereich;
    untrack(() => {
      stand = null;
      void lade(b);
    });
    // Das Limit gilt für alle Arbeitsbereiche und die Messung zusammen.
    return lausche(() => void lade(b));
  });
  // Testfragen und neue Limits melden sich nicht, deshalb beim Zurückkommen neu.
  beimZurueckkommen(() => (void lade(bereich), void ladeProfile()));
</script>

<div class="kopf">
  <h1>KI-Übersicht</h1>
  <div class="reihe">
    <Knopf art="still" data-seite={kiseite(bereich, "auftraege")} onclick={() => z.flaeche.zeige(kiseite(bereich, "auftraege"))}>Alle Aufträge</Knopf>
    <Knopf art="still" onclick={() => z.oeffneEinstellungen("ki")}>Zugang und Limits</Knopf>
  </div>
</div>

{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
{#if stand}
  <section aria-labelledby="kioffen">
    <h2 id="kioffen">Offene Punkte</h2>
    <div class="reihe">
      <p>{stand.offen ? `${mehrzahl(stand.offen, "Punkt wartet", "Punkte warten")} auf dich.` : "Nichts offen."}</p>
      <Knopf data-seite={kiseite(bereich, "posteingang")} onclick={() => z.flaeche.zeige(kiseite(bereich, "posteingang"))}>Zum Posteingang</Knopf>
    </div>
  </section>

  <section aria-labelledby="kikosten">
    <h2 id="kikosten">Kosten in diesem Monat</h2>
    <dl>
      <dt>Ausgegeben</dt>
      <dd>{inDollar(stand.verbraucht)}</dd>
      {#if stand.reaktionen}
        <dt>Davon für Reaktionen der Figuren</dt>
        <dd>{inDollar(stand.reaktionen)}</dd>
      {/if}
      <dt>Reserviert</dt>
      <dd>{inDollar(stand.reserviert)}</dd>
      <dt>Noch frei</dt>
      <dd>{inDollar(stand.frei, true)}</dd>
    </dl>
    {#if stand.frei === 0}<Hinweis art="warnung" ruhig>Gerade ist nichts mehr frei. Ein neuer Auftrag startet nicht.</Hinweis>{/if}
    <p class="leise">Das Limit gilt für alle Arbeitsbereiche zusammen. Testfragen {z.info?.ki ? "und Messungen " : ""}zählen mit.</p>
  </section>

  <section aria-labelledby="kiprofile">
    <h2 id="kiprofile">Profile</h2>
    {#if profilfehler}<Hinweis art="warnung">{profilfehler}</Hinweis>{/if}
    {#if profile}
      <ul>
        {#each profile.profile as { profil: p, geaendert, vorrat, ...pfade } (p.id)}
          {@const s = kiseite(bereich, `profil-${p.id}`)}
          {@const gruss = spruch(mitVorrat({ profil: p, vorrat }), gruesst, {}, stelle)}
          {@const bild = mimik(pfade, gruesst, bildfehlt)}
          {@const eigenerName = figurname(p) !== p.name}
          <li style:--profilfarbe={p.figur.farbe}>
            {#if bild}<img src={dateiUrl(bild, 160)} alt="" loading="lazy" onerror={() => (bildfehlt = [...bildfehlt, bild])} />{:else}<Emblem name={p.figur.emblem} farbe={p.figur.farbe} />{/if}
            <div class="profil">
              <div><a href="#{s}" data-seite={s} onclick={(e) => (e.preventDefault(), z.flaeche.zeige(s))}>{p.name}</a>{geaendert ? " (geändert)" : ""}</div>
              {#if p.beschreibung}<span class="leise">{p.beschreibung}</span>{/if}
              {#if gruss || eigenerName}<span class="gruss">{#if eigenerName}<strong>{figurname(p)}{gruss ? ":" : ""}</strong>{/if} {gruss ? `„${gruss}“` : ""}</span>{/if}
            </div>
          </li>
        {/each}
      </ul>
      {#if profile.unlesbar.length}<Hinweis art="warnung" ruhig>Diese Profile lassen sich nicht lesen oder haben ungültige Angaben: {profile.unlesbar.join(", ")}</Hinweis>{/if}
      <div><Knopf disabled={holt} onclick={ausDatei}>Profil aus Datei</Knopf></div>
      <p class="leise">Gemeint ist eine Datei mit der Endung „.json“, in der ein ganzes Profil steht. Claude Code schreibt dir eine. Das Muster dafür liegt beim Bauplan der App: „docs/beispiel-ki-profil.json“.</p>
    {/if}
    <h3>Kosten je Profil</h3>
    {#if stand.profile.some((p) => p.auftraege)}
      <div class="tabelle">
        <table aria-labelledby="kiprofile">
          <thead><tr><th>Profil</th><th class="zahl">Aufträge</th><th class="zahl">Kosten</th></tr></thead>
          <tbody>
            {#each stand.profile as p (p.id)}<tr><td>{p.name}</td><td class="zahl">{p.auftraege}</td><td class="zahl">{inDollar(p.kosten)}</td></tr>{/each}
          </tbody>
        </table>
      </div>
    {:else}
      <p>Noch kein Auftrag in diesem Monat.</p>
    {/if}
  </section>

  {#if stand.modelle.length}
    <section aria-labelledby="kimodelle">
      <h2 id="kimodelle">Modelle</h2>
      <div class="tabelle">
        <table aria-labelledby="kimodelle">
          <thead><tr><th>Modell</th><th class="zahl">Kosten</th></tr></thead>
          <tbody>
            {#each stand.modelle as m (m.id)}<tr><td>{modellname(m.name)}</td><td class="zahl">{inDollar(m.kosten)}</td></tr>{/each}
          </tbody>
        </table>
      </div>
    </section>
  {/if}

  <section aria-labelledby="kigroesse">
    <h2 id="kigroesse">Berichte</h2>
    {#if stand.berichte.unlesbar}
      <Hinweis art="warnung" ruhig>{mehrzahl(stand.berichte.unlesbar, "Bericht lässt", "Berichte lassen")} sich nicht lesen. Was darin offen ist, zählt hier nicht mit. „Alle Aufträge“ nennt {stand.berichte.unlesbar === 1 ? "die Datei" : "die Dateien"}.</Hinweis>
    {/if}
    {#if stand.berichte.anzahl || !stand.berichte.unlesbar}<p>{stand.berichte.anzahl ? `${mehrzahl(stand.berichte.anzahl, "Bericht", "Berichte")}, ${groesse(stand.berichte.bytes)}. Die App löscht keinen.` : "Noch gibt es keinen Bericht."}</p>{/if}
  </section>
{:else if !fehler}
  <p role="status">Die Übersicht wird geladen …</p>
{/if}

<style>
  .kopf,
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .kopf {
    justify-content: space-between;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  p {
    margin: 0;
  }
  h3 {
    margin: var(--abstand-3) 0 0;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    display: flex;
    align-items: center;
    gap: var(--abstand-3);
    min-height: var(--ziel);
    padding: var(--abstand-2) 0;
  }
  li img {
    flex: none;
    width: 3rem;
    height: 3rem;
    border: var(--rahmen) solid var(--profilfarbe, var(--rand));
    border-radius: var(--ecke-1);
    object-fit: cover;
  }
  .profil {
    display: flex;
    flex-direction: column;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: var(--abstand-1) var(--abstand-4);
    margin: 0;
  }
  dt {
    color: var(--text-leise);
  }
  dd {
    margin: 0;
    font-variant-numeric: tabular-nums;
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .tabelle {
    overflow-x: auto;
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th,
  td {
    padding: var(--abstand-1) var(--abstand-2);
    border-bottom: var(--rahmen) solid var(--rand);
    text-align: left;
  }
  .zahl {
    text-align: right;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
</style>
