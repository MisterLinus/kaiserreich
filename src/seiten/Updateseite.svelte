<script lang="ts">
  // „Update“ (0.6.0), nur für die Spielleitung: alles, was beim
  // Veröffentlichen einer neuen Version zu tun ist, an einem Ort und in der
  // richtigen Reihenfolge. Die Schalter sind dieselben wie in den
  // Einstellungen. Ein Haken heißt: Die App hat nachgesehen, und es stimmt.
  // Was sie nicht nachsehen kann, hakt die Spielleitung selbst ab.
  import type { Snippet } from "svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import {
    fehlertext,
    gleicheGeraeteAb,
    hoere,
    ladeDienststand,
    ladeGeraetestand,
    ladeLivestand,
    ladeSicherung,
    ladeUpdate,
    pruefeUpdate,
    setzePflichtUpdate,
    sichereJetzt,
    stelleLiveEin,
    type Dienststand,
    type Geraeteansicht,
    type Livestand,
    type Sicherungsstand,
  } from "../lib/kern";
  import { frisch, juengste, leererLauf, merkeLauf, liesLauf, type Updatelaufzettel } from "../lib/updateseite";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const darf = $derived(z.rolle === "admin" && !z.gesperrt);

  let sicherung = $state<Sicherungsstand | null>(null);
  let dienst = $state<Dienststand | null>(null);
  let geraete = $state<Geraeteansicht | null>(null);
  let live = $state<Livestand | null>(null);
  let pausiert = $state(false);
  let pflicht = $state(true);
  let zettel = $state<Updatelaufzettel>(leererLauf(""));
  /** Welcher Schritt gerade arbeitet, und was dort schiefging. */
  let arbeitet = $state<string | null>(null);
  let fehler = $state<Record<string, string>>({});
  let jetzt = $state(Date.now());

  const version = $derived(z.update?.version ?? z.info?.version ?? "");
  $effect(() => {
    if (version) zettel = liesLauf(version);
  });
  function merke(teil: Partial<Updatelaufzettel>) {
    zettel = { ...zettel, ...teil };
    merkeLauf(zettel);
  }

  function nimmLive(s: Livestand | undefined) {
    if (!s) return;
    live = s;
    pausiert = s.erst_auf_klick;
    if (s.erst_auf_klick && version && !zettel.pausiert) merke({ pausiert: true });
  }
  function nimmDienst(s: Dienststand | undefined) {
    if (!s) return;
    dienst = s;
    pflicht = s.pflicht;
  }

  async function tu(schritt: string, arbeit: () => Promise<unknown>) {
    arbeitet = schritt;
    delete fehler[schritt];
    try {
      await arbeit();
    } catch (e) {
      fehler[schritt] = fehlertext(e);
    } finally {
      arbeitet = null;
      jetzt = Date.now();
    }
  }

  const ladeServer = () => tu("server", async () => nimmDienst(await ladeDienststand()));

  $effect(() => {
    if (!darf) return;
    const still = (p: Promise<unknown>, schritt: string) => void Promise.resolve(p).catch((e) => (fehler[schritt] = fehlertext(e)));
    still(ladeUpdate().then((s) => s && (z.update = s)), "version");
    still(ladeDienststand().then(nimmDienst), "server");
    still(ladeGeraetestand().then((s) => s && (geraete = s)), "geraete");
    still(ladeLivestand().then(nimmLive), "pause");
    let vorbei = false;
    const ab: (() => void)[] = [];
    const auf = (p: Promise<() => void> | undefined) => void p?.then((loese) => (vorbei ? loese?.() : ab.push(loese))).catch(() => {});
    auf(hoere<Dienststand>("dienst", (n) => nimmDienst(n.inhalt)));
    auf(hoere<Geraeteansicht>("geraete", (n) => (geraete = n.inhalt)));
    auf(hoere<Livestand>("livestand", (n) => nimmLive(n.inhalt)));
    auf(hoere<boolean>("pflicht", (n) => (pflicht = n.inhalt)));
    const uhr = setInterval(() => (jetzt = Date.now()), 60_000);
    return () => {
      vorbei = true;
      clearInterval(uhr);
      ab.forEach((f) => f?.());
    };
  });
  $effect(() => {
    void z.gesichertesStand;
    if (darf) void ladeSicherung().then((s) => s && (sicherung = s)).catch((e) => (fehler.sicherung = fehlertext(e)));
  });

  const zeit = new Intl.DateTimeFormat("de-DE", { dateStyle: "medium", timeStyle: "short" });
  const wann = (ms: number) => zeit.format(new Date(ms));

  const letzte = $derived(juengste(sicherung));
  const sucht = $derived(arbeitet === "version" || z.update?.prueft === true);
  const versionGut = $derived(!!z.update?.geprueft && !z.update.fehler && !z.update.angebot && !sucht);
  const sicherungGut = $derived(!!letzte && !sicherung?.problem && frisch(letzte, jetzt));
  const serverGut = $derived(!!dienst?.uebersicht && !fehler.server);
  const abgeglichen = $derived((geraete?.zuletzt ?? 0) * 1000);
  const geraeteGut = $derived(!!geraete?.moeglich && !geraete.laeuft && !geraete.problem && geraete.konflikte === 0 && frisch(abgeglichen, jetzt));
  const pauseGut = $derived(live !== null && (pausiert || zettel.pausiert));
  const sendenGut = $derived(live !== null && !pausiert && zettel.pausiert && zettel.release);

  async function schaltePause(schritt: string, an: boolean) {
    await tu(schritt, async () => nimmLive(await stelleLiveEin(an)));
    pausiert = live?.erst_auf_klick ?? pausiert;
  }
  async function schaltePflicht(an: boolean) {
    await tu("pflicht", () => setzePflichtUpdate(an));
    // Der Server kann gerade fehlen, der Schalter gilt hier trotzdem schon.
    await tu("server", async () => nimmDienst(await ladeDienststand()));
  }
</script>

{#snippet schritt(nr: number, kennung: string, titel: string, stand: "gut" | "offen" | "selbst" | "wahl", inhalt: Snippet)}
  <li class="schritt" data-testid={`schritt-${kennung}`} data-stand={stand}>
    <span class="marke" class:gut={stand === "gut"} aria-hidden="true">{stand === "gut" ? "✓" : nr}</span>
    <div class="inhalt">
      <h2>{titel} <span class="leise klein">{stand === "gut" ? "erledigt" : stand === "selbst" ? "hakst du selbst ab" : stand === "wahl" ? "wie du willst" : "offen"}</span></h2>
      {@render inhalt()}
      {#if fehler[kennung]}<Hinweis art="fehler">{fehler[kennung]}</Hinweis>{/if}
    </div>
  </li>
{/snippet}

{#if !darf}
  <p class="leise">Diese Seite gibt es nur für die Spielleitung.</p>
{:else}
  <header>
    <h1>Update</h1>
    <p class="leise">
      Die Schritte für eine neue Version, in dieser Reihenfolge. Die Schalter sind dieselben wie in den Einstellungen. Einen grünen Haken setzt die
      App nur, wenn sie es nachgesehen hat. Diese Seite lädt nichts auf GitHub hoch.
    </p>
  </header>

  <ol class="schritte">
    {#snippet s1()}
      <p>
        Du nutzt Version {version || "…"}.
        {#if sucht}Sehe auf GitHub nach …
        {:else if z.update?.angebot}Auf GitHub liegt schon {z.update.angebot.version}. Hol sie dir zuerst unter Einstellungen › Über die App.
        {:else if z.update?.fehler}GitHub antwortet nicht: {z.update.fehler}
        {:else if z.update?.geprueft}Auf GitHub gibt es keine neuere, nachgesehen am {wann(new Date(z.update.geprueft).getTime())}.
        {:else}Auf GitHub hat die App seit dem Start noch nicht nachgesehen.{/if}
      </p>
      <Knopf onclick={() => tu("version", async () => { const s = await pruefeUpdate(); if (s) z.update = s; })} disabled={sucht}>Auf GitHub nachsehen</Knopf>
    {/snippet}
    {@render schritt(1, "version", "Neueste Version auf diesem PC", versionGut ? "gut" : "offen", s1)}

    {#snippet s2()}
      <p>
        {#if sicherung?.problem}Die letzte Sicherung hat nicht geklappt: {sicherung.problem}
        {:else if letzte}Letzte Sicherung: {wann(letzte)}{sicherungGut ? "." : ", also vor mehr als einem Tag."}
        {:else}Es gibt noch keine Sicherung.{/if}
      </p>
      <Knopf onclick={() => tu("sicherung", async () => { sicherung = (await sichereJetzt()) ?? sicherung; z.gesichertesStand++; })} disabled={arbeitet === "sicherung"}>{arbeitet === "sicherung" ? "Sichert …" : "Jetzt sichern"}</Knopf>
    {/snippet}
    {@render schritt(2, "sicherung", "Deine Welt ist gesichert", sicherungGut ? "gut" : "offen", s2)}

    {#snippet s3()}
      <p>
        {#if arbeitet === "server" && !dienst}Frage den Server …
        {:else if dienst?.uebersicht}Er antwortet und läuft mit Version {dienst.uebersicht.version}. Braucht eine neue App auch einen neuen Server, steht das im Text zur Version.
        {:else if dienst && !dienst.eingerichtet}Auf diesem Gerät ist kein Server eingerichtet.
        {:else}Er antwortet gerade nicht{dienst?.problem ? `: ${dienst.problem}` : "."}{/if}
      </p>
      <Knopf onclick={ladeServer} disabled={arbeitet === "server"}>Noch einmal fragen</Knopf>
    {/snippet}
    {@render schritt(3, "server", "Der Server läuft", serverGut ? "gut" : "offen", s3)}

    {#snippet s4()}
      <p>
        {#if !geraete}Sehe nach …
        {:else if !geraete.moeglich}{geraete.grund ?? "Auf diesem Gerät gibt es keinen Abgleich."}
        {:else if geraete.laeuft}Gleicht gerade ab{geraete.gesamt > 0 ? `: ${geraete.fertig} von ${geraete.gesamt}` : " …"}
        {:else if geraete.problem}Der letzte Abgleich klappte nicht: {geraete.problem}
        {:else if geraete.konflikte > 0}{geraete.konflikte === 1 ? "Ein Artikel wartet" : `${geraete.konflikte} Artikel warten`} unter Einstellungen › Server und Geräte auf deine Wahl.
        {:else if abgeglichen}Dieser PC hat sich zuletzt am {wann(abgeglichen)} abgeglichen. Ob deine anderen PCs das auch getan haben, sieht die App von hier nicht.
        {:else}Noch nicht abgeglichen.{/if}
      </p>
      <Knopf onclick={() => tu("geraete", async () => { geraete = (await gleicheGeraeteAb()) ?? geraete; })} disabled={!geraete?.moeglich || geraete.laeuft || arbeitet === "geraete"}>Jetzt abgleichen</Knopf>
    {/snippet}
    {@render schritt(4, "geraete", "Dieser PC ist abgeglichen", geraeteGut ? "gut" : "offen", s4)}

    {#snippet s5()}
      <p>
        {#if pausiert}Pausiert: Änderungen bleiben bei dir, bis du sie sendest.
        {:else if zettel.pausiert}Es war für dieses Update pausiert und ist wieder an.
        {:else}So geht während des Updates nichts Halbes an die Spieler.{/if}
      </p>
      <Schalter beschriftung="Erst nach Klick auf Senden" bind:an={pausiert} disabled={live === null || arbeitet === "pause"} onchange={(an) => void schaltePause("pause", an)} />
    {/snippet}
    {@render schritt(5, "pause", "Automatisches Senden an die Spieler pausieren", pauseGut ? "gut" : "offen", s5)}

    {#snippet s6()}
      <p>Die Dateien und den Text dazu bekommst du von Claude. Ob alles auf GitHub liegt, kann die App nicht sicher sagen.</p>
      <p class="klein leise"><code>https://github.com/MisterLinus/kaiserreich/releases/new</code></p>
      <Schalter beschriftung="Der Release ist veröffentlicht" an={zettel.release} onchange={(release) => merke({ release })} />
    {/snippet}
    {@render schritt(6, "release", "Release auf GitHub anlegen", "selbst", s6)}

    {#snippet s7()}
      <p>Öffne die App auf jedem deiner PCs, klick auf „Jetzt aktualisieren“ und warte, bis dort unter Einstellungen › Server und Geräte „Zuletzt abgeglichen“ steht.</p>
      <Schalter beschriftung="Alle meine PCs haben die neue Version" an={zettel.pcs} onchange={(pcs) => merke({ pcs })} />
    {/snippet}
    {@render schritt(7, "pcs", "Deine anderen PCs aktualisieren", "selbst", s7)}

    {#snippet s8()}
      <p>
        {#if live === null}Sehe nach …
        {:else if pausiert}Noch pausiert.{live.offen ? ` Es warten ${live.offen === 1 ? "ein geänderter Artikel" : `${live.offen} geänderte Artikel`}.` : ""}
        {:else if sendenGut}Es ist wieder an. Gespeicherte Änderungen gehen von selbst an die Spieler.
        {:else}Das automatische Senden ist an. Hier ist erst nach Schritt 5 und 6 etwas zu tun.{/if}
      </p>
      <Knopf onclick={() => schaltePause("senden", false)} disabled={!pausiert || arbeitet === "senden"}>Wieder automatisch senden</Knopf>
    {/snippet}
    {@render schritt(8, "senden", "Automatisches Senden wieder einschalten", sendenGut ? "gut" : "offen", s8)}

    {#snippet s9()}
      <p>Ist es an, kommen Spieler nur mit deiner Version ins Wiki, höchstens aber mit der neuesten veröffentlichten. Wer eine ältere hat, sieht nur „Aktualisieren“.</p>
      <Schalter beschriftung="Spieler müssen nachziehen" bind:an={pflicht} disabled={!dienst?.eingerichtet || arbeitet === "pflicht"} onchange={(an) => void schaltePflicht(an)} />
    {/snippet}
    {@render schritt(9, "pflicht", "Müssen die Spieler aktualisieren?", "wahl", s9)}
  </ol>

  <Knopf art="still" onclick={() => merke(leererLauf(version))}>Eigene Haken zurücksetzen</Knopf>
{/if}

<style>
  header p {
    max-width: 46rem;
  }
  .schritte {
    display: grid;
    gap: var(--abstand-3);
    margin: var(--abstand-4) 0;
    padding: 0;
    list-style: none;
  }
  .schritt {
    display: grid;
    grid-template-columns: 2.25rem minmax(0, 1fr);
    gap: var(--abstand-3);
    padding: var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-2);
  }
  .marke {
    display: grid;
    place-items: center;
    width: 2.25rem;
    height: 2.25rem;
    border: var(--rahmen) solid var(--rand);
    border-radius: 50%;
    font-weight: 600;
  }
  .marke.gut {
    border-color: var(--erfolg);
    color: var(--erfolg);
  }
  .inhalt {
    display: grid;
    justify-items: start;
    gap: var(--abstand-2);
    min-width: 0;
  }
  h2,
  .inhalt p {
    margin: 0;
  }
  h2 {
    font-size: 1.1rem;
  }
  code {
    user-select: all;
    overflow-wrap: anywhere;
  }
</style>
