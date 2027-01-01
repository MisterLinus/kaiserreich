<script lang="ts">
  import Aktionsfilter from "../ansichten/regeln/Aktionsfilter.svelte";
  // Der Assistent (0.6.2): Schritt für Schritt zum ersten Charakter. Jeder
  // Schritt lässt sich überspringen und später ändern, nichts wird gesperrt,
  // und jede Wahl ist sofort gespeichert.
  import { tick, untrack } from "svelte";
  import Ausgeschaltet from "../ansichten/bogen/Ausgeschaltet.svelte";
  import Bildnis from "../ansichten/bogen/Bildnis.svelte";
  import { ausgeschaltete } from "../lib/aufnull";
  import Levelschau from "../ansichten/bogen/Levelschau.svelte";
  import Klassenwahl from "../ansichten/bogen/Klassenwahl.svelte";
  import Freiwahl from "../ansichten/bogen/Freiwahl.svelte";
  import Wunschwerte from "../ansichten/bogen/Wunschwerte.svelte";
  import Punktezeile from "../ansichten/bogen/Punktezeile.svelte";
  import Schreibfeld from "../ansichten/bogen/Schreibfeld.svelte";
  import Schutzwahl from "../ansichten/bogen/Schutzwahl.svelte";
  import Wahlliste from "../ansichten/bogen/Wahlliste.svelte";
  import Zauberliste from "../ansichten/bogen/Zauberliste.svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { aendertGrundwert, ausruestung, fehltDafuer, gewaehlt, grenzensatz, grenzeVoll, gruppensatz, klassenname, kurzwerte, merkeWurf, offenes, probenzeile, prozent, schalteWahl, selbstGewaehlt, vertraegtSich, SCHRITTE, schrittstaende, STANDWORT, seitentext, setzeAusruestung, setzePunkte, setzeSeitentext, setzeWahl, setzeWurf, startzeile, waehlbareKampfkuenste, waehlbareSkills, wertzeile, wozu, wuerfle, zurWahl, type Schrittkennung, erstes, wahlwort } from "../lib/bogen";
  import { bogenansicht as wie } from "../lib/bogenansicht.svelte";
  import { Bogenblatt } from "../lib/bogenblatt.svelte";
  import type { Regeleintrag } from "../lib/kern";
  import { regelbuch as buch } from "../lib/regelbuch.svelte";
  import { regelnFuer } from "../lib/kampagne";
  import { kampagnen } from "../lib/kampagnen.svelte";
  import { hatAktionsart, aktionsart, gruppenname, nameVon } from "../lib/regelwerk";
  import { blick } from "../lib/wertblick.svelte";
  import Wertblick from "../ansichten/bogen/Wertblick.svelte";
  import { bogenseite, CHARAKTERE } from "../lib/seiten";
  import { stilklasse } from "../lib/bogenstil";
  import { holeZustand } from "../lib/zustand.svelte";

  let { id, anfang = "" }: { id: string; anfang?: string } = $props();
  const z = holeZustand();
  const blatt = new Bogenblatt(untrack(() => id), (s) => z.verlauf?.merke(s));
  $effect(() => buch.oeffne());
  $effect(() => blatt.oeffne());
  $effect(() => kampagnen.oeffne());
  /** Was in seiner Kampagne gilt (0.6.8). Im Baukasten gilt alles. */
  const kampagne = $derived(blatt.bogen?.art === "baukasten" ? null : kampagnen.regeln(blatt.bogen?.kampagnen));
  const regeln = $derived(regelnFuer(buch.eintraege, kampagne));

  let schritt = $state<Schrittkennung>(untrack(() => SCHRITTE.find((s) => s.id === anfang)?.id ?? "volk"));
  const nummer = $derived(SCHRITTE.findIndex((s) => s.id === schritt));
  let kopf = $state<HTMLElement>();
  async function geheZu(s: Schrittkennung) {
    schritt = s;
    await tick();
    kopf?.focus();
    kopf?.scrollIntoView?.({ block: "nearest" });
  }

  /** Nach „Auf Null“ warten eigene Einträge darauf, wieder zu gelten (0.6.19). */
  const aus = $derived(blatt.bogen ? ausgeschaltete(blatt.bogen, blatt.rechnung, buch.finde) : []);
  let zeigtAus = $state(false);
  const weiter = () => (nummer < SCHRITTE.length - 1 ? void geheZu(SCHRITTE[nummer + 1].id) : z.flaeche.zeige(bogenseite(id)));

  const b = $derived(blatt.bogen);
  const r = $derived(blatt.rechnung);
  const fehlt = $derived(b && r ? offenes(b, r) : null);
  const eintraege = (liste: string, art = liste) => zurWahl(regeln, liste, b ? gewaehlt(b, art) : []);
  const eines = (art: string) => (e: Regeleintrag) => {
    const weg = b && gewaehlt(b, art).includes(e.id);
    void blatt.aendere((x) => setzeWahl(x, art, weg ? null : e.id), weg ? `„${e.name}“ zurückgenommen` : `„${e.name}“ gewählt`);
  };
  const mehrere = (art: string) => (e: Regeleintrag) => void blatt.aendere((x) => schalteWahl(x, art, e.id), `„${e.name}“ geändert`);
  const trage = (art: string) => (e: Regeleintrag) => {
    const weg = b && ausruestung(b, art)?.vorlage === e.id;
    void blatt.aendere((x) => setzeAusruestung(x, art, weg ? null : e.id, e.name, e), weg ? `„${e.name}“ abgelegt` : `„${e.name}“ angelegt`);
  };

  // Geübte Waffen gibt es nur so viele, wie die Regeln erlauben (0.6.4). Bei
  // einer springt die Wahl um wie beim Volk, bei mehreren ist erst eine abzuwählen.
  const geuebt = $derived(r?.wahlen.find((w) => w.id === "geuebt"));
  const geuebtvoll = $derived(!!geuebt && geuebt.hat > 0 && geuebt.ausgegeben >= geuebt.hat);
  const geuebtwahl = $derived(geuebt?.hat === 1 && geuebt.ausgegeben <= 1 ? eines("geuebt") : mehrere("geuebt"));
  /** Was dieser Charakter mit der Waffe würfelt, wie es später auf dem Bogen steht (0.6.4). */
  const attacke = (id: string, geuebte: boolean) => blatt.offen?.kampf.angriffe[id]?.[geuebte ? 0 : 1] ?? null;
  // Beim Ansehen einer Waffe steht rechts schon ihre Attacke (0.6.4). Die Zeile
  // ist immer da, damit nichts springt. Ohne Waffe in der Hand zählt die eine geübte.
  let waffenblick = $state.raw<{ name: string; zahl: number } | null>(null);
  // Ebenso, was ein Schild umstellt, meist die Parade.
  let schildblick = $state.raw<Regeleintrag | null>(null);
  const schildwert = (id: string) => blatt.offen?.kampf.schilde[id] ?? null;
  const ohneSchild = $derived(schildwert(""));
  const sieheWaffe = (geuebte: boolean) => (e: Regeleintrag | null) => {
    const zahl = e ? attacke(e.id, geuebte) : null;
    waffenblick = e && zahl !== null ? { name: e.name, zahl } : null;
  };
  const probengrenze = $derived(regeln.find((e) => e.id === "probe_hoechstens")?.formel?.[0]?.faktor);
  const werteliste = $derived.by(() => {
    if (!r || !b) return [];
    const alle = kurzwerte(r, buch.finde).map((w) => ({ id: w.id, name: w.name, zahl: String(w.zahl), wert: w as typeof w | undefined, vorschau: false }));
    let stelle = alle.findIndex((w) => w.id.startsWith("waffe:"));
    if (stelle < 0) {
      const eine = gewaehlt(b, "geuebt").length === 1 ? buch.finde(gewaehlt(b, "geuebt")[0]) : undefined;
      const zahl = eine ? attacke(eine.id, true) : null;
      stelle = alle.reduce((n, w, i) => (buch.finde(w.id)?.liste === "wert" ? i + 1 : n), 0);
      alle.splice(stelle, 0, { id: "waffe:", name: eine && zahl !== null ? `Attacke (${eine.name})` : "Attacke (mit Waffe)", zahl: zahl === null ? "–" : String(zahl), wert: undefined, vorschau: false });
    }
    if (waffenblick) alle[stelle] = { ...alle[stelle], name: `Attacke (${waffenblick.name})`, zahl: String(waffenblick.zahl), wert: undefined, vorschau: true };
    if (!ohneSchild) return alle;
    // Beides untereinander: ohne Schild und mit dem, den er trägt oder den man ansieht.
    const blick = schildblick && schildwert(schildblick.id);
    return alle.flatMap((w) => {
      if (w.id !== ohneSchild.id) return [w];
      const mit = blick || (ausruestung(b, "schild") ? w.wert : undefined);
      return [
        { ...w, name: `${w.name} ohne Schild`, zahl: String(ohneSchild.zahl), wert: ohneSchild },
        { id: "schild:", name: `${w.name} mit Schild`, zahl: mit ? String(mit.zahl) : "–", wert: mit, vorschau: !!blick },
      ];
    });
  });
  const eigenschaftssatz = $derived(b ? gruppensatz(b, regeln, "eigenschaft") : { satz: "", falsch: false });
  /** Wie es um jeden Schritt steht (0.6.18). */
  const staende = $derived(b && r ? schrittstaende(b, r, [...(eigenschaftssatz.falsch ? (["eigenschaften"] as const) : []), ...(Object.values(r.preise).some((p) => p.verfaellt) ? (["grundwerte"] as const) : [])]) : null);
  // Die Klasse ergibt sich aus der Unterklasse. Allein steht sie nur, solange noch keine gewählt ist.
  const klasse = $derived(b ? (buch.finde(gewaehlt(b, "unterklasse")[0] ?? "")?.bezug?.[0] ?? gewaehlt(b, "klasse")[0]) : undefined);
  function waehleKlasse(e: Regeleintrag) {
    const weg = klasse === e.id;
    void blatt.aendere((x) => setzeWahl(setzeWahl(x, "unterklasse", null), "klasse", weg ? null : e.id), weg ? `„${e.name}“ zurückgenommen` : `„${e.name}“ gewählt`);
  }
  function waehleUnterklasse(e: Regeleintrag) {
    const weg = b && gewaehlt(b, "unterklasse").includes(e.id);
    void blatt.aendere((x) => (weg ? setzeWahl(setzeWahl(x, "unterklasse", null), "klasse", e.bezug?.[0] ?? null) : setzeWahl(setzeWahl(x, "klasse", null), "unterklasse", e.id)), weg ? `„${e.name}“ zurückgenommen` : `„${e.name}“ gewählt`);
  }

  const wert = (w: string) => r?.werte.find((x) => x.id === w)?.zahl ?? 0;
  const punkte = (liste: "grundwerte" | "proben", w: string) => b?.[liste]?.find((x) => x.id === w)?.punkte ?? 0;
  const kauf = $derived(r?.budgets.find((x) => x.id === "kaufpunkte"));
  const probengruppen = $derived(r ? [...new Set(r.proben.map((p) => p.gruppe))].map((g) => ({ id: g, titel: gruppenname(g, buch.finde), budget: r.budgets.find((x) => x.id === g), proben: r.proben.filter((p) => p.gruppe === g) })) : []);
  const restsatz = (x: { hat: number; ausgegeben: number }) => {
    const rest = x.hat - x.ausgegeben;
    return rest < 0 ? `${-rest} zu viel ausgegeben (${x.ausgegeben} von ${x.hat})` : `Noch ${rest} von ${x.hat} Punkten`;
  };
  // Jeder Wurf steht danach auch im Buch, das nur die Spielleitung sieht (0.6.5).
  const wurf = (s: { wofuer: string; name: string; seiten: number }, ergebnis: number | null, vonHand = false) => blatt.aendere((x) => setzeWurf(ergebnis === null ? x : merkeWurf(x, s.wofuer, s.seiten, ergebnis, vonHand), s.wofuer, ergebnis), `Anfangswurf für ${s.name}`);

  // Eigenschaften nach dem Grundwert, den sie ändern (0.6.3).
  let filterwert = $state("");
  let richtung = $state<"" | "hoch" | "runter">("");
  const eigenschaften = $derived(eintraege("eigenschaft").filter((e) => !filterwert || aendertGrundwert(e, filterwert, richtung)));
  // Was Klasse und Volk ohne Zutun geben.
  const gegeben = $derived((blatt.offen?.kampf.aktionen ?? []).filter((a) => a.art === "kampfkunst" && a.quelle && !(b?.wahl ?? []).some((w) => w.vorlage === a.id) && !(b?.faehigkeiten ?? []).some((f) => f.id === a.id)));
  const elementfrei = $derived(r?.wahlen.find((w) => w.id === "element"));

  const SAETZE: Record<Schrittkennung, string> = {
    volk: "Dein Volk bestimmt, womit du beginnst: deine ersten Grundwerte, Leben und Mana, und was dir auf späteren Leveln zuwächst. Lies ein paar durch und nimm, was dir gefällt.",
    klasse: "Die Klasse sagt, was dein Charakter gelernt hat. Sie gibt dir die Punkte für deine Proben. Danach suchst du dir eine ihrer Unterklassen aus.",
    herkunft: "Woher kommt dein Charakter? Die Herkunft gibt einen kleinen Bonus. Ein Skill ist etwas, das er besonders gut kann.",
    grundwerte: "Hier verteilst du Punkte darauf, was dein Charakter von Natur aus gut kann. Hohe Werte kosten mehr. Unter jedem Wert steht, wofür er zählt. Eigenschaften kommen später obendrauf und machen hier nichts teurer.",
    proben: "Proben sind das, was dein Charakter kann, etwa Klettern oder Lügen. Für jede Gruppe hast du eigene Punkte. Der Prozentsatz zeigt, wie oft die Probe gelingt.",
    eigenschaften: "Wie ist dein Charakter? Eigenschaften machen ihn besonders: Gute gibt es nur zusammen mit gleich vielen schlechten. Sie kommen auf deine Grundwerte obendrauf.",
    kampfkuenste: "Kampfkünste sind besondere Kniffe für den Kampf. Eine bringt deine Klasse mit, weitere suchst du dir aus: allgemeine und solche, die zu deinem Volk und deiner Unterklasse gehören.",
    ausruestung: "Womit zieht dein Charakter los? Mit einer geübten Waffe triffst du besser.",
    name: "Zum Schluss: Wie heißt dein Charakter, und wie sieht er aus? Alles darf auch leer bleiben.",
  };
  /** Die Kampfkünste lassen sich nach der Aktionsart eingrenzen (0.6.11). */
  let kunstarten = $state<string[]>([]);
</script>

{#snippet kunstfilter()}<Aktionsfilter bind:gewaehlt={kunstarten} />{/snippet}

{#snippet verfallen(r: NonNullable<typeof blatt.rechnung>)}
  {#each regeln.filter((e) => e.liste === "grundwert" && r.preise[e.id]?.verfaellt) as g (g.id)}
    {@const n = r.preise[g.id].verfaellt}
    <Hinweis art="warnung">{g.name}: {n === 1 ? "1 Punkt verfällt" : `${n} Punkte verfallen`}, denn vor dem ersten Aufstieg geht es nicht höher. Verteile lieber anders.</Hinweis>
  {/each}
{/snippet}

<div class="bogenstil assistent {wie.groesse} {stilklasse(b?.stil)}">
  {#if blatt.fehler}<Hinweis art="fehler">{blatt.fehler}</Hinweis>{/if}
  {#if blatt.weg}
    <div><Knopf onclick={() => z.flaeche.zeige(CHARAKTERE)}>Zu allen Charakteren</Knopf></div>
  {:else if !b || !r || !buch.stand}
    <p class="leise">Lädt …</p>
  {:else}
    <nav aria-label="Schritte">
      <ol>
        {#each SCHRITTE as s, i (s.id)}
          <li>
            <button type="button" aria-current={s.id === schritt ? "step" : undefined} onclick={() => geheZu(s.id)}>
              <span class="nummer {staende?.[s.id].stand}" aria-hidden="true">{staende?.[s.id].stand === "fertig" ? "✓" : i + 1}</span>
              <span class="titel">{s.titel}{" "}<span class="stand" class:zuviel={staende?.[s.id].zuviel}>{staende?.[s.id].zuviel ? `${staende[s.id].zuviel} zu viel` : STANDWORT[staende?.[s.id].stand ?? "unbegonnen"]}</span></span>
            </button>
          </li>
        {/each}
      </ol>
    </nav>
    <div class="spalten">
      <main>
        <div class="oben">
          <h2 tabindex="-1" bind:this={kopf}>{nummer + 1}. {SCHRITTE[nummer].titel}</h2>
          <Knopf art="haupt" onclick={weiter}>{nummer < SCHRITTE.length - 1 ? "Weiter" : "Fertig"}</Knopf>
        </div>
        <p class="erklaerung">{SAETZE[schritt]}</p>

        {#if schritt === "volk"}
          {#if kampagne?.nurVoelker}<p class="leise">In „{kampagne.name}“ sind nicht alle Völker erlaubt. Hier stehen die erlaubten{gewaehlt(b, "volk").some((v) => !kampagne.voelker.includes(v)) ? " und das, was du schon gewählt hast" : ""}.</p>{/if}
          <Wahlliste titel="Völker" eintraege={eintraege("volk")} gewaehlt={gewaehlt(b, "volk")} onwahl={eines("volk")} kurz={(e) => startzeile(e, buch.finde)} leer="Fahr mit der Maus über ein Volk, um es kennenzulernen. Ein Klick wählt es, umentscheiden kannst du dich immer." />
          {#each blatt.rechnung?.schutzwahlen ?? [] as w (w.aus)}<Schutzwahl {blatt} wahl={w} />{/each}
          <p class="leise klein">Die Zahlen sind die Startwerte. Was ein Volk nicht nennt, beginnt beim üblichen Wert.</p>
        {:else if schritt === "klasse"}
          <Klassenwahl klassen={eintraege("klasse")} unterklassen={klasse ? eintraege("unterklasse").filter((e) => e.bezug?.includes(klasse) && (gewaehlt(b, "unterklasse").includes(e.id) || vertraegtSich(b, e, buch.finde))) : []} klasse={klasse ? buch.finde(klasse) : undefined} unterklasse={buch.finde(gewaehlt(b, "unterklasse")[0] ?? "")} onklasse={waehleKlasse} onunterklasse={waehleUnterklasse} />
          {#if elementfrei}
            <Wahlliste titel="Dein Element" eintraege={regeln.filter((e) => e.liste === "element" && !e.felder?.Freitext)} gewaehlt={gewaehlt(b, "element")} onwahl={eines("element")} leer="Dein eigenes Element macht passende Zauber günstiger." />
          {/if}
        {:else if schritt === "herkunft"}
          <Wahlliste titel="Herkunft" eintraege={eintraege("herkunft")} gewaehlt={gewaehlt(b, "herkunft")} onwahl={eines("herkunft")} leer="Wähle eine Herkunft." />
          <Wahlliste titel="Skills" satz={grenzensatz(r, "skill")} falsch={r.grenzen?.some((g) => g.art === "skill" && g.hat > g.hoechstens)} gesperrt={(e) => grenzeVoll(r, "skill", e)} eintraege={waehlbareSkills(regeln, b, r.level)} gewaehlt={selbstGewaehlt(b, "skill")} onwahl={mehrere("skill")} leer="Ein Skill ist etwas, das dein Charakter besonders gut kann." />
          <p class="leise klein">Manche Skills gibt es erst später. Sie stehen dann beim Aufstieg zur Wahl.</p>
        {:else if schritt === "grundwerte"}
          {#if kauf}<p class="budget" class:zuviel={kauf.ausgegeben > kauf.hat} aria-live="polite">{restsatz(kauf)}</p>{/if}
          <ul class="punkte">
            {#each regeln.filter((e) => e.liste === "grundwert") as g (g.id)}
              <Punktezeile name={g.name} zahl={r.preise[g.id]?.wert ?? wert(g.id)} herkunft={r.werte.find((x) => x.id === g.id)} dazu={r.preise[g.id] && r.preise[g.id].wert !== wert(g.id) ? `mit allem anderen ${wert(g.id)}` : ""} beschreibung={wozu(g.id, regeln)} punkte={punkte("grundwerte", g.id)} preis={r.preise[g.id]} onpunkte={(n) => blatt.aendere((x) => setzePunkte(x, "grundwerte", g.id, n), `Punkte in ${g.name}`)} />
            {/each}
          </ul>
          {@render verfallen(r)}
          <Freiwahl {blatt} arten={["grundwertvorteil", "kampfwert"]} />
          {#if z.darfRegeln}<Wunschwerte {blatt} {regeln} />{/if}
        {:else if schritt === "proben"}
          <Freiwahl {blatt} arten={["punkte", "vorteil"]} />
          {#each probengruppen as g (g.id)}
            <details class="gruppe" open>
              <summary><h3>{g.titel}</h3>{#if g.budget}<span class="budget" class:zuviel={g.budget.ausgegeben > g.budget.hat}>{restsatz(g.budget)}</span>{/if}</summary>
              <ul class="punkte zwei">
                {#each g.proben as p (p.id)}
                  <Punktezeile name={p.name} zahl={p.punkte} beschreibung={probenzeile(p.werte, regeln)} dazu={`gelingt zu ${prozent(p.chance)}`} tippbar voll={probengrenze ? `Höchstwert erreicht: Mehr als ${probengrenze} Punkte gibt es auf eine Probe nicht` : undefined} punkte={punkte("proben", p.id)} preis={r.preise[p.id]} onpunkte={(n) => blatt.aendere((x) => setzePunkte(x, "proben", p.id, n), `Punkte in ${p.name}`)} />
                {/each}
              </ul>
            </details>
          {/each}
        {:else if schritt === "eigenschaften"}
          <Wahlliste titel="Eigenschaften" satz={eigenschaftssatz.satz} falsch={eigenschaftssatz.falsch} eintraege={eigenschaften} auch={eintraege("eigenschaft")} gewaehlt={gewaehlt(b, "eigenschaft")} gesperrt={(e) => fehltDafuer(e, b!, r, buch.finde)} onwahl={mehrere("eigenschaft")} leer="Eigenschaften sind freiwillig. Du kannst mehrere wählen.">
            {#snippet filter()}
              <Auswahl nebenbei beschriftung="Ändert den Grundwert" bind:wert={filterwert} moeglichkeiten={[{ wert: "", anzeige: "alle zeigen" }, ...regeln.filter((e) => e.liste === "grundwert").map((e) => ({ wert: e.id, anzeige: e.name }))]} />
              {#if filterwert}<Auswahl nebenbei beschriftung="und zwar" bind:wert={richtung} moeglichkeiten={[{ wert: "", anzeige: "rauf oder runter" }, { wert: "hoch", anzeige: "nur rauf" }, { wert: "runter", anzeige: "nur runter" }]} />{/if}
            {/snippet}
          </Wahlliste>
          {@render verfallen(r)}
          <Freiwahl {blatt} arten={["grundwert", "grundwert_minus"]} />
          {#if r.startwuerfe.length}
            <section class="wuerfe">
              <h3>Anfangswürfe</h3>
              <p>Dazu kommt einmal ein Wurf. Würfle selbst und trag ihn ein, oder lass die App würfeln. Mach das, wenn deine Grundwerte und Eigenschaften stehen, denn zusammen bestimmen sie den Würfel.</p>
              <p class="leise klein">{z.darfRegeln ? "Jeder Wurf steht danach im Verlauf des Bogens, auch die verworfenen." : "Deine Spielleitung sieht jeden Wurf, auch die verworfenen."}</p>
              {#each r.startwuerfe as s (s.wofuer)}
                <div class="wurf">
                  <label>{s.name} (1W{s.seiten}) <input type="number" min="1" max={s.seiten} value={s.ergebnis ?? ""} onchange={(e) => wurf(s, e.currentTarget.value === "" ? null : Math.round(e.currentTarget.valueAsNumber), true)} /></label>
                  <Knopf onclick={() => wurf(s, wuerfle(s.seiten))}>{s.ergebnis === null ? "Würfeln" : "Neu würfeln"}</Knopf>
                </div>
              {/each}
            </section>
          {/if}
        {:else if schritt === "kampfkuenste"}
          {#each gegeben as a (a.id)}<p class="gegeben"><strong>{a.name}</strong> <span class="leise">von selbst dabei: {a.quelle}</span><br />{a.text}</p>{/each}
          <Wahlliste titel="Kampfkünste" eintraege={waehlbareKampfkuenste(regeln, b, r.fremde).filter((e) => hatAktionsart(e, kunstarten))} auch={waehlbareKampfkuenste(regeln, b, r.fremde)} filter={kunstfilter} gewaehlt={gewaehlt(b, "kampfkunst")} onwahl={mehrere("kampfkunst")} kurz={(e) => [e.aktionsarten?.map(aktionsart).join(", "), e.text].filter(Boolean).join(": ")} leer="Such dir aus, was zu deinem Charakter passt." />
          <section class="eigene" aria-label="Eigene Kampfkünste">
            <h3>Selbst erfunden</h3>
            <Zauberliste {blatt} arten={["kampfkunst"]} neu={["kampfkunst"]} />
          </section>
        {:else if schritt === "ausruestung"}
          <Wahlliste titel="Geübte Waffen" satz={geuebt?.hat ? `${geuebt.ausgegeben} von ${geuebt.hat}` : ""} falsch={!!geuebt && geuebt.ausgegeben > geuebt.hat} voll={geuebtvoll && geuebt?.hat !== 1 ? "Mehr geübte Waffen erlauben die Regeln nicht. Nimm erst eine zurück." : ""} eintraege={eintraege("waffe", "geuebt")} gewaehlt={gewaehlt(b, "geuebt")} onwahl={geuebtwahl} rand={(e) => attacke(e.id, true)} onblick={sieheWaffe(true)} kurz={(e) => wertzeile(e, buch.finde)} leer="Womit hat dein Charakter geübt?" />
          {#each [["waffe", "Waffe in der Hand"], ["ruestung", "Rüstung"], ["schild", "Schild"]] as [art, titel] (art)}
            {@const da = ausruestung(b, art)?.vorlage ?? ""}
            <Wahlliste {titel} eintraege={eintraege(art).filter((e) => art !== "waffe" || e.id === da || gewaehlt(b, "geuebt").includes(e.id))} gewaehlt={[da]} onwahl={trage(art)} rand={art === "waffe" ? (e) => attacke(e.id, false) : art === "schild" ? (e) => schildwert(e.id)?.zahl ?? null : undefined} randname={art === "schild" ? ohneSchild?.name : undefined} onblick={art === "waffe" ? sieheWaffe(false) : art === "schild" ? (e) => (schildblick = e) : undefined} kurz={(e) => [art === "waffe" && !gewaehlt(b, "geuebt").includes(e.id) ? "nicht geübt" : "", wertzeile(e, buch.finde)].filter(Boolean).join(" · ")} nichts={art === "waffe" ? "Hier stehen deine geübten Waffen. Wähle erst oben eine." : undefined} leer="Darf leer bleiben." />
          {/each}
        {:else}
          <div class="namensfeld">
            <Schreibfeld einzeilig beschriftung="Name" text={b.name} onfertig={(t) => blatt.aendere((x) => ({ ...x, name: t.trim() }), "Name geändert")} />
            <Schreibfeld einzeilig beschriftung="Titel" platzhalter="Etwa ein Adels- oder Ehrentitel" text={b.titel ?? ""} onfertig={(t) => blatt.aendere((x) => ({ ...x, titel: t.trim() }), "Titel geändert")} />
            <Knopf onclick={() => blatt.waehleBild()}>{b.bild ? "Anderes Bild wählen" : "Bild wählen"}</Knopf>
          </div>
          <Schreibfeld beschriftung="Hintergrund" platzhalter="Woher kommt dein Charakter, was treibt ihn an?" text={seitentext(b, "hintergrund")} onfertig={(t) => blatt.aendere((x) => setzeSeitentext(x, "hintergrund", "Hintergrund", t), "Hintergrund geändert")} />
        {/if}

        {#if schritt === "name" && aus.length}
          <Hinweis>Denk daran: {aus.length === 1 ? "Ein eigener Eintrag ist" : `${aus.length} eigene Einträge sind`} seit „Auf Null“ noch ausgeschaltet. <Knopf onclick={() => (zeigtAus = true)}>Ansehen und einschalten</Knopf></Hinweis>
        {/if}
        {#if fehlt?.[schritt].length}
          <div class="offen" aria-live="polite"><strong>In diesem Schritt noch offen:</strong> {fehlt[schritt].join(". ")}. <span class="leise">Du kannst trotzdem weitergehen.</span></div>
        {/if}
        <div class="weiter">
          {#if nummer > 0}<Knopf onclick={() => geheZu(SCHRITTE[nummer - 1].id)}>Zurück</Knopf>{/if}
          {#if nummer < SCHRITTE.length - 1}
            <Knopf art="haupt" onclick={() => geheZu(SCHRITTE[nummer + 1].id)}>{fehlt?.[schritt].length ? "Später, weiter" : "Weiter"}: {SCHRITTE[nummer + 1].titel}</Knopf>
          {:else}
            <Knopf art="haupt" onclick={() => z.flaeche.zeige(bogenseite(id))}>Zum fertigen Bogen</Knopf>
          {/if}
        </div>
      </main>

      <aside aria-label="Dein Charakter bisher">
        <div class="kopf">
          <Bildnis klein bild={blatt.bild} name={b.name} />
          <div>
            <strong>{b.name || "Ohne Namen"}</strong>
            <span>{wahlwort(erstes(b, "volk"), (x) => nameVon(x, buch.finde))}</span>
            <span>{wahlwort(erstes(b, "unterklasse"), (x) => klassenname(x, buch.finde)) || nameVon(klasse, buch.finde)}</span>
          </div>
        </div>
        <dl>
          {#each werteliste as w (w.id)}
            <div class:vorschau={w.vorschau} title={w.vorschau ? "Vorschau, noch nicht gewählt" : undefined}><dt>{#if w.wert}<button type="button" class="wert" use:blick={{ wert: w.wert, tippen: true }} aria-label={`${w.name}: ${w.zahl}. Herkunft zeigen`}>{w.name}</button>{:else}{w.name}{/if}</dt><dd>{w.zahl}</dd></div>
          {/each}
        </dl>
        <Levelschau bogen={b} rechnung={r} />
        <Knopf onclick={() => z.flaeche.zeige(bogenseite(id))}>Bogen ansehen</Knopf>
        <p class="leise klein">Alles ist schon gespeichert. Du kannst jederzeit aufhören und später weitermachen.</p>
      </aside>
    </div>
  {/if}
  {#if zeigtAus}<Ausgeschaltet {blatt} onschliessen={() => (zeigtAus = false)} />{/if}
  <Wertblick />
</div>

<style>
  .assistent {
    container: blatt / inline-size;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    padding: var(--abstand-4);
    border: var(--rahmen) solid var(--bogen-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-grundbild) center top / 900px auto var(--bogen-grund);
  }
  h2,
  h3,
  p {
    margin: 0;
  }
  h2 {
    font-family: var(--bogen-schrift-titel);
    font-size: 1.7em;
    font-weight: 400;
    outline: none;
  }
  h3 {
    font-size: var(--text-gross);
  }
  /* Gleich breite Felder: Kein Schritt rückt, wenn sich sein Stand ändert. */
  ol {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(11.5em, 1fr));
    gap: var(--abstand-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  nav button {
    display: flex;
    width: 100%;
    text-align: left;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
    padding: var(--abstand-1) var(--abstand-3) var(--abstand-1) var(--abstand-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    background: var(--bogen-feld);
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  nav button:hover {
    border-color: var(--bogen-linie);
  }
  nav button[aria-current] {
    border-color: var(--bogen-siegel);
    font-weight: 600;
  }
  .nummer {
    display: grid;
    place-items: center;
    width: 1.7em;
    aspect-ratio: 1;
    border-radius: 50%;
    background: var(--bogen-messing);
    color: var(--bogen-messing-text);
  }
  .nummer {
    flex: none;
    box-sizing: border-box;
    border: var(--rahmen) solid transparent;
  }
  /* Erst ausgefüllt, wenn dort etwas getan ist. */
  .nummer.unbegonnen,
  .nummer.freiwillig {
    border-color: currentColor;
    background: none;
    color: var(--text-leise);
  }
  .nummer.freiwillig {
    border-style: dashed;
  }
  [aria-current] .nummer:not(.unbegonnen, .freiwillig) {
    background: var(--bogen-siegel);
  }
  .stand {
    display: block;
    color: var(--text-leise);
    font-size: var(--text-klein);
    font-weight: 400;
  }
  .stand.zuviel {
    color: var(--gefahr);
    font-weight: 700;
  }
  .spalten {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 14em;
    align-items: start;
    gap: var(--abstand-5);
  }
  main {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
    min-width: 0;
  }
  .oben {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-2) var(--abstand-4);
  }
  .erklaerung {
    max-width: 90ch;
  }
  .klein {
    font-size: var(--text-klein);
  }
  .budget {
    font-weight: 600;
    color: var(--akzent-text);
  }
  .zuviel {
    color: var(--gefahr);
  }
  p.budget {
    position: sticky;
    top: 0;
    z-index: 1;
    padding: var(--abstand-2) var(--abstand-3);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
  }
  .punkte {
    display: grid;
    gap: 0 var(--abstand-5);
    margin: 0;
    padding: 0 var(--abstand-3);
    background: var(--bogen-feld);
    list-style: none;
  }
  .zwei {
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 17rem), 1fr));
  }
  summary {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--abstand-1) var(--abstand-3);
    padding: var(--abstand-2) 0;
    cursor: pointer;
  }
  .gegeben {
    padding: var(--abstand-2) var(--abstand-3);
    border-left: 4px solid var(--bogen-siegel);
    background: var(--bogen-feld);
  }
  .wuerfe,
  .wurf,
  .namensfeld,
  .weiter {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
  }
  .wuerfe {
    flex-direction: column;
  }
  .wurf,
  .namensfeld {
    align-items: center;
  }
  .namensfeld > :global(label) {
    flex: 1 1 16rem;
    margin: 0;
  }
  .namensfeld {
    align-items: end;
  }
  input[type="number"] {
    width: 5rem;
    min-height: var(--ziel);
    margin-left: var(--abstand-2);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .offen {
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) dashed var(--bogen-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  .weiter {
    justify-content: space-between;
  }
  aside {
    position: sticky;
    top: var(--abstand-3);
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--bogen-linie);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
  }
  .kopf {
    display: grid;
    grid-template-columns: 5.4rem minmax(0, 1fr);
    align-items: center;
    gap: var(--abstand-3);
  }
  .kopf span,
  .kopf strong {
    display: block;
    overflow-wrap: anywhere;
  }
  dl {
    margin: 0;
  }
  .wert {
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: help;
  }
  dl div {
    display: flex;
    justify-content: space-between;
    gap: var(--abstand-2);
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .vorschau {
    color: var(--akzent-text);
    font-style: italic;
  }
  .vorschau dt {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  dd {
    margin: 0;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  @container blatt (max-width: 56rem) {
    .spalten {
      grid-template-columns: minmax(0, 1fr);
    }
    aside {
      position: static;
    }
    dl {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(10rem, 1fr));
      gap: 0 var(--abstand-4);
    }
  }
  /* Auf Handybreite tragen nur der offene Schritt und die Nummern einen Platz. */
  @container blatt (max-width: 34rem) {
    nav button {
      padding: var(--abstand-1);
    }
    nav button:not([aria-current]) .titel {
      display: none;
    }
    nav button[aria-current] {
      padding-right: var(--abstand-3);
    }
  }
  @media (max-width: 40rem) {
    .assistent {
      padding: var(--abstand-3);
    }
  }
</style>
