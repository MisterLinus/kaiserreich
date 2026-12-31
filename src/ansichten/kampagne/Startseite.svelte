<script lang="ts">
  // Die Startseite bei der Spielleitung (0.6.14): so, wie die Spieler sie
  // sehen, nur mit allen Blättern. Dazu, was sich daran einstellen lässt.
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import { neueZeile } from "../../lib/bogen";
  import { zeilen } from "../../lib/kampagne";
  import { kampagnen, type Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import { fehlertext, waehleKampagnendatei, type Kampagnentag, type Kampagnentor, type Kampagnenstart } from "../../lib/kern";
  import { reihe } from "../../lib/mappen";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";
  import Reihenknoepfe from "../Reihenknoepfe.svelte";
  import { ersterOffener } from "../../lib/machtapparat";
  import { bogenseite } from "../../lib/seiten";
  import { karteFuerSpieler, werkzeuge as alleWerkzeuge } from "../../lib/werkzeug";
  import { holeZustand } from "../../lib/zustand.svelte";
  import { alles, karteVon } from "../../lib/landkarte";
  import Kartenvorschau from "./Kartenvorschau.svelte";
  import Startansicht from "./Startansicht.svelte";
  import Szene from "./Szene.svelte";

  let { blatt, ort = $bindable(""), ongehe }: { blatt: Kampagnenblatt; ort?: string; /** Öffnet einen anderen Teil der Kampagne. */ ongehe: (teil: string) => void } = $props();
  const k = $derived(blatt.kampagne!);
  const s = $derived<Kampagnenstart>(k.start || {});
  const tage = $derived(s.tage ?? []);
  const tore = $derived(s.tore ?? []);
  const fraktionen = $derived(k.mit_fraktionen ? zeilen(k, "fraktionen") : []);
  // Wie bei den Spielern: nur, was für alle sichtbar ist.
  const maechte = $derived(fraktionen.filter((f) => f.sicht === "alle").map((f) => ({ id: f.id, name: f.name ?? "", portraet: ersterOffener(f).bild || f.wappen || "", vertreter: ersterOffener(f).name })));
  const auftraege = $derived(
    zeilen(k, "plaetze").flatMap((p, i) => {
      const f = fraktionen.find((x) => x.id === p.fraktion);
      if (!p.auftrag && !f) return [];
      return [{ id: p.id, titel: f?.name || p.name || `Platz ${i + 1}`, text: p.auftrag ?? "", wappen: f?.wappen ?? "", ziele: (f?.ziele ?? []).filter((g) => g.sicht).map((g) => ({ id: g.id, art: g.art ?? "", text: g.text ?? "", stand: g.stand ?? "" })) }];
    }),
  );
  const aus = $derived((k.blaetter ?? []).filter((b) => b.stand === "ausgelegt").length);
  // Auch die Werkzeuge stehen hier, wie die Spieler sie sehen.
  const werkzeuge = $derived(alleWerkzeuge(k).filter((w) => !w.verdeckt && (w.sicht === "alle" || w.sicht === "zugeordnet")).map((w) => (w.art === "sternkarte" ? karteFuerSpieler(w) : w)));
  const z = holeZustand();
  function gehe(art: string) {
    if (art !== "bogen") return ongehe(art);
    const bogen = (k.plaetze ?? []).find((p) => p.bogen)?.bogen;
    if (bogen) z.flaeche.zeige(bogenseite(bogen));
    else z.melde("Noch sitzt kein Charakter auf einem Platz.");
  }
  const szene = $derived(kampagnen.datei(k.id, s.bild));
  $effect(() => kampagnen.hole(k.id, s.bild));
  /** Was der nächste Klick auf die Szene setzt. */
  let setzt = $state<{ id: string; was: "punkt" | "schild" } | null>(null);
  const zugangsname = (t: Kampagnentor) => t.titel || (t.art === "werkzeug" && alleWerkzeuge(k).find((w) => w.id === t.ziel)?.name) || ARTEN.find((a) => a.wert === t.art)?.anzeige || "Zugang";
  function lege(x: number, y: number) {
    const [jetzt, t] = [setzt, tore.find((t) => t.id === setzt?.id)];
    if (!jetzt || !t) return;
    // Ein erster Punkt bekommt sein Schild gleich daneben.
    void tor(t.id, jetzt.was === "schild" ? { schild_x: x, schild_y: y } : { x, y: y || 1 }, jetzt.was === "schild" ? "Schild gesetzt" : "Punkt gesetzt");
    setzt = null;
  }
  async function waehleSzene() {
    fehler = null;
    try {
      const bild = await waehleKampagnendatei(k.id, "szene");
      if (bild) await setze((x) => ({ ...x, bild }), "Szene gewählt");
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  let bearbeitet = $state(false);
  let fehler = $state<string | null>(null);
  $effect(() => {
    if (ort === "unterschriften") {
      ort = "";
      ongehe("unterschriften");
    }
  });
  const landkarte = $derived(karteVon(k));
  const setze = (wie: (x: Kampagnenstart) => Kampagnenstart, was: string) => blatt.aendere((x) => ({ ...x, start: wie(x.start || {}) }), was);
  const tag = (id: string, neu: Partial<Kampagnentag>, was = "Tag geändert") => setze((x) => ({ ...x, tage: (x.tage ?? []).map((t) => (t.id === id ? { ...t, ...neu } : t)) }), was);
  const tor = (id: string, neu: Partial<Kampagnentor>, was = "Zugang geändert") => setze((x) => ({ ...x, tore: (x.tore ?? []).map((t) => (t.id === id ? { ...t, ...neu } : t)) }), was);
  const ARTEN = [
    { wert: "tage", anzeige: "Tagesordnung" },
    { wert: "auftrag", anzeige: "Blatt des Platzes" },
    { wert: "unterschriften", anzeige: "Unterschriften" },
    { wert: "werkzeug", anzeige: "Werkzeug" },
    { wert: "bogen", anzeige: "Eigener Charakterbogen" },
    { wert: "sitzungen", anzeige: "Was bisher geschah" },
    { wert: "dateien", anzeige: "Dateien" },
    { wert: "quests", anzeige: "Quests" },
    { wert: "blogs", anzeige: "Blogs" },
    { wert: "karte", anzeige: "Karte" },
  ];
  /** Punkte stehen im Feld Zeile für Zeile. Unveränderte behalten ihre Kennung. */
  const punkte = (t: Kampagnentag, text: string) => {
    const da = [...(t.punkte ?? [])];
    return text.split("\n").map((x) => x.trim()).filter(Boolean).map((x) => { const i = da.findIndex((p) => p.text === x); return i < 0 ? { id: neueZeile(), text: x } : da.splice(i, 1)[0]; });
  };
  const schalte = (an: boolean) => setze((x) => ({ ...x, an, tore: x.tore?.length ? x.tore : ARTEN.slice(0, 3).map((a) => ({ id: neueZeile(), art: a.wert })) }), an ? "Startseite eingeschaltet" : "Startseite ausgeschaltet");
  async function waehleBild(id: string) {
    fehler = null;
    try {
      const bild = await waehleKampagnendatei(k.id, "bild");
      if (bild) await tor(id, { bild }, "Bild gewählt");
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
</script>

<div class="zeile">
  <Schalter beschriftung="Eigene Startseite für diese Kampagne" bind:an={() => !!s.an, (x) => void schalte(x)} />
  {#if s.an}
    {#if tage.length}<Auswahl nebenbei beschriftung="Heute ist" moeglichkeiten={[{ wert: "", anzeige: "Noch kein Tag" }, ...tage.map((t) => ({ wert: t.id, anzeige: [t.name, t.titel].filter(Boolean).join(": ") || "Ohne Namen" }))]} bind:wert={() => s.heute ?? "", (t) => void setze((x) => ({ ...x, heute: t }), "Tag umgestellt")} />{/if}
    <Knopf onclick={() => (bearbeitet = !bearbeitet)}>{bearbeitet ? "Fertig" : "Startseite bearbeiten"}</Knopf>
  {/if}
</div>
{#if landkarte}
  <div class="zeile">
    <Schalter beschriftung="Karte in klein auf der Startseite" bind:an={() => !k.ohne_kartenvorschau, (x) => void blatt.aendere((y) => ({ ...y, ohne_kartenvorschau: !x }), x ? "Kartenvorschau eingeschaltet" : "Kartenvorschau ausgeschaltet")} />
    {#if !k.ohne_kartenvorschau}<span class="leise">{landkarte.offen ? "Spieler sehen darauf nur, was du auf der Karte aufgedeckt hast." : "Die Karte ist noch verdeckt, Spieler sehen auch die Vorschau nicht."}</span>{/if}
  </div>
{/if}
{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
{#if !s.an}{@render vorschau()}
  <p class="leise">Mit Banner, einer Leiste für die Tage, großen Zugängen und den Fraktionen mit ihren Vertretern. Ausgeschaltet sehen die Spieler die gewohnte Übersicht.</p>
{:else if bearbeitet}
  <div class="offen">
    <Schreibfeld beschriftung="Zeilen im Banner, etwa Datum und Ort" text={s.zeilen ?? ""} onfertig={(t) => setze((x) => ({ ...x, zeilen: t.trim() }), "Zeilen im Banner geändert")} />
    <Schreibfeld einzeilig beschriftung="Überschrift über den Fraktionen" platzhalter="Fraktionen" text={s.gruppe ?? ""} onfertig={(t) => setze((x) => ({ ...x, gruppe: t.trim() }), "Überschrift geändert")} />
    <h3>Tage</h3>
    {#each tage as t (t.id)}
      <div class="karte">
        <div class="zeile"><div class="breit"><Schreibfeld einzeilig beschriftung="Name in der Leiste" text={t.name ?? ""} onfertig={(x) => tag(t.id, { name: x.trim() })} /></div><div class="breit"><Schreibfeld einzeilig beschriftung="Titel" text={t.titel ?? ""} onfertig={(x) => tag(t.id, { titel: x.trim() })} /></div><div class="breit"><Schreibfeld einzeilig beschriftung="Zeile darunter" text={t.text ?? ""} onfertig={(x) => tag(t.id, { text: x.trim() })} /></div>
          <Reihenknoepfe liste={tage.map((x) => x.id)} eintrag={t.id} name={t.name ?? ""} onvor={(v) => setze((x) => ({ ...x, tage: reihe(x.tage ?? [], t.id, v ?? null) }), "Tag verschoben")} /></div>
        <Schreibfeld beschriftung="Punkte, je Zeile einer" text={(t.punkte ?? []).map((p) => p.text).join("\n")} onfertig={(x) => tag(t.id, { punkte: punkte(t, x) }, "Tagesordnung geändert")} />
        <div><Knopf art="still" onclick={() => setze((x) => ({ ...x, heute: x.heute === t.id ? "" : x.heute, tage: (x.tage ?? []).filter((y) => y.id !== t.id) }), "Tag entfernt")}>Tag entfernen</Knopf></div>
      </div>
    {/each}
    <div><Knopf onclick={() => setze((x) => ({ ...x, tage: [...(x.tage ?? []), { id: neueZeile(), name: `Tag ${(x.tage?.length ?? 0) + 1}` }] }), "Tag angelegt")}>+ Tag</Knopf></div>
    <h3>Szene</h3>
    <p class="leise">Ein großes Bild im Querformat statt Banner und Kacheln. Zugänge mit einem Punkt liegen auf dem Bild, alle anderen stehen links in der Liste. Das linke Viertel sollte ruhig sein.</p>
    <div class="zeile"><Knopf onclick={waehleSzene}>{s.bild ? "Andere Szene" : "Szene wählen"}</Knopf>{#if s.bild}<Knopf art="still" onclick={() => setze((x) => ({ ...x, bild: "" }), "Szene entfernt")}>Szene entfernen</Knopf>{/if}</div>
    {#if szene}
      {#if setzt}<p role="status">Klicke auf das Bild: {setzt.was === "punkt" ? "Punkt" : "Schild"} für „{zugangsname(tore.find((t) => t.id === setzt?.id) ?? { id: "" })}“.</p>{/if}
      <Szene bild={szene} name={k.name} zeilen={s.zeilen} zugaenge={tore.map((t) => ({ ...t, titel: zugangsname(t), satz: t.text ?? "" }))} onoeffne={() => {}} onort={lege} />
    {/if}
    <h3>Zugänge</h3>
    {#each tore as t (t.id)}
      <div class="karte">
        <div class="zeile"><Auswahl nebenbei beschriftung="Führt zu" moeglichkeiten={ARTEN} bind:wert={() => t.art ?? "", (x) => void tor(t.id, { art: x, ...(x === "werkzeug" && { ziel: t.ziel || alleWerkzeuge(k)[0]?.id }) })} />{#if t.art === "werkzeug"}<Auswahl nebenbei beschriftung="Welches" moeglichkeiten={alleWerkzeuge(k).map((w) => ({ wert: w.id, anzeige: w.name || "Ohne Namen" }))} bind:wert={() => t.ziel ?? "", (x) => void tor(t.id, { ziel: x })} />{/if}<div class="breit"><Schreibfeld einzeilig beschriftung="Überschrift, freiwillig" platzhalter={ARTEN.find((a) => a.wert === t.art)?.anzeige} text={t.titel ?? ""} onfertig={(x) => tor(t.id, { titel: x.trim() })} /></div>
          <Reihenknoepfe liste={tore.map((x) => x.id)} eintrag={t.id} name={t.titel ?? ""} onvor={(v) => setze((x) => ({ ...x, tore: reihe(x.tore ?? [], t.id, v ?? null) }), "Zugang verschoben")} /></div>
        <Schreibfeld einzeilig beschriftung="Satz darunter, freiwillig. Leer schreibt die App ihn selbst." text={t.text ?? ""} onfertig={(x) => tor(t.id, { text: x.trim() })} />
        {#if t.art === "werkzeug" && !werkzeuge.some((w) => w.id === t.ziel)}<p class="leise">Spieler sehen dieses Werkzeug nicht, also auch den Zugang nicht.</p>{/if}
        {#if t.art === "karte" && !k.karten?.[0]?.offen}<p class="leise">{k.karten?.length ? "Die Karte ist noch verdeckt." : "Diese Kampagne hat noch keine Karte."} Solange sehen die Spieler auch diesen Zugang nicht.</p>{/if}
        {#if s.bild}
          <div class="zeile">
            <Knopf onclick={() => (setzt = { id: t.id, was: "punkt" })}>{t.x || t.y ? "Punkt versetzen" : "Auf das Bild legen"}</Knopf>
            {#if t.x || t.y}<Knopf onclick={() => (setzt = { id: t.id, was: "schild" })}>Schild versetzen</Knopf><Knopf art="still" onclick={() => tor(t.id, { x: 0, y: 0, schild_x: 0, schild_y: 0 }, "Zugang vom Bild genommen")}>In die Liste</Knopf>{/if}
          </div>
        {/if}
        <div class="zeile"><Knopf onclick={() => waehleBild(t.id)}>{t.bild ? "Anderes Bild" : "Eigenes Bild"}</Knopf>{#if t.bild}<Knopf art="still" onclick={() => tor(t.id, { bild: "" }, "Bild entfernt")}>Bild entfernen</Knopf>{/if}<Knopf art="still" onclick={() => setze((x) => ({ ...x, tore: (x.tore ?? []).filter((y) => y.id !== t.id) }), "Zugang entfernt")}>Zugang entfernen</Knopf></div>
      </div>
    {/each}
    <div><Knopf onclick={() => setze((x) => ({ ...x, tore: [...(x.tore ?? []), { id: neueZeile(), art: "tage" }] }), "Zugang angelegt")}>+ Zugang</Knopf></div>
  </div>
{:else}
  <Startansicht id={k.id} name={k.name} {werkzeuge} ongehe={gehe} start={s} aussehen={k.aussehen ?? {}} {maechte} {auftraege} geheim={false} blattsatz={aus ? `${aus === 1 ? "Ein Blatt liegt" : `${aus} Blätter liegen`} aus.` : "Gerade liegt nichts aus."} karte={vorschau} bind:ort />
{/if}

{#snippet vorschau()}{#if landkarte && !k.ohne_kartenvorschau}<Kartenvorschau kampagne={k.id} karte={alles(landkarte)} onoeffne={() => ongehe("karte")} />{/if}{/snippet}

<style>
  p,
  h3 {
    margin: 0;
  }
  .offen,
  .karte {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    min-width: 0;
  }
  .karte {
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--k-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-4);
  }
  .breit {
    flex: 1 1 12rem;
  }
</style>
