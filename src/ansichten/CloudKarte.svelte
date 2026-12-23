<script lang="ts">
  // „Persönliche Cloud“ (Schritt 12e): Lese-Ecke, Notizen und die eigenen
  // Einstellungen reisen über den Server zu jedem Gerät, an dem du dich
  // anmeldest. Ohne Server oder Anmeldung zeigt die Karte nichts.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import { fehlertext, gleicheCloudAb, hoere, ladeCloudstand, stelleCloudEin, type Cloudansicht } from "../lib/kern";

  let stand = $state<Cloudansicht | null>(null);
  let an = $state(true);
  let verschluesselt = $state(false);
  let fehler = $state<string | null>(null);
  let beschaeftigt = $state(false);

  function nimm(s: Cloudansicht) {
    stand = s;
    an = !s.aus;
    verschluesselt = s.verschluesselt;
  }

  $effect(() => {
    Promise.resolve(ladeCloudstand())
      .then((s) => s && nimm(s))
      .catch(() => {});
    let vorbei = false;
    let loese: (() => void) | undefined;
    Promise.resolve(hoere<Cloudansicht>("cloud", (n) => nimm(n.inhalt)))
      .then((f) => (vorbei ? f?.() : (loese = f)))
      .catch(() => {});
    return () => {
      vorbei = true;
      loese?.();
    };
  });

  const datum = (sek: number) => new Date(sek * 1000).toLocaleString("de-DE", { dateStyle: "medium", timeStyle: "short" });

  async function stelleEin(neuAn: boolean, neuVerschluesselt: boolean) {
    fehler = null;
    beschaeftigt = true;
    try {
      nimm(await stelleCloudEin(!neuAn, neuVerschluesselt));
    } catch (e) {
      if (stand) nimm(stand);
      fehler = fehlertext(e);
    } finally {
      beschaeftigt = false;
    }
  }

  async function abgleichen() {
    fehler = null;
    beschaeftigt = true;
    try {
      nimm(await gleicheCloudAb());
    } catch (e) {
      fehler = fehlertext(e);
    } finally {
      beschaeftigt = false;
    }
  }
</script>

{#if stand?.moeglich}
  <Karte titel="Persönliche Cloud">
    <p class="leise">
      Deine Lese-Ecke mit Favoriten, Ordnern und Spitznamen, deine Notizen und deine eigenen Einstellungen liegen auch auf dem Server. Meldest du
      dich an einem anderen Gerät an, ist alles wieder da. Ändern zwei Geräte etwas, führt die App beides zusammen.
    </p>
    <Schalter beschriftung="Cloud nutzen" bind:an onchange={(x) => stelleEin(x, verschluesselt)} />
    {#if an}
      <Schalter beschriftung="Verschlüsselung" bind:an={verschluesselt} onchange={(x) => stelleEin(true, x)} />
      <p class="leise klein" data-testid="cloud-erklaerung">
        {#if verschluesselt}
          Verschlossen: Der Server kann nichts davon lesen.
          {#if stand.spielleitung}
            Der Schlüssel hängt an deinem Admin-Passwort.
          {:else if !stand.private_dabei && stand.zuletzt}
            Notizen „Nur für mich“ bleiben gerade auf diesem Gerät. Melde dich hier einmal ab und mit deinem Passwort wieder an, dann reisen sie mit.
          {:else}
            Auch Notizen „Nur für mich“ reisen mit, mit einem eigenen Schlüssel aus deinem Passwort, den auch die Spielleitung nicht hat.
            Setzt die Spielleitung dein Passwort zurück, brauchst du dein altes Passwort, um sie wieder zu öffnen.
          {/if}
        {:else}
          Unverschlüsselt: Wer den Server betreibt, könnte es lesen.
          {#if !stand.spielleitung}Notizen „Nur für mich“ bleiben dann auf diesem Gerät.{/if}
        {/if}
      </p>
      {#if !stand.verschluesselung_moeglich && !verschluesselt}
        <p class="leise klein">Verschlüsseln geht erst, wenn {stand.spielleitung ? "ein Admin-Passwort gesetzt ist" : "du angemeldet bist"}.</p>
      {/if}
      <p class="leise klein" data-testid="cloud-stand">
        {#if stand.laeuft}Gleicht gerade ab …{:else if stand.zuletzt}Zuletzt abgeglichen: {datum(stand.zuletzt)}{:else}Noch nicht abgeglichen.{/if}
      </p>
      <div><Knopf art="neben" onclick={abgleichen} disabled={beschaeftigt}>Jetzt abgleichen</Knopf></div>
    {:else}
      <p class="leise klein" data-testid="cloud-erklaerung">
        Aus: Außer der Anmeldung verlässt nichts diesen PC.
        {#if stand.aus_offen}
          Der Server ist gerade nicht erreichbar. Was dort noch liegt, löscht er bei der nächsten Verbindung, auch nach einem Neustart der App.
        {:else}
          Was schon in der Cloud lag, ist dort gelöscht.
        {/if}{#if !stand.spielleitung}
          Deine Spielleitung sieht „Cloud aus“ und bekommt auch keine Notizen von dir.{/if}
      </p>
    {/if}
    {#if fehler}
      <Hinweis art="fehler">{fehler}</Hinweis>
    {:else if stand.problem && !stand.aus}
      <Hinweis art="warnung">Der letzte Abgleich klappte nicht: {stand.problem}</Hinweis>
    {/if}
  </Karte>
{/if}
