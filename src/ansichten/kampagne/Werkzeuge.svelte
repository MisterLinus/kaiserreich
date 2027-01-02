<script lang="ts">
  // Werkzeuge einer Kampagne anlegen und füllen (0.6.12): Fächer mit
  // Gegenständen, Siegel, Buch, Nachschlagetabelle. Was Spieler davon sehen,
  // entscheidet der Kern; „Ansehen als …“ zeigt es.
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { neueZeile } from "../../lib/bogen";
  import { bogenliste } from "../../lib/bogenliste.svelte";
  import { SICHTBAR } from "../../lib/kampagne";
  import { kampagnen, type Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import { fehlertext, liesBucheintraege, liesKampagnenwerkzeuge, uebernimmBucheintraege, waehleKampagnendatei, type Bucheintrag, type Kartenbild, type Sichtbar, type Werkzeug, type Werkzeugzeile } from "../../lib/kern";
  import { gruppenVon, SIEGELSTAENDE, WERKZEUGARTEN, BILDARTEN, kartenhoehe, aendereWerkzeug, aendereZeile, artname, uebernimmWerkzeuge, vergleicheWerkzeuge, zaehleBucheintraege, nimmStern, verbindeSterne, registerAlsText, registerAusText, felderAlsText, felderAusText, mitGruppensatz, spaltenAlsText, spaltenAusText, freiesFach, legeWerkzeug, legeZeile, neuesWerkzeug, nimmWerkzeug, nimmZeile, werkzeuge } from "../../lib/werkzeug";
  import { istTagebuch, REGISTER, TAGEBUCH } from "../../lib/tagebuch";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";
  import Beute from "./Beute.svelte";
  import Sternkarte from "./Sternkarte.svelte";
  import Werkzeugansicht from "./Werkzeugansicht.svelte";

  let { blatt }: { blatt: Kampagnenblatt } = $props();
  const k = $derived(blatt.kampagne!);
  const alle = $derived(werkzeuge(k));
  let gewaehlt = $state<string | null>(null);
  const w = $derived(alle.find((x) => x.id === gewaehlt) ?? alle[0] ?? null);
  const figuren = $derived((k.plaetze ?? []).flatMap((p) => (p.bogen ? [{ id: p.bogen, name: bogenliste.karten?.find((x) => x.id === p.bogen)?.name || "Ohne Namen" }] : [])));
  let neu = $state("faecher");
  let zeile = $state<string | null>(null);
  let fehler = $state<string | null>(null);
  let vorschau = $state(false);
  let fragt = $state(false);

  const mit = (neuer: Partial<Werkzeug>, was: string) => w && blatt.aendere((x) => aendereWerkzeug(x, w.id, neuer), was);
  const mitZeile = (id: string, neuer: Partial<Werkzeugzeile>, was: string) => w && blatt.aendere((x) => aendereZeile(x, w.id, id, neuer), was);
  async function lege() {
    const frisch = neuesWerkzeug(neu);
    if (await blatt.aendere((x) => legeWerkzeug(x, frisch), `${artname(neu)} angelegt`)) [gewaehlt, zeile] = [frisch.id, null];
  }
  async function neueZeileAn() {
    if (!w) return;
    const frisch: Werkzeugzeile = { id: neueZeile(), ...(w.art === "faecher" && { platz: freiesFach(w) }), ...(w.art === "siegel" && { status: "offen" }) };
    if (await blatt.aendere((x) => legeZeile(x, w.id, frisch), "Eintrag angelegt")) zeile = frisch.id;
  }
  async function waehleBild(ziel: string | null) {
    if (!w) return;
    fehler = null;
    try {
      const name = await waehleKampagnendatei(k.id, ziel ? "wappen" : "block");
      if (!name) return;
      if (ziel) await mitZeile(ziel, { bild: name }, "Bild gewählt");
      else await mit({ bild: name }, "Hintergrund gewählt");
      kampagnen.hole(k.id, name);
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  let karteOffen = $state(false);
  /** Einträge für ein Buch aus einer Datei, die noch an keinem Bogen hängen. */
  let buchdatei = $state.raw<Bucheintrag[] | null>(null);
  let buchziel = $state("");
  let buchmeldung = $state<string | null>(null);
  const buchzahl = $derived(buchdatei && w ? zaehleBucheintraege(w, buchdatei) : null);
  async function liesBuchdatei() {
    [fehler, buchmeldung] = [null, null];
    try {
      buchdatei = await liesBucheintraege();
      buchziel = w?.bogen || figuren[0]?.id || "";
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  async function uebernimmBuchdatei() {
    if (!buchdatei || !w || !buchziel) return;
    fehler = null;
    try {
      const [neu, schon] = await uebernimmBucheintraege(k.id, w.id, buchziel, buchdatei.filter((e) => (w.register ?? []).some((r) => r.id === (e.register ?? ""))));
      const name = figuren.find((f) => f.id === buchziel)?.name ?? "dem Charakter";
      buchmeldung = `${neu} ${neu === 1 ? "Eintrag steht" : "Einträge stehen"} jetzt im Buch von ${name}.${schon ? ` ${schon} gab es dort schon, ${schon === 1 ? "er blieb" : "sie blieben"}, wie ${schon === 1 ? "er war" : "sie waren"}.` : ""}`;
      buchdatei = null;
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  /** Werkzeuge aus einer Datei, die noch nicht übernommen sind. */
  let datei = $state.raw<{ werkzeuge: Werkzeug[]; ohne_bild: number } | null>(null);
  const vergleich = $derived(datei ? vergleicheWerkzeuge(k, datei.werkzeuge) : []);
  async function liesDatei() {
    fehler = null;
    try {
      datei = await liesKampagnenwerkzeuge(k.id);
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  async function uebernimmDatei() {
    if (!datei) return;
    const neu = datei.werkzeuge;
    if (await blatt.aendere((x) => uebernimmWerkzeuge(x, neu), `${neu.length} ${neu.length === 1 ? "Werkzeug" : "Werkzeuge"} aus Datei übernommen`)) datei = null;
  }
  /** Die Bilder einer Sternkarte: Himmel, Nebel, Berge, Sternbilder und die Bilder der Sterne selbst. */
  let bildart = $state("himmel");
  const mitBild = (id: string, neuer: Partial<Kartenbild>, was: string) => w && mit({ bilder: (w.bilder ?? []).map((b) => (b.id === id ? { ...b, ...neuer } : b)) }, was);
  async function waehleKartenbild(id: string | null, feld: "bild" | "hell") {
    if (!w) return;
    fehler = null;
    try {
      // Einbände und Papier sind volle Bilder ohne Durchsicht: „block“ macht
      // sie klein genug für den Weg zum Spieler.
      const name = await waehleKampagnendatei(k.id, istTagebuch(w) ? "block" : "karte");
      if (!name) return;
      if (id) await mitBild(id, { [feld]: name }, "Bild gewählt");
      else await mit({ bilder: [...(w.bilder ?? []), { id: neueZeile(), art: bildart, bild: name, ...(bildart === "sternbild" && { x: 500, y: Math.round(kartenhoehe(w) / 2), breite: 400 }) }] }, "Bild hinzugefügt");
      kampagnen.hole(k.id, name);
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
  const zahl = (v: string, von: number, bis: number) => Math.max(von, Math.min(bis, Math.round(Number(v) || 0)));
</script>

<section class="beute" aria-label="Beute">
  <h3>Beute</h3>
  <p class="leise">Gegenstände und Geld auf einen Schlag an die Charaktere geben.</p>
  <Beute {blatt} />
</section>
<div class="zwei">
  <aside>
    <ul class="liste">
      {#each alle as x (x.id)}
        <li><button type="button" aria-pressed={w?.id === x.id} onclick={() => ([gewaehlt, zeile, vorschau, fragt] = [x.id, null, false, false])}>{x.name || "Ohne Namen"}<span class="leise">{artname(x.art)}</span></button></li>
      {:else}
        <li class="leise">Noch kein Werkzeug. Ein Werkzeug ist etwas, das die Spieler in die Hand nehmen: eine Rolle mit Fächern, ein Brief mit Siegeln, ein Buch, eine Tabelle zum Nachschlagen.</li>
      {/each}
    </ul>
    <div class="neu">
      <Auswahl nebenbei beschriftung="Neues Werkzeug" bind:wert={neu} moeglichkeiten={WERKZEUGARTEN} />
      <Knopf onclick={lege}>Anlegen</Knopf>
    </div>
    <p class="leise">{WERKZEUGARTEN.find((a) => a.wert === neu)?.hilfe}</p>
    <div class="neu"><Knopf art="still" onclick={liesDatei}>Aus Datei einlesen …</Knopf></div>
    {#if datei}
      <div class="uebernahme" role="group" aria-label="Das käme aus der Datei">
        <strong>Das käme aus der Datei</strong>
        <ul>
          {#each vergleich as v (v.id)}
            <li><strong>{v.name}</strong> <span class="leise">{v.art}</span><br />{v.neu ? "neu" : `heute ${v.vorher} ${v.vorher === 1 ? "Eintrag" : "Einträge"}`}, danach {v.nachher}{v.erreicht ? `, davon ${v.erreicht}` : ""}</li>
          {:else}
            <li class="leise">Die Datei enthält kein Werkzeug.</li>
          {/each}
        </ul>
        {#if datei.ohne_bild}<Hinweis art="warnung" ruhig>{datei.ohne_bild} {datei.ohne_bild === 1 ? "Bild der Datei gibt" : "Bilder der Datei gibt"} es in dieser Kampagne nicht. {datei.ohne_bild === 1 ? "Es bleibt" : "Sie bleiben"} weg, du wählst {datei.ohne_bild === 1 ? "es" : "sie"} danach neu.</Hinweis>{/if}
        <p class="leise">Ein Werkzeug mit gleicher Kennung wird ersetzt, alle anderen bleiben. Strg+Z nimmt die Übernahme zurück.</p>
        <div class="neu"><Knopf art="haupt" disabled={!vergleich.length} onclick={uebernimmDatei}>Übernehmen</Knopf><Knopf art="still" onclick={() => (datei = null)}>Verwerfen</Knopf></div>
      </div>
    {/if}
  </aside>

  {#if w}
    <div class="eines">
      {#if fehler}<Hinweis art="fehler" ruhig>{fehler}</Hinweis>{/if}
      <div class="kopf">
        <Textfeld beschriftung="Name" bind:wert={() => w.name ?? "", (v) => void mit({ name: v }, "Werkzeug umbenannt")} maxlength={120} />
        <Auswahl nebenbei beschriftung="Wer es sieht" bind:wert={() => (w.sicht ?? "") as Sichtbar, (v) => void mit({ sicht: v }, "Sichtbarkeit geändert")} moeglichkeiten={SICHTBAR} />
        <Auswahl nebenbei beschriftung="Gehört zu" bind:wert={() => w.bogen ?? "", (v) => void mit({ bogen: v }, "Zuordnung geändert")} moeglichkeiten={[{ wert: "", anzeige: "Allen" }, ...figuren.map((f) => ({ wert: f.id, anzeige: f.name }))]} />
      </div>
      {#if w.sicht === "zugeordnet" && !w.bogen}<Hinweis art="warnung" ruhig>„Zugeordnete Spieler“ braucht einen Charakter bei „Gehört zu“. So sieht es niemand.</Hinweis>{/if}
      <div class="kopf">
        <Textfeld beschriftung="Unterzeile" bind:wert={() => w.text ?? "", (v) => void mit({ text: v }, "Unterzeile geändert")} />
        <Textfeld beschriftung="Stand in der Spielwelt" bind:wert={() => w.stand ?? "", (v) => void mit({ stand: v }, "Stand geändert")} maxlength={80} />
        {#if w.art === "siegel" || w.art === "faecher"}
          <Auswahl nebenbei beschriftung="Aussehen" bind:wert={() => w.aussehen ?? "", (v) => void mit({ aussehen: v }, "Aussehen geändert")} moeglichkeiten={[{ wert: "", anzeige: "Schlicht" }, w.art === "siegel" ? { wert: "urkunde", anzeige: "Urkunde auf Pergament" } : { wert: "rolle", anzeige: "Lederrolle" }]} />
        {/if}
        {#if w.art === "buch"}
          <Auswahl nebenbei beschriftung="Aussehen" bind:wert={() => w.aussehen ?? "", (v) => void mit(v === TAGEBUCH ? { aussehen: v, register: [...REGISTER, ...(w.register ?? []).filter((r) => !REGISTER.some((x) => x.id === r.id))] } : { aussehen: v }, "Aussehen geändert")} moeglichkeiten={[{ wert: "", anzeige: "Schlicht, mit Registern" }, { wert: TAGEBUCH, anzeige: "Tagebuch mit Seiten" }]} />
        {/if}
        {#if w.aussehen === "urkunde"}
          <Textfeld beschriftung="Zeile über dem Titel" bind:wert={() => w.kopf ?? "", (v) => void mit({ kopf: v }, "Kopfzeile geändert")} maxlength={120} />
          {#each gruppenVon(w) as g (g)}
            <Textfeld beschriftung={`Satz unter „${g}“${w.gruppen?.find((x) => x.id === g)?.verdeckt ? " (nur für mich)" : ""}`} bind:wert={() => w.gruppen?.find((x) => x.id === g)?.wert ?? "", (v) => void mit({ gruppen: mitGruppensatz(w, g, v) }, "Satz zur Gruppe geändert")} maxlength={200} />
          {/each}
        {/if}
        {#if w.art === "faecher"}<Textfeld beschriftung="Fächer" type="number" min="1" max="60" bind:wert={() => String(w.anzahl ?? 0), (v) => void mit({ anzahl: Math.max(1, Math.min(60, Math.round(Number(v) || 1))) }, "Zahl der Fächer geändert")} />{/if}
        {#if w.art === "tabelle"}<Textfeld beschriftung="Spalten, mit Komma getrennt" bind:wert={() => spaltenAlsText(w), (v) => void mit({ spalten: spaltenAusText(v, w.spalten) }, "Spalten geändert")} />{/if}
      </div>
      {#if w.art === "buch"}
        {#if istTagebuch(w)}
          <p class="leise">Ein Tagebuch zum Blättern. Der Spieler schreibt und ändert alles darin, du liest mit und kannst selbst Einträge dazuschreiben. Andere Spieler bekommen nichts davon. Unter „Ansehen“ schlägst du es auf.</p>
          <h4>Einbände und Papier</h4>
          <p class="leise">Aus diesen Einbänden wählt der Spieler. Der Titel steht im unteren Drittel, dort sollte das Bild ruhig sein. Ohne Bilder gibt es einen schlichten Einband.</p>
          <ul class="zeilen">
            {#each w.bilder ?? [] as b (b.id)}
              <li class="band">
                  <strong>{b.art === "papier" ? "Papier" : "Einband"}</strong>
                  {#if b.art !== "papier"}<Textfeld beschriftung="Name" bind:wert={() => b.gruppe ?? "", (v) => void mitBild(b.id, { gruppe: v }, "Einband umbenannt")} maxlength={80} />{/if}
                <div class="knoepfe">
                  <Knopf art="still" onclick={() => waehleKartenbild(b.id, "bild")}>Anderes Bild</Knopf>
                  <Knopf art="still" onclick={() => mit({ bilder: (w.bilder ?? []).filter((x) => x.id !== b.id) }, "Bild entfernt")}>Entfernen</Knopf>
                </div>
              </li>
            {/each}
          </ul>
          <div class="knoepfe">
            <Knopf onclick={() => ((bildart = "einband"), waehleKartenbild(null, "bild"))}>Einband hinzufügen …</Knopf>
            {#if !(w.bilder ?? []).some((b) => b.art === "papier")}<Knopf art="still" onclick={() => ((bildart = "papier"), waehleKartenbild(null, "bild"))}>Papier wählen …</Knopf>{/if}
          </div>
        {:else}
        <Schreibfeld beschriftung="Register und ihre Felder, je Zeile ein Register" platzhalter="Fälle: Patient, Befund (lang), Ausgang [gut|offen|schlecht]" text={registerAlsText(w)} onfertig={(v) => mit({ register: registerAusText(v, w.register) }, "Register geändert")} />
        <p class="leise">Schreibweise: „Register: Feld, Feld (lang), Feld [a|b|c], Feld (versuche)“. Was nur du sehen sollst, bekommt „(nur für mich)“ hinter den Namen, auch in einer Auswahl. In die Register schreibt der Spieler selbst, du liest unter „Ansehen“ mit.</p>
        {/if}
        <div class="knoepfe"><Knopf art="still" onclick={liesBuchdatei}>Einträge aus Datei übernehmen …</Knopf></div>
        {#if buchmeldung}<Hinweis art="erfolg" ruhig>{buchmeldung}</Hinweis>{/if}
        {#if buchdatei && buchzahl}
          <div class="uebernahme" role="group" aria-label="Einträge aus der Datei">
            <strong>{buchdatei.length} {buchdatei.length === 1 ? "Eintrag" : "Einträge"} in der Datei</strong>
            <ul>
              {#each buchzahl.register as r (r.id)}<li>{r.id}: {r.anzahl}</li>{/each}
            </ul>
            {#if buchzahl.fremd}<Hinweis art="warnung" ruhig>{buchzahl.fremd} {buchzahl.fremd === 1 ? "Eintrag gehört" : "Einträge gehören"} in ein Register, das dieses Buch nicht hat. {buchzahl.fremd === 1 ? "Er bleibt" : "Sie bleiben"} weg.</Hinweis>{/if}
            {#if figuren.length}
              <Auswahl nebenbei beschriftung="In das Buch von" bind:wert={buchziel} moeglichkeiten={figuren.map((f) => ({ wert: f.id, anzeige: f.name }))} />
              <p class="leise">Die Einträge hängen danach am Bogen dieses Charakters, als hätte sein Spieler sie geschrieben. Vorher legt die App eine Sicherung an. Was dort schon steht, wird nicht verdoppelt.</p>
              <div class="knoepfe"><Knopf art="haupt" disabled={!buchziel || buchzahl.register.length === 0} onclick={uebernimmBuchdatei}>Übernehmen</Knopf><Knopf art="still" onclick={() => (buchdatei = null)}>Verwerfen</Knopf></div>
            {:else}
              <Hinweis art="warnung" ruhig>In dieser Kampagne hat noch kein Charakter einen Platz. Ohne Platz gibt es keinen Bogen, an den die Einträge gehen könnten.</Hinweis>
              <div class="knoepfe"><Knopf art="still" onclick={() => (buchdatei = null)}>Verwerfen</Knopf></div>
            {/if}
          </div>
        {/if}
      {/if}
      <div class="knoepfe">
        <Knopf art="still" onclick={() => (vorschau = !vorschau)}>{vorschau ? "Zurück zum Bearbeiten" : "Ansehen"}</Knopf>
        {#if fragt}
          <span>Mit allen Einträgen wegnehmen?</span>
          <Knopf art="gefahr" onclick={async () => { if (await blatt.aendere((x) => nimmWerkzeug(x, w.id), `„${w.name || artname(w.art)}“ weggenommen`)) [gewaehlt, fragt] = [null, false]; }}>Wegnehmen</Knopf>
          <Knopf art="still" onclick={() => (fragt = false)}>Abbrechen</Knopf>
        {:else}
          <Knopf art="still" onclick={() => (fragt = true)}>Werkzeug wegnehmen</Knopf>
        {/if}
      </div>

      {#if w.art === "sternkarte"}
        <p class="leise">Die Sterne legst du auf der Karte selbst an: Doppelklick auf den Himmel, Ziehen verschiebt, im Feld daneben änderst du sie, wählst ihre Voraussetzungen und entfachst sie. Spieler lesen einen Stern, sobald alle seine Voraussetzungen entfacht sind. Die Sterne dahinter sehen sie als stumme Schemen, alles Weitere gar nicht.</p>
        <div class="knoepfe">
          <Knopf art="haupt" onclick={() => (karteOffen = true)}>Karte bearbeiten</Knopf>
          <Textfeld beschriftung="Höhe der Karte (Breite ist 1000)" type="number" min="200" max="6000" bind:wert={() => String(kartenhoehe(w)), (v) => void mit({ anzahl: zahl(v, 200, 6000) }, "Höhe der Karte geändert")} />
        </div>
        <h4>Bilder der Karte</h4>
        <ul class="zeilen">
          {#each w.bilder ?? [] as b (b.id)}
            <li>
              <div class="kopf">
                <Auswahl nebenbei beschriftung="Art" bind:wert={() => b.art ?? "himmel", (v) => void mitBild(b.id, { art: v }, "Art des Bildes geändert")} moeglichkeiten={BILDARTEN} />
                {#if b.art === "sternbild"}
                  <Textfeld beschriftung="Gruppe der Sterne" bind:wert={() => b.gruppe ?? "", (v) => void mitBild(b.id, { gruppe: v }, "Gruppe geändert")} maxlength={80} />
                  <Textfeld beschriftung="Mitte von links" type="number" bind:wert={() => String(b.x ?? 500), (v) => void mitBild(b.id, { x: zahl(v, 0, 1000) }, "Ort geändert")} />
                  <Textfeld beschriftung="Mitte von oben" type="number" bind:wert={() => String(b.y ?? 500), (v) => void mitBild(b.id, { y: zahl(v, 0, kartenhoehe(w)) }, "Ort geändert")} />
                  <Textfeld beschriftung="Breite" type="number" bind:wert={() => String(b.breite ?? 400), (v) => void mitBild(b.id, { breite: zahl(v, 50, 2000) }, "Breite geändert")} />
                {/if}
              </div>
              <div class="knoepfe">
                <Knopf art="still" onclick={() => waehleKartenbild(b.id, "bild")}>Anderes Bild</Knopf>
                {#if b.art === "sternbild"}<Knopf art="still" onclick={() => waehleKartenbild(b.id, "hell")}>{b.hell ? "Andere helle Fassung" : "Helle Fassung fürs Aufleuchten wählen …"}</Knopf>{/if}
                <Knopf art="still" onclick={() => mit({ bilder: (w.bilder ?? []).filter((x) => x.id !== b.id) }, "Bild entfernt")}>Entfernen</Knopf>
              </div>
            </li>
          {:else}
            <li class="leise">Noch kein Bild. Ohne Bilder ist der Himmel einfach dunkel.</li>
          {/each}
        </ul>
        <div class="knoepfe">
          <Auswahl nebenbei beschriftung="Neues Bild" bind:wert={bildart} moeglichkeiten={BILDARTEN} />
          <Knopf onclick={() => waehleKartenbild(null, "bild")}>Bild wählen …</Knopf>
        </div>
        <p class="leise">{BILDARTEN.find((a) => a.wert === bildart)?.hilfe}</p>
        {#if karteOffen}
          <Sternkarte
            kampagne={k.id}
            werkzeug={w}
            onschliessen={() => (karteOffen = false)}
            werk={{
              lege: (z) => blatt.aendere((x) => legeZeile(x, w.id, z), "Stern angelegt"),
              aendere: (id, neuer, was) => mitZeile(id, neuer, was),
              verbinde: (a, b) => blatt.aendere((x) => verbindeSterne(x, w.id, a, b), "Linie geändert"),
              nimm: (id) => blatt.aendere((x) => nimmStern(x, w.id, id), "Stern gelöscht"),
            }}
          />
        {/if}
      {:else if vorschau}
        <p class="leise">So sieht es aus, mit allem, auch dem Verborgenen. Was ein Spieler bekommt, zeigt „Ansehen als …“ hinter deinem Namen oben rechts.</p>
        {#if w.aussehen === "urkunde"}<p class="leise">Ein Klick auf ein Siegel setzt es: offen, angemeldet, vergeben. Das Zeichen eines Siegels steht in seiner Angabe „Zeichen“, etwa Feder, Hand, Mond, Knochen, Kraut, Herz, Stern.</p>{/if}
        <Werkzeugansicht kampagne={k.id} werkzeug={w} onsetze={(z, stand) => void mitZeile(z.id, { status: stand }, stand === "bestanden" ? "Siegel vergeben" : stand === "angemeldet" ? "Siegel angemeldet" : "Siegel zurückgenommen")} />
      {:else if !istTagebuch(w)}
        <ul class="zeilen">
          {#each w.zeilen ?? [] as z (z.id)}
            <li>
              {#if zeile === z.id}
                <div class="kopf">
                  <Textfeld beschriftung="Name" bind:wert={() => z.name ?? "", (v) => void mitZeile(z.id, { name: v }, "Eintrag umbenannt")} maxlength={160} />
                  <Textfeld beschriftung={w.art === "buch" ? "Register" : "Gruppe"} bind:wert={() => z.gruppe ?? "", (v) => void mitZeile(z.id, { gruppe: v }, "Gruppe geändert")} maxlength={80} />
                  {#if w.art === "faecher"}<Textfeld beschriftung="Fach" type="number" min="0" max={w.anzahl ?? 60} bind:wert={() => String(z.platz ?? 0), (v) => void mitZeile(z.id, { platz: Math.max(0, Math.round(Number(v) || 0)) }, "Fach geändert")} />{/if}
                  {#if w.art === "siegel"}<Auswahl nebenbei beschriftung="Stand" bind:wert={() => z.status ?? "offen", (v) => void mitZeile(z.id, { status: v }, "Stand des Siegels geändert")} moeglichkeiten={SIEGELSTAENDE} />{/if}
                </div>
                <Schreibfeld beschriftung="Text" text={z.text ?? ""} onfertig={(v) => mitZeile(z.id, { text: v }, "Text geändert")} />
                <Schreibfeld beschriftung={w.art === "siegel" ? "Beschreibung, für Spieler erst ab „Angemeldet“" : "Zusatz"} text={z.spaeter ?? ""} onfertig={(v) => mitZeile(z.id, { spaeter: v }, "Beschreibung geändert")} />
                <Schreibfeld beschriftung={w.art === "tabelle" ? "Spalten und weitere Angaben, je Zeile „Name: Wert“" : "Angaben, je Zeile „Name: Wert“"} text={felderAlsText(z)} onfertig={(v) => mitZeile(z.id, { felder: felderAusText(v, z.felder) }, "Angaben geändert")} />
                <p class="leise">„Name (nur für mich): Wert“ behält eine einzelne Angabe bei dir. Steht ein Name zweimal da, bekommt der zweite eine Nummer.</p>
                <div class="knoepfe">
                  <Knopf onclick={() => waehleBild(z.id)}>{z.bild ? "Anderes Bild" : "Bild wählen …"}</Knopf>
                  {#if z.bild}<Knopf art="still" onclick={() => mitZeile(z.id, { bild: "" }, "Bild entfernt")}>Bild entfernen</Knopf>{/if}
                  <Schalter beschriftung="Nur für mich" bind:an={() => !!z.verdeckt, (an) => void mitZeile(z.id, { verdeckt: an }, an ? "Eintrag verborgen" : "Eintrag sichtbar")} />
                  <Knopf art="still" onclick={() => blatt.aendere((x) => nimmZeile(x, w.id, z.id), "Eintrag weggenommen")}>Wegnehmen</Knopf>
                  <Knopf art="still" onclick={() => (zeile = null)}>Fertig</Knopf>
                </div>
              {:else}
                <button type="button" class="zeile" onclick={() => (zeile = z.id)}>
                  <strong>{z.name || "Ohne Namen"}</strong>
                  <span class="leise">{[w.art === "faecher" && z.platz ? `Fach ${z.platz}` : "", z.gruppe, w.art === "siegel" ? SIEGELSTAENDE.find((s) => s.wert === (z.status ?? "offen"))?.anzeige : "", z.verdeckt ? "nur für mich" : ""].filter(Boolean).join(" · ")}</span>
                </button>
              {/if}
            </li>
          {:else}
            <li class="leise">Noch leer.</li>
          {/each}
        </ul>
        <div class="knoepfe">
          <Knopf onclick={neueZeileAn}>Neuer Eintrag</Knopf>
          <Knopf art="still" onclick={() => waehleBild(null)}>{w.bild ? "Anderer Hintergrund" : "Hintergrund wählen …"}</Knopf>
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .band {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2) var(--abstand-4);
  }
  h4 {
    margin: 0;
  }
  .band strong {
    min-width: 5rem;
  }
  .beute {
    display: grid;
    gap: var(--abstand-1);
    padding-bottom: var(--abstand-3);
  }
  .beute h3,
  .beute p {
    margin: 0;
  }
  .zwei {
    display: grid;
    grid-template-columns: minmax(14rem, 20rem) minmax(0, 1fr);
    gap: var(--abstand-4);
    align-items: start;
  }
  @media (max-width: 60rem) {
    .zwei {
      grid-template-columns: 1fr;
    }
  }
  aside,
  .eines {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    min-width: 0;
  }
  ul,
  p {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .liste button,
  .zeile {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: var(--abstand-1) var(--abstand-3);
    width: 100%;
    min-height: var(--ziel);
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
    overflow-wrap: anywhere;
  }
  .liste button[aria-pressed="true"] {
    border-color: var(--akzent-text);
  }
  .liste li + li,
  .zeilen li + li {
    margin-top: var(--abstand-2);
  }
  .neu,
  .kopf,
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .kopf > :global(*) {
    flex: 1 1 12rem;
  }
  .zeilen li {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .uebernahme {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .uebernahme ul {
    margin: 0;
    padding-left: var(--abstand-4);
  }
</style>
