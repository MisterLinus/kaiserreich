<script lang="ts">
  // Der Komplett-Export: der ganze Datenordner als eine .zip-Datei in einem
  // Ordner nach Wahl, mit Fortschritt und geschätzter Restzeit.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import {
    brecheExportAb,
    fehlertext,
    hoere,
    ladeExport,
    starteExport,
    waehleExportordner,
    type Exportfortschritt,
    type Exportstand,
  } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();

  let stand = $state<Exportstand | null>(null);
  let lauf = $state<Exportfortschritt | null>(null);
  let meldung = $state<{ art: "erfolg" | "fehler" | "info"; text: string } | null>(null);
  let beschaeftigt = $state(false);
  /** Wann der laufende Export begonnen hat, in Millisekunden. */
  let beginn = 0;
  let rest = $state<number | null>(null);
  /** Ob verschlüsselte Daten für den Export entschlüsselt werden. */
  let offen = $state(false);
  let passwort = $state("");
  let vorbelegt = false;
  const verschluesselt = $derived(z.schutz?.verschluesselung === true);

  const lade = () =>
    ladeExport()
      .then((s) => {
        stand = s;
        // Die Wahl vom letzten Mal ist nur die Vorbelegung.
        if (!vorbelegt) {
          vorbelegt = true;
          offen = s.einstellung.klartext === true;
        }
        if (s.laeuft && !lauf) lauf = { fertig: 0, gesamt: s.umfang.bytes, laeuft: true, datei: null, fehler: null, abgebrochen: false };
      })
      .catch((e) => (meldung = { art: "fehler", text: fehlertext(e) }));

  $effect(() => {
    void z.gesichertesStand;
    lade();
  });

  $effect(() => {
    let ab: (() => void) | undefined;
    let vorbei = false;
    hoere<Exportfortschritt>("export", (n) => nimm(n.inhalt))
      ?.then((loese) => (vorbei ? loese() : (ab = loese)))
      .catch(() => {});
    return () => {
      vorbei = true;
      ab?.();
    };
  });

  function nimm(f: Exportfortschritt) {
    if (f.laeuft) {
      if (!beginn) beginn = Date.now();
      lauf = f;
      const sekunden = (Date.now() - beginn) / 1000;
      // Erst nach ein paar Sekunden ist die Hochrechnung etwas wert.
      rest = sekunden >= 2 && f.fertig > 0 ? Math.max(0, (sekunden * (f.gesamt - f.fertig)) / f.fertig) : null;
      return;
    }
    lauf = null;
    beginn = 0;
    rest = null;
    if (f.fehler) meldung = { art: "fehler", text: f.fehler };
    else if (f.abgebrochen) meldung = { art: "info", text: "Der Export wurde abgebrochen. Es ist keine halbe Datei zurückgeblieben." };
    else meldung = { art: "erfolg", text: `Der Export ist fertig: ${f.datei}` };
    lade();
  }

  async function waehle() {
    beschaeftigt = true;
    try {
      const neu = await waehleExportordner();
      if (neu) stand = neu;
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    } finally {
      beschaeftigt = false;
    }
  }

  async function starte() {
    meldung = null;
    beginn = Date.now();
    rest = null;
    lauf = { fertig: 0, gesamt: stand?.umfang.bytes ?? 0, laeuft: true, datei: null, fehler: null, abgebrochen: false };
    try {
      const klar = offen && verschluesselt;
      await starteExport(klar, klar ? passwort : null);
      passwort = "";
    } catch (e) {
      lauf = null;
      beginn = 0;
      meldung = { art: "fehler", text: fehlertext(e) };
    }
  }

  const zeit = new Intl.DateTimeFormat("de-DE", { dateStyle: "medium", timeStyle: "short" });
  const wann = (text: string | null | undefined) => {
    const datum = text ? new Date(text) : null;
    return datum && !Number.isNaN(datum.getTime()) ? zeit.format(datum) : null;
  };
  const zahl = (wert: number) => wert.toFixed(1).replace(".", ",");
  const groesse = (byte: number) =>
    byte < 1024 * 1024
      ? `${Math.max(1, Math.round(byte / 1024))} KB`
      : byte < 1024 * 1024 * 1024
        ? `${zahl(byte / 1024 / 1024)} MB`
        : `${zahl(byte / 1024 / 1024 / 1024)} GB`;
  const dauer = (sekunden: number) =>
    sekunden < 10
      ? "wenige Sekunden"
      : sekunden < 90
        ? `etwa ${Math.round(sekunden / 5) * 5} Sekunden`
        : sekunden < 5400
          ? `etwa ${Math.round(sekunden / 60)} Minuten`
          : `etwa ${zahl(sekunden / 3600)} Stunden`;

  const zuletzt = $derived(wann(stand?.einstellung.zuletzt));
  /** Schätzung vor dem Start: aus der Dauer des letzten Exports, sonst aus einer vorsichtigen Faustregel. */
  const geschaetzt = $derived.by(() => {
    if (!stand) return null;
    const e = stand.einstellung;
    if (e.dauer_sekunden != null && e.umfang) return Math.max(1, (e.dauer_sekunden * stand.umfang.bytes) / e.umfang);
    return stand.umfang.bytes / (40 * 1024 * 1024);
  });
  const prozent = $derived(lauf && lauf.gesamt > 0 ? Math.min(100, Math.floor((lauf.fertig / lauf.gesamt) * 100)) : 0);
</script>

<Karte titel="Komplett-Export">
  <p class="leise">
    Packt den ganzen Datenordner in eine einzige komprimierte .zip-Datei: alle Arbeitsbereiche mit ihren Texten, Bildern, Musik und Videos,
    dazu Einstellungen, Speicherplätze und Papierkorb. Die Datei landet in einem Ordner deiner Wahl, etwa auf einer externen Platte.
  </p>
  {#if stand}
    <p class="klein" data-testid="export-zuletzt">{zuletzt ? `Letzter Export: ${zuletzt}` : "Bisher wurde noch nicht exportiert."}</p>
    <p class="klein">
      Zielordner: {#if stand.einstellung.ordner}<code data-testid="export-ordner">{stand.einstellung.ordner}</code>{:else}noch keiner gewählt{/if}
    </p>
    <p class="klein" data-testid="export-umfang">
      Umfang jetzt: {stand.umfang.dateien} Dateien, {groesse(stand.umfang.bytes)}.
      {#if !lauf && geschaetzt != null}Geschätzte Dauer: {dauer(geschaetzt)}.{/if}
    </p>
    {#if lauf}
      <div class="lauf" data-testid="export-lauf">
        <progress max="100" value={prozent} aria-label="Fortschritt des Exports"></progress>
        <span class="klein">
          {prozent} %, {groesse(lauf.fertig)} von {groesse(lauf.gesamt)}.
          {rest != null ? `Noch ${dauer(rest)}.` : geschaetzt != null ? `Voraussichtlich ${dauer(geschaetzt)}.` : ""}
        </span>
      </div>
      <div><Knopf art="still" onclick={() => brecheExportAb().catch(() => {})}>Export abbrechen</Knopf></div>
    {:else}
      <div class="reihe">
        <Knopf art="haupt" onclick={starte} disabled={beschaeftigt || !stand.einstellung.ordner || (offen && verschluesselt && passwort === "")}>Jetzt exportieren</Knopf>
        <Knopf onclick={waehle} disabled={beschaeftigt}>{stand.einstellung.ordner ? "Anderen Ordner wählen …" : "Zielordner wählen …"}</Knopf>
      </div>
    {/if}
    {#if verschluesselt}
      <div class="wahl">
        <Schalter beschriftung="Unverschlüsselt exportieren" bind:an={offen} />
        {#if offen}
          <Hinweis art="warnung" ruhig>
            Der Export enthält dann alles im Klartext und lässt sich ohne Kaiserreich und ohne Passwort öffnen. Bewahre die Datei so auf, dass
            sie niemand Fremdes bekommt. Im Datenordner bleibt alles verschlüsselt.
          </Hinweis>
          <div class="feld">
            <Textfeld beschriftung="Admin-Passwort zur Bestätigung" type="password" bind:wert={passwort} autocomplete="current-password" />
          </div>
        {:else}
          <p class="leise klein" data-testid="export-verschluesselt">
            Der Export enthält die Daten so, wie sie auf der Platte liegen, also verschlüsselt. Zum Öffnen braucht es Kaiserreich und dein
            Passwort.
          </p>
        {/if}
      </div>
    {/if}
  {/if}
  {#if meldung}
    <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
  {/if}
</Karte>

<style>
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .lauf {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  progress {
    width: 100%;
    accent-color: var(--akzent);
  }
  code {
    overflow-wrap: anywhere;
  }
  .wahl {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .feld {
    max-width: 26rem;
  }
</style>
