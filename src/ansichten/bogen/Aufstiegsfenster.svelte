<script lang="ts">
  // Ein Level aufsteigen (0.6.3): alles, was es dabei auszusuchen gibt, auf
  // einer Seite, und daneben, was von selbst dazukommt. Gesperrt ist nichts,
  // gespeichert wird erst mit dem letzten Knopf.
  import { untrack } from "svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { eigeneZeile, hoechstesLevel, leereWahl, letztesLevel, steigeAb, steigeAuf, type Aufstiegswahl } from "../../lib/aufstieg";
  import { doppeltFrei, erlaubtAus, freiname, gewaehlt, grenzensatz, grenzeVoll, neueZeile, probenzeile, prozent, verdraengt, vertraegtSich, waehlbareKampfkuenste, waehlbareSkills, wahltitel, wuerfle, zurWahl } from "../../lib/bogen";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { fehlertext, rechneAufstieg, type Aufstiegsangebot, type Rechnung, type Regeleintrag } from "../../lib/kern";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { regelnFuer } from "../../lib/kampagne";
  import { kampagnen } from "../../lib/kampagnen.svelte";
  import { aktionsart, gruppenname, liesZahl, nameVon, wirkungssatz } from "../../lib/regelwerk";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Auswahlschau from "./Auswahlschau.svelte";
  import Fenster from "./Fenster.svelte";
  import Punktzahl from "./Punktzahl.svelte";
  import Wurffeld from "./Wurffeld.svelte";

  let { blatt, onschliessen }: { blatt: Bogenblatt; onschliessen: () => void } = $props();
  const b = $derived(blatt.bogen!);
  $effect(() => kampagnen.oeffne());
  /** Was in seiner Kampagne gilt (0.6.8). */
  const regeln = $derived(regelnFuer(buch.eintraege, b.art === "baukasten" ? null : kampagnen.regeln(b.kampagnen)));
  const level = untrack(() => hoechstesLevel(blatt.bogen!)) + 1;
  const LETZTES_LEVEL = $derived(letztesLevel(regeln));
  const fertigEnde = $derived(level > LETZTES_LEVEL);
  /** Bis wohin die Spielleitung in dieser Kampagne freigegeben hat (0.6.12). */
  const grenze = $derived(b.art === "baukasten" ? 0 : (kampagnen.regeln(b.kampagnen)?.levelBis ?? 0));
  /** Wonach dieser Charakter rechnet (0.6.12): Ohne Platz in einer Kampagne sind es die Grundregeln. */
  const wonach = $derived.by(() => {
    const k = b.art === "baukasten" ? null : kampagnen.regeln(b.kampagnen);
    if (!k) return "Dieser Charakter hat keinen Platz in einer Kampagne. Er rechnet nach den Grundregeln.";
    return k.schicht.length ? `Rechnet nach den eigenen Regeln der Kampagne „${k.name || "Ohne Namen"}“.` : `Die Kampagne „${k.name || "Ohne Namen"}“ hat keine eigenen Regeln. Er rechnet nach den Grundregeln.`;
  });
  const z = holeZustand();
  const gesperrt = $derived(grenze > 0 && level > grenze && !z.darfRegeln);
  let w = $state<Aufstiegswahl>(leereWahl());
  /** Je Angebot, was an welcher Stelle gewählt ist. */
  let stellen = $state<Record<string, string[]>>({});
  let buffs = $state<{ id: string; name: string; text: string; ziel: string; zahl: string; zahlId: string }[]>([]);
  let wurf = $state("");
  /** Würfe, die es bei jedem Aufstieg dazugibt (0.6.21). */
  let levelwuerfe = $state<Record<string, number | null>>({});
  let stand = $state.raw<{ angebot: Aufstiegsangebot; rechnung: Rechnung } | null>(null);
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);

  const NEU = ["skill", "kampfkunst", "geuebt", "element"];
  const VORSATZ: Record<string, string> = { punkte: "wahlpunkte:" };
  const schluessel = (x: { id: string; nur: string[] }) => [x.id, ...x.nur].join("|");
  const fertig = $derived.by<Aufstiegswahl>(() => {
    const aus: Aufstiegswahl = { ...$state.snapshot(w), bonuswurf: wurf.trim() ? Math.round(Number(wurf)) || null : null, frei: [], neu: w.neu.filter((n) => n.art === "nebenunterklasse"), tausch: [], eigene: [], zahlen: [], wuerfe: Object.entries(levelwuerfe).flatMap(([wofuer, n]) => (n === null ? [] : [{ wofuer, ergebnis: n }])) };
    for (const x of stand?.angebot.wahlen ?? []) {
      const da = (stellen[schluessel(x)] ?? []).filter(Boolean);
      if (NEU.includes(x.id) || x.id.startsWith("nebenunterklasse")) aus.neu.push(...da.map((v) => ({ art: x.id, vorlage: v })));
      else if (x.id.endsWith("tausch")) for (const t of da) {
        const [weg, vorlage] = t.split("|");
        if (weg && vorlage) aus.tausch.push({ art: x.id.replace(/tausch$/, ""), weg, vorlage });
      }
      else if (x.id !== "buff") aus.frei.push(...da.map((v) => (VORSATZ[x.id] ?? `${x.id}:`) + v));
    }
    for (const f of buffs) {
      if (!f.name.trim()) continue;
      aus.eigene.push({ ...eigeneZeile("buff"), id: f.id, name: f.name.trim(), text: f.text.trim() });
      const n = liesZahl(f.zahl);
      if (f.ziel && n !== null) aus.zahlen.push({ id: f.zahlId, ziel: f.ziel, art: "plus", wert: n, grund: f.name.trim(), von: "spielleitung", seit_level: level });
    }
    // Was mit der Nebenklasse nicht mehr gilt, samt dem, was es gegeben hat (0.6.11).
    aus.entfaellt = weicht.map((v) => v.wahl.id);
    aus.genommen = weicht.flatMap((v) => v.gab.flatMap((g) => Array.from({ length: g.anzahl }, (_, i) => faellt[`${v.wahl.id}|${g.was}|${i}`] ?? (kandidaten(g.was).length === g.anzahl ? kandidaten(g.was)[i] : "")))).filter(Boolean);
    return aus;
  });
  const danach = $derived(steigeAuf(b, level, fertig));

  let runde = 0;
  // Die Antwort des Kerns baut `fertig` neu. Gefragt wird nur, wenn sich dabei
  // etwas ändert, sonst fragte das Fenster ohne Ende (0.6.22).
  const frage = $derived(JSON.stringify(fertig));
  $effect(() => {
    void [frage, b];
    const bogen = untrack(() => danach);
    const ich = ++runde;
    rechneAufstieg($state.snapshot(bogen) as typeof bogen, level).then(
      (s) => ich === runde && ([stand, fehler] = [s, null]),
      (e) => ich === runde && (fehler = fehlertext(e)),
    );
  });
  $effect(() => {
    const n = stand?.angebot.wahlen.filter((x) => x.id === "buff").reduce((s, x) => s + x.anzahl, 0) ?? 0;
    untrack(() => {
      while (buffs.length < n) buffs.push({ id: neueZeile(), name: "", text: "", ziel: "", zahl: "", zahlId: neueZeile() });
    });
  });

  /** „Alle verfügbaren ansehen“ (0.6.22): dieselben Einträge wie in der Auswahl daneben. */
  let schau = $state<{ titel: string; art: string; da: string; frei: string[]; ids: string[]; nimm: (id: string) => void } | null>(null);
  const SCHAU = ["skill", "kampfkunst"];
  const schaukarten = $derived((schau?.ids ?? []).flatMap((id) => {
    const e = buch.finde(id);
    return e && schau ? [{ e, grund: schau.frei.includes(id) ? null : grenzeVoll(stand?.rechnung, schau.art, e, schau.frei.map((x) => buch.finde(x))) }] : [];
  }));
  const setze = (k: string, i: number, v: string) => {
    const liste = [...(stellen[k] ?? [])];
    liste[i] = v;
    stellen = { ...stellen, [k]: Array.from(liste, (x) => x ?? "") };
  };
  const mitText = (e: Regeleintrag) => ({ wert: e.id, anzeige: [e.name, e.gruppe && gruppenname(e.gruppe, buch.finde)].filter(Boolean).join(" · ") });
  /** Eine Wahl kann auf bestimmte Einträge oder eine Gruppe beschränkt sein (0.6.19). */
  const moeglich = (x: Aufstiegsangebot["wahlen"][number]): Regeleintrag[] => {
    // Bei fremden Kampfkünsten sagt der Kern, welche es sind (0.6.21). Die gewählten fehlen dort.
    if (x.id === "kampfkunst" && x.nur.length) return [...new Set([...(stellen[schluessel(x)] ?? []), ...(x.eintraege ?? [])])].flatMap((id) => regeln.find((e) => e.id === id) ?? []);
    return alle(x).filter((e) => erlaubtAus(x.nur, e));
  };
  /** Zu viele von einer Art: Der Eintrag bleibt zu sehen, lässt sich aber nicht wählen (0.6.21). */
  const mitGrenze = (art: string, frei: string[]) => (m: { wert: string; anzeige: string }) => {
    const e = buch.finde(m.wert);
    const grund = e && !frei.includes(m.wert) ? grenzeVoll(stand?.rechnung, art, e, frei.map((id) => buch.finde(id))) : null;
    return grund ? { ...m, anzeige: `${m.anzeige} (${grund})`, zu: true } : m;
  };
  function alle(x: Aufstiegsangebot["wahlen"][number]): Regeleintrag[] {
    if (x.id === "skill") return waehlbareSkills(regeln, b, level).filter((e) => !gewaehlt(b, "skill").includes(e.id));
    if (x.id === "kampfkunst") return waehlbareKampfkuenste(regeln, danach).filter((e) => !gewaehlt(b, "kampfkunst").includes(e.id));
    if (x.id === "geuebt") return zurWahl(regeln, "waffe").filter((e) => !gewaehlt(b, "geuebt").includes(e.id));
    if (x.id === "element") return regeln.filter((e) => e.liste === "element");
    // Eine weitere Klasse aus der Leveltabelle der Kampagne (0.6.12): jede, die er noch nicht hat.
    if (x.id.startsWith("nebenunterklasse")) return zurWahl(regeln, "unterklasse").filter((u) => !u.bezug?.some((k) => meineKlassen.has(k)) && vertraegtSich(b, u, buch.finde));
    // Der Bonus eines Klassenpaars: nur Paare seiner eigenen Klassen, jeden einmal.
    if (x.id === "kombination1" || x.id === "kombination2") {
      const schon = new Set((b.aufstiege ?? []).flatMap((s) => s.gewaehlt ?? []).filter((g) => g.startsWith(`${x.id}:`)).map((g) => g.slice(x.id.length + 1)));
      return regeln.filter((e) => e.liste === "kombination" && e.bezug?.length === 2 && e.bezug.every((k) => meineKlassen.has(k)) && !schon.has(e.id));
    }
    if (x.id === "vorteil") return regeln.filter((e) => e.liste === "probe");
    if (x.id === "punkte") return regeln.filter((e) => e.liste === "probengruppe");
    if (x.id === "kampfwert") return regeln.filter((e) => e.liste === "wert" && e.gruppe === "kampfwert");
    return regeln.filter((e) => e.liste === "grundwert");
  }
  /** Alle Klassen des Charakters, auch die weiteren einer Kampagne. */
  const meineKlassen = $derived(new Set((b.wahl ?? []).filter((z) => /^(neben)?(unter)?klasse\d?$/.test(z.art ?? "")).flatMap((z) => { const e = buch.finde(z.vorlage ?? ""); return e?.liste === "klasse" ? [e.id] : (e?.bezug ?? []); })));
  const tauschbar = (id: string) => (b.wahl ?? []).filter((z) => z.art === id.replace(/tausch$/, "") && !z.entfallen);
  /** Wogegen getauscht werden kann. Was doppelt sein darf, steht noch einmal dabei (0.6.11). */
  function gegen(id: string, weg: string): { wert: string; anzeige: string }[] {
    const art = id.replace(/tausch$/, "");
    const neu = moeglich({ id: art, anzahl: 1, nur: [] }).map(mitText);
    const zwei = doppeltFrei(regeln, danach, art);
    const geht = b.wahl?.find((z) => z.id === weg)?.vorlage;
    // Was gerade an dieser Stelle gewählt ist, zählt in `danach` schon mit.
    const hier = (stellen[id] ?? []).some((t) => t.startsWith(`${weg}|`) && gewaehlt(b, art).includes(t.split("|")[1]));
    const noch = zwei.frei + (hier ? 1 : 0);
    const nochmal = noch > 0 ? regeln.filter((e) => e.liste === art && e.id !== geht && gewaehlt(b, art).includes(e.id) && zwei.darf(e)) : [];
    return [...neu, ...nochmal.map((e) => ({ wert: e.id, anzeige: `${e.name} · ein zweites Mal` }))];
  }

  // Die Nebenklasse hält denselben Wert fest wie eine Eigenschaft: Die gilt dann nicht mehr (0.6.11).
  const weicht = $derived(verdraengt(regeln, b, w.neu.find((n) => n.art === "nebenunterklasse")?.vorlage ?? ""));
  let faellt = $state<Record<string, string>>({});
  /** Was aus früheren Leveln herausfallen kann, als `<Level>:<Wahl>`. */
  const kandidaten = (was: string) => (b.aufstiege ?? []).flatMap((x) => (x.gewaehlt ?? []).filter((g) => g.startsWith(`${was}:`)).map((g) => `${x.level ?? 0}:${g}`));
  const kandidatentext = (k: string) => `${freiname(k.slice(k.indexOf(":") + 1), buch.finde)}${k.startsWith("0:") ? "" : `, Level ${k.slice(0, k.indexOf(":"))}`}`;

  const gruppen = $derived(regeln.filter((e) => e.liste === "probengruppe"));
  const freiIn = (g: string) => {
    const x = stand?.rechnung.budgets.find((y) => y.id === g);
    return x ? x.hat - x.ausgegeben : 0;
  };
  const probenIn = (g: string) => stand?.rechnung.proben.filter((p) => p.gruppe === g) ?? [];
  /** Jede Gruppe, in der es etwas zu verteilen gibt: auch die Punkte der Klasse für eine andere Gruppe (0.6.11).
      Die gerade gewählte steht zuoberst (0.6.18). */
  const punktgruppen = $derived(gruppen.filter((g) => g.id === w.gruppe || freiIn(g.id) !== 0 || probenIn(g.id).some((p) => w.punkte[p.id])).sort((x, y) => Number(y.id === w.gruppe) - Number(x.id === w.gruppe)));
  /** Wechselt die Gruppe der Levelpunkte. Nur was in der alten verteilt war, ist weg. */
  function waehleGruppe(id: string) {
    const alt = new Set(probenIn(w.gruppe).map((p) => p.id));
    [w.gruppe, w.punkte] = [id, Object.fromEntries(Object.entries(w.punkte).filter(([k]) => !alt.has(k)))];
  }
  const setzePunkt = (id: string, n: number) => (w.punkte = { ...w.punkte, [id]: Math.max(0, n) });
  const punkt = (id: string, n: number) => setzePunkt(id, (w.punkte[id] ?? 0) + n);
  const klassen = $derived(regeln.filter((e) => e.liste === "klasse").map((k) => ({ k, unter: zurWahl(regeln, "unterklasse").filter((u) => u.bezug?.includes(k.id) && !gewaehlt(b, "unterklasse").includes(u.id) && vertraegtSich(b, u, buch.finde)) })).filter((x) => x.unter.length));
  const neben = $derived(w.neu.find((n) => n.art === "nebenunterklasse")?.vorlage ?? "");

  const a = $derived(stand?.angebot);
  // Bei Proben genügt, wie oft sie nun gelingen: der letzte Teil der Zeile.
  const probennamen = $derived(new Set(stand?.rechnung.proben.map((p) => p.name)));
  const andere = $derived(a?.neues.filter((n) => !probennamen.has(n.name)) ?? []);
  const probenneu = $derived((a?.neues.filter((n) => probennamen.has(n.name)) ?? []).map((n) => ({ name: n.name, vorher: n.vorher.split(", ").at(-1), nachher: n.nachher.split(", ").at(-1) })));
  const offen = $derived.by(() => {
    if (!a) return [];
    const aus: string[] = [];
    if (a.zuwachs.length && !w.zuwachs) aus.push(a.zuwachs.map((x) => x.name).join(" oder "));
    if (a.sonder.length && !w.bonus) aus.push("Sonderzuwachs");
    else if (a.sonder.length && fertig.bonuswurf === null) aus.push("Wurf für den Sonderzuwachs");
    for (const x of a.wuerfe ?? []) if ((levelwuerfe[x.wofuer] ?? null) === null) aus.push(`Wurf für ${x.name}`);
    if (a.punkte && !w.gruppe) aus.push("Probengruppe");
    for (const g of punktgruppen) if (freiIn(g.id) > 0) aus.push(`${freiIn(g.id)} ${freiIn(g.id) === 1 ? "Punkt" : "Punkte"} für ${punktgruppen.length > 1 ? g.name : "Proben"}`);
    if (weicht.some((v) => v.gab.some((g) => kandidaten(g.was).length > g.anzahl && !Array.from({ length: g.anzahl }, (_, i) => faellt[`${v.wahl.id}|${g.was}|${i}`]).every(Boolean)))) aus.push("Punkt, der wegfällt");
    for (const x of a.wahlen) {
      if (x.id.endsWith("tausch")) continue;
      const da = x.id === "buff" ? fertig.eigene.length : (stellen[schluessel(x)] ?? []).filter(Boolean).length;
      if (da < x.anzahl) aus.push(wahltitel(x.id));
    }
    if (a.nebenklasse && !neben) aus.push("Nebenklasse");
    return aus;
  });

  async function steige() {
    laeuft = true;
    const wahl = $state.snapshot(fertig) as Aufstiegswahl;
    if (await blatt.aendere((x) => steigeAuf(x, level, wahl), `Aufstieg auf Level ${level}`)) onschliessen();
    else fehler = blatt.fehler;
    laeuft = false;
  }
  const zurueck = async () => (await blatt.aendere(steigeAb, `Level ${level - 1} zurückgenommen`)) && onschliessen();
</script>

{#snippet neu(n: { name: string; vorher?: string; nachher?: string })}
  <li><span>{n.name}</span><span><span class="leise">{n.vorher || "nichts"} auf</span> <strong>{n.nachher || "nichts"}</strong></span></li>
{/snippet}

<Fenster breit fest={!fertigEnde} titel={fertigEnde ? `Level ${level - 1}` : `Aufstieg auf Level ${level}`} {onschliessen}>
  {#if fertigEnde}<p>Weiter geht es nicht: Level {LETZTES_LEVEL} ist das letzte.</p>{/if}
  <p class="wonach">{wonach}</p>
  {#if !fertigEnde && grenze > 0 && level > grenze}
    <Hinweis art="warnung" ruhig>{z.darfRegeln ? `In dieser Kampagne ist bisher Level ${grenze} freigegeben. Du kannst trotzdem aufsteigen lassen.` : `Die Spielleitung hat in dieser Kampagne bisher Level ${grenze} freigegeben. Level ${level} geht noch nicht.`}</Hinweis>
  {/if}
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#if fertigEnde}
    <!-- nichts mehr zu wählen -->
  {:else if !a || !stand}
    {#if !fehler}<p class="leise">Rechnet …</p>{/if}
  {:else}
    {#if a.text}<p class="leise">{a.text}</p>{/if}
    <div class="spalten">
      <div class="wahl">
        {#if a.fest?.length}<p>Kommt von selbst dazu: {a.fest.map((x) => `${x.zahl} ${x.name}`).join(" und ")}.</p>{/if}
        {#if a.zuwachs.length}
          <fieldset>
            <legend>Zuwachs: eines davon</legend>
            {#each a.zuwachs as x (x.id)}<label class="knopf"><input type="radio" name="zuwachs" value={x.id} bind:group={w.zuwachs} /> {x.zahl} {x.name}</label>{/each}
          </fieldset>
        {/if}
        {#if a.sonder.length}
          <fieldset>
            <legend>Sonderzuwachs: eines davon, dazu ein Wurf</legend>
            {#each a.sonder as x (x.id)}<label class="knopf"><input type="radio" name="bonus" value={x.id} bind:group={w.bonus} /> {x.zahl} + 1W{a.seiten} {x.name}</label>{/each}
            <span class="wurf"><Textfeld beschriftung={`Wurf (1W${a.seiten})`} type="number" min="1" max={a.seiten} bind:wert={() => wurf, (x) => (wurf = String(x ?? ""))} /><Knopf onclick={() => (wurf = String(wuerfle(a.seiten)))}>Würfeln</Knopf></span>
          </fieldset>
        {/if}
        {#each a.wuerfe ?? [] as x (x.wofuer)}
          <fieldset>
            <legend>{x.name}: {x.anzahl}W{x.seiten} dazu ({x.quelle})</legend>
            <Wurffeld anzahl={x.anzahl} seiten={x.seiten} wert={levelwuerfe[x.wofuer] ?? null} onwurf={(n) => (levelwuerfe = { ...levelwuerfe, [x.wofuer]: n })} />
          </fieldset>
        {/each}
        {#each a.wahlen as x (schluessel(x))}
          {#if x.id === "buff"}
            {#each buffs as f, i (f.id)}
              <fieldset class="buff">
                <legend>Eigener Buff{buffs.length > 1 ? ` ${i + 1}` : ""}</legend>
                <Textfeld beschriftung="Name" bind:wert={f.name} maxlength={120} />
                <Textfeld beschriftung="Was er bewirkt" bind:wert={f.text} />
                <Auswahl nebenbei beschriftung="Ändert eine Zahl (freiwillig)" bind:wert={f.ziel} moeglichkeiten={[{ wert: "", anzeige: "Nein" }, ...regeln.filter((e) => ["grundwert", "vorrat", "wert"].includes(e.liste) && !e.id.startsWith("regeneration")).map((e) => ({ wert: e.id, anzeige: e.name }))]} />
                {#if f.ziel}<Textfeld beschriftung="um wie viel" bind:wert={f.zahl} inputmode="text" placeholder="2 oder -1" />{/if}
              </fieldset>
            {/each}
          {:else if x.id.endsWith("tausch")}
            <fieldset>
              <legend>{wahltitel(x.id)} (freiwillig)</legend>
              {#each { length: x.anzahl } as _, i (i)}
                {@const [weg = "", dafuer = ""] = (stellen[schluessel(x)]?.[i] ?? "").split("|")}
                <Auswahl nebenbei beschriftung="Weg" bind:wert={() => weg, (v) => setze(schluessel(x), i, `${v}|${dafuer}`)} moeglichkeiten={[{ wert: "", anzeige: "Nichts tauschen" }, ...tauschbar(x.id).map((t) => ({ wert: t.id, anzeige: t.name || nameVon(t.vorlage, buch.finde) }))]} />
                {#if weg}<Auswahl nebenbei beschriftung="Dafür" bind:wert={() => dafuer, (v) => setze(schluessel(x), i, `${weg}|${v}`)} moeglichkeiten={[{ wert: "", anzeige: "Aussuchen …" }, ...gegen(x.id, weg).map(mitGrenze(x.id.replace(/tausch$/, ""), [dafuer || (b.wahl?.find((z) => z.id === weg)?.vorlage ?? "")]))]} />{/if}
                {#if weg}<p class="dazu"><strong>Geht:</strong> {buch.finde(b.wahl?.find((z) => z.id === weg)?.vorlage ?? "")?.text}</p>{/if}
                {#if weg && SCHAU.includes(x.id.replace(/tausch$/, ""))}<Knopf onclick={() => (schau = { titel: `${wahltitel(x.id)}: alle verfügbaren`, art: x.id.replace(/tausch$/, ""), da: dafuer, frei: [dafuer || (b.wahl?.find((z) => z.id === weg)?.vorlage ?? "")], ids: gegen(x.id, weg).map((m) => m.wert), nimm: (id) => setze(schluessel(x), i, `${weg}|${id}`) })}>Alle verfügbaren ansehen</Knopf>{/if}
                {#if dafuer}<p class="dazu"><strong>Kommt:</strong> {buch.finde(dafuer)?.text}</p>{/if}
              {/each}
            </fieldset>
          {:else}
            <fieldset>
              <legend>{wahltitel(x.id)}{x.nur.length ? ` (nur ${x.nur.map((g) => gruppenname(g, buch.finde)).join(" oder ")})` : ""}</legend>
              {#each { length: x.anzahl } as _, i (i)}
                {@const da = stellen[schluessel(x)]?.[i] ?? ""}
                {@const e = da ? buch.finde(da) : undefined}
                <Auswahl nebenbei beschriftung={x.anzahl > 1 ? `${i + 1}. Wahl` : "Deine Wahl"} bind:wert={() => da, (v) => setze(schluessel(x), i, v)} moeglichkeiten={[{ wert: "", anzeige: "Aussuchen …" }, ...moeglich(x).filter((m) => !NEU.includes(x.id) || m.id === da || !(stellen[schluessel(x)] ?? []).includes(m.id)).map(mitText).map(mitGrenze(x.id, da ? [da] : []))]} />
                {#if SCHAU.includes(x.id)}<Knopf onclick={() => (schau = { titel: `${wahltitel(x.id)}: alle verfügbaren`, art: x.id, da, frei: da ? [da] : [], ids: moeglich(x).filter((m) => m.id === da || !(stellen[schluessel(x)] ?? []).includes(m.id)).map((m) => m.id), nimm: (id) => setze(schluessel(x), i, id) })}>Alle verfügbaren ansehen</Knopf>{/if}
                {#if e && NEU.includes(x.id)}<p class="dazu">{[e.aktionsarten?.map(aktionsart).join(", "), e.text || e.wirkungen?.map((y) => wirkungssatz(y, buch.finde)).join(", ")].filter(Boolean).join(": ")}</p>{/if}
              {/each}
              {#if x.id === "skill" && grenzensatz(stand.rechnung, "skill")}<p class="dazu">{grenzensatz(stand.rechnung, "skill")}</p>{/if}
              {#if x.id === "kampfkunst"}<p class="dazu">Eine selbst erfundene trägst du danach auf dem Bogen unter „Zauber und Inventar“ ein.</p>{/if}
            </fieldset>
          {/if}
        {/each}
        {#if a.nebenklasse}
          <fieldset>
            <legend>Nebenklasse</legend>
            <label class="auswahl"><span>Deine zweite Klasse</span>
              <select value={neben} onchange={(e) => (w.neu = e.currentTarget.value ? [{ art: "nebenunterklasse", vorlage: e.currentTarget.value }] : [])}>
                <option value="">Aussuchen …</option>
                {#each klassen as { k, unter } (k.id)}<optgroup label={k.name}>{#each unter as u (u.id)}<option value={u.id}>{u.name}</option>{/each}</optgroup>{/each}
              </select>
            </label>
          </fieldset>
        {/if}
        {#each weicht as v (v.wahl.id)}
          <fieldset>
            <legend>„{v.eintrag.name}“ gilt nicht mehr</legend>
            <p class="dazu">Mit dieser Nebenklasse fällt „{v.eintrag.name}“ weg, samt dem, was es gegeben hat. Der Platz bleibt belegt, einen Ersatz gibt es nicht. Nimmst du das Level zurück, ist alles wieder da.</p>
            {#each v.gab as g (g.was)}
              {#each { length: g.anzahl } as _, i (i)}
                {#if kandidaten(g.was).length > g.anzahl}
                  {@const k = `${v.wahl.id}|${g.was}|${i}`}
                  <Auswahl nebenbei beschriftung="Was fällt weg?" bind:wert={() => faellt[k] ?? "", (x) => (faellt = { ...faellt, [k]: x })} moeglichkeiten={[{ wert: "", anzeige: "Aussuchen …" }, ...[...new Set(kandidaten(g.was))].map((x) => ({ wert: x, anzeige: kandidatentext(x) }))]} />
                {:else if kandidaten(g.was)[i]}
                  <p class="dazu">Fällt weg: {kandidatentext(kandidaten(g.was)[i])}</p>
                {/if}
              {/each}
            {/each}
          </fieldset>
        {/each}
        {#if a.punkte}
          <fieldset>
            <legend>{a.punkte} Punkte für Proben, alle in einer Gruppe</legend>
            {#if !w.gruppe}<p class="dazu">Ohne Gruppe gibt es die Punkte noch nicht. Du kannst sie später am Bogen nachholen.</p>{/if}
            {#each gruppen as g (g.id)}<label class="knopf"><input type="radio" name="gruppe" value={g.id} checked={w.gruppe === g.id} onchange={() => waehleGruppe(g.id)} /> {g.name}</label>{/each}
          </fieldset>
        {/if}
        {#each punktgruppen as g (g.id)}
          {@const frei = freiIn(g.id)}
          <fieldset>
            <legend>Proben: {g.name}</legend>
            {#if true}
              <p class="rest" class:zuviel={frei < 0} aria-live="polite">{frei < 0 ? `${-frei} zu viel verteilt` : `Noch ${frei} zu verteilen`}</p>
              <ul>
                {#each probenIn(g.id) as p (p.id)}
                  <li class:mehr={w.punkte[p.id]}>
                    <span>{p.name} <span class="leise">{probenzeile(p.werte, regeln)}{(stand.rechnung.preise[p.id]?.naechster ?? null) === null ? " · Höchstwert erreicht" : ""}</span></span>
                    <span class="leise">{prozent(p.chance)}</span>
                    <button type="button" aria-label={`${p.name}: einen Punkt weniger`} disabled={!w.punkte[p.id]} onclick={() => punkt(p.id, -1)}>−</button>
                    <Punktzahl name={p.name} zahl={p.punkte} punkte={w.punkte[p.id] ?? 0} preis={stand.rechnung.preise[p.id]} onpunkte={(n) => setzePunkt(p.id, n)} />
                    <button type="button" aria-label={`${p.name}: einen Punkt mehr`} disabled={(stand.rechnung.preise[p.id]?.naechster ?? null) === null} onclick={() => punkt(p.id, 1)}>+</button>
                  </li>
                {/each}
              </ul>
            {/if}
          </fieldset>
        {/each}
      </div>
      <aside aria-label="Was sich ändert">
        {#if a.gibt.length}
          <h3>Neu dabei</h3>
          <ul>{#each a.gibt as [name, text] (name)}<li class="block"><strong>{name}</strong> <span class="leise">{text}</span></li>{/each}</ul>
        {/if}
        <h3>Danach</h3>
        <ul>{#each andere as n (n.name)}{@render neu(n)}{:else}{#if !probenneu.length}<li class="leise">Noch ändert sich nichts.</li>{/if}{/each}</ul>
        {#if probenneu.length}
          <details>
            <summary>{probenneu.length === 1 ? "Eine Probe gelingt anders" : `${probenneu.length} Proben gelingen anders`}</summary>
            <ul>{#each probenneu as n (n.name)}{@render neu(n)}{/each}</ul>
          </details>
        {/if}
      </aside>
    </div>
  {/if}
  {#snippet fuss()}
    <!-- Eigener Platz, immer gleich hoch und immer da: So bleiben die Knöpfe darunter stehen (0.6.18). -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    {#if !fertigEnde}<p class="offen" role="status" tabindex={offen.length ? 0 : undefined}>{!a ? "" : offen.length ? `Noch offen: ${offen.join(", ")}` : "Alles gewählt."}</p>{/if}
    {#if !fertigEnde}<Knopf art="haupt" disabled={laeuft || !stand || gesperrt} onclick={steige}><span class="gleichbreit" data-breit="Trotzdem aufsteigen">{offen.length ? "Trotzdem aufsteigen" : "Aufsteigen"}</span></Knopf>{/if}
    <Knopf art="still" onclick={onschliessen}>Abbrechen</Knopf>
    {#if level > 1}<Knopf art="still" onclick={zurueck}>Level {level - 1} zurücknehmen</Knopf>{/if}
  {/snippet}
</Fenster>
{#if schau}
  <Auswahlschau titel={schau.titel} karten={schaukarten} gewaehlt={schau.da} onnimm={(id) => { schau?.nimm(id); schau = null; }} onschliessen={() => (schau = null)} />
{/if}

<style>
  .spalten {
    display: grid;
    grid-template-columns: minmax(0, 1.5fr) minmax(0, 1fr);
    gap: var(--abstand-5);
    align-items: start;
  }
  .wahl {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  fieldset {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2) var(--abstand-3);
    min-width: 0;
    margin: 0;
    padding: var(--abstand-2) var(--abstand-3) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  legend,
  h3 {
    font-size: 1em;
    font-weight: 700;
  }
  h3,
  p {
    margin: 0;
  }
  .knopf {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--bogen-linie, var(--rand));
    border-radius: var(--ecke-rund);
    background: var(--flaeche-0);
    cursor: pointer;
  }
  .wurf {
    display: flex;
    align-items: end;
    gap: var(--abstand-2);
  }
  .dazu,
  .rest {
    flex-basis: 100%;
  }
  .dazu {
    color: var(--text-leise);
    white-space: pre-line;
  }
  .rest {
    font-weight: 600;
  }
  .zuviel {
    color: var(--gefahr);
  }
  .auswahl {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  select {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
  }
  ul {
    flex-basis: 100%;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .wahl li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto var(--ziel) 2rem var(--ziel);
    align-items: center;
    gap: var(--abstand-1);
    border-top: var(--rahmen) solid var(--rand);
    text-align: left;
  }
  /* Bleibt beim Rollen stehen, damit man beim Verteilen sieht, was es bringt (0.6.18). */
  aside {
    position: sticky;
    top: 0;
    max-height: 100cqh;
    overflow: auto;
  }
  .offen {
    box-sizing: border-box;
    flex: 0 0 100%;
    height: 3.2em;
    overflow: auto;
    line-height: 1.5;
    color: var(--text-leise);
  }
  .gleichbreit {
    display: inline-grid;
    justify-items: center;
  }
  .gleichbreit::after {
    content: attr(data-breit);
    height: 0;
    overflow: hidden;
    visibility: hidden;
  }
  .mehr {
    background: color-mix(in oklab, var(--bogen-messing-hell) 20%, transparent);
  }
  li button {
    width: var(--ziel);
    height: var(--ziel);
    border: 0;
    border-radius: 50%;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  li button:disabled {
    opacity: 0.35;
  }
  aside li:not(.block) {
    display: flex;
    justify-content: space-between;
    gap: var(--abstand-2);
  }
  aside li {
    padding: 2px 0;
    border-top: var(--rahmen) solid var(--rand);
  }
  @media (max-width: 48rem) {
    .spalten {
      grid-template-columns: minmax(0, 1fr);
    }
    aside {
      position: static;
      max-height: none;
    }
  }
  .wonach {
    margin: 0;
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
</style>
