<script lang="ts">
  // Eine Kampagne (0.6.8). Die Spielleitung pflegt sie hier in drei Reihen von Reitern,
  // ein Spieler sieht die Seite, die sie für ihn zusammengestellt hat.
  import { untrack } from "svelte";
  import Abgeschlossen from "../ansichten/kampagne/Abgeschlossen.svelte";
  import Abschlussfenster from "../ansichten/kampagne/Abschlussfenster.svelte";
  import Kampagnenfriedhof from "../ansichten/kampagne/Kampagnenfriedhof.svelte";
  import Ablage from "../ansichten/kampagne/Ablage.svelte";
  import Startseite from "../ansichten/kampagne/Startseite.svelte";
  import Unterschriften from "../ansichten/kampagne/Unterschriften.svelte";
  import Blogliste from "../ansichten/kampagne/Blogliste.svelte";
  import Ereignisse from "../ansichten/kampagne/Ereignisse.svelte";
  import FuerKi from "../ansichten/kampagne/FuerKi.svelte";
  import Quests from "../ansichten/kampagne/Quests.svelte";
  import Sitzungen from "../ansichten/kampagne/Sitzungen.svelte";
  import Aussehen from "../ansichten/kampagne/Aussehen.svelte";
  import Blockeditor from "../ansichten/kampagne/Blockeditor.svelte";
  import Gespraech from "../ansichten/kampagne/Gespraech.svelte";
  import Fraktionen from "../ansichten/kampagne/Fraktionen.svelte";
  import Gegner from "../ansichten/kampagne/Gegner.svelte";
  import Kartenseite from "../ansichten/kampagne/Kartenseite.svelte";
  import Machtapparat from "../ansichten/kampagne/Machtapparat.svelte";
  import Kampagnenansicht from "../ansichten/kampagne/Kampagnenansicht.svelte";
  import Werkzeuge from "../ansichten/kampagne/Werkzeuge.svelte";
  import Kampagnenrahmen from "../ansichten/kampagne/Kampagnenrahmen.svelte";
  import Plaetze from "../ansichten/kampagne/Plaetze.svelte";
  import Platzwahl from "../ansichten/kampagne/Platzwahl.svelte";
  import Regelwahl from "../ansichten/kampagne/Regelwahl.svelte";
  import Mappenblock from "../ansichten/bogen/Mappenblock.svelte";
  import Schreibfeld from "../ansichten/bogen/Schreibfeld.svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { bogenansicht as wie } from "../lib/bogenansicht.svelte";
  import { wahlwort } from "../lib/bogen";
  import { bogenliste } from "../lib/bogenliste.svelte";
  import { ABSAGEN, STAENDE, standname, wechselwunsch, wunsch } from "../lib/kampagne";
  import { kampagnen as alle, Kampagnenblatt } from "../lib/kampagnen.svelte";
  import { bitteUmPlatz, fehlertext, gleicheBoegenAb, ladeKigespraech, type Kampagnenaussehen, type Kampagnensicht } from "../lib/kern";
  import { regelbuch as buch } from "../lib/regelbuch.svelte";
  import { nameVon } from "../lib/regelwerk";
  import { bogenseite, KAMPAGNEN } from "../lib/seiten";
  import { innenort } from "../lib/ort";
  import { holeZustand } from "../lib/zustand.svelte";

  let { id }: { id: string } = $props();
  const z = holeZustand();
  const blatt = new Kampagnenblatt(untrack(() => id), (s) => z.verlauf?.merke(s));
  $effect(() => alle.oeffne());
  $effect(() => buch.oeffne());
  $effect(() => bogenliste.oeffne(untrack(() => z.darfRegeln)));
  $effect(() => {
    const k = alle.stand?.kampagnen.find((x) => x.id === id);
    if (alle.stand) untrack(() => blatt.nimm(k));
  });
  const k = $derived(blatt.kampagne);
  const sicht = $derived(alle.stand?.sichten.find((x) => x.id === id));

  // Oben, was beim Spielen gebraucht wird, darunter, was nie ein Spieler sieht, dann das Einrichten.
  // Die eigene Figur gibt es nur, wo es die KI gibt (0.6.22). Der Reiter heißt wie sie.
  let figurname = $state("Figur");
  $effect(() => {
    if (z.mitKi && k) untrack(() => void ladeKigespraech(id).then((s) => (figurname = s?.figur?.name || "Figur"), () => {}));
  });
  const REIHEN = $derived([
    { name: "Spielen", reiter: [{ id: "startseite", titel: "Startseite" }, { id: "karte", titel: "Karte" }, { id: "sitzungen", titel: "Sitzungen" }, { id: "ereignisse", titel: "Ereignisse" }, { id: "quests", titel: "Quests" }, { id: "fraktionen", titel: "Fraktionen" }, { id: "unterschriften", titel: "Unterschriften" }, { id: "werkzeuge", titel: "Werkzeuge" }, { id: "dateien", titel: "Dateien" }, { id: "blogs", titel: "Blogs" }, ...(k?.abschluss?.friedhof && k.abschluss.am ? [{ id: "friedhof", titel: "Friedhof" }] : [])] },
    { name: "Hinter den Kulissen", reiter: [{ id: "machtapparat", titel: "Machtapparat" }, { id: "gegner", titel: "Gegner" }, { id: "notizen", titel: "Meine Notizen" }, ...(z.mitKi ? [{ id: "figur", titel: figurname }] : [])] },
    { name: "Einrichten", reiter: [{ id: "plaetze", titel: "Plätze" }, { id: "seite", titel: "Seite für die Spieler" }, { id: "regeln", titel: "Völker und Regeln" }, { id: "aussehen", titel: "Aussehen" }, { id: "ki", titel: "Für KI" }] },
  ]);
  const REITER = $derived(REIHEN.flatMap((r) => r.reiter));
  // Reiter und Unterseite in einem, damit der Pfeil in der Leiste beides kennt (0.6.19).
  const innen = innenort(untrack(() => z.flaeche));
  const gewaehlt = $derived(REITER.find((x) => x.id === innen.wert.split("/")[0])?.id ?? null);
  // Bis es Sitzungen gibt, geht es erst einmal ums Einrichten.
  const reiter = $derived(gewaehlt ?? (k?.start?.an ? "startseite" : k?.sitzungen?.length ? "sitzungen" : "plaetze"));
  const ort = $derived(innen.wert.split("/").slice(1).join("/"));
  function geh(teil: string, wohin = "") {
    // Die Unterschriften haben ihren eigenen Reiter.
    if (wohin === "unterschriften") return geh(wohin);
    if (teil !== reiter || wohin !== ort) innen.geh(wohin ? `${teil}/${wohin}` : teil);
  }
  function taste(e: KeyboardEvent) {
    const n = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
    if (!n) return;
    e.preventDefault();
    const neu = REITER[(REITER.findIndex((x) => x.id === reiter) + n + REITER.length) % REITER.length].id;
    geh(neu);
    (e.currentTarget as HTMLElement).querySelector<HTMLElement>(`[data-reiter="${neu}"]`)?.focus();
  }

  /** Bringt sie eigene Bilder, Farben oder Schrift mit, bleibt sie auch im Tiefenwald, wie sie ist (0.6.23). */
  const eigenesAussehen = (a: Kampagnenaussehen | undefined) => !!a && [a.banner, a.rahmen, a.schrift, a.hell, a.dunkel].some(Boolean);
  let fehler = $state<string | null>(null);

  // Beim Spieler: Was er angefragt hat, entscheidet die App der Spielleitung.
  let platz = $state.raw<Kampagnensicht["plaetze"][number] | null>(null);
  const anfrage = $derived.by(() => {
    if (!sicht || sicht.frueher_seit || sicht.plaetze.some((p) => p.mein)) return null;
    for (const c of bogenliste.karten ?? []) {
      // Wer schon woanders sitzt, hat seinen Wunsch an zweiter Stelle (0.6.26).
      const w = [wunsch(c.kampagnen), wechselwunsch(c.kampagnen)].find((x) => x?.kampagne === id);
      if (w) return { bogen: c.id, name: c.name || "Ohne Namen", platz: w.platz };
    }
    return null;
  });
  const meiner = $derived(sicht?.plaetze.find((p) => p.mein)?.person ?? null);
  let laeuft = $state(false);
  let schliesstAb = $state(false);
  // „Beendet“ wählt man nicht mehr aus, dafür gibt es den Abschluss (0.6.26).
  const WAEHLBAR = STAENDE.filter((s) => s.wert !== "beendet");
  const friedhof = $derived(alle.stand?.friedhoefe?.[id] ?? null);
  async function gibZurueck(bogen: string, satz: string) {
    laeuft = true;
    fehler = null;
    try {
      await bitteUmPlatz(bogen);
      await Promise.all([bogenliste.lade(), alle.lade()]);
      z.melde(satz);
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
  }
  async function siehNach() {
    laeuft = true;
    try {
      bogenliste.reise = await gleicheBoegenAb();
      await alle.lade();
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
  }
  const meinVolk = $derived(bogenliste.karten?.find((c) => c.id === meiner?.bogen)?.volk ?? "");
  // Ein Platz mit eigener Auswahl geht vor (0.6.14).
  const meinPlatz = $derived(sicht?.plaetze.find((p) => p.mein));
  const erlaubt = $derived(meinPlatz?.eigene_voelker ? (meinPlatz.voelker ?? []) : sicht?.nur_voelker ? sicht.voelker : null);
  const passtNicht = $derived(!!erlaubt && !!meinVolk && !erlaubt.includes(meinVolk));
  const zuHoch = $derived(!!meinPlatz?.level_bis && (meiner?.level ?? 0) > meinPlatz.level_bis);
</script>

<div class="bogenstil seite {wie.groesse}" class:eigenerstil={eigenesAussehen(k?.aussehen ?? sicht?.aussehen)}>
  <div class="zeile"><Knopf art="still" onclick={() => z.flaeche.zeige(KAMPAGNEN)}>Alle Kampagnen</Knopf>
  </div>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#if k}
    {#if blatt.fehler}<Hinweis art="fehler">{blatt.fehler}</Hinweis>{/if}
    <Kampagnenrahmen flach ohnerahmen={!!k.start?.an} onbanner={k.start?.an ? () => geh("startseite") : undefined} id={k.id} aussehen={k.aussehen ?? {}} name={k.name} unterzeile={k.start?.an && k.start.zeilen ? "" : k.kurz} zeilen={k.start?.an ? k.start.zeilen : ""} marke={standname(k.stand)}>
      <div class="kopf">
        <Schreibfeld einzeilig beschriftung="Name" text={k.name} onfertig={(t) => blatt.aendere((x) => ({ ...x, name: t.trim() }), "Name der Kampagne geändert")} />
        <Schreibfeld einzeilig beschriftung="Kurze Beschreibung" text={k.kurz ?? ""} onfertig={(t) => blatt.aendere((x) => ({ ...x, kurz: t.trim() }), "Beschreibung geändert")} />
        {#if k.stand !== "beendet"}<div class="zeile"><Auswahl nebenbei beschriftung="Stand" moeglichkeiten={WAEHLBAR} bind:wert={() => k.stand, (s) => void blatt.aendere((x) => ({ ...x, stand: s }), "Stand der Kampagne geändert")} />{#if k.stand !== "vorbereitung"}<Knopf onclick={() => (schliesstAb = true)}>Kampagne abschließen …</Knopf>{/if}</div>{/if}
      </div>
      {#if k.stand === "beendet"}<Abgeschlossen {blatt} onabschluss={() => (schliesstAb = true)} />{/if}
      {#if schliesstAb}<Abschlussfenster {blatt} ongehe={(teil) => geh(teil)} onschliessen={() => (schliesstAb = false)} />{/if}
      {#if k.stand === "vorbereitung"}<p class="leise">In Vorbereitung sieht niemand außer dir diese Kampagne.</p>{/if}
      <!-- svelte-ignore a11y_interactive_supports_focus -->
      <div class="reihen" role="tablist" aria-label="Teile der Kampagne" onkeydown={taste}>
        {#each REIHEN as r (r.name)}
          <div class="reiter" role="presentation"><span class="leise" aria-hidden="true">{r.name}</span>{#each r.reiter as x (x.id)}<button type="button" role="tab" data-reiter={x.id} aria-selected={reiter === x.id} tabindex={reiter === x.id ? 0 : -1} onclick={() => geh(x.id)}>{x.titel}</button>{/each}</div>
        {/each}
      </div>
      <div class="teil" role="tabpanel" aria-label={REITER.find((x) => x.id === reiter)?.titel}>
        {#if reiter === "startseite"}<Startseite {blatt} bind:ort={() => ort, (o) => geh("startseite", o)} ongehe={(teil) => geh(teil)} />
        {:else if reiter === "karte"}<Kartenseite {blatt} />
        {:else if reiter === "unterschriften"}<Unterschriften {blatt} />
        {:else if reiter === "plaetze"}<Plaetze {blatt} />
        {:else if reiter === "seite"}<Blockeditor {blatt} />
        {:else if reiter === "regeln"}<Regelwahl {blatt} />
        {:else if reiter === "fraktionen"}<Fraktionen {blatt} />
        {:else if reiter === "werkzeuge"}<Werkzeuge {blatt} />
        {:else if reiter === "machtapparat"}<Machtapparat {blatt} />
        {:else if reiter === "gegner"}<Gegner {blatt} />
        {:else if reiter === "notizen"}<p class="leise">Diese Notizen bleiben bei dir. Sie gehen nie an einen Spieler, auch nicht ihre Titel.</p><Mappenblock {blatt} kampagne />
        {:else if reiter === "sitzungen"}<Sitzungen {blatt} />
        {:else if reiter === "ereignisse"}<Ereignisse {blatt} />
        {:else if reiter === "quests"}<Quests {blatt} />
        {:else if reiter === "dateien"}<Ablage id={k.id} dateien={k.ablage ?? []} ordner={k.dateiordner ?? []} {blatt} />
        {:else if reiter === "friedhof" && friedhof}<Kampagnenfriedhof id={k.id} name={k.name} {friedhof} />
        {:else if reiter === "blogs"}<Blogliste kampagne={k.id} blogs={alle.stand?.blogs?.[k.id] ?? []} />
        {:else if reiter === "figur"}<Gespraech {blatt} onname={(n) => (figurname = n)} />
        {:else if reiter === "ki"}<FuerKi {blatt} />
        {:else}<Aussehen {blatt} />{/if}
      </div>
    </Kampagnenrahmen>
  {:else if sicht}
    {#if anfrage}
      <Hinweis>Der Platz für „{anfrage.name}“ ist angefragt. Bestätigt wird er, sobald die App deiner Spielleitung das nächste Mal abgleicht. Du kannst solange weiterbauen.</Hinweis>
      <div class="zeile"><Knopf onclick={() => z.flaeche.zeige(bogenseite(anfrage.bogen))}>Zu „{anfrage.name}“</Knopf><Knopf disabled={laeuft} onclick={siehNach}>Jetzt nachsehen</Knopf><Knopf art="still" disabled={laeuft} onclick={() => gibZurueck(anfrage.bogen, "Die Anfrage ist zurückgenommen.")}>Anfrage zurücknehmen</Knopf></div>
    {:else if sicht.absage}
      <Hinweis art="warnung">{ABSAGEN[sicht.absage] ?? "Der Platz ging nicht an dich."}</Hinweis>
    {/if}
    {#if sicht.frueher_seit}<Hinweis ruhig>Du hast diese Kampagne am {new Date(sicht.frueher_seit).toLocaleDateString("de-DE", { dateStyle: "long" })} verlassen. Du siehst sie so wie an diesem Tag.</Hinweis>{/if}
    {#if passtNicht}<Hinweis art="warnung" ruhig>Das Volk „{wahlwort(meinVolk, (x) => nameVon(x, buch.finde))}“ ist in dieser Kampagne nicht vorgesehen. Du spielst trotzdem mit, deine Spielleitung sieht es auch.</Hinweis>{/if}
    {#if zuHoch}<Hinweis art="warnung" ruhig>Dein Charakter hat Level {meiner?.level}, für deinen Platz ist höchstens Level {meinPlatz?.level_bis} vorgesehen. Du spielst trotzdem mit, deine Spielleitung sieht es auch.</Hinweis>{/if}
    <Kampagnenansicht {sicht} eigen>
      {#snippet platzfuss(p)}{#if !meiner && !anfrage && !sicht.frueher_seit && sicht.stand !== "beendet"}<Knopf art="haupt" onclick={() => (platz = p)}>Platz nehmen</Knopf>{:else if anfrage?.platz === p.id}<span>Von dir angefragt</span>{/if}{/snippet}
    </Kampagnenansicht>
    {#if meiner}
      <div class="zeile"><Knopf art="haupt" onclick={() => z.flaeche.zeige(bogenseite(meiner.bogen))}>Zu meinem Charakter</Knopf>
      </div>
    {/if}
    {#if platz}<Platzwahl {sicht} {platz} onschliessen={() => (platz = null)} />{/if}
  {:else if alle.stand}
    <p>Diese Kampagne gibt es nicht mehr, oder sie ist gerade nicht für dich sichtbar.</p>
  {/if}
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
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .kopf {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 2fr) auto;
    align-items: end;
    gap: var(--abstand-3);
  }
  p {
    margin: 0;
  }
  .reihen {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .reiter {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1);
  }
  .reiter > span {
    width: 6rem;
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
    border-color: var(--k-linie);
    border-bottom-color: var(--k-ton);
    background: var(--flaeche-1);
  }
  .teil {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
    min-width: 0;
  }
  @media (max-width: 50rem) {
    .kopf {
      grid-template-columns: minmax(0, 1fr);
    }
    .seite {
      padding: var(--abstand-3);
    }
  }
</style>
