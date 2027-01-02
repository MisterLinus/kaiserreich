<script lang="ts">
  // Der Charakterbogen: Kopf, Grundwerte und Kampfwerte stehen immer da, der
  // Rest in Reitern oder dicht nebeneinander (0.6.3). Welcher Block wo steht,
  // sagen `REITER` und `ALLES`, oder seit 0.6.7 die eigene Anordnung am Bogen.
  import { untrack } from "svelte";
  import Anordnung from "../ansichten/bogen/Anordnung.svelte";
  import Formeln from "../ansichten/bogen/Formeln.svelte";
  import Tageswurf from "../ansichten/bogen/Tageswurf.svelte";
  import Aufstiegsfenster from "../ansichten/bogen/Aufstiegsfenster.svelte";
  import Bildnis from "../ansichten/bogen/Bildnis.svelte";
  import Bogenblock from "../ansichten/bogen/Bogenblock.svelte";
  import Darstellung from "../ansichten/bogen/Darstellung.svelte";
  import Fenster from "../ansichten/bogen/Fenster.svelte";
  import Besonderheiten from "../ansichten/bogen/Besonderheiten.svelte";
  import GeuebteWaffen from "../ansichten/bogen/GeuebteWaffen.svelte";
  import Herkunftsfenster from "../ansichten/bogen/Herkunftsfenster.svelte";
  import Inventar from "../ansichten/bogen/Inventar.svelte";
  import Anhaenge from "../ansichten/bogen/Anhaenge.svelte";
  import Lebenslauf from "../ansichten/bogen/Lebenslauf.svelte";
  import Kachelinhalt from "../ansichten/bogen/kacheln/Kachelinhalt.svelte";
  import Kachelwahl from "../ansichten/bogen/kacheln/Kachelwahl.svelte";
  import Kampfansicht from "../ansichten/bogen/Kampfansicht.svelte";
  import Nachholen from "../ansichten/bogen/Nachholen.svelte";
  import Mappenblock from "../ansichten/bogen/Mappenblock.svelte";
  import Probenblock from "../ansichten/bogen/Probenblock.svelte";
  import Pruefbericht from "../ansichten/bogen/Pruefbericht.svelte";
  import Regelkurz from "../ansichten/bogen/Regelkurz.svelte";
  import Schutzblock from "../ansichten/bogen/Schutzblock.svelte";
  import Spielregeln from "../ansichten/bogen/Spielregeln.svelte";
  import Verlaufsblock from "../ansichten/bogen/Verlaufsblock.svelte";
  import VonHand from "../ansichten/bogen/VonHand.svelte";
  import Vorrat from "../ansichten/bogen/Vorrat.svelte";
  import Werteblock from "../ansichten/bogen/Werteblock.svelte";
  import Wertblick from "../ansichten/bogen/Wertblick.svelte";
  import Zauberliste from "../ansichten/bogen/Zauberliste.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import { ausruestung, erstes, gewaehlt, klassenname, legeAn, offenes, prozent, vorteilswort, wozu, wahlwort } from "../lib/bogen";
  import { bogenansicht as wie } from "../lib/bogenansicht.svelte";
  import { eigeneAnordnung, kacheln, plaetze, seiteVon, SICHTEN, vorraete, zeigeKachel } from "../lib/bogenbausteine";
  import { bogenordner } from "../lib/bogenordner.svelte";
  import { Bogenblatt } from "../lib/bogenblatt.svelte";
  import { aendereSeite, eigenerArtikel, KACHELSEITEN } from "../lib/mappen";
  import { seitenblick } from "../lib/seitenblick.svelte";
  import { setzeVorrat } from "../lib/faehigkeit";
  import type { Rechnung } from "../lib/kern";
  import { regelbuch as buch } from "../lib/regelbuch.svelte";
  import { kennzeichnung, aktionsart, gruppenname, nameVon } from "../lib/regelwerk";
  import { ABARBEITUNG, assistentseite, CHARAKTERE } from "../lib/seiten";
  import { blick } from "../lib/wertblick.svelte";
  import { stilklasse } from "../lib/bogenstil";
  import { kampagnen } from "../lib/kampagnen.svelte";
  import { istWerkzeug, werkzeugeVon } from "../lib/werkzeugkacheln";
  import Excelabgleich from "../ansichten/bogen/Excelabgleich.svelte";
  import Druckfenster from "../ansichten/bogen/Druckfenster.svelte";
  import Standfenster from "../ansichten/bogen/Standfenster.svelte";
  import { ausgeschaltete } from "../lib/aufnull";
  import AufNull from "../ansichten/bogen/AufNull.svelte";
  import Ausgeschaltet from "../ansichten/bogen/Ausgeschaltet.svelte";
  import { innenort } from "../lib/ort";
  import { holeZustand } from "../lib/zustand.svelte";
  import { istTagebuchstelle } from "../lib/tagebuch";

  let { id }: { id: string } = $props();
  const z = holeZustand();
  const blatt = new Bogenblatt(untrack(() => id), (s) => z.verlauf?.merke(s));
  $effect(() => buch.oeffne());
  $effect(() => blatt.oeffne());

  type Block = "proben" | "kampf" | "zauber" | "inventar" | "eigenschaften" | "besonderheiten" | "ordner" | "lebenslauf" | "verlauf" | "kacheln";
  const REITER: { id: string; titel: string; bloecke: Block[] }[] = [
    { id: "proben", titel: "Proben", bloecke: ["proben"] },
    { id: "kampf", titel: "Kampf", bloecke: ["kampf"] },
    { id: "zauber", titel: "Zauber und Inventar", bloecke: ["zauber", "inventar"] },
    { id: "ordner", titel: "Ordner und Notizen", bloecke: ["ordner"] },
    { id: "hintergrund", titel: "Eigenschaften und Skills", bloecke: ["eigenschaften", ...(untrack(() => z.darfRegeln) ? (["verlauf"] as const) : [])] },
    { id: "besonderheiten", titel: "Besonderheiten", bloecke: ["besonderheiten"] },
    { id: "kacheln", titel: "Kacheln und Begleiter", bloecke: ["kacheln"] },
    { id: "lebenslauf", titel: "Lebenslauf", bloecke: ["lebenslauf"] },
  ];
  const ALLES: Block[] = ["proben", "kampf", "zauber", "inventar", "eigenschaften", "besonderheiten", "ordner", "lebenslauf"];
  const b = $derived(blatt.bogen);
  const r = $derived(blatt.rechnung);
  /** Der Bogen steht so, wie es an ihm selbst festgelegt ist, oder wird gerade angepasst. */
  let richtet = $state(false);
  let standOffen = $state(false);
  let druckt = $state(false);
  let sucht = $state(false);
  let benennt = $state<{ id: string; titel: string } | null>(null);
  const TITEL: Record<Block, string> = { proben: "Proben", kampf: "Kampf", zauber: "Zauber und eigene Kampfkünste", inventar: "Inventar", eigenschaften: "Eigenschaften und Skills", besonderheiten: "Besonderheiten", ordner: "Ordner und Notizen", lebenslauf: "Lebenslauf", verlauf: "Verlauf", kacheln: "Kacheln und Begleiter" };
  // Der Pfeil in der Leiste geht auch von Reiter zu Reiter zurück (0.6.19).
  const innen = innenort(untrack(() => z.flaeche));
  const anfang = untrack(() => (bogenordner.ruf.id === id ? "ordner" : "proben"));
  const reiter = $derived(innen.wert || anfang);
  const geh = (x: string) => void (x !== reiter && innen.geh(x));
  // Ein Klick auf einen Ordner in der Leiste zeigt ihn hier.
  let gerufen = untrack(() => bogenordner.ruf.nr);
  $effect(() => {
    const r = bogenordner.ruf;
    if (r.nr === gerufen) return;
    gerufen = r.nr;
    if (r.id === id) untrack(() => geh("ordner"));
  });
  const neues = $derived(bogenordner.ordner[id]?.some((m) => m.neu) ?? false);
  $effect(() => {
    if (b) bogenordner.melde(b, z.darfRegeln);
  });
  const eigen = $derived(richtet || (!!b && eigeneAnordnung(b)));
  const werkzeuge = $derived(b ? werkzeugeVon(b, kampagnen.stand) : []);
  const kachelliste = $derived(b ? kacheln(b).filter((p) => !istWerkzeug(p.id) || werkzeuge.some((w) => w.id === p.id)) : []);
  $effect(() => kampagnen.oeffne());
  // Ohne Kacheln steht in den Ansichten ohne Reiter kein leerer Block dafür.
  const alles = $derived<Block[]>(kachelliste.length ? [...ALLES, "kacheln"] : ALLES);
  const bloecke = $derived(wie.ansicht !== "reiter" ? alles : (REITER.find((x) => x.id === reiter) ?? REITER[0]).bloecke);
  // Wie früher stehen Zauber, Inventar und Ordner neben allem anderen.
  const gruppen = $derived<Block[][]>(wie.ansicht === "frueher" ? [["proben", "kampf", "eigenschaften", "besonderheiten", "lebenslauf", ...(kachelliste.length ? (["kacheln"] as const) : [])], ["zauber", "inventar", "ordner"]] : [bloecke]);
  function reitertaste(e: KeyboardEvent) {
    const n = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (!n) return;
    e.preventDefault();
    const neu = REITER[(REITER.findIndex((x) => x.id === reiter) + n + REITER.length) % REITER.length].id;
    geh(neu);
    (e.currentTarget as HTMLElement).querySelector<HTMLElement>(`[data-reiter="${neu}"]`)?.focus();
  }
  let fensterart = $state<"aufstieg" | "pruefen" | "regeln" | "vonhand" | "aufnull" | "ausgeschaltet" | "excel" | null>(null);

  const eigener = $derived(b ? eigenerArtikel(b) : undefined);
  type Wert = Rechnung["werte"][number];
  type Probe = Rechnung["proben"][number];
  const werte = (...gruppen: string[]) => r?.werte.filter((w) => gruppen.includes(w.gruppe)) ?? [];
  const grundwerte = $derived(r?.werte.filter((w) => buch.finde(w.id)?.liste === "grundwert" || w.gruppe === "Glück") ?? []);
  // Wer keine Waffe trägt, sieht keine leere Zahl dafür.
  const kampf = $derived(werte("kampfwert").filter((w) => w.id !== "waffenangriff" || ausruestung(b!, "waffe")));
  const staende = $derived((blatt.offen?.kampf.staende ?? []).filter((s) => s.hoechstens || s.id === "leben" || s.id === "mana"));
  const zaehler = $derived([{ id: "schild", name: "Schildpunkte" }, ...staende.map((s) => ({ id: s.id, name: s.name }))]);
  const vorratsplatz = $derived(b ? plaetze(b).find((p) => p.id === "vorrat") : undefined);
  const kacheltitel = (k: string) => SICHTEN.find((s) => s.id === k)?.titel ?? (istWerkzeug(k) ? werkzeuge.find((w) => w.id === k)?.werkzeug.name || "Werkzeug" : seiteVon(b!, k)?.titel || "Ohne Titel");
  /** Was Schlaf zurückbringt, steht gleich unter dem Vorrat (0.6.4). */
  const schlaf = (vorrat: string) => werte("vorrat").find((w) => w.id === `schlaf:${vorrat}` && w.zahl);
  const einheit = (w: Wert) => buch.finde(w.id)?.felder?.Einheit ?? "";

  const ARTEN = [["volk", "Volk"], ["unterklasse", "Klasse"], ["nebenunterklasse", "Nebenklasse"], ["herkunft", "Herkunft"], ["eigenschaft", "Eigenschaft"], ["skill", "Skill"], ["geuebt", "Geübte Waffe"], ["kampfkunst", "Kampfkunst"], ["element", "Element"]] as const;
  const merkmale = $derived(ARTEN.flatMap(([art, titel]) => (b?.wahl ?? []).filter((w) => w.art === art).map((w) => ({ art: titel, id: w.id, name: (w.vorlage ? nameVon(w.vorlage, buch.finde) : (w.name ?? "")) + (w.entfallen ? " (gilt nicht mehr)" : ""), eintrag: w.vorlage ? buch.finde(w.vorlage) : undefined, woher: w.besonderheit ? `Besonderheit: ${w.text || "ohne Grund"}` : w.von_hand ? ["von Hand gegeben", w.text].filter(Boolean).join(": ") : "" }))));
  // Was von selbst dazukommt (0.6.21): Kampfkünste von Volk und Klassen, und was ein Volk mitbringt.
  const vonSelbst = $derived([
    ...(r?.gebracht ?? []).map(([id, von]) => ({ art: "Eigenschaft", id, name: nameVon(id, buch.finde), eintrag: buch.finde(id), woher: `von selbst durch ${von}` })),
    ...(blatt.offen?.kampf.aktionen ?? []).filter((a) => a.art === "kampfkunst" && a.quelle && !(b?.wahl ?? []).some((w) => w.vorlage === a.id) && !(b?.faehigkeiten ?? []).some((f) => f.id === a.id)).map((a) => ({ art: "Kampfkunst", id: a.id, name: a.name, eintrag: buch.finde(a.id), woher: `von selbst durch ${a.quelle}` })),
  ]);
  // Schilde wechselt man mitten im Kampf (0.6.4). Was das kostet, sagen die Regeln.
  const schilde = $derived((b?.gegenstaende ?? []).filter((g) => g.art === "schild"));
  const schildkosten = $derived((buch.finde("regel-schildwechsel")?.aktionsarten ?? []).map(aktionsart).join(", "));
  const getragen = $derived((b?.gegenstaende ?? []).filter((g) => g.angelegt).map((g) => ({ id: g.id, name: g.name || nameVon(g.vorlage, buch.finde), eintrag: g.vorlage ? buch.finde(g.vorlage) : undefined })));
  const fehlt = $derived(b && r ? Object.values(offenes(b, r)).flat() : []);

  /** Was seit „Auf Null“ auf das Einschalten wartet (0.6.19). */
  const aus = $derived(b ? ausgeschaltete(b, r, buch.finde) : []);

  let gezeigt = $state<string | null>(null);
  const fenster = $derived.by(() => {
    if (!gezeigt || !r) return null;
    const w: Wert | undefined = r.werte.find((x) => x.id === gezeigt);
    if (w) {
      const e = buch.finde(w.id);
      const ziel = w.id.includes(":") && !w.id.startsWith("waffe:") ? "" : w.id;
      return { ziel, wert: { titel: w.name, zahl: `${w.zahl}${einheit(w) ? ` ${einheit(w)}` : ""}`, genau: w.genau, gedeckelt: w.gedeckelt, teile: w.teile, erklaerung: e?.liste === "grundwert" ? wozu(w.id, buch.eintraege) : e?.text, dazu: vorteilswort(w.vorteil) } };
    }
    const p: Probe | undefined = r.proben.find((x) => x.id === gezeigt);
    if (!p) return null;
    return {
      ziel: p.id,
      wert: {
        titel: p.name,
        zahl: `${p.punkte} ${p.punkte === 1 ? "Punkt" : "Punkte"}`,
        teile: p.teile,
        erklaerung: `Du würfelst auf ${p.werte.map(([n, w]) => `${n} (${w})`).join(", ")}. Jeder Wurf soll höchstens so hoch sein wie der Wert. Was darüber liegt, gleichen die Punkte aus.`,
        dazu: `Gelingt zu ${prozent(p.chance)}${p.vorteil ? `, mit ${vorteilswort(p.vorteil)}` : ""}.`,
      },
    };
  });

  const ersetzt = $derived((b?.ersetzt ?? []).filter((e) => !e.erledigt && !istTagebuchstelle(b!, e.ort)));
  const erledige = () => blatt.aendere((x) => ({ ...x, ersetzt: (x.ersetzt ?? []).map((e) => (e.erledigt || istTagebuchstelle(x, e.ort) ? e : { ...e, erledigt: Date.now() })) }));
  const zumAssistenten = (schritt = "") => z.flaeche.zeige(assistentseite(id, schritt));
</script>

{#snippet vorratsblock(hochkant = false)}
  <div class="vorraete" class:hochkant>
    {#each vorraete(b!, zaehler.map((x) => x.id)).filter((x) => !eigen || !x.aus) as { id: welcher } (welcher)}
      {@const s = staende.find((x) => x.id === welcher)}
      {@const ruhe = s && schlaf(s.id)}
      <div class="stand">
        {#if s}
          <Vorrat name={s.name} aktuell={s.aktuell} hoechstens={s.hoechstens} onsetze={(n) => blatt.aendere((x) => setzeVorrat(x, s.id, n), `${s.name} geändert`)} onherkunft={() => (gezeigt = s.id)} />
          {#if ruhe}<button type="button" class="ruhe" onclick={() => (gezeigt = ruhe.id)} aria-label={`${s.name} bei Schlaf: ${ruhe.zahl}. Herkunft zeigen`}>bei Schlaf <strong>+{ruhe.zahl}</strong></button>{/if}
        {:else}
          <Vorrat name="Schildpunkte" aktuell={blatt.offen!.kampf.schild} onsetze={(n) => blatt.aendere((x) => setzeVorrat(x, "kampf:schild", Math.max(0, n)), "Schildpunkte geändert")} />
        {/if}
      </div>
    {/each}
  </div>
{/snippet}

{#snippet kampfwerte()}
  <Werteblock form="schild" werte={kampf} bogen={b!} onwahl={(w) => (gezeigt = w.id)} />
  {#each schilde as g (g.id)}
    {@const name = g.name || nameVon(g.vorlage, buch.finde)}
    <p class="schildzeile">
      <span>{name}{g.angelegt ? "" : " (abgelegt)"}</span>
      <Knopf aria-label={g.angelegt ? `${name} ablegen` : `${name} ausrüsten`} onclick={() => blatt.aendere((x) => legeAn(x, g.id), g.angelegt ? `„${name}“ abgelegt` : `„${name}“ ausgerüstet`)}>{g.angelegt ? "Ablegen" : "Ausrüsten"}</Knopf>
      {#if schildkosten}<span class="leise">im Kampf: {schildkosten}</span>{/if}
    </p>
  {/each}
{/snippet}

{#snippet zusatz()}
  <ul class="zeilen">
    {#each [...werte("schutz", "bewegung"), ...werte("passiv")] as w (w.id)}
      <li><button type="button" use:blick={{ wert: w }} onclick={() => (gezeigt = w.id)} aria-label={`${w.name}: ${w.zahl}. Herkunft zeigen`}><span>{w.name}</span><strong>{w.zahl} {einheit(w)}</strong></button></li>
    {/each}
  </ul>
  {#if r!.merkmale.length}<p class="merkmale">{#each r!.merkmale as m, i (m.name)}{i ? ", " : ""}<span title={m.quellen.join(", ")}>{m.name}{m.quellen.length > 1 ? ` (${m.quellen.length}×)` : ""}</span>{/each}</p>{/if}
{/snippet}

{#snippet blockinhalt(block: Block, dicht: boolean)}
  {#if block === "proben"}
    <Probenblock rechnung={r!} {dicht} onwahl={(p) => (gezeigt = p.id)} />
  {:else if block === "kampf"}
    <Kampfansicht schmal={wie.ansicht === "frueher" && !eigen} {blatt} kampf={blatt.offen!.kampf} onherkunft={(w) => (gezeigt = w)} />
  {:else if block === "zauber"}
    <Zauberliste {blatt} neu={["zauber", "kampfkunst", "waffenlos"]} />
  {:else if block === "inventar"}
    <Inventar {blatt} />
  {:else if block === "eigenschaften"}
    {#each [...merkmale, ...vonSelbst] as m (m.art + m.id)}
      <details class="eintrag">
        <summary><strong>{m.name}</strong> <span class="leise">{[m.art, m.art === "Volk" || m.art === "Klasse" ? "" : gruppenname(m.eintrag?.gruppe, buch.finde), kennzeichnung(m.eintrag), m.woher].filter(Boolean).join(", ")}</span>{#if m.eintrag?.text}<span class="kurz">{m.eintrag.text}</span>{/if}</summary>
        {#if m.eintrag}<Regelkurz eintrag={m.eintrag} />{/if}
      </details>
    {:else}<p class="leise">Noch nichts gewählt.</p>{/each}
  {:else if block === "besonderheiten"}
    <Besonderheiten {blatt} />
    <GeuebteWaffen {blatt} />
    <Formeln {blatt} />
  {:else if block === "ordner"}
    <Mappenblock {blatt} />
    <Anhaenge {blatt} />
  {:else if block === "lebenslauf"}
    <Lebenslauf {blatt} />
  {:else if block === "verlauf"}
    <p class="leise">Wer wann was geändert hat. Das siehst nur du als Spielleitung.</p>
    <Verlaufsblock bogen={b!} />
  {:else if block === "kacheln"}
    {#if kachelliste.length}
      <div class="kacheln">{#each kachelliste as k (k.id)}{@render baustein(k.id)}{/each}</div>
    {:else}
      <p class="leise">Kacheln sind eigene Blöcke für alles, was sonst keinen Platz hat: Begleiter, Effekte, Zähler, Pfade, eine zweite Form oder eine angepinnte Notiz. Mit „Anpassen“ oben stellst du sie dorthin, wo du sie brauchst.</p>
    {/if}
    <div class="schildzeile">
      {#if !kachelliste.some((k) => k.id === "begleiter")}<Knopf onclick={() => blatt.aendere((x) => zeigeKachel(x, "begleiter"), "Kachel „Begleiter“ hinzugefügt")}>Begleiter hinzufügen</Knopf>{/if}
      <Knopf onclick={() => (sucht = true)}>Kachel hinzufügen</Knopf>
    </div>
  {/if}
{/snippet}

<!-- Ein Baustein der eigenen Anordnung (0.6.7), nach seiner Kennung. -->
{#snippet baustein(k: string)}
  {#if k === "vorrat"}<Bogenblock titel="Vorräte">{@render vorratsblock(vorratsplatz?.hochkant)}</Bogenblock>
  {:else if k === "grundwerte"}<Bogenblock titel="Grundwerte"><Werteblock form="plakette" werte={grundwerte} bogen={b!} onwahl={(w) => (gezeigt = w.id)} /><Tageswurf {blatt} /></Bogenblock>
  {:else if k === "kampfwerte"}<Bogenblock titel="Kampfwerte">{@render kampfwerte()}</Bogenblock>
  {:else if k === "zusatz"}<Bogenblock titel="Zusatzwerte">{@render zusatz()}</Bogenblock>
  {:else if k === "schutz"}<Schutzblock {blatt} />
  {:else if k in TITEL}<Bogenblock titel={TITEL[k as Block]}>{@render blockinhalt(k as Block, false)}</Bogenblock>
  {:else}<Bogenblock titel={kacheltitel(k)}>{#snippet rechts()}{@const s = seiteVon(b!, k)}{#if s && KACHELSEITEN.includes(s.art ?? "")}<Knopf art="still" aria-label={`Kachel „${s.titel}“ umbenennen`} onclick={() => (benennt = { id: s.id, titel: s.titel ?? "" })}>Umbenennen</Knopf>{/if}{/snippet}<Kachelinhalt {blatt} id={k} /></Bogenblock>{/if}
{/snippet}

<div class="bogenstil bogen {wie.groesse} {stilklasse(b?.stil)}" class:alles={wie.ansicht === "alles" && !eigen} class:frueher={wie.ansicht === "frueher" && !eigen} class:eigen>
  {#if blatt.fehler}<Hinweis art="fehler">{blatt.fehler}</Hinweis>{/if}
  {#if blatt.weg}
    <div><Knopf onclick={() => z.flaeche.zeige(CHARAKTERE)}>Zu allen Charakteren</Knopf></div>
  {:else if !b || !r || !blatt.offen}
    <p class="leise">Lädt …</p>
  {:else}
    <header class="kopf">
      <button type="button" class="bildknopf" aria-label={b.bild ? "Anderes Bild wählen" : "Bild wählen"} title={b.bild ? "Anderes Bild" : "Bild wählen"} onclick={() => blatt.waehleBild()}><Bildnis bild={blatt.bild} name={b.name} /></button>
      <div class="wer">
        <h1>{b.name || "Ohne Namen"}{#if b.titel}<span class="ehrentitel">{b.titel}</span>{/if}</h1>
        <p><strong class="stufe">Level {r.level}</strong><span class="unsichtbar">, </span><span>{[wahlwort(erstes(b, "volk"), (x) => nameVon(x, buch.finde)) || "noch kein Volk", wahlwort(erstes(b, "unterklasse"), (x) => klassenname(x, buch.finde)) || nameVon(gewaehlt(b, "klasse")[0], buch.finde) || "noch keine Klasse", klassenname(gewaehlt(b, "nebenunterklasse")[0], buch.finde)].filter(Boolean).join(", ")}{b.art === "baukasten" ? " · im Baukasten" : ""}</span></p>
      </div>
      {#if !eigen || (vorratsplatz?.ort === "kopf" && !vorratsplatz.aus)}{@render vorratsblock()}{/if}
      <div class="knoepfe">
        <Knopf art="haupt" onclick={() => (fensterart = "aufstieg")}>Aufsteigen</Knopf>
        <Knopf onclick={() => zumAssistenten()}>{fehlt.length ? "Im Assistenten weiterbauen" : "Im Assistenten ändern"}</Knopf>
        <Knopf onclick={() => (fensterart = "pruefen")}>Prüfen</Knopf>
        <Knopf onclick={() => (fensterart = "regeln")}>Spielregeln</Knopf>
        {#if z.darfRegeln}<Knopf title="Gibt dem Charakter etwas aus den Regeln, auch gegen die Regeln" onclick={() => (fensterart = "vonhand")}>Von Hand geben</Knopf>{/if}
        {#if b.art === "charakter"}<Knopf title="Stellt die alte Excel-Tabelle neben diesen Bogen. Du wählst, was dazukommt" onclick={() => (fensterart = "excel")}>Aus Excel aktualisieren</Knopf>{/if}
        {#if z.darfRegeln}<Knopf title="Beginnt den Charakter von vorn, sein Besitz bleibt" onclick={() => (fensterart = "aufnull")}>Auf Null</Knopf>{/if}
        {#if z.darfRegeln && b.art === "charakter"}<Knopf title="Gefallen, im Ruhestand, oder den Bogen festhalten, wie er jetzt ist" onclick={() => (standOffen = true)}>{b.zustand === "gefallen" ? "Gefallen" : b.zustand === "ruhestand" ? "Im Ruhestand" : "Stand"}</Knopf>{/if}
        {#if eigener?.ziel}<Knopf title={`Der Wikiartikel über ${b.name}`} onclick={() => seitenblick.zeige(eigener!.ziel!)}>Im Wiki</Knopf>{/if}
        <Knopf title="Eine helle Fassung für A4, zum Ausdrucken oder Weitergeben" onclick={() => (druckt = true)}>Als PDF speichern …</Knopf>
        <Darstellung {blatt} />
        <Knopf aria-pressed={richtet} title="Bausteine verschieben, ausblenden und Kacheln hinzufügen" onclick={() => (richtet = !richtet)}>{richtet ? "Fertig angepasst" : "Anpassen"}</Knopf>
        <Knopf art="still" onclick={() => blatt.aendere((x) => ({ ...x, art: x.art === "baukasten" ? "charakter" : "baukasten" }), "Ablage geändert")}>{b.art === "baukasten" ? "Zu den Charakteren" : "In den Baukasten"}</Knopf>
      </div>
    </header>

    {#if druckt}<Druckfenster stand={{ bogen: b, rechnung: r, kampf: blatt.offen.kampf, finde: buch.finde }} bild={blatt.bild} onschliessen={() => (druckt = false)} />{/if}
    {#if standOffen}<Standfenster bogen={b} artikel={eigener?.ziel ?? ""} onschliessen={() => (standOffen = false)} />{/if}
    {#if ersetzt.length}
      <Hinweis art="warnung" ruhig>
        {ersetzt.length === 1 ? "An einer Stelle" : `An ${ersetzt.length} Stellen`} wurde auf zwei PCs zugleich etwas anderes eingetragen. Es gilt das Spätere{z.darfRegeln ? ", das Frühere steht im Verlauf" : ""}.
        <Knopf art="still" onclick={erledige}>Verstanden</Knopf>
      </Hinweis>
    {/if}
    {#if b.pruefliste?.length}
      <Hinweis ruhig>
        Beim Einlesen {b.pruefliste.length === 1 ? "war ein Punkt" : `waren ${b.pruefliste.length} Punkte`} unsicher.
        <Knopf art="still" onclick={() => z.flaeche.zeige(ABARBEITUNG)}>Zur Abarbeitungsliste</Knopf>
      </Hinweis>
    {/if}
    {#if aus.length}
      <Hinweis ruhig>
        {aus.length === 1 ? "Ein eigener Eintrag ist" : `${aus.length} eigene Einträge sind`} seit „Auf Null“ ausgeschaltet und {aus.length === 1 ? "zählt" : "zählen"} nirgends mit.
        <Knopf art="still" onclick={() => (fensterart = "ausgeschaltet")}>Ansehen und einschalten</Knopf>
      </Hinweis>
    {/if}
    <Nachholen {blatt} onverteilen={() => zumAssistenten("proben")} />
    {#if fehlt.length}
      <details class="offen">
        <summary>Noch offen: {fehlt.length === 1 ? "eine Sache" : `${fehlt.length} Sachen`}</summary>
        <ul>{#each fehlt as f, i (i)}<li>{f}</li>{/each}</ul>
      </details>
    {/if}

    {#if eigen}
      <Anordnung {blatt} {richtet} staende={zaehler} {neues} bind:reiter={() => reiter, geh} inhalt={baustein} onfertig={() => (richtet = false)} />
    {:else}
    <div class="blatt">
      <div class="immer">
        {@render baustein("grundwerte")}
        <Bogenblock titel="Kampfwerte">{@render kampfwerte()}{@render zusatz()}</Bogenblock>
        {@render baustein("schutz")}
      </div>
      <div class="rechts">
        {#if wie.ansicht === "reiter"}
          <!-- svelte-ignore a11y_interactive_supports_focus -->
          <div class="reiter" role="tablist" aria-label="Teile des Bogens" onkeydown={reitertaste}>
            {#each REITER as x (x.id)}<button type="button" role="tab" data-reiter={x.id} aria-selected={reiter === x.id} tabindex={reiter === x.id ? 0 : -1} onclick={() => geh(x.id)}>{x.titel}{#if x.id === "ordner" && neues}<span class="neupunkt" title="Etwas Neues"><span class="unsichtbar">, etwas Neues</span></span>{/if}</button>{/each}
          </div>
        {/if}
        <div class="bloecke {wie.ansicht === 'alles' ? 'dicht' : wie.ansicht === 'frueher' ? '' : reiter}">
          {#each gruppen as g, i (i)}
          <div class="gruppe">
          {#each g as block (block)}
            <div class="fach {block}">
              <Bogenblock titel={TITEL[block]} rollt={block !== "kampf" && wie.ansicht !== "frueher"}>
                {@render blockinhalt(block, wie.ansicht === "alles")}
              </Bogenblock>
            </div>
          {/each}
          </div>
          {/each}
        </div>
      </div>
    </div>
    {/if}
    {#if sucht}<Kachelwahl {blatt} onschliessen={() => (sucht = false)} />{/if}
    {#if benennt}
      <Fenster titel="Kachel umbenennen" onschliessen={() => (benennt = null)}>
        <form id="kachelname" data-zuerst onsubmit={async (e) => { e.preventDefault(); const { id: s, titel } = benennt!; if (titel.trim() && (await blatt.aendere((x) => aendereSeite(x, s, { titel: titel.trim() }), "Kachel umbenannt"))) benennt = null; }}><Textfeld beschriftung="Name" bind:wert={benennt.titel} maxlength={60} /></form>
        {#snippet fuss()}<Knopf art="haupt" type="submit" form="kachelname" disabled={!benennt?.titel.trim()}>Speichern</Knopf><Knopf art="still" onclick={() => (benennt = null)}>Abbrechen</Knopf>{/snippet}
      </Fenster>
    {/if}
    {#if fensterart === "aufstieg"}<Aufstiegsfenster {blatt} onschliessen={() => (fensterart = null)} />
    {:else if fensterart === "vonhand"}<VonHand {blatt} onschliessen={() => (fensterart = null)} />
    {:else if fensterart === "excel"}<Excelabgleich {blatt} onschliessen={() => (fensterart = null)} />
    {:else if fensterart === "aufnull"}<AufNull {blatt} onschliessen={() => (fensterart = null)} />
    {:else if fensterart === "ausgeschaltet"}<Ausgeschaltet {blatt} onschliessen={() => (fensterart = null)} />
    {:else if fensterart === "regeln"}<Spielregeln onschliessen={() => (fensterart = null)} />
    {:else if fensterart === "pruefen"}
      <Fenster breit titel="Bogen prüfen" onschliessen={() => (fensterart = null)}><Pruefbericht sofort bogen={b} onschritt={zumAssistenten} /></Fenster>
    {/if}
    {#if fenster}<Herkunftsfenster {blatt} ziel={fenster.ziel} altziel={gezeigt ?? ""} wert={fenster.wert} onschliessen={() => (gezeigt = null)} />{/if}
  {/if}
  <Wertblick />
</div>

<style>
  /* Auf einem großen Fenster passt der Bogen genau hinein, und nur einzelne
     Listen rollen für sich. Auf einem kleinen rollt die Seite. */
  .bogen {
    position: relative;
    container: blatt / inline-size;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-1) var(--abstand-3) var(--abstand-3);
    border: var(--rahmen) solid var(--bogen-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-grundbild) center top / 900px auto var(--bogen-grund);
  }
  h1,
  p {
    margin: 0;
  }
  h1 {
    font-family: var(--bogen-schrift-titel);
    font-size: 3em;
    font-weight: 400;
    line-height: 1;
    overflow-wrap: anywhere;
  }
  /* Bild, Name, Level und Klassen sind das Erste, was man sieht (0.6.22). */
  .kopf {
    display: grid;
    grid-template-columns: auto minmax(12em, 1fr) fit-content(62%);
    align-items: center;
    gap: var(--abstand-2) var(--abstand-5);
  }
  .bildknopf {
    grid-row: 1 / 3;
    width: 7.6em;
    padding: 0;
    border: 0;
    background: none;
    cursor: pointer;
  }
  .bildknopf :global(.bildnis span) {
    font-size: 2em;
  }
  .wer {
    grid-column: 2;
    align-self: end;
    min-width: 0;
  }
  .wer p {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0 var(--abstand-4);
    margin-top: var(--abstand-2);
    font-size: 1.3em;
  }
  .stufe {
    color: var(--akzent-text);
    font-family: var(--bogen-schrift-titel);
    font-size: 1.35em;
    font-weight: 400;
    white-space: nowrap;
  }
  .vorraete,
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .knoepfe {
    grid-column: 2 / 4;
    align-self: start;
    gap: var(--abstand-1);
  }
  .knoepfe :global(.knopf) {
    padding: 0 var(--abstand-3);
  }
  .ehrentitel {
    margin-left: 0.6em;
    color: var(--akzent-text);
    font-family: var(--schrift-foliant);
    font-size: 0.55em;
    font-style: italic;
  }
  .ruhe {
    padding: 0;
    border: 0;
    background: none;
    color: var(--text-leise);
    font: inherit;
    font-size: var(--text-klein);
    text-decoration: underline dotted;
    text-underline-offset: 3px;
    cursor: pointer;
  }
  .offen {
    padding: var(--abstand-1) var(--abstand-3);
    border: var(--rahmen) dashed var(--bogen-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .offen ul {
    max-height: 9em;
    margin: 0;
    overflow-y: auto;
  }
  summary {
    cursor: pointer;
  }
  .blatt {
    display: grid;
    grid-template-columns: 24em minmax(0, 1fr);
    gap: var(--abstand-2);
  }
  .immer,
  .rechts {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    min-width: 0;
    min-height: 0;
  }
  .reiter {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
  }
  .reiter button {
    min-height: calc(var(--ziel) + 4px);
    padding: 0 var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-bottom: 3px solid transparent;
    border-radius: var(--ecke-1) var(--ecke-1) 0 0;
    background: var(--bogen-feld);
    color: inherit;
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .reiter button[aria-selected="true"] {
    border-color: var(--bogen-linie);
    border-bottom-color: var(--bogen-siegel);
    background: var(--flaeche-1);
  }
  .neupunkt {
    display: inline-block;
    width: 0.6em;
    height: 0.6em;
    margin-left: var(--abstand-2);
    border-radius: 50%;
    background: var(--bogen-siegel);
  }
  .bloecke {
    display: grid;
    gap: var(--abstand-2);
    flex: 1;
    min-height: 0;
  }
  .fach {
    display: grid;
    min-width: 0;
    min-height: 0;
  }
  .kacheln {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 24em), 1fr));
    align-items: start;
    gap: var(--abstand-2);
    margin-bottom: var(--abstand-2);
  }
  .vorraete.hochkant {
    flex-direction: column;
    align-items: stretch;
  }
  .zauber,
  .hintergrund {
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 24em), 1fr));
  }
  .zeilen {
    margin: var(--abstand-2) 0 0;
    padding: 0;
    list-style: none;
  }
  .zeilen li {
    border-top: var(--rahmen) solid var(--rand);
  }
  .zeilen button {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--abstand-2);
    width: 100%;
    min-height: calc(var(--ziel) - 3px);
    padding: 0 var(--abstand-1);
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .zeilen button:hover {
    background: color-mix(in oklab, var(--bogen-messing-hell) 16%, transparent);
  }
  .zeilen strong {
    white-space: nowrap;
  }
  .schildzeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1) var(--abstand-2);
  }
  .merkmale {
    padding: var(--abstand-1);
    border-top: var(--rahmen) solid var(--rand);
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .eintrag {
    padding: var(--abstand-1) 0;
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .eintrag .kurz {
    display: block;
    font-size: var(--text-klein);
    color: var(--text-leise);
    white-space: pre-line;
  }
  .eintrag[open] .kurz {
    display: none;
  }
  @container blatt (min-width: 82rem) {
    .dicht {
      grid-template-columns: 33em minmax(0, 1.5fr) minmax(0, 1fr);
      grid-template-rows: repeat(4, minmax(0, 1fr));
    }
    .dicht .proben {
      grid-row: 1 / -1;
    }
    .dicht .kampf {
      grid-area: 1 / 2 / -1 / 3;
    }
  }
  /* Wie in den alten Bögen: Werte oben, Proben darunter, Zauber und Inventar
     rechts daneben. Nichts rollt für sich, nur die Seite. */
  .gruppe {
    display: contents;
  }
  @container blatt (min-width: 70rem) {
    .frueher .blatt {
      grid-template-columns: minmax(0, 2.2fr) minmax(0, 1fr);
      grid-template-rows: auto 1fr;
    }
    .frueher :is(.rechts, .bloecke) {
      display: contents;
    }
    .frueher .immer {
      display: grid;
      grid-template-columns: minmax(0, 1fr) minmax(0, 2fr);
      grid-template-rows: auto 1fr;
    }
    .frueher .immer > :global(:nth-child(2)) {
      grid-area: 1 / 2 / 3 / 3;
    }
    .frueher .gruppe {
      display: grid;
      align-content: start;
      gap: var(--abstand-2);
      min-width: 0;
    }
    .frueher .gruppe:first-child {
      grid-area: 2 / 1;
      grid-template-columns: minmax(0, 2fr) minmax(0, 1fr);
    }
    .frueher .gruppe + .gruppe {
      grid-area: 1 / 2 / 3 / 3;
    }
    .frueher .proben {
      grid-column: 1 / -1;
    }
    .frueher .zauber {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  @media (min-width: 82rem) and (min-height: 44rem) {
    .bogen:not(.gross, .frueher, .eigen) {
      flex: 1;
      min-height: 0;
    }
    .bogen:not(.gross, .frueher, .eigen) .blatt {
      flex: 1;
      grid-template-rows: minmax(0, 1fr);
      min-height: 0;
    }
    .bogen:not(.gross, .frueher, .eigen) .immer {
      overflow-y: auto;
    }
    .bogen:not(.gross, .frueher, .eigen) .immer > :global(*) {
      flex: none;
    }
    .bogen:not(.gross, .frueher, .eigen) .bloecke {
      grid-auto-rows: minmax(0, 1fr);
    }
  }
  @container blatt (max-width: 52rem) {
    .blatt.blatt {
      grid-template-columns: minmax(0, 1fr);
    }
    .kopf {
      grid-template-columns: auto minmax(0, 1fr);
    }
    .bildknopf {
      grid-row: 1;
      width: 6em;
    }
    .wer {
      align-self: center;
    }
    h1 {
      font-size: 2.2em;
    }
    .kopf > .vorraete,
    .knoepfe {
      grid-column: 1 / 3;
    }
  }
</style>
