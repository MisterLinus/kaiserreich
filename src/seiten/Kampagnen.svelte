<script lang="ts">
  // Alle Kampagnen (0.6.8). Spieler sehen die, zu denen sie eingeladen sind.
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import Lieferung from "../ansichten/kampagne/Lieferung.svelte";
  import Paket from "../ansichten/kampagne/Paket.svelte";
  import { bogenansicht as wie } from "../lib/bogenansicht.svelte";
  import { ausCode, standname } from "../lib/kampagne";
  import { kampagnen as alle } from "../lib/kampagnen.svelte";
  import { fehlertext, legeKampagneAn, liesKampagnenpaket, liesLieferung, sichereKampagnenpaket, wirfKampagneWeg, type Lieferung as Gelesen, type Paketschau } from "../lib/kern";
  import { kampagnenseite } from "../lib/seiten";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  $effect(() => alle.oeffne());
  type Karte = { id: string; name: string; kurz: string; stand: string; bild?: string; satz: string };
  const karten = $derived<Karte[]>([
    ...(alle.stand?.kampagnen ?? []).map((k) => {
      const [n, voll] = [k.plaetze?.length ?? 0, k.plaetze?.filter((p) => p.bogen).length ?? 0];
      return { id: k.id, name: k.name, kurz: k.kurz ?? "", stand: k.stand, bild: k.aussehen?.bild, satz: n ? `${voll} von ${n} Plätzen besetzt` : "Noch keine Plätze" };
    }),
    ...(alle.stand?.sichten ?? []).map((k) => {
      const frei = k.plaetze.filter((p) => !p.person && !p.freigehalten).length;
      return { id: k.id, name: k.name, kurz: k.kurz, stand: k.stand, bild: k.aussehen.bild, satz: k.frueher_seit ? "Du hast mitgespielt" : k.plaetze.some((p) => p.mein) ? "Du spielst mit" : frei ? `${frei === 1 ? "Ein Platz ist" : `${frei} Plätze sind`} frei` : "Zurzeit kein freier Platz" };
    }),
  ]);
  $effect(() => {
    for (const k of karten) alle.hole(k.id, k.bild);
  });
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  let fragt = $state<string | null>(null);
  let code = $state("");
  let codesatz = $state<string | null>(null);
  async function tu(was: () => Promise<unknown>) {
    if (laeuft) return;
    laeuft = true;
    fehler = null;
    try {
      await was();
      await alle.lade();
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
  }
  const neu = () =>
    tu(async () => {
      const k = await legeKampagneAn("Neue Kampagne");
      z.flaeche.zeige(kampagnenseite(k.id));
    });
  let gelesen = $state.raw<Gelesen | null>(null);
  const lies = () => tu(async () => (gelesen = await liesLieferung("")));
  // Eine ganze Kampagne als eine Datei (0.6.14).
  let paket = $state.raw<{ pfad: string; schau: Paketschau } | null>(null);
  const liesPaket = () => tu(async () => (paket = await liesKampagnenpaket()));
  const sichere = (k: Karte) => tu(async () => { if (await sichereKampagnenpaket(k.id)) z.melde(`„${k.name || "Ohne Namen"}“ ist als Paket gesichert. Darin steht auch alles Geheime: Gib die Datei keinem Spieler.`); });
  const weg = (k: Karte) =>
    tu(async () => {
      await wirfKampagneWeg(k.id);
      fragt = null;
      z.melde(`„${k.name || "Ohne Namen"}“ liegt im Papierkorb. Alle Charaktere bleiben, wie sie sind.`);
    });
  function loese(e: SubmitEvent) {
    e.preventDefault();
    const id = ausCode(code);
    if (id && karten.some((k) => k.id === id)) return z.flaeche.zeige(kampagnenseite(id));
    codesatz = id ? "Diese Kampagne ist bei dir noch nicht angekommen. Entweder hat deine Spielleitung dich noch nicht eingeladen, oder deine App hat noch nicht mit dem Server abgeglichen." : "Das ist kein Kampagnencode. Er beginnt mit KAMPAGNE-.";
  }
</script>

<div class="bogenstil seite {wie.groesse}">
  <header>
    <h2>Kampagnen</h2>
    {#if z.darfRegeln}<Knopf art="haupt" disabled={laeuft} onclick={neu}>Neue Kampagne</Knopf><Knopf disabled={laeuft} title="Liest den Ordner „Rueckgabe“ aus einem Kampagnenprojekt" onclick={lies}>Lieferung einlesen</Knopf><Knopf disabled={laeuft} title="Liest eine ganze Kampagne aus einer Datei, die diese App gesichert hat" onclick={liesPaket}>Paket einlesen</Knopf>{/if}
  </header>
  {#if fehler ?? alle.fehler}<Hinweis art="fehler">{fehler ?? alle.fehler}</Hinweis>{/if}
  {#each alle.stand?.unlesbar ?? [] as u (u.id)}<Hinweis art="warnung" ruhig>Eine Kampagne lässt sich nicht öffnen: {u.problem}</Hinweis>{/each}
  {#if alle.stand && !karten.length}<p class="leise">{z.darfRegeln ? "Noch keine Kampagne. Leg eine an, sie ist erst nur für dich sichtbar." : "Du bist noch zu keiner Kampagne eingeladen."}</p>{/if}
  <ul>
    {#each karten as k (k.id)}
      {@const bild = alle.datei(k.id, k.bild)}
      <li>
        <button type="button" class="oeffnen" onclick={() => z.flaeche.zeige(kampagnenseite(k.id))}>
          <span class="bild">{#if bild}<img src={bild} alt="" />{:else}<span aria-hidden="true">{k.name.trim().charAt(0).toLocaleUpperCase("de") || "?"}</span>{/if}</span>
          <span class="text"><strong>{k.name || "Ohne Namen"}</strong>{#if k.kurz}<span>{k.kurz}</span>{/if}<span class="leise">{standname(k.stand)} · {k.satz}</span></span>
        </button>
        {#if z.darfRegeln}
          <div class="werkzeuge">
            {#if fragt === k.id}<span>In den Papierkorb? Die Charaktere bleiben.</span><Knopf art="gefahr" disabled={laeuft} onclick={() => weg(k)}>Ja</Knopf><Knopf art="still" onclick={() => (fragt = null)}>Nein</Knopf>
            {:else}<Knopf art="still" aria-label={`${k.name || "Ohne Namen"} als Paket sichern`} title="Die ganze Kampagne als eine Datei, ohne Spieler und Charaktere" onclick={() => sichere(k)}>Als Paket sichern</Knopf><Knopf art="still" aria-label={`${k.name || "Ohne Namen"} in den Papierkorb`} onclick={() => (fragt = k.id)}>Papierkorb</Knopf>{/if}
          </div>
        {/if}
      </li>
    {/each}
  </ul>
  {#if !z.darfRegeln}
    <form onsubmit={loese}>
      <Textfeld beschriftung="Code von deiner Spielleitung" bind:wert={code} placeholder="KAMPAGNE-…" />
      <Knopf type="submit" disabled={!code.trim()}>Öffnen</Knopf>
    </form>
    {#if codesatz}<p role="status">{codesatz}</p>{/if}
  {/if}
  {#if gelesen}<Lieferung lieferung={gelesen} onschliessen={() => (gelesen = null)} />{/if}
  {#if paket}<Paket {...paket} onschliessen={() => (paket = null)} />{/if}
</div>

<style>
  .seite {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
    padding: var(--abstand-5);
    border-radius: var(--ecke-2);
    background: var(--bogen-grundbild) center top / 900px auto var(--bogen-grund);
  }
  header,
  form,
  .werkzeuge {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--abstand-3);
  }
  form {
    justify-content: flex-start;
  }
  .werkzeuge {
    align-items: center;
    justify-content: flex-end;
  }
  h2,
  p {
    margin: 0;
  }
  h2 {
    font-family: var(--bogen-schrift-titel);
    font-size: 2rem;
    font-weight: 400;
  }
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 24rem), 1fr));
    gap: var(--abstand-4);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--bogen-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .oeffnen {
    display: grid;
    grid-template-columns: 8rem minmax(0, 1fr);
    align-items: center;
    gap: var(--abstand-3);
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .oeffnen:hover strong {
    text-decoration: underline;
    text-underline-offset: 0.15em;
  }
  .bild {
    display: grid;
    place-items: center;
    aspect-ratio: 1;
    overflow: hidden;
    border-radius: var(--ecke-1);
    background: color-mix(in oklab, var(--bogen-linie) 18%, transparent);
    font-family: var(--bogen-schrift-titel);
    font-size: 3rem;
  }
  .bild img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .text {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    overflow-wrap: anywhere;
  }
  .text strong {
    font-size: var(--text-gross);
  }
</style>
