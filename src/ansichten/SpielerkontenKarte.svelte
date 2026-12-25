<script lang="ts">
  // Spielerkonten (Schritt 8): Die Spielleitung legt Konten an, ordnet sie
  // Gruppen zu, sperrt sie und setzt sie zurück. Ein Spieler ist ein Konto
  // in dieser App, kein Spieler-Charakter im Wiki.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import {
    aendereKonto,
    benenneGruppeUm,
    benenneSpielleitung,
    ladeFreigabenFuer,
    setzeSpielleitungsgruppen,
    type Ansichtsziel,
    type Freigabeeintrag,
    fehlertext,
    hoere,
    ladeKonten,
    legeGruppeAn,
    legeKontoAn,
    loescheGruppe,
    loescheKonto,
    loescheKontoEndgueltig,
    setzeKontoZurueck,
    sperreKonto,
    stelleKontoWiederHer,
    type Kontenstand,
    type Kontoansicht,
    type Startbrief,
    erstelleSpielerpaket,
    ladePaketstand,
    type Paketstand,
    ladeKontoEin,
    ladeServerkonten,
    loescheServerkonto,
    type Serverkonten,
    type Serverkonto,
    ladeArchivkonten,
    ladeCloudkonten,
    type Spielercloud,
  } from "../lib/kern";
  import SpielercloudKarte from "./SpielercloudKarte.svelte";
  import { dieseAnmeldung } from "../lib/anmelderunde";
  import { uebernimmKonten } from "../lib/freigaben.svelte";
  import WikiHochladenKarte from "./WikiHochladenKarte.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();

  let stand = $state<Kontenstand | null>(null);
  let meldung = $state<{ art: "erfolg" | "fehler"; text: string } | null>(null);
  let beschaeftigt = $state(false);
  /** Ein frisches Startkennwort. Es ist nur dieses eine Mal zu sehen. */
  let brief = $state<Startbrief | null>(null);
  let kopiert = $state(false);

  let name = $state("");
  let anzeigename = $state("");
  let neueGruppen = $state<string[]>([]);
  let gruppenname = $state("");
  /** Das Konto, das gerade bearbeitet wird. */
  let bearbeitet = $state<{ kennung: string; anzeigename: string; gruppen: string[]; vorher: { anzeigename: string; gruppen: string[] } } | null>(null);
  /** Rückfrage vor Reset und Löschen. */
  let frage = $state<{ art: "zuruecksetzen" | "loeschen" | "endgueltig"; konto: Kontoansicht } | null>(null);

  const schutz = $derived(z.schutz?.eingerichtet === true);
  const aktive = $derived((stand?.konten ?? []).filter((k) => k.geloescht === null));
  const geloeschte = $derived((stand?.konten ?? []).filter((k) => k.geloescht !== null));
  const gruppenname_von = (kennung: string) => stand?.gruppen.find((g) => g.kennung === kennung)?.name ?? "?";

  const tagform = new Intl.DateTimeFormat("de-DE", { dateStyle: "medium", timeStyle: "short" });
  const zeit = (sekunden: number | null) => (sekunden ? tagform.format(new Date(sekunden * 1000)) : "noch nie");
  const STATUS: Record<string, string> = {
    aktiv: "aktiv",
    wartet: "wartet auf erste Anmeldung",
    abgelaufen: "Startkennwort abgelaufen",
    gesperrt: "gesperrt",
  };

  /** Das Konto der Spielleitung (Schritt 9), wie es im Formular steht. */
  let slName = $state("");
  let slAnzeige = $state("");
  let slGruppen = $state<string[]>([]);
  const sl = $derived(stand?.spielleitung ?? null);

  /** „Was sieht …“: für wen, und was je Welt eigens freigegeben ist. */
  let blick = $state<{ name: string; ziel: Ansichtsziel; welten: { name: string; eintraege: Freigabeeintrag[] }[] } | null>(null);

  /** Wie es um das Spielerpaket jedes Kontos steht (Schritt 10). */
  let pakete = $state<Record<string, Paketstand>>({});

  async function ladePakete(konten: Kontoansicht[]) {
    const neu: Record<string, Paketstand> = {};
    for (const k of konten.filter((k) => k.geloescht === null)) {
      try {
        neu[k.kennung] = await ladePaketstand(k.kennung);
      } catch {
        // Ohne Stand steht beim Konto nur der Knopf.
      }
    }
    pakete = neu;
  }

  const groesse = (bytes: number) =>
    bytes >= 1e9 ? `${(bytes / 1e9).toLocaleString("de-DE", { maximumFractionDigits: 1 })} GB` : `${Math.max(1, Math.round(bytes / 1e6)).toLocaleString("de-DE")} MB`;

  function paket(k: Kontoansicht) {
    tu(async () => {
      const fertig = await erstelleSpielerpaket(k.kennung);
      if (!fertig) return;
      const teile = [
        fertig.ganz ? "ganzes Paket" : "nur Änderungen",
        `${fertig.artikel} Artikel`,
        `${fertig.bilder} Bilder`,
        fertig.gesperrte_bilder ? `${fertig.gesperrte_bilder} davon noch verschlossen` : "",
        fertig.freigegebene_bilder ? `${fertig.freigegebene_bilder} freigegeben` : "",
        groesse(fertig.bytes),
      ].filter(Boolean);
      meldung = { art: "erfolg", text: `Das Paket für „${k.anzeigename}“ liegt unter ${fertig.datei} (${teile.join(", ")}).` };
    });
  }

  /** Wie die Konten auf dem Server stehen (Schritt 12b); `null` ohne Server. */
  let server = $state<Serverkonten | null>(null);
  let serverProblem = $state<string | null>(null);
  const aufServer = (kennung: string) => server?.konten.find((k) => k.kennung === kennung) ?? null;
  const SERVERSTATUS: Record<string, string> = { wartet: "Einladung offen", aktiv: "angemeldet", gesperrt: "gesperrt", ruht: "ruht, bis es in der Kontenliste steht" };

  /** Konten, die nur der Server kennt: Dieser PC hat sie nicht (mehr). */
  const nurServer = $derived(stand && server ? server.konten.filter((s) => !stand!.konten.some((k) => k.kennung === s.kennung)) : []);
  const nameVon = (s: Serverkonto) => s.anzeigename || s.name || `Konto ${s.kennung}`;
  let serverfrage = $state<Serverkonto | null>(null);

  function loescheAufServer() {
    const s = serverfrage;
    serverfrage = null;
    if (s) tu(async () => void (await loescheServerkonto(s.kennung)), `„${nameVon(s)}“ ist vom Server gelöscht.`);
  }

  /** Konten, für die schon ein Wiki auf dem Server liegt (0.5.8); `null`, solange das nicht bekannt ist. */
  let mitWiki = $state<string[] | null>(null);
  function ladeMitWiki() {
    Promise.resolve(ladeArchivkonten())
      .then((k) => (mitWiki = k ?? null))
      .catch(() => {});
  }

  async function ladeServer() {
    try {
      server = await ladeServerkonten();
      serverProblem = null;
    } catch (e) {
      serverProblem = fehlertext(e);
    }
    ladeMitWiki();
    // Schritt 12e: Feed und Notizen der Spieler, erst gemerkt, dann frisch.
    Promise.resolve(ladeCloudkonten(false))
      .then((c) => {
        if (c) cloud = c.konten;
        return ladeCloudkonten(true);
      })
      .then((c) => c && (cloud = c.konten))
      .catch(() => {});
  }

  /** Die Cloud der Spieler (Schritt 12e), je Konto. */
  let cloud = $state<Record<string, Spielercloud>>({});

  async function lade() {
    ladeServer();
    const gilt = dieseAnmeldung();
    try {
      stand = await ladeKonten();
      ladePakete(stand.konten);
      if (gilt()) uebernimmKonten(stand);
      const s = stand.spielleitung;
      if (s) {
        slName = s.eigener_name ? s.name : "";
        slAnzeige = s.eigener_name ? s.anzeigename : "";
        slGruppen = [...s.gruppen];
      }
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    }
  }

  $effect(() => {
    lade();
    let ab: (() => void) | undefined;
    let vorbei = false;
    let ab2: (() => void) | undefined;
    hoere<null>("konten", () => lade())
      ?.then((loese) => (vorbei ? loese() : (ab = loese)))
      .catch(() => {});
    hoere<Serverkonten>("serverkonten", (n) => (server = n.inhalt))
      ?.then((loese) => (vorbei ? loese() : (ab2 = loese)))
      .catch(() => {});
    let ab4: (() => void) | undefined;
    // Nach dem Hochladen hat ein neues Konto sein Wiki.
    hoere<{ laeuft: string | null }>("spielerarchiv", (n) => n.inhalt?.laeuft || ladeMitWiki())
      ?.then((loese) => (vorbei ? loese() : (ab4 = loese)))
      .catch(() => {});
    let ab3: (() => void) | undefined;
    hoere<Record<string, Spielercloud>>("cloudkonten", (n) => (cloud = n.inhalt))
      ?.then((loese) => (vorbei ? loese() : (ab3 = loese)))
      .catch(() => {});
    return () => {
      vorbei = true;
      ab?.();
      ab2?.();
      ab3?.();
      ab4?.();
    };
  });

  async function tu(arbeit: () => Promise<void>, erfolg?: string) {
    beschaeftigt = true;
    meldung = null;
    try {
      await arbeit();
      if (erfolg) meldung = { art: "erfolg", text: erfolg };
      await lade();
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    } finally {
      beschaeftigt = false;
    }
  }

  function legeAn(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    if (name.trim() === "") return;
    tu(async () => {
      brief = await legeKontoAn(name.trim(), anzeigename.trim(), neueGruppen);
      kopiert = false;
      name = "";
      anzeigename = "";
      neueGruppen = [];
    });
  }

  function gruppeAn(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    if (gruppenname.trim() === "") return;
    tu(async () => {
      await legeGruppeAn(gruppenname.trim());
      gruppenname = "";
    });
  }

  function benenne(kennung: string, alt: string) {
    const neu = prompt("Neuer Name der Gruppe", alt)?.trim();
    if (neu && neu !== alt) tu(() => benenneGruppeUm(kennung, neu));
  }

  function umschalten(liste: string[], kennung: string): string[] {
    return liste.includes(kennung) ? liste.filter((g) => g !== kennung) : [...liste, kennung];
  }

  function speichere() {
    if (!bearbeitet) return;
    const b = bearbeitet;
    tu(async () => {
      // Nur was hier geändert wurde, auf den frischen Stand: Sonst käme ein
      // Spieler in eine Gruppe zurück, aus der er inzwischen heraus ist.
      const jetzt = (await ladeKonten()).konten.find((k) => k.kennung === b.kennung) ?? b.vorher;
      const gruppen = [...jetzt.gruppen.filter((g) => b.gruppen.includes(g) || !b.vorher.gruppen.includes(g)), ...b.gruppen.filter((g) => !b.vorher.gruppen.includes(g) && !jetzt.gruppen.includes(g))];
      await aendereKonto(b.kennung, b.anzeigename === b.vorher.anzeigename ? jetzt.anzeigename : b.anzeigename, gruppen);
      bearbeitet = null;
    }, "Gespeichert.");
  }

  function speichereSpielleitung(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    tu(async () => {
      // Ohne neuen Spielernamen bleibt der bisherige; der Anzeigename zählt trotzdem.
      const name = slName.trim() || sl?.name || "";
      const anzeige = slAnzeige.trim();
      const eingetragen = slName.trim() !== "" || anzeige !== "" || !!sl?.eigener_name;
      if (eingetragen && (name !== sl?.name || anzeige !== sl?.anzeigename)) await benenneSpielleitung(name, anzeige);
      await setzeSpielleitungsgruppen(slGruppen);
      // Die Fensterleiste zeigt den neuen Namen.
      z.schutz = { ...z.schutz!, spielleitung: (await ladeKonten()).spielleitung ?? null };
    }, "Dein Konto ist gespeichert.");
  }

  /** Zeigt, was einem Spieler oder einer Gruppe in jeder Welt eigens freigegeben ist. */
  function schaue(name: string, ziel: Ansichtsziel) {
    tu(async () => {
      const welten = z.bereiche.filter((b) => b.art === "welt" && b.id);
      blick = {
        name,
        ziel,
        welten: await Promise.all(welten.map(async (w) => ({ name: w.name, eintraege: await ladeFreigabenFuer(w.id!, ziel) }))),
      };
    });
  }

  function fuehreAus() {
    if (!frage) return;
    const { art, konto } = frage;
    frage = null;
    if (art === "zuruecksetzen")
      tu(async () => {
        brief = await setzeKontoZurueck(konto.kennung);
        kopiert = false;
      });
    else if (art === "loeschen") tu(() => loescheKonto(konto.kennung), `„${konto.anzeigename}“ liegt im Papierkorb.`);
    else tu(() => loescheKontoEndgueltig(konto.kennung), `„${konto.anzeigename}“ ist endgültig gelöscht.`);
  }

  async function kopiere() {
    if (!brief) return;
    try {
      await navigator.clipboard.writeText(brief.link ?? `${brief.konto.name}\n${brief.startkennwort}`);
      kopiert = true;
    } catch {
      kopiert = false;
    }
  }
</script>

{#if schutz && sl}
  <Karte titel="Dein Konto als Spielleitung">
    <p class="leise">
      Du bist der einzige Spieler mit Spielleitung. Mit deinem Spielernamen und deinem Admin-Passwort meldest du dich an; Passwort, Zwei-Faktor und
      Notfall-Codes bleiben, wie sie sind. Über den Knopf mit deinem Namen oben in der Fensterleiste schaltest du die Spielleitung aus und siehst,
      was dein Konto sieht. Mit einem Klick bist du wieder Spielleitung.
    </p>
    <form class="neu" onsubmit={speichereSpielleitung} aria-label="Dein Konto als Spielleitung">
      <Textfeld beschriftung={`Spielername (bisher „${sl.name}“)`} bind:wert={slName} maxlength={40} autocomplete="off" />
      <Textfeld beschriftung="Anzeigename (frei)" bind:wert={slAnzeige} maxlength={40} autocomplete="off" />
      {#if (stand?.gruppen.length ?? 0) > 0}
        <fieldset class="gruppenwahl">
          <legend class="klein leise">Deine Gruppen</legend>
          {#each stand?.gruppen ?? [] as g (g.kennung)}
            <label><input type="checkbox" checked={slGruppen.includes(g.kennung)} onchange={() => (slGruppen = umschalten(slGruppen, g.kennung))} /> {g.name}</label>
          {/each}
        </fieldset>
      {/if}
      <div class="reihe">
        <Knopf type="submit" art="haupt" disabled={beschaeftigt}>Speichern</Knopf>
        <Knopf art="still" onclick={() => schaue(sl.anzeigename, { art: "ich" })} disabled={beschaeftigt}>Was sehe ich als Spieler?</Knopf>
      </div>
    </form>
  </Karte>
{/if}

<Karte titel="Spielerkonten">
  <p class="leise">
    Ein Spieler ist ein Konto in dieser App. Es regelt, was jemand sehen darf, und gehört nur ihm. Mit einem Spieler-Charakter im Wiki hat es
    nichts zu tun. Jeder bekommt genau ein Konto für die ganze App.
  </p>
  {#if !schutz}
    <Hinweis art="info">Spielerkonten gibt es erst mit einem Admin-Passwort. Richte es unter Einstellungen › Sicherheit ein.</Hinweis>
  {/if}
  {#if meldung}
    <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
  {/if}

  {#if brief}
    <div class="brief" role="status" data-testid="startbrief">
      {#if brief.link}
        <p><strong>Einladung für „{brief.konto.anzeigename}“</strong> (Spielername <code>{brief.konto.name}</code>)</p>
        <p class="kennwort"><code data-testid="einladungslink">{brief.link}</code></p>
        <p class="leise klein">
          Schick diesen Link dem Spieler, etwa per Discord oder Mail. Er ist nur jetzt zu sehen, gilt 7 Tage und nur einmal. Die Seite dahinter
          zeigt den Download der App und einen Code. Mit dem Code wählt er beim ersten Start ein eigenes Passwort.
        </p>
        {#if !brief.auf_server}
          <Hinweis art="warnung">Die Einladung ist noch nicht auf dem Server. Die App schickt sie nach, sobald er antwortet und dieser PC mit deinen anderen Geräten abgeglichen ist. Erst dann gilt der Link.</Hinweis>
        {/if}
        <p class="leise klein">Ohne Server geht es auch mit einem Spielerpaket und diesem Startkennwort: <code data-testid="startkennwort">{brief.startkennwort}</code></p>
      {:else}
        <p><strong>Startkennwort für „{brief.konto.anzeigename}“</strong> (Spielername <code>{brief.konto.name}</code>)</p>
        <p class="kennwort"><code data-testid="startkennwort">{brief.startkennwort}</code></p>
        <p class="leise klein">
          Gib es dem Spieler. Es ist nur jetzt zu sehen und gilt 7 Tage. Bei der ersten Anmeldung wählt er damit ein eigenes Passwort, danach
          gilt das Startkennwort nicht mehr.
        </p>
      {/if}
      <div class="reihe">
        <Knopf art="still" onclick={kopiere}>{kopiert ? "Kopiert" : "Kopieren"}</Knopf>
        <Knopf art="still" onclick={() => (brief = null)}>Ich habe es weitergegeben</Knopf>
      </div>
    </div>
  {/if}

  <form class="neu" onsubmit={legeAn} aria-label="Neues Spielerkonto">
    <Textfeld beschriftung="Spielername (zum Anmelden, ohne Leerzeichen)" bind:wert={name} maxlength={40} autocomplete="off" disabled={!schutz} />
    <Textfeld beschriftung="Anzeigename (frei)" bind:wert={anzeigename} maxlength={40} autocomplete="off" disabled={!schutz} />
    {#if (stand?.gruppen.length ?? 0) > 0}
      <fieldset class="gruppenwahl">
        <legend class="klein leise">Gruppen</legend>
        {#each stand?.gruppen ?? [] as g (g.kennung)}
          <label><input type="checkbox" checked={neueGruppen.includes(g.kennung)} onchange={() => (neueGruppen = umschalten(neueGruppen, g.kennung))} /> {g.name}</label>
        {/each}
      </fieldset>
    {/if}
    <div><Knopf type="submit" art="haupt" disabled={!schutz || beschaeftigt || name.trim() === ""}>Konto anlegen</Knopf></div>
  </form>

  {#if serverProblem}
    <Hinweis art="warnung">Den Stand auf dem Server konnte ich nicht abfragen: {serverProblem}</Hinweis>
  {/if}
  {#if aktive.length > 0}
    <!-- 0.4.1: Je Konto ein Block statt einer breiten Tabelle. In der
         schmalen Karte brachen die Spalten sonst Buchstabe für Buchstabe um. -->
    <ul class="konten" aria-label="Spielerkonten">
        {#each aktive as k (k.kennung)}
          <li class="konto" data-konto={k.name} aria-label="{k.anzeigename} ({k.name})">
            <div class="kopf"><strong>{k.anzeigename}</strong> <span class="klein leise">{k.name}</span></div>
            <dl class="angaben">
            <div><dt>Gruppen</dt><dd>{k.gruppen.map(gruppenname_von).join(", ") || "–"}</dd></div>
            <div><dt>Status</dt><dd>{STATUS[k.status]}{#if k.status === "wartet" && k.startkennwort_bis}<br /><span class="klein leise">bis {zeit(k.startkennwort_bis)}</span>{/if}</dd></div>
            <div><dt>Zwei-Faktor</dt><dd>{k.zweifaktor ? `an (${k.rueckhol_codes} Rückhol-Codes)` : "aus"}</dd></div>
            <div><dt>E-Mail</dt><dd>{k.email ? "hinterlegt" : "–"}</dd></div>
            <div><dt>Letzte Anmeldung</dt><dd>{zeit(k.letzte_anmeldung)}</dd></div>
            <div><dt>Spielerpaket</dt><dd data-testid="paketstand">
              {#if pakete[k.kennung]?.braucht_neues}
                <strong>braucht ein neues Paket</strong>
              {:else if pakete[k.kennung] && !pakete[k.kennung].moeglich}
                <span class="klein leise">erst nach „Passwort zurücksetzen“</span>
              {:else if pakete[k.kennung]?.letztes}
                {zeit(pakete[k.kennung].letztes)}<br /><span class="klein leise">{pakete[k.kennung].geaendert === 0 ? "seitdem nichts geändert" : `${pakete[k.kennung].geaendert} Artikel seitdem geändert`}</span>
              {:else}
                noch keins
              {/if}
            </dd></div>
            {#if server}
              {@const sk = aufServer(k.kennung)}
              <div><dt>Server</dt><dd data-testid="serverstand">
                {#if !sk}
                  <span class="klein leise">noch nicht dort</span>
                {:else}
                  {SERVERSTATUS[sk.status] ?? sk.status}
                  {#if sk.status === "wartet" && sk.einladung_bis}<br /><span class="klein leise">Link gilt bis {zeit(sk.einladung_bis)}</span>{/if}
                  {#if sk.geraete.length > 0}<br /><span class="klein leise">{sk.geraete.length} Gerät{sk.geraete.length === 1 ? "" : "e"}: {sk.geraete.map((g) => g.name).join(", ")}</span>{/if}
                  {#if mitWiki && !mitWiki.includes(k.kennung)}<br /><span class="klein warnung" data-testid="ohne-wiki">Noch kein Wiki für dieses Konto. „Wiki für Spieler hochladen“ schickt es hin.</span>{/if}
                  {@const c = cloud[k.kennung]}
                  {#if c}<br /><span class="klein leise" data-testid="cloudstand">{c.aus ? "Cloud aus" : c.verschluesselt ? "Cloud an, verschlüsselt" : c.geaendert ? "Cloud an" : "Cloud noch leer"}</span>{/if}
                {/if}
              </dd></div>
            {/if}
            </dl>
            <div class="aktionen">
              {#if server}
                <Knopf art="still" onclick={() => tu(async () => {
                      brief = await ladeKontoEin(k.kennung);
                      kopiert = false;
                    })} disabled={beschaeftigt}>Neuer Einladungslink</Knopf>
              {/if}
              <Knopf art="still" onclick={() => paket(k)} disabled={beschaeftigt || pakete[k.kennung]?.moeglich === false}>Spielerpaket erstellen …</Knopf>
              <Knopf art="still" onclick={() => (bearbeitet = { kennung: k.kennung, anzeigename: k.anzeigename, gruppen: [...k.gruppen], vorher: { anzeigename: k.anzeigename, gruppen: [...k.gruppen] } })} disabled={beschaeftigt}>Bearbeiten</Knopf>
              <Knopf art="still" onclick={() => schaue(k.anzeigename, { art: "konto", kennung: k.kennung })} disabled={beschaeftigt}>Was sieht {k.anzeigename}?</Knopf>
              <Knopf art="still" onclick={() => z.zeigeAls({ art: "konto", kennung: k.kennung })} disabled={beschaeftigt}>Ansehen</Knopf>
              {#if k.status === "gesperrt"}
                <Knopf art="still" onclick={() => tu(() => sperreKonto(k.kennung, false), `„${k.anzeigename}“ ist entsperrt.`)} disabled={beschaeftigt}>Entsperren</Knopf>
              {:else}
                <Knopf art="still" onclick={() => tu(() => sperreKonto(k.kennung, true), `„${k.anzeigename}“ ist gesperrt.`)} disabled={beschaeftigt}>Sperren</Knopf>
              {/if}
              <Knopf art="still" onclick={() => (frage = { art: "zuruecksetzen", konto: k })} disabled={beschaeftigt}>Passwort zurücksetzen</Knopf>
              <Knopf art="still" onclick={() => (frage = { art: "loeschen", konto: k })} disabled={beschaeftigt}>Löschen</Knopf>
            </div>
          </li>
        {/each}
    </ul>
  {:else if stand}
    <p class="leise">Noch kein Spielerkonto angelegt.</p>
  {/if}

  {#if blick}
    <div class="brief" role="region" aria-label={`Was sieht ${blick.name}?`} data-testid="freigabeblick">
      <p><strong>Was {blick.name} eigens freigegeben ist</strong></p>
      <p class="leise klein">Dazu kommt alles, was „Für alle“ ist. Hier stehen nur geheime Artikel, Absätze und Werte, die {blick.name} trotzdem sieht.</p>
      {#each blick.welten as w (w.name)}
        <p class="klein"><strong>{w.name}</strong></p>
        {#if w.eintraege.length === 0}
          <p class="leise klein">Nichts eigens freigegeben.</p>
        {:else}
          <ul class="papierkorb">
            {#each w.eintraege as e (e.kennung)}
              <li>
                {e.titel}
                <span class="klein leise">
                  {[e.artikel ? "ganzer Artikel" : "", e.absaetze ? `${e.absaetze} Absatz${e.absaetze === 1 ? "" : "e"}` : "", e.werte ? `${e.werte} Wert${e.werte === 1 ? "" : "e"}` : ""]
                    .filter(Boolean)
                    .join(", ")}
                </span>
              </li>
            {/each}
          </ul>
        {/if}
      {/each}
      <div class="reihe">
        <Knopf art="still" onclick={() => blick && z.zeigeAls(blick.ziel)}>So ansehen</Knopf>
        <Knopf art="still" onclick={() => (blick = null)}>Schließen</Knopf>
      </div>
    </div>
  {/if}

  {#if bearbeitet}
    <div class="bearbeiten" role="group" aria-label="Konto bearbeiten">
      <Textfeld beschriftung="Anzeigename" bind:wert={bearbeitet.anzeigename} maxlength={40} />
      {#if (stand?.gruppen.length ?? 0) > 0}
        <fieldset class="gruppenwahl">
          <legend class="klein leise">Gruppen</legend>
          {#each stand?.gruppen ?? [] as g (g.kennung)}
            <label><input type="checkbox" checked={bearbeitet.gruppen.includes(g.kennung)} onchange={() => bearbeitet && (bearbeitet.gruppen = umschalten(bearbeitet.gruppen, g.kennung))} /> {g.name}</label>
          {/each}
        </fieldset>
      {/if}
      <div class="reihe">
        <Knopf art="haupt" onclick={speichere} disabled={beschaeftigt}>Speichern</Knopf>
        <Knopf art="still" onclick={() => (bearbeitet = null)}>Abbrechen</Knopf>
      </div>
    </div>
  {/if}

  {#if frage}
    <div class="frage" role="alertdialog" aria-label="Rückfrage">
      {#if frage.art === "zuruecksetzen"}
        <p>
          Passwort von „{frage.konto.anzeigename}“ zurücksetzen? Das wirkt immer, auch wenn der Spieler alles verloren hat. Sein Passwort,
          seine Authenticator-App und seine Rückhol-Codes gelten danach nicht mehr, und er bekommt ein neues Startkennwort.
        </p>
      {:else if frage.art === "loeschen"}
        <p>„{frage.konto.anzeigename}“ in den Papierkorb legen? Das Konto meldet sich nicht mehr an. Seine Freigaben bleiben bis zum endgültigen Löschen. Sein Fach auf dem Server verschwindet nach 30 Tagen.</p>
      {:else}
        <p>„{frage.konto.anzeigename}“ endgültig löschen? Das lässt sich nicht rückgängig machen.</p>
      {/if}
      <div class="reihe">
        <Knopf art="haupt" onclick={fuehreAus}>{frage.art === "zuruecksetzen" ? "Zurücksetzen" : frage.art === "loeschen" ? "In den Papierkorb" : "Endgültig löschen"}</Knopf>
        <Knopf art="still" onclick={() => (frage = null)}>Abbrechen</Knopf>
      </div>
    </div>
  {/if}

  {#if geloeschte.length > 0}
    <details>
      <summary>Papierkorb ({geloeschte.length})</summary>
      <ul class="papierkorb">
        {#each geloeschte as k (k.kennung)}
          <li>
            {k.anzeigename} <span class="klein leise">({k.name})</span>
            <Knopf art="still" onclick={() => tu(() => stelleKontoWiederHer(k.kennung), `„${k.anzeigename}“ ist wieder da.`)} disabled={beschaeftigt}>Wiederherstellen</Knopf>
            <Knopf art="still" onclick={() => (frage = { art: "endgueltig", konto: k })} disabled={beschaeftigt}>Endgültig löschen</Knopf>
          </li>
        {/each}
      </ul>
    </details>
  {/if}

  {#if nurServer.length > 0}
    <details data-testid="nur-server">
      <summary>Nur auf dem Server ({nurServer.length})</summary>
      <p class="leise klein">
        Diese Konten kennt dieser PC nicht, etwa weil du eine ältere Sicherung zurückgespielt hast. Der Server behält sie, bis du sie hier löschst.
        {#if !server?.kennt_geloeschte}Dein Server ist noch älter als 0.4.9: Solange sie hier stehen, schickt die App ihm keine Konten.{/if}
      </p>
      <ul class="papierkorb">
        {#each nurServer as s (s.kennung)}
          <li>
            {nameVon(s)} <span class="klein leise">({SERVERSTATUS[s.status] ?? s.status}{s.fehlt_seit ? `, fehlt seit ${zeit(s.fehlt_seit)}` : ""})</span>
            <Knopf art="still" onclick={() => (serverfrage = s)} disabled={beschaeftigt}>Vom Server löschen</Knopf>
          </li>
        {/each}
      </ul>
    </details>
  {/if}
  {#if serverfrage}
    <div class="frage" role="alertdialog" aria-label="Rückfrage zum Server">
      <p>„{nameVon(serverfrage)}“ endgültig vom Server löschen? Der Spieler kommt damit nicht mehr herein, und sein Fach dort verschwindet. Das lässt sich nicht rückgängig machen.</p>
      <div class="reihe">
        <Knopf art="haupt" onclick={loescheAufServer}>Endgültig löschen</Knopf>
        <Knopf art="still" onclick={() => (serverfrage = null)}>Abbrechen</Knopf>
      </div>
    </div>
  {/if}
</Karte>

{#if server}
  <WikiHochladenKarte />
  <SpielercloudKarte konten={aktive} {cloud} />
{/if}

<Karte titel="Gruppen">
  <p class="leise">Gruppen sind nur Namen für Freigaben, etwa „Runde Dienstag“. Sie gehören zu keinem Wiki und zu keiner Kampagne. Die App legt keine von selbst an.</p>
  {#if (stand?.gruppen.length ?? 0) > 0}
    <ul class="gruppen">
      {#each stand?.gruppen ?? [] as g (g.kennung)}
        <li>
          {g.name}
          <span class="klein leise">({aktive.filter((k) => k.gruppen.includes(g.kennung)).length} Spieler)</span>
          <Knopf art="still" onclick={() => benenne(g.kennung, g.name)} disabled={beschaeftigt}>Umbenennen</Knopf>
          <Knopf art="still" onclick={() => schaue(`Gruppe ${g.name}`, { art: "gruppe", kennung: g.kennung })} disabled={beschaeftigt}>Was sieht die Gruppe?</Knopf>
          <Knopf art="still" onclick={() => tu(() => loescheGruppe(g.kennung), `Die Gruppe „${g.name}“ ist entfernt.`)} disabled={beschaeftigt}>Entfernen</Knopf>
        </li>
      {/each}
    </ul>
  {/if}
  <form class="reihe" onsubmit={gruppeAn} aria-label="Neue Gruppe">
    <div class="feld"><Textfeld beschriftung="Neue Gruppe" bind:wert={gruppenname} maxlength={40} disabled={!schutz} /></div>
    <Knopf type="submit" disabled={!schutz || beschaeftigt || gruppenname.trim() === ""}>Gruppe anlegen</Knopf>
  </form>
</Karte>

<style>
  .neu,
  .bearbeiten,
  .frage,
  .brief {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .brief,
  .frage {
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--akzent);
    border-radius: var(--ecke-1);
  }
  .kennwort code {
    font-size: var(--text-titel);
    letter-spacing: 0.08em;
    user-select: all;
    -webkit-user-select: all;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--abstand-2);
  }
  .feld {
    flex: 1;
    min-width: 12rem;
  }
  .gruppenwahl {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1) var(--abstand-3);
    border: none;
    padding: 0;
    margin: 0;
  }
  .konten {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    font-size: var(--text-klein);
  }
  .konto {
    padding-bottom: var(--abstand-3);
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .angaben {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(10rem, 1fr));
    gap: var(--abstand-2) var(--abstand-3);
    margin: var(--abstand-2) 0;
  }
  .angaben dt {
    color: var(--text-leise);
  }
  .angaben dd {
    margin: 0;
  }
  .aktionen {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
  }
  .gruppen,
  .papierkorb {
    margin: 0;
    padding-left: var(--abstand-4);
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .warnung {
    color: var(--warnung);
  }
</style>
