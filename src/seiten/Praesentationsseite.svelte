<script lang="ts">
  // Eine Präsentation zum Ansehen, Bearbeiten und Vorführen. PowerPoint-
  // Dateien laufen in DeckCraft, PDF im eingebauten Betrachter. Auf die
  // Folien lassen sich Verweise zu Wiki-Artikeln setzen: kleine Marken, die
  // auch beim Vorführen da sind und den Artikel in einem Tab öffnen.
  import { getContext, onDestroy, untrack } from "svelte";
  import Artikelwahl from "../ansichten/Artikelwahl.svelte";
  import Folienvorschlaege from "../ansichten/Folienvorschlaege.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Rueckfrage from "../ansichten/Rueckfrage.svelte";
  import { dialogfokus } from "../design/dialogfokus";
  import Knopf from "../design/Knopf.svelte";
  import Freigabewahl from "../design/Freigabewahl.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import * as dc from "../lib/deckcraft";
  import {
    aenderePraesentation,
    dateiUrl,
    fehlertext,
    holeAusPapierkorb,
    ladePraesentation,
    loeseFenster,
    oeffneAdresse,
    speicherePraesentation,
    speicherePraesentationAlsPdf,
    wirfPraesentationWeg,
    type Folienverweis,
    type Freigabe,
    type Kurz,
    type Praesentationsansicht,
  } from "../lib/kern";
  import { artikelseite, praesentationenseite, praesentationsnamen, sprecherseite, stosseLesenAn, zurFolie } from "../lib/wiki.svelte";
  import { dieseAnmeldung } from "../lib/anmelderunde";
  import { holeZustand } from "../lib/zustand.svelte";
  import { lesbar } from "../lib/notiztext";
  import { Notizfeld } from "../lib/notizfeld.svelte";
  import { nacheinander, UNVERAENDERT } from "../lib/reihe";
  import { ungespeichert as waechter } from "../lib/ungespeichert.svelte";
  import { sprecherkanal, type Sprechernachricht } from "../lib/sprecher";
  import { aendereLeseecke, ladeLeseecke, leseecken, setzeLeseecke, wiederholeLeseecke } from "../lib/leseecke.svelte";

  let { bereich, kennung }: { bereich: string; kennung: string } = $props();
  const z = holeZustand();
  // Spieler sehen, führen vor und speichern als PDF; ändern tun sie nichts
  // (Schritt 11). Was sie im Editor verschieben, wird nicht gespeichert.
  const verwalten = $derived(z.darfVerwalten);

  let p = $state<Praesentationsansicht | null>(null);
  let fehler = $state<string | null>(null);

  async function lade() {
    const gilt = dieseAnmeldung();
    try {
      p = await ladePraesentation(bereich, kennung);
      if (gilt()) praesentationsnamen[kennung] = p.name;
      fehler = null;
    } catch (f) {
      fehler = fehlertext(f);
    }
  }
  void lade();

  // ---------- DeckCraft ----------

  let rahmen = $state<HTMLIFrameElement | null>(null);
  let buehne = $state<HTMLDivElement | null>(null);
  let bereit = $state(false);
  let geladen = $state(false);
  let ungespeichert = $state(false);
  let speichert = $state(false);
  /** Unter diesem Namen bekommt DeckCraft die Datei; nur so zurückkommendes wird gespeichert. */
  let gesendet = "";
  /** Der Abdruck der Datei, von der die Folien hier ausgehen. */
  let basis = "";
  let lage = $state<dc.Lage>({ folie: 0, vorfuehrung: false, folienfeld: null });

  async function gibDatei() {
    if (!rahmen || !p || p.art !== "pptx" || geladen) return;
    try {
      const antwort = await fetch(dateiUrl(p.datei));
      if (!antwort.ok) throw new Error(`Die Datei ließ sich nicht laden (${antwort.status}).`);
      gesendet = `${p.name.replace(/[\\/]/g, "-")}.pptx`;
      const daten = await antwort.arrayBuffer();
      // Davor: Danach gehört der Puffer DeckCraft.
      basis = dc.abdruck(daten);
      dc.oeffne(rahmen, gesendet, daten);
      geladen = true;
    } catch (f) {
      fehler = fehlertext(f);
    }
  }

  /**
   * Speichert nicht über Folien, die inzwischen ein anderes Fenster oder ein
   * anderer PC gespeichert hat, ohne dass es die Spielleitung weiß.
   */
  async function speichereFolien(daten: ArrayBuffer) {
    const da = p && (await fetch(dateiUrl(p.datei), { cache: "no-store" }).catch(() => null));
    const jetzt = da?.ok ? dc.abdruck(await da.arrayBuffer()) : basis;
    if (jetzt !== basis) {
      basis = jetzt;
      throw "Die Folien wurden inzwischen anderswo geändert. Gespeichert ist noch nichts. Speicherst du jetzt noch einmal, ersetzen deine Folien den neuen Stand.";
    }
    const neu = dc.abdruck(daten);
    await speicherePraesentation(bereich, kennung, daten);
    basis = neu;
  }

  $effect(() => {
    if (bereit && p) untrack(() => void gibDatei());
  });

  const aufhoeren = dc.lausche(() => rahmen, {
    bereit: () => {
      bereit = true;
      if (rahmen) {
        dc.fangeLinks(rahmen, (k) => void oeffneArtikel(k), oeffneFremdenLink);
        dc.meldeRegung(rahmen);
      }
    },
    geaendert: (u) => {
      ungespeichert = u;
      void ladeTexte();
    },
    fehlgeschlagen: (grund) => (fehler = `Der Präsentations-Editor ließ sich nicht starten. ${grund}`),
    gespeichert: (name, daten, alsNeu) => {
      if (!verwalten) {
        z.melde("Präsentationen lassen sich hier ansehen und vorführen, aber nicht ändern. Die Datei bleibt, wie sie ist.");
        return;
      }
      if (alsNeu || name !== gesendet) {
        z.melde("Kaiserreich speichert nur die Präsentation selbst. „Speichern unter“ und Exporte gehen hier noch nicht; die Datei ist unverändert.");
        return;
      }
      speichert = true;
      speichereFolien(daten)
        .then(() => {
          z.melde(`„${p?.name}“ ist gespeichert.`);
          stosseLesenAn(bereich);
          gesichert(true);
        })
        .catch((f) => {
          ungespeichert = true;
          gesichert(false);
          z.melde(`Die Präsentation ließ sich nicht speichern: ${fehlertext(f)}`, null, "fehler");
        })
        .finally(() => (speichert = false));
    },
  });

  // Vor dem Verlassen fragt die App nach, solange Folien ungespeichert sind (0.4.7).
  let warten: ((ok: boolean) => void)[] = [];
  function gesichert(ok: boolean) {
    const alle = warten;
    warten = [];
    for (const w of alle) w(ok);
  }
  let weggeworfen = false;
  const abmelden = waechter.melde(getContext<number>("tab") ?? 0, {
    name: () => `Präsentation „${p?.name ?? ""}“`,
    offen: () => verwalten && !weggeworfen && (ungespeichert || speichert),
    sichere: async () => {
      const fertig = new Promise<boolean>((r) => {
        warten.push(r);
        setTimeout(() => r(false), 60_000);
      });
      if (!speichert) await speichere();
      const ok = await fertig;
      if (ok) {
        ungespeichert = false;
        speichert = false;
      }
      return ok;
    },
  });

  async function speichere() {
    await dc.api(rahmen)?.execute("file.save", {});
  }

  // Wo der Editor steht, für die Marken und die Sprecheransicht.
  let fragt = false;
  /** Zählt die Starts. Eine Auskunft von vor dem Start sagt nichts über die Vorführung. */
  let starts = 0;
  let startet = false;
  let mass: [number, number] | null = null;
  async function frageLage() {
    const d = dc.api(rahmen);
    if (!d || !geladen || fragt || document.hidden) return;
    fragt = true;
    const beiStart = startet ? -1 : starts;
    try {
      mass ??= await dc.foliengroesse(d);
      await geheZurFolie(d);
      const neu = await dc.lage(d, { breite: rahmen!.clientWidth, hoehe: rahmen!.clientHeight }, mass);
      const wechsel = neu.folie !== lage.folie || neu.vorfuehrung !== lage.vorfuehrung;
      if (wechsel || JSON.stringify(neu.folienfeld) !== JSON.stringify(lage.folienfeld)) lage = neu;
      if (wechsel) void sendeStand();
      if (neu.folie !== textfolie) void ladeTexte();
      if (!neu.vorfuehrung && vollbild && !startet && beiStart === starts) beendeVollbild();
    } catch {
      // Der Editor ist gerade beschäftigt; beim nächsten Mal.
    } finally {
      fragt = false;
    }
  }
  const takt = setInterval(frageLage, 600);

  /** Von einem Artikel aus geöffnet (0.6.28): zur Folie, die auf ihn verweist, sobald sie da ist. */
  let versuche = 0;
  async function geheZurFolie(d: dc.DeckcraftApi) {
    const ziel = zurFolie[kennung];
    if (ziel === undefined) return void (versuche = 0);
    if ((await dc.folien(d)).length > ziel) await d.execute("slide.go", { index: ziel });
    else if (versuche++ < 50) return;
    delete zurFolie[kennung];
  }

  // ---------- Vorführen ----------

  let vollbild = $state(false);

  async function fuehreVor() {
    if (!p) return;
    starts++;
    startet = p.art === "pptx";
    // Nicht auf das Vollbild warten: Manche Umgebungen beantworten die
    // Bitte nie. Die Vorführung startet so oder so.
    (p.art === "pdf" ? rahmen : buehne)
      ?.requestFullscreen?.()
      .then(() => (vollbild = !!document.fullscreenElement))
      .catch(() => {});
    const d = dc.api(rahmen);
    if (p.art === "pptx" && d) {
      try {
        await dc.fuehreVor(d, lage.folie);
      } finally {
        startet = false;
      }
      dc.fokussiere(rahmen);
      void frageLage();
    } else startet = false;
  }

  /** Beendet Vorführung und Vollbild, bevor ein Artikel aufgeht. Sonst nähme
      das Vollbild im verdeckten Tab alle Klicks an (0.4.7). */
  async function verlasseVorfuehrung() {
    if (lage.vorfuehrung) await Promise.resolve(dc.api(rahmen)?.execute("show.end", {})).catch(() => {});
    vollbild = false;
    lage = { ...lage, vorfuehrung: false };
    if (!document.fullscreenElement) return;
    // Manche Umgebungen beantworten die Bitte nie; länger als eine halbe Sekunde wartet niemand.
    await Promise.race([Promise.resolve(document.exitFullscreen?.()).catch(() => {}), new Promise((r) => setTimeout(r, 500))]);
  }

  function beendeVollbild() {
    vollbild = false;
    if (document.fullscreenElement) void document.exitFullscreen?.();
  }

  function vollbildWechsel() {
    if (document.fullscreenElement) return void (vollbild = true);
    vollbild = false;
    if (lage.vorfuehrung) void dc.api(rahmen)?.execute("show.end", {});
  }

  // ---------- Folienüberblick ----------

  let ueberblick = $state<{ titel: string; bild: string }[] | null>(null);

  async function zeigeUeberblick() {
    const d = dc.api(rahmen);
    if (!d) return;
    ueberblick = [];
    const liste = await dc.folien(d);
    for (const [i, f] of liste.entries()) {
      if (ueberblick === null) return;
      ueberblick = [...ueberblick, { titel: f.titel, bild: await dc.folienbild(d, i, 0.25).catch(() => "") }];
    }
  }

  async function springe(folie: number) {
    ueberblick = null;
    const d = dc.api(rahmen);
    if (!d) return;
    if (lage.vorfuehrung) await d.execute("show.start", { from: folie });
    else await d.execute("slide.go", { index: folie });
    dc.fokussiere(rahmen);
    void frageLage();
  }

  // ---------- Sprecheransicht ----------

  // Die Seite steht in {#key}, Bereich und Kennung ändern sich also nicht.
  const kanal = untrack(() => sprecherkanal(bereich, kennung));
  let sprecherDa = false;
  kanal.onmessage = (e: MessageEvent<Sprechernachricht>) => {
    const n = e.data;
    if (n.art === "hallo") {
      sprecherDa = true;
      void sendeStand();
    } else if (n.art === "gehe") void springe(n.folie);
  };

  async function sendeStand() {
    const d = dc.api(rahmen);
    if (!sprecherDa || !d || !p) return;
    const liste = await dc.folien(d).catch(() => []);
    const i = lage.folie;
    const [bild, naechstes] = await Promise.all([
      dc.folienbild(d, i, 0.6).catch(() => ""),
      i + 1 < liste.length ? dc.folienbild(d, i + 1, 0.4).catch(() => "") : Promise.resolve(""),
    ]);
    kanal.postMessage({
      art: "stand",
      name: p.name,
      folie: i,
      anzahl: liste.length,
      titel: liste[i]?.titel ?? "",
      notizen: liste[i]?.notizen ?? "",
      naechsterTitel: liste[i + 1]?.titel ?? null,
      bild,
      naechstesBild: naechstes,
      vorfuehrung: lage.vorfuehrung,
    } satisfies Sprechernachricht);
  }

  async function oeffneSprecher() {
    try {
      await loeseFenster(sprecherseite(bereich, kennung));
    } catch (f) {
      z.melde(`Die Sprecheransicht ließ sich nicht öffnen: ${fehlertext(f)}`, null, "fehler");
    }
  }

  onDestroy(() => {
    abmelden();
    aufhoeren();
    clearInterval(takt);
    kanal.close();
  });

  // ---------- Verweise ----------

  let setzen = $state(false);
  let neuerVerweis = $state<{ folie: number; x: number; y: number } | null>(null);
  /** Der markierte Text, auf den ein Verweis soll. */
  let neueTextstelle = $state<dc.Textstelle | null>(null);
  /** Die Text-Verweise der aktuellen Folie; sie stecken in der Datei selbst. */
  let texte = $state<dc.Textverweis[]>([]);
  let textfolie = -1;
  /** Die Liste der Vorschläge neben der Präsentation ist offen (0.4.3). */
  let vorschlaege = $state(false);

  async function ladeTexte() {
    const d = dc.api(rahmen);
    if (!d || !geladen) return;
    const folie = lage.folie;
    try {
      const liste = await dc.textverweise(d, folie);
      if (folie === lage.folie) {
        texte = liste;
        textfolie = folie;
      }
    } catch {
      // Beim nächsten Folienwechsel noch einmal.
    }
  }

  /** Mit markiertem Text bekommt dieser den Verweis, sonst wird eine Stelle angeklickt. */
  async function verweisKnopf() {
    if (setzen) return void (setzen = false);
    const d = dc.api(rahmen);
    const stelle = d ? await dc.markierterText(d).catch(() => null) : null;
    if (stelle) neueTextstelle = stelle;
    else setzen = true;
  }

  async function verlinkeText(a: Kurz) {
    const stelle = neueTextstelle;
    neueTextstelle = null;
    const d = dc.api(rahmen);
    if (!stelle || !d) return;
    try {
      await dc.verlinke(d, stelle, a.kennung, a.titel);
      z.melde(`„${stelle.text.trim()}“ verweist jetzt auf „${a.titel}“. Speichern nicht vergessen.`);
    } catch (f) {
      z.melde(`Der Verweis ließ sich nicht setzen: ${fehlertext(f)}`, null, "fehler");
    }
    await ladeTexte();
  }

  async function entlinkeText(t: dc.Textverweis) {
    const d = dc.api(rahmen);
    if (!d) return;
    try {
      await dc.entlinke(d, t);
    } catch (f) {
      z.melde(`Der Verweis ließ sich nicht entfernen: ${fehlertext(f)}`, null, "fehler");
    }
    await ladeTexte();
  }

  function oeffneFremdenLink(adresse: string) {
    if (!/^https?:\/\//i.test(adresse)) return;
    oeffneAdresse(adresse).catch((f) => z.melde(`Der Link ließ sich nicht öffnen: ${fehlertext(f)}`, null, "fehler"));
  }

  const hierVerweise = $derived((p?.verweise ?? []).map((v, i) => ({ v, i })).filter(({ v }) => v.folie === lage.folie));

  function marke(v: Folienverweis) {
    const f = lage.folienfeld;
    if (!f) return null;
    return { left: f[0] + ((f[2] - f[0]) * v.x) / 100, top: f[1] + ((f[3] - f[1]) * v.y) / 100 };
  }

  function klickAufFolie(e: MouseEvent) {
    // Mit der Tastatur (Eingabe oder Leertaste) gibt es keinen Mauspunkt: Die Marke kommt in die Mitte.
    if (e.detail === 0) return void (neuerVerweis = { folie: lage.folie, x: 50, y: 50 });
    const ziel = e.currentTarget as HTMLElement;
    const r = ziel.getBoundingClientRect();
    const ort = dc.aufFolie(lage.folienfeld, e.clientX - r.left, e.clientY - r.top);
    if (!ort) return z.melde("Bitte auf die Folie selbst klicken.");
    neuerVerweis = { folie: lage.folie, ...ort };
  }

  type Stand = { name: string; nur: boolean; verweise: Folienverweis[]; freigabe: Freigabe };
  const standVon = (a: Praesentationsansicht): Stand => ({
    name: a.name, nur: a.nur_spielleitung, verweise: a.verweise, freigabe: a.freigabe ?? { spieler: [], gruppen: [] },
  });
  const gleich = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);
  const ohne = (alle: Folienverweis[], weg: Folienverweis[]) => alle.filter((v) => !weg.some((w) => gleich(v, w)));
  /** Bringt nur zurück, was seit `von` niemand sonst geändert hat. */
  const zurueckAuf = (jetzt: Stand, von: Stand, nach: Stand): Stand => ({
    name: jetzt.name === von.name ? nach.name : jetzt.name,
    ...(jetzt.nur === von.nur && gleich(jetzt.freigabe, von.freigabe) ? { nur: nach.nur, freigabe: nach.freigabe } : { nur: jetzt.nur, freigabe: jetzt.freigabe }),
    verweise: [...ohne(jetzt.verweise, ohne(von.verweise, nach.verweise)), ...ohne(ohne(nach.verweise, von.verweise), jetzt.verweise)],
  });

  /**
   * Ändert den frisch geladenen Stand, nicht den angezeigten: Sonst nähme ein
   * zweites Fenster zurück, was inzwischen geändert wurde, auch „Nur für die
   * Spielleitung“.
   */
  async function aendere(neu: (jetzt: Stand) => Partial<Stand>, beschreibung: string) {
    if (!p) return;
    const gilt = dieseAnmeldung();
    const schreibe = (rechne: (jetzt: Stand) => Stand, immer = false) =>
      nacheinander(`praesentation:${bereich}:${kennung}`, async () => {
        const vorher = standVon(await ladePraesentation(bereich, kennung));
        const s = rechne(vorher);
        if (!immer && gleich(s, vorher)) throw UNVERAENDERT;
        p = await aenderePraesentation(bereich, kennung, s.name, s.nur, s.verweise, gleich(s.freigabe, vorher.freigabe) ? null : s.freigabe);
        if (gilt()) praesentationsnamen[kennung] = p.name;
        stosseLesenAn(bereich);
        return { vorher, nachher: standVon($state.snapshot(p) as Praesentationsansicht) };
      });
    try {
      const { vorher, nachher } = await schreibe((jetzt) => ({ ...jetzt, ...neu(jetzt) }), true);
      z.verlauf.merke({
        name: beschreibung,
        zurueck: async () => void (await schreibe((jetzt) => zurueckAuf(jetzt, nachher, vorher))),
        wieder: async () => void (await schreibe((jetzt) => zurueckAuf(jetzt, vorher, nachher))),
      });
    } catch (f) {
      z.melde(`Die Präsentation ließ sich nicht ändern: ${fehlertext(f)}`, null, "fehler");
    }
  }

  function waehleArtikel(a: Kurz) {
    const n = neuerVerweis;
    neuerVerweis = null;
    setzen = false;
    if (!p || !n) return;
    void aendere((jetzt) => ({ verweise: [...jetzt.verweise, { ...n, artikel: a.kennung }] }), `Verweis auf „${a.titel}“ gesetzt`);
  }

  function entferne(i: number) {
    if (!p) return;
    const weg = $state.snapshot(p.verweise[i]) as Folienverweis;
    const titel = p.artikel[weg.artikel]?.titel ?? "gelöschten Artikel";
    void aendere((jetzt) => ({ verweise: ohne(jetzt.verweise, [weg]) }), `Verweis auf „${titel}“ entfernt`);
  }

  async function oeffneArtikel(kennung: string) {
    if (lage.vorfuehrung || document.fullscreenElement) await verlasseVorfuehrung();
    z.flaeche.oeffne(artikelseite(bereich, kennung));
  }

  // ---------- Einstellungen ----------

  let einstellungen = $state(false);
  let neuerName = $state("");

  let verwerfen = $state<(() => void) | null>(null);

  /** Ein getippter Name geht nicht ohne Nachfrage verloren. */
  function schliesseEinstellungen() {
    const zu = () => void (einstellungen = false);
    if (p && neuerName.trim() && neuerName.trim() !== p.name) verwerfen = zu;
    else zu();
  }

  function oeffneEinstellungen() {
    neuerName = p?.name ?? "";
    einstellungen = true;
  }

  async function wirfWeg() {
    if (!p) return;
    const name = p.name;
    try {
      let eintrag = await wirfPraesentationWeg(bereich, kennung);
      weggeworfen = true;
      z.verlauf.merke({
        name: `„${name}“ in den Papierkorb gelegt`,
        zurueck: async () => {
          await holeAusPapierkorb(eintrag);
          weggeworfen = false;
          stosseLesenAn(bereich);
        },
        wieder: async () => {
          eintrag = await wirfPraesentationWeg(bereich, kennung);
          weggeworfen = true;
          stosseLesenAn(bereich);
        },
      });
      stosseLesenAn(bereich);
      z.melde(`„${name}“ liegt im Papierkorb.`);
      z.flaeche.zeige(praesentationenseite(bereich));
    } catch (f) {
      z.melde(`Die Präsentation ließ sich nicht wegwerfen: ${fehlertext(f)}`, null, "fehler");
    }
  }

  const groesse = (b: number) => (b >= 1e6 ? `${(b / 1e6).toLocaleString("de-DE", { maximumFractionDigits: 1 })} MB` : `${Math.max(1, Math.round(b / 1e3))} KB`);

  // ---------- Als PDF speichern (Schritt 11) ----------

  let druckt = $state(false);

  /** Eine PDF wird kopiert; eine PowerPoint geht Folie für Folie ins Druckfenster, ohne ausgeblendete Folien und Notizen. */
  async function alsPdf() {
    if (!p || druckt) return;
    druckt = true;
    try {
      if (p.art === "pdf") {
        const ziel = await speicherePraesentationAlsPdf(bereich, kennung);
        if (ziel) z.melde(`„${p.name}“ ist gespeichert: ${ziel}`);
      } else {
        const d = dc.api(rahmen);
        if (!d) return;
        const anzahl = await dc.druckeFolien(d, p.name);
        if (anzahl === 0) z.melde("Es gibt keine Folie zum Speichern.");
        else z.melde(`${anzahl} ${anzahl === 1 ? "Folie geht" : "Folien gehen"} ins Druckfenster. Dort „Als PDF speichern“ oder „Microsoft Print to PDF“ wählen.`);
      }
    } catch (f) {
      z.melde(`Die Präsentation ließ sich nicht als PDF speichern: ${fehlertext(f)}`, null, "fehler");
    } finally {
      druckt = false;
    }
  }

  // ---------- Notiz zur Folie (Schritt 11) ----------

  let notizOffen = $state(false);
  // Eine angefangene Notiz speichert die App beim Verlassen von selbst; nur „Abbrechen“ verwirft sie.
  const notizfeld = new Notizfeld("Deine Notiz zu einer Präsentation");
  const notizZeigen = $derived(notizOffen && notizfeld.offen !== null);
  let nurFuerMich = $state(true);
  $effect(() => {
    if (!leseecken[bereich]) ladeLeseecke(bereich).catch(() => {});
  });
  /** Bei einer PDF gibt es keine Folie, die Notiz gilt der ganzen Präsentation. */
  const notizfolie = $derived(p?.art === "pptx" ? lage.folie : null);
  const hierNotizen = $derived((leseecken[bereich]?.notiz ?? []).filter((n) => n.praesentation === kennung && (n.folie ?? null) === notizfolie));

  /** Klappt das Notizfeld auf oder zu. Zugeklappt behält es, was darin steht. */
  function schalteNotiz() {
    notizOffen = !notizZeigen;
    if (notizOffen && notizfeld.offen === null) void notizfeld.oeffne("neu", {}, speichereFolienNotiz);
  }

  /** Liefert, ob die Notiz gespeichert ist. */
  async function speichereFolienNotiz(): Promise<boolean> {
    const gilt = dieseAnmeldung();
    const text = notizfeld.text.trim();
    const neu = { id: "", artikel: "", praesentation: kennung, folie: notizfolie, text, fuer_admin: z.schutz?.spieler ? !nurFuerMich : false, geaendert: new Date().toISOString() };
    const aendern = (ecke: import("../lib/kern").LeseEcke) => ({ ...ecke, notiz: [...(ecke.notiz ?? []), neu] });
    try {
      const vorher = await aendereLeseecke(bereich, aendern);
      if (!gilt()) return true;
      z.verlauf.merke({ name: "Notiz zur Folie angelegt", zurueck: () => setzeLeseecke(bereich, vorher), wieder: () => wiederholeLeseecke(bereich, vorher) });
      z.melde("Die Notiz liegt in deiner Lese-Ecke.");
      return true;
    } catch (f) {
      if (gilt()) z.melde(`Die Notiz ließ sich nicht speichern: ${fehlertext(f)}`, null, "fehler");
      return false;
    }
  }
</script>

<svelte:document onfullscreenchange={vollbildWechsel} />

<div class="praesentation">
  <header class="kopf">
    <div>
      <h1>{p?.name ?? "Präsentation"}</h1>
      {#if p}
        <p class="leise klein">
          {p.art.toUpperCase()} · {groesse(p.groesse)}{verwalten && p.nur_spielleitung ? " · nur für die Spielleitung" : ""}
          {#if p.art === "pptx" && verwalten}
            · <span aria-live="polite">{speichert ? "wird gespeichert …" : ungespeichert ? "ungespeicherte Änderungen" : geladen ? "gespeichert" : "lädt …"}</span>
          {/if}
        </p>
      {/if}
    </div>
    <div class="werkzeuge" role="toolbar" aria-label="Präsentation">
      <Knopf art="haupt" onclick={fuehreVor} disabled={!p || (p.art === "pptx" && !geladen)}>Vorführen</Knopf>
      {#if p?.art === "pptx"}
        {#if verwalten}<Knopf art="neben" onclick={speichere} disabled={!ungespeichert || speichert}><Zeichen name="sichern" /> Speichern</Knopf>{/if}
        <Knopf art="still" onclick={zeigeUeberblick} disabled={!geladen}>Folienüberblick</Knopf>
        {#if verwalten}
          <Knopf art="still" onclick={oeffneSprecher} disabled={!geladen}>Sprecheransicht</Knopf>
          <Knopf art={setzen ? "haupt" : "still"} aria-pressed={setzen} onclick={verweisKnopf} disabled={!geladen}><Zeichen name="verweis" /> Verweis setzen</Knopf>
          <Knopf art={vorschlaege ? "haupt" : "still"} aria-pressed={vorschlaege} onclick={() => (vorschlaege = !vorschlaege)} disabled={!geladen || lage.vorfuehrung}>Verweise vorschlagen</Knopf>
        {/if}
      {/if}
      <Knopf art="still" onclick={alsPdf} disabled={!p || druckt || (p.art === "pptx" && !geladen)}>Als PDF speichern</Knopf>
      <Knopf art={notizZeigen ? "haupt" : "still"} aria-pressed={notizZeigen} onclick={schalteNotiz} disabled={!p}><Zeichen name="stift" /> {p?.art === "pptx" ? "Notiz zur Folie" : "Notiz"}</Knopf>
      {#if verwalten}<Knopf art="still" onclick={oeffneEinstellungen} disabled={!p}>Name und Sichtbarkeit</Knopf>{/if}
    </div>
  </header>

  {#if fehler}<Hinweis art="warnung">{fehler}</Hinweis>{/if}
  {#if notizZeigen && p}
    <form class="folienotiz" onsubmit={(e) => (e.preventDefault(), void notizfeld.speichere())} aria-label="Notiz zur Folie">
      <label class="klein" for="folienotiz-text">{notizfolie === null ? `Notiz zu „${p.name}“` : `Notiz zu Folie ${notizfolie + 1}`}, sie kommt in deine Lese-Ecke</label>
      <textarea id="folienotiz-text" bind:value={notizfeld.text} readonly={notizfeld.speichert} rows="3" placeholder="Deine Notiz …"></textarea>
      <div class="reihe">
        {#if z.schutz?.spieler}<label class="haken klein"><input type="checkbox" bind:checked={nurFuerMich} /> Nur für mich</label>{/if}
        <Knopf art="haupt" type="submit" disabled={!notizfeld.text.trim() || notizfeld.speichert}>In die Lese-Ecke</Knopf>
        <Knopf art="still" onclick={() => notizfeld.schliesse()}>Abbrechen</Knopf>
      </div>
      {#if hierNotizen.length}
        <ul class="hiernotizen klein">
          {#each hierNotizen as n (n.id)}<li>{lesbar(n.text)}</li>{/each}
        </ul>
      {/if}
    </form>
  {/if}
  {#if setzen}<Hinweis art="info">Klicke auf die Stelle der Folie, an die der Verweis soll. Danach wählst du den Artikel. Soll ein Wort den Verweis tragen, markiere es vorher im Text und drücke dann „Verweis setzen“.</Hinweis>{/if}

  {#if p?.art === "pdf"}
    <iframe class="rahmen" title="PDF {p.name}" src={dateiUrl(p.datei)} bind:this={rahmen}></iframe>
    <p class="leise klein">Bei PDF-Dateien gibt es keine Verweise auf Folien und keine Bearbeitung.</p>
  {:else if p}
    <div class="flaeche">
      <div class="buehne" class:vollbild bind:this={buehne}>
        <iframe class="rahmen" title="Präsentations-Editor" src={dc.DECKCRAFT_ADRESSE} allow="fullscreen; clipboard-read; clipboard-write" bind:this={rahmen}></iframe>
        <div class="ebene" class:setzen>
          {#if setzen}
            <button type="button" class="klickflaeche" aria-label="Stelle für den Verweis wählen. Mit der Eingabetaste kommt die Marke in die Mitte der Folie." onclick={klickAufFolie}></button>
          {/if}
          {#each hierVerweise as { v, i } (i)}
            {@const ort = marke(v)}
            {@const a = p.artikel[v.artikel]}
            {#if ort}
              <button
                type="button"
                class="marke"
                class:verwaist={!a}
                style:left="{ort.left}px"
                style:top="{ort.top}px"
                title={a ? a.titel : "gelöschter Artikel"}
                aria-label={a ? `Zum Artikel ${a.titel}` : "Verweis auf einen gelöschten Artikel"}
                onclick={() => a && oeffneArtikel(v.artikel)}
              >
                {#if a?.bild}<img src={dateiUrl(a.bild, 240)} alt="" />{:else}{(a?.titel ?? "?").slice(0, 1).toUpperCase()}{/if}
              </button>
            {/if}
          {/each}
        </div>
      </div>
      {#if vorschlaege && verwalten && geladen && !lage.vorfuehrung}
        <Folienvorschlaege
          {bereich}
          editor={() => dc.api(rahmen)}
          ongesetzt={(text) => z.melde(text)}
          ongelesen={() => void ladeTexte()}
          onspringe={(folie) => void springe(folie)}
          onschliessen={() => (vorschlaege = false)}
        />
      {/if}
    </div>
    <section class="verweise" aria-label="Verweise auf dieser Folie">
      <span class="leise klein">Folie {lage.folie + 1}:</span>
      {#if hierVerweise.length === 0 && texte.length === 0}<span class="leise klein">keine Verweise</span>{/if}
      {#each texte as t (`${t.form}:${t.zelle ?? ""}:${t.von}`)}
        <span class="verweis">
          <span class="leise">„{t.text.trim()}“</span>
          <a href="#{artikelseite(bereich, t.kennung)}" onclick={(e) => (e.preventDefault(), oeffneArtikel(t.kennung))}>{t.titel || "Artikel"}</a>
          {#if verwalten}<Knopf art="still" aria-label="Verweis von „{t.text.trim()}“ entfernen" onclick={() => entlinkeText(t)}>×</Knopf>{/if}
        </span>
      {/each}
      {#each hierVerweise as { v, i } (i)}
        {@const a = p.artikel[v.artikel]}
        <span class="verweis">
          {#if a}
            <a href="#{artikelseite(bereich, v.artikel)}" onclick={(e) => (e.preventDefault(), oeffneArtikel(v.artikel))}>{a.titel}</a>
          {:else}<span class="leise">gelöschter Artikel</span>{/if}
          {#if verwalten}<Knopf art="still" aria-label="Verweis auf {a?.titel ?? 'gelöschten Artikel'} entfernen" onclick={() => entferne(i)}>×</Knopf>{/if}
        </span>
      {/each}
    </section>
  {/if}
  {#if p?.art === "pptx"}<p class="leise klein hinweis">{verwalten ? "Bearbeiten und Vorführen mit DeckCraft." : "Ansehen und Vorführen mit DeckCraft. Was du an den Folien änderst, wird nicht gespeichert."}</p>{/if}
</div>

{#snippet dialog(titel: string, schliessen: () => void, inhalt: import("svelte").Snippet, mitVorschlaegen = false)}
  <div class="hintergrund" use:dialogfokus={schliessen}>
    <div class="dialog" class:hoch={mitVorschlaegen} role="dialog" aria-modal="true" aria-label={titel}>
      <div class="dialogkopf">
        <h2>{titel}</h2>
        <Knopf art="still" aria-label="Schließen" onclick={schliessen}>×</Knopf>
      </div>
      <div class="inhalt" data-zuerst>{@render inhalt()}</div>
    </div>
  </div>
{/snippet}

{#if neuerVerweis}
  {#snippet wahl()}
    <Artikelwahl {bereich} beschriftung="Artikel für den Verweis" onwahl={waehleArtikel} />
  {/snippet}
  {@render dialog("Verweis auf Folie " + (neuerVerweis.folie + 1), () => (neuerVerweis = null), wahl, true)}
{/if}

{#if neueTextstelle}
  {#snippet textwahl()}
    <Artikelwahl {bereich} beschriftung="Artikel für den Verweis" onwahl={verlinkeText} />
  {/snippet}
  {@render dialog(`Verweis auf „${neueTextstelle.text.trim()}“`, () => (neueTextstelle = null), textwahl, true)}
{/if}

{#if ueberblick}
  {#snippet folienliste()}
    <ol class="folien">
      {#each ueberblick! as f, i (i)}
        <li>
          <button type="button" onclick={() => springe(i)} aria-label="Folie {i + 1}: {f.titel}">
            {#if f.bild}<img src="data:image/png;base64,{f.bild}" alt="" />{:else}<span class="leer"></span>{/if}
            <span class="klein">{i + 1}. {f.titel}</span>
          </button>
        </li>
      {/each}
    </ol>
  {/snippet}
  {@render dialog("Folienüberblick", () => (ueberblick = null), folienliste)}
{/if}

{#if einstellungen && p}
  {#snippet einst()}
    {@const nur = p!.nur_spielleitung}
    <form
      class="spalte"
      onsubmit={(e) => {
        e.preventDefault();
        einstellungen = false;
        const name = neuerName;
        void aendere(() => ({ name }), "Präsentation umbenannt");
      }}
    >
      <label class="zeile"><span>Name</span><input bind:value={neuerName} aria-label="Name der Präsentation" /></label>
      <div class="reihe">
        <Knopf art="haupt" type="submit" disabled={!neuerName.trim() || neuerName.trim() === p!.name}>Umbenennen</Knopf>
      </div>
    </form>
    <label class="haken">
      <input type="checkbox" checked={nur} onchange={(e) => {
          const geheim = e.currentTarget.checked;
          void aendere(() => ({ nur: geheim }), geheim ? "Nur für die Spielleitung" : "Für alle sichtbar");
        }} />
      Nur für die Spielleitung
    </label>
    <Freigabewahl
      geheim={nur}
      freigabe={p!.freigabe ?? null}
      beschriftung="Die Präsentation trotzdem sehen"
      onaendern={(fg) => void aendere(() => ({ nur: true, freigabe: fg ?? { spieler: [], gruppen: [] } }), "Freigabe der Präsentation geändert")}
    />
    <div class="reihe">
      <Knopf art="still" onclick={() => ((einstellungen = false), wirfWeg())}><Zeichen name="papierkorb" /> In den Papierkorb</Knopf>
    </div>
  {/snippet}
  {@render dialog("Name und Sichtbarkeit", schliesseEinstellungen, einst)}
{/if}

{#if verwerfen}
  <Rueckfrage
    titel="Eingaben verwerfen?"
    text="Der eingegebene Name ist noch nicht gespeichert."
    knopf="Verwerfen"
    nein="Weiter bearbeiten"
    gefahr
    onja={() => (verwerfen?.(), (verwerfen = null))}
    onnein={() => (verwerfen = null)}
  />
{/if}

<style>
  .folienotiz {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
  }
  .folienotiz .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: center;
  }
  .hiernotizen {
    margin: 0;
    padding-left: var(--abstand-4);
  }
  .praesentation {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    height: calc(100svh - 9rem);
    min-height: 28rem;
  }
  .kopf {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
    align-items: flex-end;
    justify-content: space-between;
  }
  h1 {
    margin: 0;
    font-family: var(--schrift-titel);
  }
  h2 {
    margin: 0;
    font-family: var(--schrift-titel);
    font-size: var(--text-gross);
  }
  p {
    margin: 0;
  }
  .werkzeuge,
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: center;
  }
  .flaeche {
    display: flex;
    flex: 1;
    gap: var(--abstand-3);
    min-height: 0;
  }
  .buehne {
    position: relative;
    flex: 1;
    min-width: 0;
    min-height: 0;
  }
  .rahmen {
    display: block;
    flex: 1;
    width: 100%;
    height: 100%;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
  }
  .vollbild .rahmen {
    border: 0;
    border-radius: 0;
  }
  .ebene {
    position: absolute;
    inset: var(--rahmen);
    pointer-events: none;
  }
  .vollbild .ebene {
    inset: 0;
  }
  .klickflaeche {
    position: absolute;
    inset: 0;
    border: 0;
    background: color-mix(in srgb, var(--akzent) 8%, transparent);
    cursor: crosshair;
    pointer-events: auto;
  }
  .marke {
    position: absolute;
    display: grid;
    place-items: center;
    overflow: hidden;
    width: 28px;
    height: 28px;
    padding: 0;
    border: 2px solid var(--flaeche-0);
    border-radius: var(--ecke-rund);
    background: var(--akzent);
    box-shadow: var(--schatten-2);
    color: var(--flaeche-0);
    font-weight: 700;
    transform: translate(-50%, -50%);
    cursor: pointer;
    pointer-events: auto;
  }
  .marke img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .marke.verwaist {
    background: var(--text-leise);
  }
  .marke:focus-visible {
    outline: 2px solid var(--text);
    outline-offset: 2px;
  }
  .verweise {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1) var(--abstand-3);
    align-items: center;
  }
  .verweis {
    display: inline-flex;
    gap: var(--abstand-1);
    align-items: center;
  }
  .folien {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(10rem, 1fr));
    gap: var(--abstand-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .folien button {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    width: 100%;
    padding: var(--abstand-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    text-align: left;
    cursor: pointer;
  }
  .folien img,
  .folien .leer {
    width: 100%;
    aspect-ratio: 16 / 9;
    object-fit: contain;
    background: var(--flaeche-2);
  }
  .hintergrund {
    position: fixed;
    inset: var(--testband) 0 0 0;
    z-index: 50;
    display: grid;
    place-items: center;
    padding: var(--abstand-4);
    background: color-mix(in srgb, var(--flaeche-0) 60%, transparent);
  }
  .dialog {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    width: min(48rem, 100%);
    max-height: 100%;
    overflow: auto;
    padding: var(--abstand-5);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  /* 0.4.2 (E-149): Platz für die Trefferliste unter dem Suchfeld, sonst
     schneidet das Fenster schon den ersten Treffer ab. */
  .dialog.hoch {
    min-height: min(32rem, 100%);
  }
  .inhalt {
    display: contents;
  }
  .dialogkopf {
    display: flex;
    gap: var(--abstand-2);
    align-items: center;
    justify-content: space-between;
  }
  .spalte {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  .zeile {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .zeile span {
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  input:not([type="checkbox"]) {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .haken {
    display: inline-flex;
    gap: var(--abstand-2);
    align-items: center;
    cursor: pointer;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
