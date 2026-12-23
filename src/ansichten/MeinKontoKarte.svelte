<script lang="ts">
  // Das eigene Spielerkonto (Schritt 8): Passwort, Authenticator-App,
  // Rückhol-Codes und E-Mail. Nur für einen angemeldeten Spieler.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import {
    aendereSpielerpasswort,
    beginneSpielerZweifaktor,
    bestaetigeSpielerZweifaktor,
    entferneSpielerZweifaktor,
    fehlertext,
    ladeEigenesKonto,
    setzeSpielerEmail,
    type EigenesKonto,
    type Zweifaktorentwurf,
    lieseSpielerpaketEin,
    oeffneSpielerpaket,
    benenneGeraetUm,
    ladeGeraete,
    ladeSpielerserver,
    meldeGeraeteAb,
    type Geraet,
  } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";
  import HinweiseKarte from "./HinweiseKarte.svelte";
  import WikiStandKarte from "./WikiStandKarte.svelte";
  import CloudKarte from "./CloudKarte.svelte";
  import SpielerlageKarte from "./SpielerlageKarte.svelte";

  /** `konto`: nur das Konto selbst, ohne Wiki-Stand, Cloud und Hinweise; so
      zeigt es der Einrichtungsassistent, der diese eigens fragt (Schritt 15). */
  let { teil = "alles" }: { teil?: "alles" | "konto" } = $props();
  const z = holeZustand();

  let konto = $state<EigenesKonto | null>(null);
  let meldung = $state<{ art: "erfolg" | "fehler"; text: string } | null>(null);
  let beschaeftigt = $state(false);
  let altes = $state("");
  let neues = $state("");
  let nochmal = $state("");
  let email = $state("");
  let entwurf = $state<Zweifaktorentwurf | null>(null);
  let code = $state("");
  let codes = $state<string[] | null>(null);
  let entfernen = $state(false);
  let bestaetigung = $state("");

  /** Schritt 12b: Gehört das Konto zu einem Server, gibt es eine Geräteliste. */
  let server = $state<{ adresse: string; name: string } | null>(null);
  let geraete = $state<Geraet[] | null>(null);
  let umbenennen = $state<string | null>(null);
  let neuerName = $state("");

  $effect(() => {
    ladeSpielerserver()
      .then((s) => {
        server = s;
        if (s) return ladeGeraete().then((g) => (geraete = g));
      })
      .catch(() => {});
  });

  const datum = (sek: number) => new Date(sek * 1000).toLocaleString("de-DE", { dateStyle: "medium", timeStyle: "short" });

  function benenne(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    const k = umbenennen;
    if (!k || neuerName.trim() === "") return;
    tu(async () => {
      geraete = await benenneGeraetUm(k, neuerName.trim());
      umbenennen = null;
    });
  }

  const passt = $derived(neues.length >= 8 && neues === nochmal && altes !== "");

  $effect(() => {
    ladeEigenesKonto()
      .then((k) => {
        konto = k;
        email = k.email ?? "";
      })
      .catch((e) => (meldung = { art: "fehler", text: fehlertext(e) }));
  });

  const RAND = 4;
  const qrPfad = $derived.by(() => {
    if (!entwurf) return "";
    let pfad = "";
    entwurf.qr.forEach((dunkel, i) => {
      if (dunkel) pfad += `M${(i % entwurf!.qr_breite) + RAND} ${Math.floor(i / entwurf!.qr_breite) + RAND}h1v1h-1z`;
    });
    return pfad;
  });

  async function tu(arbeit: () => Promise<void>, erfolg?: string) {
    beschaeftigt = true;
    meldung = null;
    try {
      await arbeit();
      if (erfolg) meldung = { art: "erfolg", text: erfolg };
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    } finally {
      beschaeftigt = false;
    }
  }

  function passwort(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    if (!passt) return;
    tu(async () => {
      await aendereSpielerpasswort(altes, neues);
      altes = neues = nochmal = "";
    }, "Dein Passwort ist geändert.");
  }

  function speichereEmail(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    tu(async () => {
      konto = await setzeSpielerEmail(email.trim());
      email = konto.email ?? "";
    }, email.trim() === "" ? "Die E-Mail-Adresse ist entfernt." : "Die E-Mail-Adresse ist hinterlegt.");
  }

  function bestaetige(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    tu(async () => {
      codes = await bestaetigeSpielerZweifaktor(code.trim());
      entwurf = null;
      code = "";
      konto = await ladeEigenesKonto();
    }, "Die Authenticator-App ist eingerichtet.");
  }

  function entferne(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    tu(async () => {
      konto = await entferneSpielerZweifaktor(bestaetigung);
      entfernen = false;
      bestaetigung = "";
      codes = null;
    }, "Die Authenticator-App ist entfernt.");
  }

  /** Ein neues Paket der Spielleitung (Schritt 10). Es ersetzt das Wiki,
      nie Lese-Ecke, Notizen, Favoriten oder Einstellungen. */
  function neuesPaket() {
    tu(async () => {
      const wahl = await oeffneSpielerpaket();
      if (!wahl) return;
      const antwort = await lieseSpielerpaketEin(wahl.pfad, null, null);
      const e = antwort.eingelesen;
      meldung = {
        art: "erfolg",
        text: `Das Paket ist eingelesen: ${e.neu} neu, ${e.geaendert} geändert${e.entfernt ? `, ${e.entfernt} entfernt` : ""}. Im Hauptmenü steht unter „Neu für dich“, was dazukam.`,
      };
    });
  }
</script>

<Karte titel="Mein Konto">
  {#if konto}
    <p>Angemeldet als <strong>{konto.anzeigename}</strong> <span class="leise">(Spielername {konto.name})</span>.</p>
  {/if}
  {#if z.schutz?.spielerordner}
    <p class="leise klein">Hat dir die Spielleitung ein neues Spielerpaket gegeben, liest du es hier ein. Deine Lese-Ecke und deine Notizen bleiben dabei, wie sie sind.</p>
    <Knopf onclick={neuesPaket} disabled={beschaeftigt}>Neues Spielerpaket einlesen …</Knopf>
  {/if}
  {#if meldung}
    <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
  {/if}
</Karte>

<SpielerlageKarte />

<Karte titel="Passwort ändern">
  <form class="spalte" onsubmit={passwort}>
    <Textfeld beschriftung="Jetziges Passwort" type="password" bind:wert={altes} autocomplete="current-password" />
    <Textfeld beschriftung="Neues Passwort (mindestens 8 Zeichen)" type="password" bind:wert={neues} autocomplete="new-password" />
    <Textfeld beschriftung="Neues Passwort wiederholen" type="password" bind:wert={nochmal} autocomplete="new-password" />
    {#if nochmal !== "" && neues !== nochmal}
      <p class="klein" role="status">Die beiden Passwörter stimmen noch nicht überein.</p>
    {/if}
    <div><Knopf type="submit" art="haupt" disabled={!passt || beschaeftigt}>Passwort ändern</Knopf></div>
  </form>
</Karte>

<Karte titel="Zweiter Faktor: Authenticator-App">
  {#if codes}
    <div class="codes" role="status">
      <p><strong>Deine Rückhol-Codes.</strong> Sie sind nur jetzt zu sehen. Jeder gilt einmal, wenn du dein Handy oder dein Passwort verlierst.</p>
      <ol data-testid="rueckhol-codes">
        {#each codes as c (c)}<li><code>{c}</code></li>{/each}
      </ol>
      <div><Knopf art="still" onclick={() => (codes = null)}>Ich habe sie notiert</Knopf></div>
    </div>
  {/if}
  {#if konto?.zweifaktor}
    <p>Eingerichtet. Noch {konto.rueckhol_codes} Rückhol-Codes gültig.</p>
    {#if entfernen}
      <form class="reihe" onsubmit={entferne}>
        <div class="feld"><Textfeld beschriftung="Dein Passwort zur Bestätigung" type="password" bind:wert={bestaetigung} autocomplete="current-password" /></div>
        <Knopf type="submit" art="haupt" disabled={beschaeftigt || bestaetigung === ""}>Entfernen</Knopf>
        <Knopf art="still" onclick={() => (entfernen = false)}>Abbrechen</Knopf>
      </form>
    {:else}
      <div><Knopf art="still" onclick={() => (entfernen = true)} disabled={beschaeftigt}>Authenticator-App entfernen</Knopf></div>
    {/if}
  {:else if entwurf}
    <p>Scanne den QR-Code mit deiner Authenticator-App und gib danach den sechsstelligen Code ein.</p>
    <svg class="qr" viewBox="0 0 {entwurf.qr_breite + 2 * RAND} {entwurf.qr_breite + 2 * RAND}" role="img" aria-label="QR-Code für die Authenticator-App">
      <rect width="100%" height="100%" />
      <path d={qrPfad} />
    </svg>
    <p class="klein">Ohne Kamera: Trage dieses Geheimnis von Hand ein: <code>{entwurf.geheimnis}</code></p>
    <form class="reihe" onsubmit={bestaetige}>
      <div class="feld"><Textfeld beschriftung="Code aus der App" bind:wert={code} inputmode="numeric" autocomplete="one-time-code" maxlength={10} placeholder="6 Ziffern" /></div>
      <Knopf type="submit" art="haupt" disabled={beschaeftigt || code.trim().length < 6}>Bestätigen</Knopf>
      <Knopf art="still" onclick={() => (entwurf = null)}>Abbrechen</Knopf>
    </form>
  {:else}
    <p class="leise">Mit einer Authenticator-App verlangt die Anmeldung neben dem Passwort einen Code, der alle 30 Sekunden wechselt.</p>
    <div><Knopf onclick={() => tu(async () => {
          entwurf = await beginneSpielerZweifaktor();
        })} disabled={beschaeftigt}>Authenticator-App einrichten</Knopf></div>
  {/if}
</Karte>

{#if server && geraete}
  <Karte titel="Meine Geräte">
    <p class="leise">Auf diesen Geräten bist du angemeldet. Meldest du eines ab, muss es sich beim nächsten Kontakt mit dem Server neu anmelden.</p>
    <ul class="geraete" data-testid="geraete">
      {#each geraete as g (g.kennung)}
        <li>
          {#if umbenennen === g.kennung}
            <form class="reihe" onsubmit={benenne}>
              <div class="feld"><Textfeld beschriftung="Name des Geräts" bind:wert={neuerName} maxlength={60} /></div>
              <Knopf type="submit" art="haupt" disabled={beschaeftigt || neuerName.trim() === ""}>Speichern</Knopf>
              <Knopf art="still" onclick={() => (umbenennen = null)}>Abbrechen</Knopf>
            </form>
          {:else}
            <div>
              <strong>{g.name}</strong>{#if g.dieses} <span class="leise">(dieses Gerät)</span>{/if}
              <div class="leise klein">Zuletzt aktiv {datum(g.letzter)}, angemeldet seit {datum(g.erste)}</div>
            </div>
            <div class="reihe">
              <Knopf art="still" onclick={() => ((umbenennen = g.kennung), (neuerName = g.name))} disabled={beschaeftigt}>Umbenennen</Knopf>
              {#if !g.dieses}
                <Knopf art="still" onclick={() => tu(async () => {
                      geraete = await meldeGeraeteAb(g.kennung);
                    }, `„${g.name}“ ist abgemeldet.`)} disabled={beschaeftigt}>Abmelden</Knopf>
              {/if}
            </div>
          {/if}
        </li>
      {/each}
    </ul>
    {#if geraete.length > 1}
      <div><Knopf onclick={() => tu(async () => {
            geraete = await meldeGeraeteAb(null);
          }, "Alle anderen Geräte sind abgemeldet.")} disabled={beschaeftigt}>Überall sonst abmelden</Knopf></div>
    {/if}
  </Karte>
{/if}

{#if server && teil === "alles"}
  <WikiStandKarte />
  <CloudKarte />
  <HinweiseKarte />
{/if}

<Karte titel="E-Mail-Adresse">
  {#if server}
    <p class="leise">
      Damit kannst du dein Passwort per E-Mail zurücksetzen: Unter „Passwort vergessen“ schickt dir der Server einen Code. Die Adresse liegt beim
      Server der Spielleitung.
    </p>
  {:else}
    <p class="leise">
      Damit kannst du später dein Passwort per E-Mail zurücksetzen. Verschickt wird darüber erst, wenn die App online gehen kann. Bis dahin
      hilft dir die Spielleitung. Die Adresse liegt so geschützt wie die Welt.
    </p>
  {/if}
  <form class="reihe" onsubmit={speichereEmail}>
    <div class="feld"><Textfeld beschriftung="Deine E-Mail-Adresse" type="email" bind:wert={email} autocomplete="email" maxlength={200} /></div>
    <Knopf type="submit" disabled={beschaeftigt}>{email.trim() === "" && konto?.email ? "Entfernen" : "Speichern"}</Knopf>
  </form>
</Karte>

<style>
  .spalte,
  .codes {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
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
  .geraete {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  .geraete li {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: var(--abstand-2);
  }
  ol {
    margin: 0;
    padding-left: var(--abstand-5);
    columns: 2 12rem;
  }
  code {
    user-select: all;
    -webkit-user-select: all;
  }
  .qr {
    width: 14rem;
    height: 14rem;
    border-radius: var(--ecke-1);
  }
  .qr rect {
    fill: var(--qr-hell);
  }
  .qr path {
    fill: var(--qr-dunkel);
  }
</style>
