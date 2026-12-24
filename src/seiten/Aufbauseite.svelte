<script lang="ts">
  // „Kategorien und Felder“: der Aufbau eines Arbeitsbereichs. Links stehen
  // die Kategorien (ziehen oder Pfeile ordnen sie), rechts die gewählte mit
  // Name, Symbol, Unter-Kategorien und Feldern. Jede Änderung wird
  // kurz danach gespeichert. Kategorien und Unter-Kategorien lassen sich nur
  // löschen, wenn kein Artikel mehr darin steht; ein gelöschtes Feld lässt
  // seine Werte in den Artikeln stehen.
  import { untrack } from "svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import UnterZusammenlegen from "../ansichten/UnterZusammenlegen.svelte";
  import { benenneUnterUm, fehlertext, KACHELZEICHEN, ladeAufbau, speichereAufbau, verschiebeUnter, zeichenFuer, type Aufbau, type Aufbaukategorie, type Aufbaustand, type Felddef, type Feldart } from "../lib/kern";
  import { kategorieseite, ladeUebersicht, symbol, symbolname, SYMBOLNAMEN, symbolschluessel, symbolUrl } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();

  const ARTEN: { wert: Feldart; anzeige: string }[] = [
    { wert: "text", anzeige: "Text" },
    { wert: "zahl", anzeige: "Zahl" },
    { wert: "datum", anzeige: "Datum" },
    { wert: "auswahl", anzeige: "Auswahl" },
    { wert: "verweis", anzeige: "Verweis auf einen Artikel" },
  ];

  let stand = $state<Aufbaustand | null>(null);
  let a = $state<Aufbau | null>(null);
  let aktiv = $state(0);
  let fehler = $state<string | null>(null);
  let status = $state<"gespeichert" | "ungespeichert" | "speichert">("gespeichert");
  let neueKategorie = $state("");
  let neueUnter = $state("");
  let symbolFuer = $state<string | null>(null);

  const kopie = <T,>(x: T): T => JSON.parse(JSON.stringify(x)) as T;

  async function lade() {
    try {
      stand = await ladeAufbau(bereich);
      basis = kopie(stand.aufbau);
      a = kopie(stand.aufbau);
      a.kategorie ??= [];
      gesendet = JSON.stringify(a);
      fehler = null;
    } catch (f) {
      fehler = fehlertext(f);
    }
  }
  $effect(() => {
    untrack(() => void lade());
  });

  // ---------- Speichern ----------

  let gesendet = "";
  /** Der Aufbau, wie er nach dem letzten Laden oder Speichern in der Datei stand. */
  let basis: Aufbau | null = null;
  let uhr: ReturnType<typeof setTimeout> | undefined;
  let laeuft: Promise<void> | null = null;

  /** Speichert bald; mit `sofort` gleich. Liefert, wenn es geschehen ist. */
  function speichere(sofort = false): Promise<void> {
    clearTimeout(uhr);
    status = "ungespeichert";
    if (!sofort) {
      uhr = setTimeout(() => void speichere(true), 800);
      return Promise.resolve();
    }
    const vorher = laeuft ?? Promise.resolve();
    laeuft = vorher.then(async () => {
      if (!a) return;
      const json = JSON.stringify(a);
      if (json === gesendet) {
        status = "gespeichert";
        return;
      }
      status = "speichert";
      try {
        const neu = await speichereAufbau(bereich, JSON.parse(json) as Aufbau, basis);
        stand = neu;
        basis = kopie(neu.aufbau);
        gesendet = json;
        // Kam inzwischen nichts dazu, gilt der gespeicherte Stand (mit neuen Kennungen).
        if (JSON.stringify(a) === json) {
          a = kopie(neu.aufbau);
          a.kategorie ??= [];
          gesendet = JSON.stringify(a);
        }
        fehler = null;
        status = JSON.stringify(a) === gesendet ? "gespeichert" : "ungespeichert";
        ladeUebersicht(bereich).catch(() => {});
      } catch (f) {
        if ((f as { art?: string } | null)?.art === "aufbau_inzwischen_anders") {
          // Ein anderes Fenster oder Gerät war schneller: Es gilt dessen Stand.
          await lade();
          aktiv = Math.max(0, Math.min(aktiv, kategorien.length - 1));
          status = "gespeichert";
        } else status = "ungespeichert";
        fehler = fehlertext(f);
      }
    });
    return laeuft;
  }

  // ---------- Kategorien ----------

  const kategorien = $derived(a?.kategorie ?? []);
  const kat = $derived<Aufbaukategorie | null>(kategorien[aktiv] ?? null);
  const anzahl = (k: Aufbaukategorie) => (k.kennung ? (stand?.anzahl[k.kennung] ?? 0) : 0);
  const anzahlUnter = (k: Aufbaukategorie, u: string) => (k.kennung ? (stand?.anzahl_unter[`${k.kennung}/${u}`] ?? 0) : 0);

  async function legeKategorieAn(e: SubmitEvent) {
    e.preventDefault();
    const name = neueKategorie.trim();
    if (!a || !name) return;
    a.kategorie!.push({ kennung: "", name, unter: [], feld: [] });
    neueKategorie = "";
    aktiv = a.kategorie!.length - 1;
    await speichere(true);
  }

  function loescheKategorie(i: number) {
    if (!a) return;
    a.kategorie!.splice(i, 1);
    aktiv = Math.max(0, Math.min(aktiv, a.kategorie!.length - 1));
    void speichere(true);
  }

  function verschiebe<T>(liste: T[], von: number, nach: number) {
    if (nach < 0 || nach >= liste.length || von === nach) return;
    const [x] = liste.splice(von, 1);
    liste.splice(nach, 0, x);
  }

  function ordneKategorie(von: number, nach: number) {
    if (!a) return;
    const gewaehlt = a.kategorie![aktiv];
    verschiebe(a.kategorie!, von, nach);
    aktiv = a.kategorie!.indexOf(gewaehlt);
    void speichere();
  }

  // Ziehen und Ablegen, für Kategorien, Unter-Kategorien und Felder.
  let gezogen = $state<{ liste: string; von: number } | null>(null);
  const ziehtUnter = $derived(!!gezogen?.liste.startsWith("unter-"));
  /** Eine Kategorie links nimmt andere Kategorien (ordnen) und Unter-Kategorien (umziehen) an. */
  function kategorieziel(i: number) {
    const ordnen = ziehbar("kategorien", i, ordneKategorie);
    return {
      ...ordnen,
      ondragover: (e: DragEvent) => {
        if (ziehtUnter && i !== aktiv) e.preventDefault();
        else ordnen.ondragover(e);
      },
      ondrop: (e: DragEvent) => {
        if (!gezogen || !ziehtUnter) return ordnen.ondrop(e);
        if (i === aktiv) return;
        e.preventDefault();
        const von = gezogen.von;
        gezogen = null;
        void zieheUnterNach(von, kategorien[i]);
      },
    };
  }
  function ziehbar(liste: string, i: number, ordne: (von: number, nach: number) => void) {
    return {
      draggable: true,
      ondragstart: (e: DragEvent) => {
        gezogen = { liste, von: i };
        e.dataTransfer?.setData("text/plain", String(i));
      },
      ondragover: (e: DragEvent) => {
        if (gezogen?.liste === liste) e.preventDefault();
      },
      ondrop: (e: DragEvent) => {
        if (gezogen?.liste !== liste) return;
        e.preventDefault();
        ordne(gezogen.von, i);
        gezogen = null;
      },
      ondragend: () => (gezogen = null),
    };
  }

  function setzeSymbol(name: string | null) {
    if (!kat || symbolFuer === null) return;
    if (symbolFuer === "") kat.symbol = name;
    else {
      kat.symbole ??= {};
      if (name) kat.symbole[symbolFuer] = name;
      else delete kat.symbole[symbolFuer];
    }
    symbolFuer = null;
    void speichere(true);
  }

  // ---------- Unter-Kategorien ----------

  function legeUnterAn(e: SubmitEvent) {
    e.preventDefault();
    const name = neueUnter.trim();
    if (!kat || !name || kat.unter.includes(name)) return;
    kat.unter.push(name);
    neueUnter = "";
    void speichere(true);
  }

  /** 0.4.1: Beim Umbenennen bleiben die Bilder der Kategorie und ihrer
      Unter-Kategorien, auch wenn sie bisher nur zum alten Namen passten. */
  function benenneKategorie(neu: string) {
    if (!kat) return;
    kat.symbol ??= symbolschluessel(kat.name);
    for (const u of kat.unter) {
      const eigenes = symbolschluessel(kat.name, u);
      if (eigenes && eigenes !== symbolschluessel(kat.name) && !kat.symbole?.[u]) {
        kat.symbole = { ...(kat.symbole ?? {}), [u]: eigenes };
      }
    }
    kat.name = neu;
    void speichere();
  }

  async function benenneUnter(alt: string, feld: HTMLInputElement) {
    const neu = feld.value.trim();
    if (!kat || !neu || neu === alt) {
      feld.value = alt;
      return;
    }
    // 0.4.1: Das Bild, das bisher zum alten Namen passte, zieht mit.
    const eigenes = symbolschluessel(kat.name, alt);
    if (eigenes && eigenes !== symbolschluessel(kat.name) && !kat.symbole?.[alt]) {
      kat.symbole = { ...(kat.symbole ?? {}), [alt]: eigenes };
    }
    try {
      await speichere(true);
      const n = await benenneUnterUm(bereich, kat.kennung, alt, neu);
      const gewaehlt = aktiv;
      await lade();
      aktiv = gewaehlt;
      ladeUebersicht(bereich).catch(() => {});
      z.melde(`„${alt}“ heißt jetzt „${neu}“${n > 0 ? `, ${n === 1 ? "ein Artikel ist" : `${n} Artikel sind`} mitgezogen` : ""}.`);
    } catch (f) {
      feld.value = alt;
      fehler = fehlertext(f);
    }
  }

  /** Lädt nach einem Schritt am Kern neu und bleibt bei derselben Kategorie. */
  async function ladeNeu(kennung: string) {
    await lade();
    aktiv = Math.max(0, kategorien.findIndex((k) => k.kennung === kennung));
    ladeUebersicht(bereich).catch(() => {});
  }

  /** 0.4.2: Zieht eine Unter-Kategorie samt Artikeln in eine andere Kategorie. */
  async function zieheUnterNach(i: number, ziel: Aufbaukategorie) {
    const quelle = kat;
    const u = quelle?.unter[i];
    if (!quelle || !u || !ziel.kennung || ziel.kennung === quelle.kennung) return;
    // Das Bild, das bisher zum Namen passte, zieht mit.
    const eigenes = symbolschluessel(quelle.name, u);
    if (eigenes && eigenes !== symbolschluessel(quelle.name) && !quelle.symbole?.[u]) quelle.symbole = { ...(quelle.symbole ?? {}), [u]: eigenes };
    await speichere(true);
    if (status !== "gespeichert") return;
    const [von, nach, zielname] = [quelle.kennung, ziel.kennung, ziel.name];
    try {
      const n = await verschiebeUnter(bereich, von, u, nach);
      z.verlauf.merke({
        name: `„${u}“ nach ${zielname} verschoben`,
        zurueck: async () => {
          await verschiebeUnter(bereich, nach, u, von, i);
          await ladeNeu(von);
        },
        wieder: async () => {
          await verschiebeUnter(bereich, von, u, nach);
          await ladeNeu(von);
        },
      });
      await ladeNeu(von);
      z.melde(`„${u}“ steht jetzt in ${zielname}${n > 0 ? `, ${n === 1 ? "ein Artikel ist" : `${n} Artikel sind`} mitgezogen` : ""}. Strg+Z nimmt es zurück.`);
    } catch (f) {
      fehler = fehlertext(f);
    }
  }

  let zusammenlegen = $state(false);

  function setzeZeichen(f: Felddef, wert: string, zeichen: string) {
    const rest = Object.fromEntries(Object.entries(f.zeichen ?? {}).filter(([w]) => w.trim().toLowerCase() !== wert.trim().toLowerCase()));
    f.zeichen = { ...rest, [wert]: zeichen };
    void speichere();
  }

  function loescheUnter(i: number) {
    if (!kat) return;
    kat.unter.splice(i, 1);
    void speichere(true);
  }

  // ---------- Felder ----------

  let offenesFeld = $state<number | null>(null);

  function legeFeldAn() {
    if (!kat) return;
    kat.feld ??= [];
    kat.feld.push({ kennung: "", name: "Neues Feld", art: "text" });
    offenesFeld = kat.feld.length - 1;
    void speichere(true);
  }

  function loescheFeld(i: number) {
    if (!kat?.feld) return;
    kat.feld.splice(i, 1);
    offenesFeld = null;
    void speichere(true);
  }

  function schalte(f: Felddef, schluessel: "mehrfach" | "mit_zeit" | "mit_rolle" | "vorschlaege" | "geheim", an: boolean) {
    f[schluessel] = an;
    void speichere();
  }

  function setzeZiel(f: Felddef, ziel: string, an: boolean) {
    const liste = (f.ziel ?? []).filter((x) => x !== ziel);
    f.ziel = an ? [...liste, ziel] : liste;
    void speichere();
  }

  const statustext = $derived(status === "gespeichert" ? "Gespeichert" : status === "speichert" ? "Speichert …" : "Ungespeicherte Änderungen");
</script>

<div class="aufbau">
  <header class="kopf">
    <div>
      <h2>Kategorien und Felder</h2>
      <p class="leise klein">Was du hier festlegst, nutzt auch ein späterer Kanka-Import. Umbenannte Kategorien findet er unter ihrem alten Namen.</p>
    </div>
    <p class="status leise klein" role="status" aria-live="polite">{statustext}</p>
  </header>

  {#if fehler}
    <Hinweis art="fehler">{fehler}</Hinweis>
  {/if}

  {#if !a}
    {#if !fehler}<p class="leise">Lade …</p>{/if}
  {:else}
    <div class="spalten">
      <section class="liste" aria-label="Kategorien">
        <ol>
          {#each kategorien as k, i (k.kennung || `neu-${i}`)}
            <li class:aktiv={i === aktiv} class:ziel={gezogen?.liste === "kategorien" || (ziehtUnter && i !== aktiv)} {...kategorieziel(i)}>
              <button type="button" class="wahl" aria-current={i === aktiv ? "true" : undefined} onclick={() => ((aktiv = i), (offenesFeld = null), (symbolFuer = null), (zusammenlegen = false))}>
                <span class="symbol" style:--bild={`url("${symbol(k.name, null, k.symbol)}")`} aria-hidden="true"></span>
                <span class="name">{k.name}</span>
                <span class="zahl leise klein">{anzahl(k)}</span>
              </button>
              <span class="pfeile">
                <button type="button" aria-label={`${k.name} nach oben`} disabled={i === 0} onclick={() => ordneKategorie(i, i - 1)}>▲</button>
                <button type="button" aria-label={`${k.name} nach unten`} disabled={i === kategorien.length - 1} onclick={() => ordneKategorie(i, i + 1)}>▼</button>
              </span>
            </li>
          {/each}
        </ol>
        <form class="neu" onsubmit={legeKategorieAn}>
          <input bind:value={neueKategorie} aria-label="Name der neuen Kategorie" placeholder="Neue Kategorie" />
          <Knopf art="neben" type="submit" disabled={!neueKategorie.trim()}><Zeichen name="plus" /> Anlegen</Knopf>
        </form>
      </section>

      {#if kat}
        <section class="kategorie" aria-label={`Kategorie ${kat.name}`}>
          <div class="reihe">
            <button type="button" class="symbolknopf" aria-label="Symbol wählen" aria-expanded={symbolFuer === ""} onclick={() => (symbolFuer = symbolFuer === "" ? null : "")}>
              <span class="symbol gross" style:--bild={`url("${symbol(kat.name, null, kat.symbol)}")`} aria-hidden="true"></span>
            </button>
            <label class="feld breit">
              <span>Name</span>
              <input value={kat.name} oninput={(e) => benenneKategorie(e.currentTarget.value)} />
            </label>
            {#if kat.kennung}
              <Knopf art="still" data-seite={kategorieseite(bereich, kat!.kennung)} onclick={() => z.flaeche.zeige(kategorieseite(bereich, kat!.kennung))}>Artikel ansehen</Knopf>
            {/if}
            <Knopf art="gefahr" disabled={anzahl(kat) > 0} onclick={() => loescheKategorie(aktiv)}><Zeichen name="papierkorb" /> Kategorie löschen</Knopf>
          </div>
          {#if anzahl(kat) > 0}
            <p class="leise klein">Löschen geht erst, wenn die {anzahl(kat)} Artikel in andere Kategorien umgehängt sind (auf der Kategorieseite mit „Auswählen“).</p>
          {/if}
          {#if kat.frueher?.length}
            <p class="leise klein">Früher hieß sie: {kat.frueher.join(", ")}.</p>
          {/if}

          {#if symbolFuer !== null}
            <div class="symbole" role="group" aria-label={symbolFuer ? `Symbol für ${symbolFuer}` : "Symbol der Kategorie"}>
              <button type="button" class="symbolwahl text" onclick={() => setzeSymbol(null)}>Passend zum Namen</button>
              {#each SYMBOLNAMEN as s (s)}
                <button type="button" class="symbolwahl" aria-label={symbolname(s)} title={symbolname(s)} onclick={() => setzeSymbol(s)}>
                  <span class="symbol" style:--bild={`url("${symbolUrl(s)}")`} aria-hidden="true"></span>
                </button>
              {/each}
            </div>
          {/if}

          <fieldset>
            <legend>Unter-Kategorien</legend>
            <p class="leise klein">Ziehen ordnet sie. Zieh eine links auf eine andere Kategorie, dann zieht sie samt ihren Artikeln dorthin um.</p>
            <ol class="unterliste">
              {#each kat.unter as u, i (u)}
                <li {...ziehbar(`unter-${aktiv}`, i, (von, nach) => (verschiebe(kat!.unter, von, nach), speichere()))}>
                  <button
                    type="button"
                    class="symbolknopf klein"
                    aria-label={`Symbol für ${u} wählen`}
                    onclick={() => (symbolFuer = symbolFuer === u ? null : u)}
                  >
                    <span class="symbol" style:--bild={`url("${symbol(kat.name, u, kat.symbole?.[u])}")`} aria-hidden="true"></span>
                  </button>
                  <input
                    value={u}
                    aria-label={`Unter-Kategorie ${u} umbenennen`}
                    onchange={(e) => benenneUnter(u, e.currentTarget)}
                    onkeydown={(e) => e.key === "Enter" && e.currentTarget.blur()}
                  />
                  <span class="zahl leise klein">{anzahlUnter(kat, u)}</span>
                  <select
                    class="umzug"
                    aria-label={`${u} in eine andere Kategorie verschieben`}
                    value=""
                    onchange={(e) => {
                      const ziel = kategorien.find((k) => k.kennung === e.currentTarget.value);
                      e.currentTarget.value = "";
                      if (ziel) void zieheUnterNach(i, ziel);
                    }}
                  >
                    <option value="">Verschieben …</option>
                    {#each kategorien.filter((k) => k.kennung && k.kennung !== kat!.kennung) as k (k.kennung)}<option value={k.kennung}>nach {k.name}</option>{/each}
                  </select>
                  <span class="pfeile">
                    <button type="button" aria-label={`${u} nach oben`} disabled={i === 0} onclick={() => (verschiebe(kat!.unter, i, i - 1), speichere())}>▲</button>
                    <button type="button" aria-label={`${u} nach unten`} disabled={i === kat.unter.length - 1} onclick={() => (verschiebe(kat!.unter, i, i + 1), speichere())}>▼</button>
                  </span>
                  <button type="button" class="weg" aria-label={`${u} löschen`} disabled={anzahlUnter(kat, u) > 0} title={anzahlUnter(kat, u) > 0 ? "Erst die Artikel umhängen" : "Löschen"} onclick={() => loescheUnter(i)}>
                    <Zeichen name="papierkorb" />
                  </button>
                </li>
              {/each}
            </ol>
            <form class="neu" onsubmit={legeUnterAn}>
              <input bind:value={neueUnter} aria-label="Name der neuen Unter-Kategorie" placeholder="Neue Unter-Kategorie" />
              <Knopf art="neben" type="submit" disabled={!neueUnter.trim()}><Zeichen name="plus" /> Hinzufügen</Knopf>
              {#if kat.kennung && kat.unter.length > 1 && !zusammenlegen}<Knopf art="still" onclick={() => (zusammenlegen = true)}>Zwei zusammenlegen …</Knopf>{/if}
            </form>
            {#if zusammenlegen && kat.kennung}
              {@const kennung = kat.kennung}
              {#key kennung}
                <UnterZusammenlegen
                  {bereich}
                  {kat}
                  sichere={async () => {
                    await speichere(true);
                    return status === "gespeichert";
                  }}
                  nach={() => ladeNeu(kennung)}
                  onschliessen={() => (zusammenlegen = false)}
                />
              {/key}
            {/if}
          </fieldset>

          <fieldset>
            <legend>Felder</legend>
            {#if !kat.feld?.length}<p class="leise klein">Noch keine Felder.</p>{/if}
            <ol class="felder">
              {#each kat.feld ?? [] as f, i (f.kennung || `neu-${i}`)}
                <li {...ziehbar(`felder-${aktiv}`, i, (von, nach) => (verschiebe(kat!.feld!, von, nach), speichere()))}>
                  <div class="feldkopf">
                    <button type="button" class="aufklapper" aria-expanded={offenesFeld === i} onclick={() => (offenesFeld = offenesFeld === i ? null : i)}>
                      <span class="name">{f.name}</span>
                      <span class="leise klein">{ARTEN.find((x) => x.wert === f.art)?.anzeige}{f.mehrfach ? ", Liste" : ""}</span>
                    </button>
                    <span class="pfeile">
                      <button type="button" aria-label={`${f.name} nach oben`} disabled={i === 0} onclick={() => (verschiebe(kat!.feld!, i, i - 1), speichere())}>▲</button>
                      <button type="button" aria-label={`${f.name} nach unten`} disabled={i === (kat.feld?.length ?? 0) - 1} onclick={() => (verschiebe(kat!.feld!, i, i + 1), speichere())}>▼</button>
                    </span>
                  </div>
                  {#if offenesFeld === i}
                    <div class="feldform" role="group" aria-label={`Feld ${f.name}`}>
                      <label class="feld">
                        <span>Name</span>
                        <input bind:value={f.name} oninput={() => speichere()} />
                      </label>
                      <label class="feld">
                        <span>Art</span>
                        <select bind:value={f.art} onchange={() => speichere()}>
                          {#each ARTEN as art (art.wert)}<option value={art.wert}>{art.anzeige}</option>{/each}
                        </select>
                      </label>
                      {#if f.art === "auswahl"}
                        <label class="feld breit">
                          <span>Möglichkeiten, mit Komma getrennt</span>
                          <input
                            value={(f.optionen ?? []).join(", ")}
                            onchange={(e) => {
                              f.optionen = e.currentTarget.value
                                .split(",")
                                .map((o) => o.trim())
                                .filter(Boolean);
                              speichere();
                            }}
                          />
                        </label>
                      {/if}
                      {#if f.art === "auswahl" && f.optionen?.length}
                        <div class="feld breit" role="group" aria-label="Zeichen auf den Kacheln">
                          <span>Zeichen auf den Kacheln</span>
                          <span class="haken-reihe">
                            {#each f.optionen as o (o)}
                              {@const jetzt = zeichenFuer(f, o)}
                              <label class="zeichenwahl">
                                {#if jetzt}<Zeichen name={jetzt} />{/if}
                                {o}
                                <select aria-label={`Zeichen für ${o}`} value={jetzt ?? "keins"} onchange={(e) => setzeZeichen(f, o, e.currentTarget.value)}>
                                  <option value="keins">Keines</option>
                                  {#each KACHELZEICHEN as k (k.wert)}<option value={k.wert}>{k.anzeige}</option>{/each}
                                </select>
                              </label>
                            {/each}
                          </span>
                        </div>
                      {/if}
                      {#if f.art === "verweis"}
                        <div class="feld breit" role="group" aria-label="Zeigt auf">
                          <span>Zeigt auf Artikel aus</span>
                          <span class="haken-reihe">
                            {#each kategorien.filter((x) => x.kennung) as z2 (z2.kennung)}
                              <label class="haken"><input type="checkbox" checked={(f.ziel ?? []).includes(z2.kennung)} onchange={(e) => setzeZiel(f, z2.kennung, e.currentTarget.checked)} /> {z2.name}</label>
                            {/each}
                          </span>
                        </div>
                      {/if}
                      <div class="haken-reihe breit">
                        <label class="haken"><input type="checkbox" checked={!!f.mehrfach} onchange={(e) => schalte(f, "mehrfach", e.currentTarget.checked)} /> Mehrere Werte (Liste)</label>
                        <label class="haken"><input type="checkbox" checked={!!f.mit_zeit} onchange={(e) => schalte(f, "mit_zeit", e.currentTarget.checked)} /> Eigener Zeitraum je Wert</label>
                        <label class="haken"><input type="checkbox" checked={!!f.mit_rolle} onchange={(e) => schalte(f, "mit_rolle", e.currentTarget.checked)} /> Rolle je Wert</label>
                        <label class="haken"><input type="checkbox" checked={!!f.vorschlaege} onchange={(e) => schalte(f, "vorschlaege", e.currentTarget.checked)} /> Vorhandene Werte vorschlagen</label>
                        <label class="haken"><input type="checkbox" checked={!!f.geheim} onchange={(e) => schalte(f, "geheim", e.currentTarget.checked)} /> <Zeichen name="schloss" /> Neue Werte nur für die Spielleitung</label>
                      </div>
                      <div class="breit">
                        <Knopf art="gefahr" onclick={() => loescheFeld(i)}><Zeichen name="papierkorb" /> Feld löschen</Knopf>
                        <p class="leise klein">Die Werte in den Artikeln bleiben erhalten und stehen dann unter „Weitere Angaben“.</p>
                      </div>
                    </div>
                  {/if}
                </li>
              {/each}
            </ol>
            <Knopf art="neben" onclick={legeFeldAn}><Zeichen name="plus" /> Feld hinzufügen</Knopf>
          </fieldset>

        </section>
      {:else}
        <p class="leise">Noch keine Kategorie. Leg links die erste an.</p>
      {/if}
    </div>
  {/if}
</div>

<style>
  .aufbau {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
  }
  .kopf {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
    justify-content: space-between;
    align-items: flex-start;
  }
  h2 {
    margin: 0;
    font-family: var(--schrift-titel);
  }
  .status {
    margin: 0;
  }
  .spalten {
    display: grid;
    grid-template-columns: minmax(14rem, 18rem) 1fr;
    gap: var(--abstand-5);
    align-items: start;
  }
  @media (max-width: 900px) {
    .spalten {
      grid-template-columns: 1fr;
    }
  }
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .liste li,
  .unterliste li,
  .felder li {
    display: flex;
    align-items: center;
    gap: var(--abstand-1);
    border-radius: var(--ecke-1);
  }
  .liste li.ziel {
    outline: 1px dashed var(--akzent);
    outline-offset: -2px;
  }
  .umzug {
    max-width: 8.5rem;
    font-size: var(--text-klein);
  }
  .zeichenwahl {
    display: inline-flex;
    gap: var(--abstand-2);
    align-items: center;
    color: var(--text);
  }
  .liste li.aktiv {
    background: var(--flaeche-3);
    box-shadow: inset 3px 0 0 var(--akzent);
  }
  .wahl {
    display: flex;
    flex: 1;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: 0;
    background: none;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .name {
    flex: 1;
  }
  .symbol {
    display: inline-block;
    width: 1.4rem;
    height: 1.4rem;
    flex: none;
    background: var(--text);
    mask: var(--bild) center / contain no-repeat;
  }
  .symbol.gross {
    width: 2.4rem;
    height: 2.4rem;
  }
  .pfeile {
    display: inline-flex;
  }
  .pfeile button,
  .weg {
    min-width: 1.8rem;
    min-height: 1.8rem;
    border: 0;
    border-radius: var(--ecke-1);
    background: none;
    color: var(--text-leise);
    cursor: pointer;
  }
  .pfeile button:disabled,
  .weg:disabled {
    opacity: 0.3;
    cursor: default;
  }
  .neu {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    margin-top: var(--abstand-3);
  }
  .neu input {
    flex: 1 1 8rem;
  }
  input:not([type="checkbox"]),
  select {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    min-width: 0;
  }
  .kategorie {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: end;
  }
  .feld {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .reihe .breit {
    flex: 1 1 14rem;
  }
  .symbolknopf {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: var(--ziel);
    min-height: var(--ziel);
    padding: var(--abstand-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    cursor: pointer;
  }
  .symbolknopf.klein {
    min-width: 2rem;
    min-height: 2rem;
  }
  .symbole {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
  }
  .symbolwahl {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 2.4rem;
    min-height: 2.4rem;
    border: var(--rahmen) solid transparent;
    border-radius: var(--ecke-1);
    background: none;
    color: var(--text);
    font: inherit;
    font-size: var(--text-klein);
    cursor: pointer;
  }
  .symbolwahl:hover {
    border-color: var(--rand);
    background: var(--flaeche-2);
  }
  fieldset {
    margin: 0;
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
  }
  legend {
    padding: 0 var(--abstand-2);
    font-weight: 600;
  }
  .unterliste li input {
    flex: 1;
  }
  .unterliste li,
  .felder > li {
    padding: var(--abstand-1) 0;
  }
  .felder > li {
    flex-direction: column;
    align-items: stretch;
  }
  .feldkopf {
    display: flex;
    align-items: center;
  }
  .aufklapper {
    display: flex;
    flex: 1;
    gap: var(--abstand-2);
    align-items: baseline;
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .feldform {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(14rem, 1fr));
    gap: var(--abstand-3);
    padding: var(--abstand-3);
  }
  .feldform .breit {
    grid-column: 1 / -1;
  }
  .haken-reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-4);
  }
  .haken {
    display: inline-flex;
    gap: var(--abstand-1);
    align-items: center;
    color: var(--text);
    font-size: var(--text-klein);
    cursor: pointer;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
