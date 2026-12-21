<script lang="ts">
  // Debug: die eigenen Zähler des Datensammlers (Schritt 13), zum Prüfen,
  // dass richtig gezählt wird.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { fehlertext, ladeZaehler, type Zaehleransicht } from "../lib/kern";
  import { dauer } from "../lib/statistik";

  let z = $state<Zaehleransicht | null>(null);
  let fehler = $state<string | null>(null);
  const lade = () =>
    ladeZaehler()
      .then((a) => {
        z = a;
        fehler = null;
      })
      .catch((f) => (fehler = fehlertext(f)));
  $effect(() => {
    lade();
  });
</script>

<Karte titel="Zähler für den Jahresrückblick">
  {#if fehler}<Hinweis art="warnung">{fehler}</Hinweis>{/if}
  {#if z}
    <p class="leise klein">
      Gerät {z.geraet.slice(0, 8)} · {z.geraete} Gerät(e) im Stand · Stand {z.stand}, beim Server {z.gesendet} · {z.sammeln ? "zählt" : "ausgeschaltet"}
    </p>
    {#if z.problem}<Hinweis art="warnung">Letzter Abgleich: {z.problem}</Hinweis>{/if}
    {#each z.jahre as j (j.jahr)}
      <p><strong>{j.jahr}:</strong> {dauer(j.sekunden)} aktiv, {j.lesungen} Lesungen ({j.gelesene_artikel} Artikel), {j.notizen} Notizen, {j.gespeichert} gespeichert, {j.kalendertage} Kalendertage, {j.streak_tage} Streak-Tage (längste Folge {j.laengste_streak})</p>
    {/each}
    <table>
      <thead><tr><th>Tag</th><th>Aktiv</th><th>Lesungen</th><th>Notizen</th><th>Gespeichert</th><th>Kalender</th></tr></thead>
      <tbody>
        {#each z.tage as [tag, t] (tag)}
          <tr><td>{tag}</td><td>{dauer(t.sekunden ?? 0)}</td><td>{t.lesungen ?? 0}</td><td>{t.notizen ?? 0}</td><td>{t.gespeichert ?? 0}</td><td>{t.kalender ? "ja" : ""}</td></tr>
        {/each}
      </tbody>
    </table>
  {:else if !fehler}
    <p class="leise">Ohne Anmeldung wird nicht gezählt.</p>
  {/if}
  <div><Knopf art="still" onclick={lade}>Neu laden</Knopf></div>
</Karte>

<style>
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
  p {
    margin: 0;
  }
  table {
    border-collapse: collapse;
    font-variant-numeric: tabular-nums;
  }
  th,
  td {
    text-align: left;
    padding: 0.15rem 0.8rem 0.15rem 0;
  }
</style>
