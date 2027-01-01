<script lang="ts">
  // Einladungen und Plätze einer Kampagne, nur für die Spielleitung (0.6.8).
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { bogenliste } from "../../lib/bogenliste.svelte";
  import { alsCode, aendere, lege, neuerPlatz, nimm, schalte, zeilen } from "../../lib/kampagne";
  import { kampagnen, type Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import { fehlertext, ladeWechselvorschau, setzeKampagnenplatz, type Kampagnenplatz, type Wertwechsel } from "../../lib/kern";
  import { reihe } from "../../lib/mappen";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { bogenseite } from "../../lib/seiten";
  import { spielerwelt as welt } from "../../lib/spielerwelt.svelte";
  import Siegel from "../welt/Siegel.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Fenster from "../bogen/Fenster.svelte";
  import Werteliste from "../Werteliste.svelte";
  import Langtext from "../bogen/Langtext.svelte";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";
  import Reihenknoepfe from "../Reihenknoepfe.svelte";

  let { blatt }: { blatt: Kampagnenblatt } = $props();
  $effect(() => welt.oeffne());
  const z = holeZustand();
  const k = $derived(blatt.kampagne!);
  const plaetze = $derived(zeilen(k, "plaetze"));
  const frei = $derived(plaetze.filter((p) => !p.bogen).length);
  const fraktionen = $derived(k.mit_fraktionen ? zeilen(k, "fraktionen") : []);
  const voelker = $derived(buch.eintraege.filter((e) => e.liste === "volk").sort((a, b) => a.name.localeCompare(b.name, "de")));
  const setzeAn = (id: string, neu: Partial<Kampagnenplatz>, was: string) => blatt.aendere((x) => aendere(x, "plaetze", id, neu), was);
  const karte = (id: string | undefined) => bogenliste.karten?.find((x) => x.id === id && !x.problem);
  // Wer schon hier sitzt oder nur im Baukasten steht, steht nicht zur Wahl.
  const waehlbar = $derived((bogenliste.karten ?? []).filter((x) => !x.problem && x.art !== "baukasten" && !plaetze.some((p) => p.bogen === x.id)));
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);

  /** Sitzt er schon woanders oder ändern sich Werte, fragt die App vorher nach (0.6.26). */
  let frage = $state.raw<{ platz: Kampagnenplatz; bogen: string; von: string; laeuft: boolean; werte: Wertwechsel[] } | null>(null);
  async function trageEin(p: Kampagnenplatz, bogen: string) {
    if (laeuft) return;
    fehler = null;
    try {
      const v = await ladeWechselvorschau(k.id, bogen);
      if (!v.von && !v.werte.length) return void setze(p, bogen);
      frage = { platz: p, bogen, ...v };
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  const ehemalige = $derived([...(k.ehemalige ?? [])].sort((a, b) => (b.bis ?? 0) - (a.bis ?? 0)));
  const tag = (ms: number | undefined) => (ms ? new Date(ms).toLocaleDateString("de-DE", { dateStyle: "medium" }) : "unbekannt");
  async function setze(p: Kampagnenplatz, bogen: string | null, wechsel = false) {
    if (laeuft) return;
    laeuft = true;
    fehler = null;
    const vorher = karte(p.bogen)?.name;
    try {
      await setzeKampagnenplatz(k.id, p.id, bogen, wechsel);
      frage = null;
      await kampagnen.lade();
      z.melde(bogen ? `„${karte(bogen)?.name || "Ohne Namen"}“ hat jetzt einen Platz.` : `Der Platz ist wieder frei. „${vorher || "Ohne Namen"}“ bleibt, wie er ist.`);
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
  }
  async function kopiere() {
    try {
      await navigator.clipboard.writeText(alsCode(k.id));
      z.melde("Der Code liegt in der Zwischenablage.");
    } catch {
      fehler = "Der Code ließ sich nicht kopieren. Markiere ihn und drücke Strg+C.";
    }
  }
</script>

<section aria-labelledby="einladen">
  <h3 id="einladen">Einladung</h3>
  <p class="leise">Eingeladene Spieler sehen die Kampagne in ihrer App, sobald sie nicht mehr in Vorbereitung ist, und suchen sich selbst einen freien Platz aus.</p>
  {#if bogenliste.konten.length}
    <div class="spieler">
      {#each bogenliste.konten as s (s.id)}
        <label><input type="checkbox" checked={(k.eingeladen ?? []).some((e) => e.id === s.id)} onchange={(e) => { const an = e.currentTarget.checked; void blatt.aendere((x) => ({ ...x, eingeladen: schalte(x.eingeladen, s.id, an) }), an ? `${s.name} eingeladen` : `${s.name} ausgeladen`); }} /> {s.name}</label>
      {/each}
    </div>
  {:else}<p>Es gibt noch keine Spielerkonten.</p>{/if}
  <div class="zeile"><span>Code zum Verschicken: <code>{alsCode(k.id)}</code></span><Knopf onclick={kopiere}>Code kopieren</Knopf></div>
  <p class="leise klein">Der Code führt nur Eingeladene zur Kampagne. Einfügen können sie ihn unter „Kampagnen“.</p>
</section>

<section aria-labelledby="plaetze">
  <div class="zeile"><h3 id="plaetze">Plätze</h3><span class="leise">{plaetze.length ? `${plaetze.length - frei} von ${plaetze.length} besetzt` : ""}</span><Knopf art="haupt" onclick={() => blatt.aendere((x) => lege(x, "plaetze", neuerPlatz()), "Platz angelegt")}>Platz anlegen</Knopf></div>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <ul>
    {#each plaetze as p, i (p.id)}
      {@const wer = karte(p.bogen)}
      <li>
        <div class="kopf">
          <strong>{p.bogen ? wer?.name || "Ohne Namen" : "Freier Charakter"} {#if p.bogen}<Siegel bogen={p.bogen} />{/if}</strong>
          <span class="leise">{p.bogen ? bogenliste.besitzername(wer?.besitzer ?? "") : `Platz ${i + 1}`}</span>
          <Reihenknoepfe liste={plaetze.map((x) => x.id)} eintrag={p.id} name={`Platz ${i + 1}`} onvor={(v) => blatt.aendere((x) => ({ ...x, plaetze: reihe(zeilen(x, "plaetze"), p.id, v ?? null) }), "Platz verschoben")} />
        </div>
        {#if p.bogen && kampagnen.stand?.passt_nicht[p.bogen]}<Hinweis art="warnung" ruhig>{kampagnen.stand.passt_nicht[p.bogen]} Mitspielen geht trotzdem.</Hinweis>{/if}
        <Schreibfeld einzeilig beschriftung="Name des Platzes, freiwillig" platzhalter="Etwa: Vertritt die Imker" text={p.name ?? ""} onfertig={(t) => blatt.aendere((x) => aendere(x, "plaetze", p.id, { name: t.trim() }), "Platz benannt")} />
        <div class="zeile">
          {#if fraktionen.length}<Auswahl nebenbei beschriftung="Vertritt" moeglichkeiten={[{ wert: "", anzeige: "Keine Fraktion" }, ...fraktionen.map((f) => ({ wert: f.id, anzeige: f.name || "Ohne Namen" }))]} bind:wert={() => p.fraktion ?? "", (x) => void setzeAn(p.id, { fraktion: x }, "Fraktion des Platzes geändert")} />{/if}
          <label class="level">Höchstens Level <input type="number" min="0" max="99" placeholder="frei" value={p.level_bis || ""} onchange={(e) => void setzeAn(p.id, { level_bis: Math.max(0, Math.min(99, Math.round(Number(e.currentTarget.value) || 0))) }, "Level-Grenze des Platzes geändert")} /></label>
        </div>
        <details>
          <summary>Erlaubte Völker: {p.eigene_voelker && p.voelker?.length ? `${p.voelker.length} ausgewählt` : "wie in der Kampagne"}</summary>
          <label><input type="checkbox" checked={!!p.eigene_voelker} onchange={(e) => void setzeAn(p.id, { eigene_voelker: e.currentTarget.checked }, "Völker des Platzes geändert")} /> Eigene Auswahl für diesen Platz</label>
          {#if p.eigene_voelker}<div class="spieler">{#each voelker as v (v.id)}<label><input type="checkbox" checked={!!p.voelker?.some((x) => x.id === v.id)} onchange={(e) => { const an = e.currentTarget.checked; void blatt.aendere((x) => aendere(x, "plaetze", p.id, { voelker: schalte(zeilen(x, "plaetze").find((y) => y.id === p.id)?.voelker, v.id, an) }), "Völker des Platzes geändert"); }} /> {v.name}</label>{/each}</div>{/if}
          <p class="leise klein">Level und Völker sperren nichts. Passt ein Charakter nicht, steht es hier und bei seinem Spieler.</p>
        </details>
        <details>
          <summary>Blatt für diesen Platz{p.auftrag ? "" : ": noch leer"}</summary>
          <p class="leise klein">Nur wer hier sitzt, bekommt es, und zwar sofort. Wechselt der Platz, bekommt es der Nächste.</p>
          <Langtext text={p.auftrag ?? ""} beschriftung="Blatt für diesen Platz" onfertig={(t) => setzeAn(p.id, { auftrag: t }, "Blatt des Platzes geändert")} />
        </details>
        <div class="zeile">
          {#if p.bogen}
            <Knopf onclick={() => z.flaeche.zeige(bogenseite(p.bogen!))}>Bogen öffnen</Knopf>
            <Knopf disabled={laeuft} title="Der Charakter bleibt seinem Spieler erhalten" onclick={() => setze(p, null)}>Platz freigeben</Knopf>
          {:else}
            {#if waehlbar.length}<Auswahl nebenbei beschriftung="Charakter eintragen" disabled={laeuft} moeglichkeiten={[{ wert: "", anzeige: "Auswählen …" }, ...waehlbar.map((x) => ({ wert: x.id, anzeige: `${x.name || "Ohne Namen"} (${bogenliste.besitzername(x.besitzer)})` }))]} bind:wert={() => "", (x) => void (x && trageEin(p, x))} />{/if}
            <Auswahl nebenbei beschriftung="Freihalten für" moeglichkeiten={[{ wert: "", anzeige: "Alle Eingeladenen" }, ...bogenliste.konten.map((s) => ({ wert: s.id, anzeige: s.name }))]} bind:wert={() => p.konto ?? "", (x) => void blatt.aendere((y) => aendere(y, "plaetze", p.id, { konto: x }), "Platz freigehalten")} />
            <Knopf art="still" onclick={() => blatt.aendere((x) => nimm(x, "plaetze", p.id), "Platz entfernt")}>Platz entfernen</Knopf>
          {/if}
        </div>
      </li>
    {:else}<li class="leise">Noch keine Plätze. Leg für jeden Mitspieler einen an.</li>{/each}
  </ul>
</section>

{#if ehemalige.length}
  <section aria-labelledby="ehemalige">
    <h3 id="ehemalige">Frühere Mitspieler</h3>
    <p class="leise">Sie lesen weiter, was sie an ihrem letzten Tag sehen durften, aber nichts, was danach dazukam. Nimmst du einen heraus, sieht er die Kampagne nicht mehr, und sie fehlt in seinem Lebenslauf.</p>
    <ul>
      {#each ehemalige as e (e.id)}
        <li><div class="kopf"><strong>{karte(e.bogen)?.name || e.name || "Ohne Namen"}</strong><span class="leise">{bogenliste.besitzername(e.konto ?? "")}</span></div>
          <div class="zeile"><span>{e.von ? `${tag(e.von)} bis ${tag(e.bis)}` : `bis ${tag(e.bis)}`}</span><Knopf art="still" aria-label={`${e.name || "Ohne Namen"} herausnehmen`} onclick={() => blatt.aendere((x) => ({ ...x, ehemalige: (x.ehemalige ?? []).filter((y) => y.id !== e.id) }), "Früheren Mitspieler herausgenommen")}>Herausnehmen</Knopf></div></li>
      {/each}
    </ul>
  </section>
{/if}

{#if frage}
  {@const name = karte(frage.bogen)?.name || "Ohne Namen"}
  <Fenster titel={frage.von ? `„${name}“ umsetzen?` : `„${name}“ eintragen?`} onschliessen={() => (frage = null)}>
    {#if frage.von}
      <p><strong>{name}</strong> {frage.laeuft ? `spielt gerade in „${frage.von}“, und diese Kampagne läuft noch` : `hat noch seinen Platz in der beendeten Kampagne „${frage.von}“`}. Er verliert dort seinen Platz. In der alten Kampagne und an seinem Bogen wird nichts gelöscht, und sein Spieler kann dort weiter lesen, was er heute sieht.</p>
    {/if}
    {#if frage.werte.length}<p>Weil hier andere Regeln gelten, ändern sich diese Werte:</p><Werteliste werte={frage.werte} />{:else}<p>An seinen Werten ändert sich nichts.</p>{/if}
    {#snippet fuss()}<Knopf art="haupt" disabled={laeuft} onclick={() => frage && setze(frage.platz, frage.bogen, true)}>{frage?.von ? "Umsetzen" : "Eintragen"}</Knopf><Knopf art="still" onclick={() => (frage = null)}>Abbrechen</Knopf>{/snippet}
  </Fenster>
{/if}

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  h3,
  p {
    margin: 0;
  }
  .spieler,
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-4);
  }
  .spieler label {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
  }
  .level input {
    width: 4.5rem;
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--k-linie);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: inherit;
    font: inherit;
  }
  summary {
    min-height: var(--ziel);
    line-height: var(--ziel);
    cursor: pointer;
  }
  code {
    user-select: all;
  }
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 26rem), 1fr));
    gap: var(--abstand-3);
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
  .kopf {
    display: flex;
    align-items: center;
    gap: var(--abstand-3);
  }
  .kopf strong {
    font-size: var(--text-gross);
  }
  .kopf .leise {
    flex: 1;
  }
</style>
