<script lang="ts">
  // Welche Völker erlaubt sind und was es nur hier gibt (0.6.8).
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import { nurUeberKampagne, schalte } from "../../lib/kampagne";
  import { kampagnen, type Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import Kampagnenregeln from "./Kampagnenregeln.svelte";

  let { blatt }: { blatt: Kampagnenblatt } = $props();
  const k = $derived(blatt.kampagne!);
  const voelker = $derived(buch.eintraege.filter((e) => e.liste === "volk" && !e.nicht_waehlbar).sort((a, b) => a.name.localeCompare(b.name, "de")));
  const besondere = $derived(nurUeberKampagne(buch.eintraege));
  const erlaubt = (id: string) => !k.nur_voelker || (k.voelker ?? []).some((v) => v.id === id);
  const n = $derived(voelker.filter((v) => erlaubt(v.id)).length);
  const abweichend = $derived((k.plaetze ?? []).flatMap((p) => (p.bogen && kampagnen.stand?.passt_nicht[p.bogen] ? [kampagnen.stand.passt_nicht[p.bogen]] : [])));
  function setzeVolk(id: string, an: boolean) {
    // Das erste Abwählen beginnt eine Auswahl, in der sonst alle stehen.
    void blatt.aendere((x) => ({ ...x, nur_voelker: true, voelker: schalte(x.nur_voelker ? x.voelker : voelker.map((v) => ({ id: v.id })), id, an) }), "Erlaubte Völker geändert");
  }
</script>

<section aria-labelledby="voelker">
  <h3 id="voelker">Erlaubte Völker</h3>
  <p class="leise">{k.nur_voelker ? `${n} von ${voelker.length} erlaubt.` : "Alle sind erlaubt."} Der Assistent zeigt in dieser Kampagne nur die erlaubten. Ein vorhandener Charakter mit einem anderen Volk darf trotzdem mitspielen, sein Spieler und du seht dann einen Hinweis.</p>
  <div class="zeile">
    <Knopf disabled={!k.nur_voelker} onclick={() => blatt.aendere((x) => ({ ...x, nur_voelker: false, voelker: [] }), "Alle Völker erlaubt")}>Alle erlauben</Knopf>
    <Knopf onclick={() => blatt.aendere((x) => ({ ...x, nur_voelker: true, voelker: [] }), "Kein Volk erlaubt")}>Keines, ich wähle selbst</Knopf>
  </div>
  <div class="wahl">
    {#each voelker as v (v.id)}<label><input type="checkbox" checked={erlaubt(v.id)} onchange={(e) => setzeVolk(v.id, e.currentTarget.checked)} /> {v.name}</label>{/each}
  </div>
  {#each abweichend as t (t)}<Hinweis art="warnung" ruhig>{t}</Hinweis>{/each}
</section>

<section aria-labelledby="freigaben">
  <h3 id="freigaben">Gibt es nur hier</h3>
  <p class="leise">Diese Einträge deiner Regeln kann sonst niemand wählen. Eingeschaltet stehen sie den Spielern dieser Kampagne offen, sobald sie einen Platz haben. Was ein Charakter gelernt hat, behält er.</p>
  {#each besondere as e (e.id)}
    <Schalter beschriftung={e.name} bind:an={() => (k.freigaben ?? []).some((f) => f.id === e.id), (an) => void blatt.aendere((x) => ({ ...x, freigaben: schalte(x.freigaben, e.id, an) }), an ? `„${e.name}“ freigeschaltet` : `„${e.name}“ wieder gesperrt`)} />
  {:else}<p>In deinen Regeln gibt es zurzeit nichts dergleichen.</p>{/each}
</section>

<Kampagnenregeln {blatt} />

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  h3,
  p {
    margin: 0;
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .wahl {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(12rem, 1fr));
    gap: 0 var(--abstand-4);
  }
  .wahl label {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
  }
</style>
