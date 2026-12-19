<script lang="ts">
  // Sicherungen: die Liste mit Zurückspielen (teil "liste") und die
  // Einstellungen dazu (teil "einstellungen").
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import {
    fehlertext,
    ladeSicherung,
    loescheSicherung,
    nimmStandardSicherungsordner,
    probiereSicherung,
    type Probe,
    sichereJetzt,
    spieleSicherungZurueck,
    stelleSicherungEin,
    waehleSicherungsordner,
    type Sicherung,
    type Sicherungseinstellung,
    type Sicherungsstand,
  } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  let { teil }: { teil: "liste" | "einstellungen" } = $props();
  const z = holeZustand();

  const ANLAESSE: Record<NonNullable<Sicherung["anlass"]>, string> = {
    start: "beim Start",
    schliessen: "beim Schließen",
    hand: "von Hand",
    vorher: "vor einer Wiederherstellung",
    update: "vor einem Update",
    import: "vor einem Kanka-Import",
  };
  const BEHALTEN = [10, 20, 30, 50, 100].map((wert) => ({ wert, anzeige: `${wert} Sicherungen` }));

  let stand = $state<Sicherungsstand | null>(null);
  let meldung = $state<{ art: "erfolg" | "fehler"; text: string } | null>(null);
  /** Datei der Sicherung, bei der gerade nachgefragt wird, und wofür. */
  let frage = $state<{ datei: string; was: "zurueck" | "loeschen" } | null>(null);
  let beschaeftigt = $state(false);

  $effect(() => {
    void z.gesichertesStand;
    ladeSicherung()
      .then((s) => (stand = s))
      .catch((e) => (meldung = { art: "fehler", text: fehlertext(e) }));
  });

  const zeit = new Intl.DateTimeFormat("de-DE", { dateStyle: "medium", timeStyle: "medium" });
  const wann = (text: string | null) => {
    const datum = text ? new Date(text) : null;
    return datum && !Number.isNaN(datum.getTime()) ? zeit.format(datum) : "unbekannt";
  };
  const groesse = (byte: number) => (byte < 1024 * 1024 ? `${Math.max(1, Math.round(byte / 1024))} KB` : `${(byte / 1024 / 1024).toFixed(1).replace(".", ",")} MB`);

  async function tue(tat: () => Promise<Sicherungsstand | null | void>, erfolg: string) {
    beschaeftigt = true;
    frage = null;
    try {
      const neu = await tat();
      if (neu) stand = neu;
      if (neu !== null) meldung = { art: "erfolg", text: erfolg };
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    } finally {
      beschaeftigt = false;
    }
  }

  // ---------- Probe-Rücksicherung ----------
  let probe = $state<Probe | null>(null);
  let probiert = $state<string | null>(null);
  async function probiere(datei: string) {
    probiert = datei;
    probe = null;
    meldung = null;
    try {
      probe = await probiereSicherung(datei);
      stand = (await ladeSicherung()) ?? stand;
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    } finally {
      probiert = null;
    }
  }
  /** Ohne Probe seit 30 Tagen (oder noch nie) erinnert die Karte daran. */
  const probeFaellig = $derived.by(() => {
    if (!stand || stand.sicherungen.length === 0) return false;
    const zuletzt = stand.einstellung.letzte_probe ? new Date(stand.einstellung.letzte_probe).getTime() : NaN;
    return Number.isNaN(zuletzt) || Date.now() - zuletzt > 30 * 24 * 60 * 60 * 1000;
  });

  const stelleEin = (neu: Partial<Sicherungseinstellung>) =>
    stand && tue(() => stelleSicherungEin({ ...stand!.einstellung, ...neu }), "Die Einstellung ist gespeichert.");
  const mitWert = (wert: number) =>
    BEHALTEN.some((b) => b.wert === wert) ? BEHALTEN : [...BEHALTEN, { wert, anzeige: `${wert} Sicherungen` }].sort((a, b) => a.wert - b.wert);
</script>

{#if teil === "liste"}
  <Karte titel="Sicherungen">
    <p class="leise">
      Die App sichert deine Daten beim Start, beim Schließen und auf Knopfdruck in einen zweiten Ordner. Jede Sicherung wird nach dem
      Schreiben geprüft. Vor dem Zurückspielen sichert die App den jetzigen Stand, damit du auch diesen Schritt zurücknehmen kannst.
    </p>
    {#if stand}
      <p class="klein">Ordner der Sicherungen: <code>{stand.ordner}</code></p>
      {#if stand.problem}
        <Hinweis art="warnung">Die letzte Sicherung hat nicht geklappt: {stand.problem}</Hinweis>
      {/if}
      <div><Knopf art="haupt" onclick={() => tue(() => sichereJetzt(), "Die Sicherung ist angelegt und geprüft.")} disabled={beschaeftigt}>Jetzt sichern</Knopf></div>
      {#if probeFaellig}
        <Hinweis art="info" ruhig>
          Seit 30 Tagen lief keine Probe-Rücksicherung. Sie spielt eine Sicherung testweise in einen leeren Ordner und zeigt, ob sie
          vollständig ist. Deine Daten bleiben dabei unberührt.
        </Hinweis>
      {/if}
      {#if stand.sicherungen.length === 0}
        <p data-testid="keine-sicherungen">Noch keine Sicherung vorhanden.</p>
      {:else}
        <ul>
          {#each stand.sicherungen as s (s.datei)}
            {@const fragtHier = frage?.datei === s.datei ? frage.was : null}
            <li data-testid="sicherung">
              <div class="kopf">
                <strong>{s.problem ? s.datei : wann(s.erstellt)}</strong>
                {#if s.anlass}<span class="marke">{ANLAESSE[s.anlass]}</span>{/if}
                {#if !s.problem}
                  <span class="leise klein">{s.texte} Textdateien, {s.medien} Bilder und Medien, {groesse(s.groesse)}</span>
                {/if}
              </div>
              {#if s.problem}
                <Hinweis art="warnung">{s.problem}</Hinweis>
              {/if}
              {#if s.fremder_schutz}
                <Hinweis art="warnung" ruhig>
                  Diese Sicherung wurde mit einem früheren Admin-Schutz verschlüsselt. Mit dem jetzigen Passwort lässt sie sich nicht öffnen.
                  Zurückspielen geht erst, wenn die Verschlüsselung aus und der jetzige Admin-Schutz entfernt ist. Dann gilt für sie wieder das
                  Passwort von damals.
                </Hinweis>
              {/if}
              <div class="reihe">
                {#if !s.problem && !s.fremder_schutz}
                  <Knopf
                    art={fragtHier === "zurueck" ? "gefahr" : "neben"}
                    onclick={() =>
                      fragtHier === "zurueck"
                        ? tue(() => spieleSicherungZurueck(s.datei), "Die Sicherung ist zurückgespielt.")
                        : (frage = { datei: s.datei, was: "zurueck" })}
                    disabled={beschaeftigt}
                  >
                    {fragtHier === "zurueck" ? "Wirklich zurückspielen" : "Zurückspielen"}
                  </Knopf>
                {/if}
                {#if !s.problem && !s.fremder_schutz}
                  <Knopf art="still" onclick={() => probiere(s.datei)} disabled={beschaeftigt || probiert !== null}>
                    {probiert === s.datei ? "Probe läuft …" : "Probe-Rücksicherung"}
                  </Knopf>
                {/if}
                <Knopf
                  art={fragtHier === "loeschen" ? "gefahr" : "still"}
                  onclick={() =>
                    fragtHier === "loeschen" ? tue(() => loescheSicherung(s.datei), "Die Sicherung ist gelöscht.") : (frage = { datei: s.datei, was: "loeschen" })}
                  disabled={beschaeftigt}
                >
                  {fragtHier === "loeschen" ? "Wirklich löschen" : "Löschen"}
                </Knopf>
                {#if fragtHier}
                  <Knopf art="still" onclick={() => (frage = null)}>Abbrechen</Knopf>
                {/if}
              </div>
              {#if probe?.datei === s.datei}
                <div data-testid="probe-ergebnis">
                  {#if probe.vollstaendig}
                    <Hinweis art="erfolg">
                      Vollständig: {probe.texte} Textdateien und {probe.medien} Bilder und Medien ließen sich einspielen und lesen. Deine Daten
                      blieben unberührt.
                    </Hinweis>
                  {:else}
                    <Hinweis art="warnung">
                      {probe.abweichungen.length === 1 ? "1 Abweichung" : `${probe.abweichungen.length} Abweichungen`}:
                      <ul class="klein">
                        {#each probe.abweichungen as a, nr (nr)}<li>{a}</li>{/each}
                      </ul>
                    </Hinweis>
                  {/if}
                </div>
              {/if}
              {#if fragtHier === "zurueck"}
                <p class="leise klein">
                  Alle Texte und Einstellungen werden auf diesen Stand gebracht, fehlende Bilder kommen zurück. Die App zeigt danach wieder das
                  Hauptmenü.
                </p>
              {/if}
            </li>
          {/each}
        </ul>
      {/if}
    {/if}
    {#if meldung}
      <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
    {/if}
  </Karte>
{:else}
  <Karte titel="Sicherung">
    {#if stand}
      <Schalter beschriftung="Beim Start sichern" an={stand.einstellung.beim_start} onchange={(an) => stelleEin({ beim_start: an })} />
      <Schalter beschriftung="Beim Schließen sichern" an={stand.einstellung.beim_schliessen} onchange={(an) => stelleEin({ beim_schliessen: an })} />
      <p class="leise klein">Hat sich seit der letzten Sicherung nichts geändert, entsteht beim Start und beim Schließen keine neue.</p>
      <Auswahl
        beschriftung="So viele Sicherungen bleiben"
        wert={stand.einstellung.behalten}
        moeglichkeiten={mitWert(stand.einstellung.behalten)}
        onchange={(ereignis) => stelleEin({ behalten: Number(ereignis.currentTarget.value) })}
      />
      <p class="leise klein">
        Ältere Sicherungen räumt die App von selbst weg. Bilder, Musik und Videos liegen nur einmal im Sicherungsordner. Was in keiner der
        verbliebenen Sicherungen mehr vorkommt, räumt die App dort ebenfalls von selbst weg.
      </p>
      <Schalter beschriftung="Videos mitsichern" an={stand.einstellung.videos !== false} onchange={(an) => stelleEin({ videos: an })} />
      <p class="leise klein">
        Videos sind groß. Ausgeschaltet kommen sie nicht mehr in den Sicherungsordner, und schon gesicherte Videos verschwinden dort, sobald
        keine der verbliebenen Sicherungen sie mehr nennt. In deinen Daten bleiben sie unberührt.
      </p>
      <Schalter beschriftung="Ordner der Sicherungen verstecken" an={stand.einstellung.versteckt !== false} onchange={(an) => stelleEin({ versteckt: an })} />
      <p class="leise klein">
        Versteckt sieht man den Ordner im Explorer nur, wenn „Ausgeblendete Elemente“ an ist. Ein Schutz ist das nicht, dafür gibt es die
        Verschlüsselung. In der App findest du die Sicherungen immer unter „Gesichertes“.
      </p>
      <p class="klein">Ordner der Sicherungen: <code data-testid="sicherungsordner">{stand.ordner}</code></p>
      <p class="leise klein">
        {stand.standard ? "Das ist der Standardordner." : "Diesen Ordner hast du selbst gewählt."} Am sichersten ist ein Ordner auf einem anderen
        Datenträger als deine Daten.
      </p>
      <div class="reihe">
        <Knopf onclick={() => tue(() => waehleSicherungsordner(), "Ab jetzt wird in den neuen Ordner gesichert.")} disabled={beschaeftigt}>Anderen Ordner wählen …</Knopf>
        {#if !stand.standard}
          <Knopf art="still" onclick={() => tue(() => nimmStandardSicherungsordner(), "Ab jetzt wird wieder in den Standardordner gesichert.")} disabled={beschaeftigt}>
            Zurück zum Standardordner
          </Knopf>
        {/if}
      </div>
      <div><Knopf art="still" data-seite="gesichertes" onclick={() => z.flaeche.zeige("gesichertes")}>Zu den Sicherungen</Knopf></div>
    {/if}
    {#if meldung}
      <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
    {/if}
  </Karte>
{/if}

<style>
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  li {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3) var(--abstand-4);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
  }
  .kopf,
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .marke {
    padding: 0 var(--abstand-2);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-3);
    font-size: var(--text-klein);
  }
  code {
    overflow-wrap: anywhere;
  }
</style>
