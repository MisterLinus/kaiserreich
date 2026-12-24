<script lang="ts">
  // „Abgleich mit deinen Geräten“ (Schritt 12f): Haupt-PC, Zweit-PC und
  // Stick bleiben auf demselben Stand, auch mit allem Geheimen. Alles geht
  // mit deinem Admin-Schlüssel verschlossen über den Server. Hier stehen
  // Stand und Konflikte. Mit `teil="aeltere"` nur die älteren Fassungen,
  // die gegen neuere verloren; die stehen unter „Gesichertes“ (E-125).
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import {
    fehlertext,
    gleicheGeraeteAb,
    holeGeraeteErsetztZurueck,
    hoere,
    ladeGeraeteErsetzt,
    ladeGeraetekonflikte,
    ladeGeraetestand,
    loeseGeraetekonflikt,
    vergissGeraeteErsetzt,
    type Geraeteansicht,
    type Geraeteersetzt,
    type Geraetekonflikt,
  } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  let { teil = "abgleich" }: { teil?: "abgleich" | "aeltere" } = $props();
  const z = holeZustand();

  let stand = $state<Geraeteansicht | null>(null);
  let konflikte = $state<Geraetekonflikt[]>([]);
  let ersetzt = $state<Geraeteersetzt[]>([]);
  let offen = $state<string | null>(null);
  let entwurf = $state("");
  let fehler = $state<string | null>(null);
  let beschaeftigt = $state(false);

  async function ladeListen() {
    try {
      konflikte = await ladeGeraetekonflikte();
      ersetzt = await ladeGeraeteErsetzt();
    } catch {
      konflikte = [];
      ersetzt = [];
    }
  }

  function nimm(s: Geraeteansicht) {
    const vorher = stand;
    stand = s;
    // Ein neuer Versuch läuft: Der Fehler vom letzten gilt nicht mehr.
    if (s.laeuft) fehler = null;
    if (!vorher || vorher.konflikte !== s.konflikte || vorher.ersetzt !== s.ersetzt) void ladeListen();
  }

  $effect(() => {
    Promise.resolve(ladeGeraetestand())
      .then((s) => s && nimm(s))
      .catch(() => {});
    let vorbei = false;
    let loese: (() => void) | undefined;
    Promise.resolve(hoere<Geraeteansicht>("geraete", (n) => nimm(n.inhalt)))
      .then((f) => (vorbei ? f?.() : (loese = f)))
      .catch(() => {});
    return () => {
      vorbei = true;
      loese?.();
    };
  });

  const datum = (sek: number) => new Date(sek * 1000).toLocaleString("de-DE", { dateStyle: "medium", timeStyle: "short" });
  const name = (pfad: string) => pfad.split("/").pop()?.replace(/\.md$/, "") ?? pfad;

  async function tu(arbeit: () => Promise<void>) {
    fehler = null;
    beschaeftigt = true;
    try {
      await arbeit();
    } catch (e) {
      fehler = fehlertext(e);
    } finally {
      beschaeftigt = false;
    }
  }

  const abgleichen = () => tu(async () => nimm(await gleicheGeraeteAb()));

  function oeffne(k: Geraetekonflikt) {
    offen = offen === k.id ? null : k.id;
    entwurf = k.hier;
  }

  const loese = (k: Geraetekonflikt, text: string | null) =>
    tu(async () => {
      await loeseGeraetekonflikt(k.id, text);
      offen = null;
      await ladeListen();
      nimm(await ladeGeraetestand());
    });

  const zurueck = (e: Geraeteersetzt) =>
    tu(async () => {
      await holeGeraeteErsetztZurueck(e.id);
      await ladeListen();
    });

  const vergiss = (e: Geraeteersetzt) =>
    tu(async () => {
      await vergissGeraeteErsetzt(e.id);
      await ladeListen();
    });
</script>

{#if teil === "aeltere"}
  {#if ersetzt.length > 0}
    <Karte titel="Ältere Fassungen von deinen Geräten">
      <p class="leise klein">Diese Dateien wurden auf zwei Geräten geändert, oder ihr Arbeitsbereich wurde anderswo endgültig gelöscht. Hier liegt die Fassung, die nicht mehr gilt.</p>
      <ul class="liste" data-testid="geraete-ersetzt">
        {#each ersetzt as e (e.id)}
          <li class="zeile">
            <span>{e.pfad}</span>
            <span class="leise klein">{e.von_hier ? "von diesem Gerät" : "vom anderen Gerät"}, {datum(e.zeit)}</span>
            <span class="platz"></span>
            <Knopf art="still" onclick={() => zurueck(e)} disabled={beschaeftigt}>Diese wieder nehmen</Knopf>
            <Knopf art="still" onclick={() => vergiss(e)} disabled={beschaeftigt}>Entfernen</Knopf>
          </li>
        {/each}
      </ul>
      {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
    </Karte>
  {/if}
{:else if stand}
  <Karte titel="Abgleich mit deinen Geräten">
    <p class="leise">
      Haupt-PC, Zweit-PC und Stick bleiben auf demselben Stand: das ganze Wiki mit allem Geheimen, dazu Spielerkonten, Gruppen und Freigaben. Alles
      geht mit deinem Admin-Schlüssel verschlossen über den Server, der davon nichts lesen kann. Fensterplätze, Datenort, Sicherungen und
      Speicherplätze bleiben auf jedem Gerät für sich.
    </p>
    {#if !stand.moeglich}
      <p class="leise klein" data-testid="geraete-grund">{stand.grund}</p>
    {:else}
      <p class="leise klein" data-testid="geraete-stand">
        {#if stand.laeuft}
          Gleicht gerade ab{stand.gesamt > 0 ? `: ${stand.fertig} von ${stand.gesamt}` : " …"}
        {:else if stand.zuletzt}
          Zuletzt abgeglichen: {datum(stand.zuletzt)}
        {:else}
          Noch nicht abgeglichen. Der erste Abgleich lädt das ganze Wiki hoch, das dauert eine Weile.
        {/if}
      </p>
      <div><Knopf art="neben" onclick={abgleichen} disabled={beschaeftigt || stand.laeuft}>Jetzt abgleichen</Knopf></div>

      <h3 class="unter">Neues Gerät</h3>
      <p class="leise klein" data-testid="geraete-kasten">
        Auf einem neuen PC oder Stick wählst du beim ersten Start „Von meinem anderen PC holen“.
        {#if stand.kasten_passwort}
          Das geht mit deinem Admin-Passwort{#if stand.kasten_codes > 0}
            oder mit einem deiner {stand.kasten_codes} Notfall-Codes{/if}.
        {:else}
          Das geht, sobald du dich hier einmal mit deinem Admin-Passwort angemeldet hast.
        {/if}
        {#if stand.kasten_codes === 0}
          Damit auch ein Notfall-Code reicht, erneuere die Notfall-Codes einmal unter Einstellungen › Sicherheit.
        {/if}
      </p>
      <p class="leise klein">Sind Passwort und alle Notfall-Codes verloren, lässt sich der Abgleich auf dem Server nicht mehr öffnen. Deine Geräte behalten ihre Kopie.</p>
    {/if}

    {#if konflikte.length > 0}
      <h3 class="unter">Auf zwei Geräten geändert</h3>
      <p class="leise klein">Diese Artikel hast du auf zwei Geräten verschieden geändert. Hier steht noch die Fassung dieses Geräts. Wähle, welche gelten soll, oder führe beide zusammen.</p>
      <ul class="liste" data-testid="geraete-konflikte">
        {#each konflikte as k (k.id)}
          <li>
            <div class="zeile">
              <strong>{name(k.pfad)}</strong>
              <span class="leise klein">anderes Gerät: {datum(k.fern_zeit)}</span>
              <span class="platz"></span>
              <Knopf art="still" onclick={() => oeffne(k)}>{offen === k.id ? "Schließen" : "Vergleichen"}</Knopf>
            </div>
            {#if k.verengt}
              <p class="leise klein" data-testid="konflikt-sicht">Die beiden Fassungen sind verschieden sichtbar. Bis du wählst, gilt für die Spieler die engere Sichtbarkeit.</p>
            {/if}
            {#if offen === k.id}
              <div class="vergleich">
                <label>
                  <span class="klein">Dieses Gerät (hier bearbeiten zum Zusammenführen)</span>
                  <textarea bind:value={entwurf} spellcheck="false" rows="16" data-testid="konflikt-hier"></textarea>
                </label>
                <label>
                  <span class="klein">Anderes Gerät</span>
                  <textarea value={k.fern} readonly spellcheck="false" rows="16" data-testid="konflikt-fern"></textarea>
                </label>
              </div>
              <div class="zeile">
                <Knopf onclick={() => loese(k, null)} disabled={beschaeftigt || entwurf !== k.hier}>Diese Fassung behalten</Knopf>
                <Knopf onclick={() => loese(k, k.fern)} disabled={beschaeftigt}>Fassung vom anderen Gerät nehmen</Knopf>
                <Knopf art="haupt" onclick={() => loese(k, entwurf)} disabled={beschaeftigt || entwurf === k.hier}>Zusammengeführt speichern</Knopf>
              </div>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}

    {#if ersetzt.length > 0}
      <p class="leise klein" data-testid="geraete-aeltere">
        {ersetzt.length === 1 ? "Eine ältere Fassung" : `${ersetzt.length} ältere Fassungen`} von Dateien, die zwei Geräte geändert haben, liegen unter „Gesichertes“.
      </p>
      <div><Knopf art="still" data-seite="gesichertes" onclick={() => z.flaeche.zeige("gesichertes")}>Zu „Gesichertes“</Knopf></div>
    {/if}

    {#if fehler}
      <Hinweis art="fehler">{fehler}</Hinweis>
    {:else if stand.problem && stand.moeglich && !stand.laeuft}
      <Hinweis art="warnung">Der letzte Abgleich klappte nicht: {stand.problem} Die App versucht es in etwa 2 Minuten von selbst wieder; was schon oben ist, bleibt.</Hinweis>
    {/if}
  </Karte>
{/if}

<style>
  .unter {
    margin: var(--abstand-3) 0 0;
    font-size: 1em;
  }
  .liste {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  .platz {
    flex: 1;
  }
  .vergleich {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--abstand-3);
    margin: var(--abstand-2) 0;
  }
  .vergleich label {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  textarea {
    font-family: var(--schrift-code);
    font-size: 0.85em;
    width: 100%;
    resize: vertical;
  }
</style>
