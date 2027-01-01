<script lang="ts">
  // Ein Spieler nimmt einen freien Platz: mit einem neuen oder einem
  // vorhandenen Charakter (0.6.8).
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { bogenliste } from "../../lib/bogenliste.svelte";
  import { bogennamen } from "../../lib/bogennamen.svelte";
  import { klassenname, wahlwort } from "../../lib/bogen";
  import { wunsch } from "../../lib/kampagne";
  import { kampagnen } from "../../lib/kampagnen.svelte";
  import { bitteUmPlatz, fehlertext, legeBogenAn, type Kampagnensicht } from "../../lib/kern";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { nameVon } from "../../lib/regelwerk";
  import { assistentseite } from "../../lib/seiten";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Fenster from "../bogen/Fenster.svelte";
  import Werteliste from "../Werteliste.svelte";

  let { sicht: k, platz, onschliessen }: { sicht: Kampagnensicht; platz: Kampagnensicht["plaetze"][number]; onschliessen: () => void } = $props();
  const z = holeZustand();
  // Ein Platz mit eigener Auswahl geht vor (0.6.14).
  const erlaubt = $derived(platz.eigene_voelker ? (platz.voelker ?? []) : k.nur_voelker ? k.voelker : null);
  const meine = $derived((bogenliste.karten ?? []).filter((x) => !x.problem && x.art !== "baukasten"));
  /** Eine Kampagne, die es für ihn nicht mehr gibt, hält den Charakter nicht fest, und seit 0.6.26 auch keine beendete. */
  const inKampagne = (k: string[] | undefined) => kampagnen.stand?.sichten.find((s) => s.id === wunsch(k)?.kampagne && !s.frueher_seit);
  /** Wer wechselt, sieht vorher, was sich ändert. */
  let wechselt = $state.raw<{ id: string; name: string; aus: string } | null>(null);
  const werte = $derived(k.wechsel?.find((w) => w.bogen === wechselt?.id)?.werte ?? []);
  function waehle(c: { id: string; name: string; kampagnen?: string[] }) {
    const aus = inKampagne(c.kampagnen);
    if (!aus && !k.wechsel?.some((w) => w.bogen === c.id)) return void nimm(c.id);
    wechselt = { id: c.id, name: c.name || "Ohne Namen", aus: aus?.name ?? "" };
  }
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  async function nimm(bogen: string | null) {
    laeuft = true;
    fehler = null;
    try {
      let id = bogen;
      if (!id) {
        id = (await legeBogenAn("charakter")).bogen.id;
        bogennamen[id] = "";
      }
      await bitteUmPlatz(id, k.id, platz.id);
      await Promise.all([bogenliste.lade(), kampagnen.lade()]);
      onschliessen();
      if (!bogen) z.flaeche.zeige(assistentseite(id));
      else z.melde("Der Platz ist angefragt.");
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
  }
</script>

<Fenster titel={`${platz.name || "Freier Charakter"}: Platz nehmen`} {onschliessen}>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#if wechselt}
    <p>{#if wechselt.aus}<strong>{wechselt.name}</strong> verlässt „{wechselt.aus}“ und kommt zu „{k.name}“. Dort bleibt alles stehen, und du kannst weiter lesen, was du heute siehst.{:else}<strong>{wechselt.name}</strong> kommt zu „{k.name}“.{/if}</p>
    {#if werte.length}<p>Diese Werte ändern sich, sobald deine Spielleitung den Platz bestätigt hat, weil hier andere Regeln gelten:</p><Werteliste {werte} />
    {:else}<p>An deinen Werten ändert sich nichts.</p>{/if}
  {:else}
  <div><Knopf art="haupt" disabled={laeuft || !buch.eintraege.length} onclick={() => nimm(null)}>Neuen Charakter bauen</Knopf></div>
  {#if platz.level_bis}<p class="leise">Vorgesehen bis Level {platz.level_bis}.</p>{/if}
  {#if erlaubt}<p class="leise">Erlaubte Völker: {erlaubt.map((v) => nameVon(v, buch.finde)).join(", ") || "noch keine"}.</p>{/if}
  {#if meine.length}
    <p><strong>Oder einen vorhandenen nehmen</strong></p>
    <ul>
      {#each meine as c (c.id)}
        {@const in_ = inKampagne(c.kampagnen)}{@const fest = !!c.zustand}{@const woanders = fest || (!!in_ && in_.stand !== "beendet")}
        <li>
          <span><strong>{c.name || "Ohne Namen"}</strong> <span class="leise">{[wahlwort(c.volk, (x) => nameVon(x, buch.finde)), wahlwort(c.unterklasse, (x) => klassenname(x, buch.finde)), `Level ${c.level}`].filter(Boolean).join(", ")}</span>
            {#if platz.level_bis && c.level > platz.level_bis}<br />Sein Level liegt über dem, was hier vorgesehen ist. Er darf trotzdem mitspielen, deine Spielleitung sieht es.{/if}
            {#if erlaubt && c.volk && !erlaubt.includes(c.volk)}<br />Sein Volk ist hier eigentlich nicht vorgesehen. Er darf trotzdem mitspielen, deine Spielleitung sieht es.{/if}
            {#if fest}<br />{c.zustand === "gefallen" ? "Ist gefallen" : "Ist im Ruhestand"}. Kopiere ihn, wenn er hier spielen soll.{:else if woanders}<br />Spielt noch in „{in_?.name}“ oder hat dort angefragt. Aus einer laufenden Kampagne holt ihn nur deine Spielleitung heraus.{:else if in_}<br />Kommt aus der beendeten Kampagne „{in_.name}“.{/if}
          </span>
          <Knopf disabled={laeuft || woanders} aria-label={`${c.name || "Ohne Namen"} nehmen`} onclick={() => waehle(c)}>Nehmen</Knopf>
        </li>
      {/each}
    </ul>
  {/if}
  {/if}
  {#snippet fuss()}{#if wechselt}<Knopf art="haupt" disabled={laeuft} onclick={() => nimm(wechselt!.id)}>Platz anfragen</Knopf><Knopf onclick={() => (wechselt = null)}>Zurück</Knopf>{/if}<Knopf art="still" onclick={onschliessen}>Abbrechen</Knopf>{/snippet}
</Fenster>

<style>
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-3);
    padding: var(--abstand-2) 0;
    border-top: var(--rahmen) solid var(--bogen-linie);
  }
  p {
    margin: 0;
  }
</style>
