<script lang="ts">
  // Alle Charaktere und der Baukasten (0.6.2). Spieler sehen ihre eigenen, die
  // Spielleitung alle (0.6.4).
  import { untrack } from "svelte";
  import Altbogen from "../ansichten/bogen/Altbogen.svelte";
  import Bildnis from "../ansichten/bogen/Bildnis.svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { klassenname, wahlwort } from "../lib/bogen";
  import { bogenansicht as wie, setzeBogenansicht } from "../lib/bogenansicht.svelte";
  import { bogenliste as alle, SPIELLEITUNG } from "../lib/bogenliste.svelte";
  import { bogennamen } from "../lib/bogennamen.svelte";
  import { fehlertext, gleicheBoegenAb, haengeBogenUm, kopiereBogen, ladeBogenbild, legeAltenBogenAn, legeBogenAn, liesAltenBogen, wirfBogenWeg, type Altvorschau, type Karteikarte } from "../lib/kern";
  import { regelbuch as buch } from "../lib/regelbuch.svelte";
  import { nameVon } from "../lib/regelwerk";
  import { ABARBEITUNG, assistentseite, bogenseite, REGELVERWALTUNG } from "../lib/seiten";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  // Gefallene stehen auf dem Friedhof, nicht mehr hier (0.6.13).
  const karten = $derived(alle.karten?.filter((k) => k.zustand !== "gefallen"));
  const zuKlaeren = $derived((karten ?? []).reduce((s, k) => s + (k.offen ?? 0), 0));
  let bilder = $state.raw<Record<string, string>>({});
  let eigenerFehler = $state<string | null>(null);
  const fehler = $derived(eigenerFehler ?? alle.fehler);
  let arbeitet = $state(false);
  let fragt = $state<string | null>(null);

  $effect(() => buch.oeffne());
  $effect(() => alle.oeffne(untrack(() => z.darfRegeln)));
  $effect(() => {
    for (const k of karten ?? []) {
      const schluessel = `${k.id}/${k.bild}`;
      if (k.bild && !untrack(() => bilder[schluessel]))
        ladeBogenbild(k.id, k.bild).then(
          (b) => b && (bilder = { ...bilder, [schluessel]: b }),
          () => {},
        );
    }
  });

  async function tu(was: () => Promise<unknown>) {
    if (arbeitet) return;
    arbeitet = true;
    eigenerFehler = null;
    try {
      await was();
    } catch (e) {
      eigenerFehler = fehlertext(e);
    }
    arbeitet = false;
  }
  const neu = (art: "charakter" | "baukasten") =>
    tu(async () => {
      const o = await legeBogenAn(art);
      bogennamen[o.bogen.id] = "";
      z.flaeche.zeige(assistentseite(o.bogen.id));
    });
  // Ein alter Bogen aus Excel: erst ansehen, dann anlegen (0.6.4).
  let alt = $state.raw<Altvorschau | null>(null);
  const liesAlt = () => tu(async () => void (alt = await liesAltenBogen()));
  const legeAltAn = () =>
    tu(async () => {
      if (!alt) return;
      const o = await legeAltenBogenAn(alt.bogen);
      alt = null;
      bogennamen[o.bogen.id] = o.bogen.name;
      const n = o.bogen.pruefliste?.length ?? 0;
      z.melde(`„${o.bogen.name || "Ohne Namen"}“ ist angelegt. Deine Excel-Datei ist unverändert.${n ? ` ${n === 1 ? "Ein Punkt steht" : `${n} Punkte stehen`} auf der Abarbeitungsliste.` : ""}`);
      z.flaeche.zeige(bogenseite(o.bogen.id));
    });
  const kopiere = (k: Karteikarte) =>
    tu(async () => {
      const o = await kopiereBogen(k.id, `${k.name || "Ohne Namen"} (Kopie)`);
      await alle.lade();
      z.melde(`„${o.bogen.name}“ angelegt. Das Original bleibt, wie es ist.`);
    });
  /** Gehört einem Spieler: Was die Spielleitung wegwirft, verschwindet auch bei ihm (0.6.16). */
  const fremd = (k: Karteikarte) => !!k.besitzer && k.besitzer !== SPIELLEITUNG;
  const wirfWeg = (k: Karteikarte) =>
    tu(async () => {
      await wirfBogenWeg(k.id);
      fragt = null;
      await alle.lade();
      z.melde(z.darfRegeln ? `„${k.name || "Ohne Namen"}“ liegt im Papierkorb.` : `„${k.name || "Ohne Namen"}“ ist weggeworfen.`);
    });
  // Die Spielleitung sieht alle, je Spieler für sich (0.6.4).
  type Gruppe = { id: string; titel: string; leer: string; neu: "" | "charakter" | "baukasten"; knopf: string; liste: Karteikarte[] };
  const gruppen = $derived.by((): Gruppe[] => {
    const eigene = (karten ?? []).filter((k) => !z.darfRegeln || k.besitzer === SPIELLEITUNG || !k.besitzer);
    const fremde = (karten ?? []).filter((k) => !eigene.includes(k));
    const je = [...new Set(fremde.map((k) => k.besitzer))].map((id) => ({ id, name: alle.besitzername(id) })).sort((a, b) => a.name.localeCompare(b.name, "de"));
    return [
      { id: "charakter", titel: "Charaktere", leer: "Noch kein Charakter. Der Assistent führt dich Schritt für Schritt durch alles, was er braucht.", neu: "charakter", knopf: "Neuer Charakter", liste: eigene.filter((k) => k.art !== "baukasten") },
      ...je.map(({ id, name }): Gruppe => ({ id, titel: name, leer: "", neu: "", knopf: "", liste: fremde.filter((k) => k.besitzer === id).sort((a, b) => Number(a.art === "baukasten") - Number(b.art === "baukasten")) })),
      { id: "baukasten", titel: "Baukasten", leer: "Zum Ausprobieren: Charaktere, die noch nirgends mitspielen.", neu: "baukasten", knopf: "Im Baukasten bauen", liste: eigene.filter((k) => k.art === "baukasten") },
    ];
  });
  const haengeUm = (k: Karteikarte, an: string) =>
    tu(async () => {
      if (an === (k.besitzer || SPIELLEITUNG)) return;
      await haengeBogenUm(k.id, an);
      await alle.lade();
      z.melde(`„${k.name || "Ohne Namen"}“ gehört jetzt: ${alle.besitzername(an)}.`);
    });
  const schalteLeiste = (id: string) => setzeBogenansicht({ versteckt: wie.versteckt.includes(id) ? wie.versteckt.filter((x) => x !== id) : [...wie.versteckt, id] });
  const gleicheAb = () => tu(async () => void (alle.reise = await gleicheBoegenAb()));
  const uhrzeit = (s: number) => new Date(s * 1000).toLocaleTimeString("de-DE", { timeStyle: "short" });
  const wann = (ms: number) => (ms ? new Date(ms).toLocaleDateString("de-DE", { dateStyle: "medium" }) : "");
</script>

<div class="bogenstil seite {wie.groesse}">
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#if alle.reise?.moeglich}
    <p class="reise" class:schief={!!alle.reise.problem}>
      <span>{alle.reise.problem ? `Der Abgleich mit dem Server hakt: ${alle.reise.problem} Hier geändert wird trotzdem, es geht später hinüber.` : alle.reise.zuletzt ? `Zuletzt mit dem Server abgeglichen um ${uhrzeit(alle.reise.zuletzt)} Uhr.` : "Noch nicht mit dem Server abgeglichen."}</span>
      <Knopf art="still" disabled={arbeitet} onclick={gleicheAb}>Jetzt abgleichen</Knopf>
    </p>
  {/if}
  {#if buch.stand && !buch.eintraege.length && z.darfRegeln}
    <Hinweis ruhig>Ohne Regeln lässt sich kein Charakter bauen. Lies zuerst unter „Regeln ändern“ deine Regeldatei ein.</Hinweis>
    <div><Knopf art="haupt" onclick={() => z.flaeche.zeige(REGELVERWALTUNG)}>Zu „Regeln ändern“</Knopf></div>
  {/if}
  {#if zuKlaeren}
    <p class="reise">
      <span>{zuKlaeren === 1 ? "Ein Punkt" : `${zuKlaeren} Punkte`} aus eingelesenen Bögen {zuKlaeren === 1 ? "ist" : "sind"} noch zu klären.</span>
      <Knopf onclick={() => z.flaeche.zeige(ABARBEITUNG)}>Zur Abarbeitungsliste</Knopf>
    </p>
  {/if}
  {#each gruppen as g (g.id)}
    <section aria-labelledby={`gruppe-${g.id}`}>
      <header>
        <h2 id={`gruppe-${g.id}`}>{g.titel}</h2>
        <span class="platz"></span>
        {#if g.neu}{@const art = g.neu}<Knopf art={art === "charakter" ? "haupt" : "neben"} disabled={arbeitet || !buch.eintraege.length} onclick={() => neu(art)}>{g.knopf}</Knopf>{/if}
        {#if g.id === "charakter"}<Knopf disabled={arbeitet || !buch.eintraege.length} title="Liest einen alten Charakterbogen (.xlsx). Die Datei bleibt, wie sie ist." onclick={liesAlt}>Aus Excel einlesen</Knopf>{/if}
      </header>
      {#if karten && !g.liste.length}<p class="leise">{g.leer}</p>{/if}
      <ul>
        {#each g.liste as k (k.id)}
          <li>
            {#if k.problem}
              <p><strong>Dieser Bogen lässt sich nicht öffnen.</strong> {k.problem}</p>
            {:else}
              <button type="button" class="oeffnen" onclick={() => z.flaeche.zeige(bogenseite(k.id))}>
                <Bildnis klein name={k.name} bild={bilder[`${k.id}/${k.bild}`] ?? null} />
                <span class="text">
                  <strong>{k.name || "Ohne Namen"}</strong>
                  <span>{[wahlwort(k.volk, (x) => nameVon(x, buch.finde)), wahlwort(k.unterklasse, (x) => klassenname(x, buch.finde))].filter(Boolean).join(", ") || "Noch nichts gewählt"}</span>
                  <span class="leise">Level {k.level} · {wann(k.geaendert)}{#if g.neu === "" && k.art === "baukasten"} · Baukasten{/if}{#if k.zustand === "ruhestand"} · Im Ruhestand{/if}</span>
                </span>
              </button>
              {#if alle.reise?.probleme?.[k.id]}<p class="schief">{alle.reise.probleme[k.id]}</p>{/if}
              <div class="werkzeuge">
                {#if z.darfRegeln && (alle.konten.length || g.neu === "")}
                  <Auswahl nebenbei beschriftung="Gehört" aria-label={`Wem gehört ${k.name || "Ohne Namen"}`} bind:wert={() => k.besitzer || SPIELLEITUNG, (x) => void haengeUm(k, x)} moeglichkeiten={[{ wert: SPIELLEITUNG, anzeige: "Spielleitung" }, ...alle.konten.map((x) => ({ wert: x.id, anzeige: x.name })), ...(k.besitzer && k.besitzer !== SPIELLEITUNG && !alle.konten.some((x) => x.id === k.besitzer) ? [{ wert: k.besitzer, anzeige: "Gelöschtes Konto" }] : [])]} />
                {/if}
                {#if fragt === k.id}
                  <span>{z.darfRegeln ? (fremd(k) ? `Er gehört ${alle.besitzername(k.besitzer)} und verschwindet auch dort. In den Papierkorb?` : "In den Papierkorb?") : "Wegwerfen? Zurückholen kann ihn nur deine Spielleitung."}</span>
                  <Knopf art="gefahr" disabled={arbeitet} onclick={() => wirfWeg(k)}>Ja</Knopf>
                  <Knopf art="still" onclick={() => (fragt = null)}>Nein</Knopf>
                {:else}
                  {#if z.darfRegeln}
                    {@const stern = z.bogensterne.includes(k.id)}
                    <Knopf art="still" aria-pressed={stern} title={stern ? "Steht oben in der Leiste. Ein Klick nimmt den Stern weg." : "Mit Stern steht der Bogen oben in der Leiste, auf allen deinen PCs."} aria-label={`Stern für ${k.name || "Ohne Namen"}`} onclick={() => z.setzeBogenstern(k.id, !stern)}><span class="stern" class:an={stern}><Zeichen name="stern" /></span></Knopf>
                  {:else}<Knopf art="still" aria-pressed={!wie.versteckt.includes(k.id)} title="Zeigt den Charakter links in der Leiste oder nimmt ihn dort weg" aria-label={`${k.name || "Ohne Namen"} in der Leiste zeigen`} onclick={() => schalteLeiste(k.id)}>{wie.versteckt.includes(k.id) ? "Nicht in der Leiste" : "In der Leiste"}</Knopf>{/if}
                  <Knopf art="still" disabled={arbeitet} aria-label={`${k.name || "Ohne Namen"} kopieren`} onclick={() => kopiere(k)}>Kopieren</Knopf>
                  <Knopf art="still" aria-label={`${k.name || "Ohne Namen"} in den Papierkorb`} onclick={() => (fragt = k.id)}>Papierkorb</Knopf>
                {/if}
              </div>
            {/if}
          </li>
        {/each}
      </ul>
    </section>
  {/each}
  {#if alt}<Altbogen vorschau={alt} {arbeitet} {fehler} onanlegen={legeAltAn} onschliessen={() => (alt = null)} />{/if}
</div>

<style>
  .seite {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-5);
    padding: var(--abstand-5);
    border-radius: var(--ecke-2);
    background: var(--bogen-grundbild) center top / 900px auto var(--bogen-grund);
  }
  .stern {
    display: inline-flex;
    color: var(--bogen-messing);
  }
  .stern.an :global(svg) {
    fill: currentColor;
  }
  .platz {
    flex: 1;
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-2) var(--abstand-3);
    margin-bottom: var(--abstand-3);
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
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 19rem), 1fr));
    gap: var(--abstand-4);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-direction: column;
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--bogen-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .oeffnen {
    display: grid;
    grid-template-columns: 5.4rem minmax(0, 1fr);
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
  .text {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    overflow-wrap: anywhere;
  }
  .text strong {
    font-size: var(--text-gross);
  }
  .text .leise {
    font-size: var(--text-klein);
  }
  .reise {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1) var(--abstand-3);
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .schief {
    color: var(--gefahr);
  }
  .werkzeuge {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: var(--abstand-1);
  }
  @media (max-width: 40rem) {
    .seite {
      padding: var(--abstand-3);
    }
  }
</style>
