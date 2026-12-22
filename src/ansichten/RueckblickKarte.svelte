<script lang="ts">
  // Jahresrückblick „Kaiserreich Wrapped“ (Schritt 13): Was der Sammler über
  // alle Spieler und die Spielleitung weiß, als Gesamtansicht mit den Plätzen
  // der drei Ranglisten. Nur für die Spielleitung; Spieler sehen nichts davon.
  // Das Wrapped selbst kommt Ende 2027.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import { fehlertext, ladeJahresrueckblick, setzeSammeln, type Rueckblick } from "../lib/kern";
  import { dauer, zahl } from "../lib/statistik";

  let r = $state<Rueckblick | null>(null);
  let jahr = $state<string | null>(null);
  let fehler = $state<string | null>(null);
  let laedt = $state(false);

  async function lade() {
    laedt = true;
    try {
      r = await ladeJahresrueckblick(jahr);
      fehler = null;
    } catch (f) {
      fehler = fehlertext(f);
    }
    laedt = false;
  }
  $effect(() => {
    void jahr;
    lade();
  });

  async function schalte(an: boolean) {
    try {
      await setzeSammeln(an);
      if (r) r.sammeln = an;
    } catch (f) {
      fehler = fehlertext(f);
    }
  }
</script>

<Karte titel="Jahresrückblick">
  <p class="leise">
    Die App zählt still mit, was alle lesen und wie lange sie aktiv sind, für den Jahresrückblick „Kaiserreich Wrapped“. Spieler sehen davon nichts. Gezählt wird verschlossen: Der Server kann nichts lesen, nur deine App öffnet die Zahlen.
    Fürs Wrapped 2027 zählt, was ab dem 1.1.2027 anfällt.
  </p>
  {#if r}
    <Schalter beschriftung="Für alle mitzählen" an={r.sammeln} onchange={schalte} />
    <p class="leise klein">Ausgeschaltet zählen die Apps der Spieler spätestens nach 10 Minuten nichts mehr. Was schon gezählt ist, bleibt.</p>
  {/if}
  {#if fehler}<Hinweis art="warnung">{fehler}</Hinweis>{/if}
  {#if r?.problem}<Hinweis art="warnung">Der Server war nicht ganz zu erreichen: {r.problem}</Hinweis>{/if}
  {#if r}
    <div class="reihe">
      <label>Jahr
        <select value={jahr ?? r.jahr} onchange={(e) => (jahr = e.currentTarget.value)}>
          {#each r.jahre as j (j)}<option value={j}>{j}</option>{/each}
        </select>
      </label>
      <Knopf art="still" disabled={laedt} onclick={lade}>{laedt ? "Lädt …" : "Neu laden"}</Knopf>
    </div>
    <div class="tabelle">
      <table>
        <thead>
          <tr>
            <th>Wer</th>
            <th title="Aktive Stunden, Platz">Zeit</th>
            <th title="Verschiedene gelesene Artikel, Platz">Gelesen</th>
            <th title="Anteil am ganzen Wiki ({zahl(r.artikel_im_wiki)} Artikel), Platz">Entdeckt</th>
            <th>Streak</th>
            <th>Notizen</th>
            <th>Gespeichert</th>
            <th>Kalendertage</th>
            <th title="Kaiserreich-dle: gelöst von gespielt, Versuche im Schnitt, längste Serie">Rätsel</th>
            <th>Liest am meisten</th>
          </tr>
        </thead>
        <tbody>
          {#each r.teilnehmer as t (t.konto)}
            <tr class:leise={t.unlesbar}>
              <td>{t.name}{#if t.spielleitung} <span class="leise">(du)</span>{/if}{#if t.unlesbar} <span class="leise">(unlesbar)</span>{/if}</td>
              <td>{dauer(t.werte.sekunden)} <span class="platz">#{t.platz_stunden}</span></td>
              <td>{zahl(t.werte.gelesene_artikel)} <span class="platz">#{t.platz_gelesen}</span></td>
              <td>{t.anteil.toLocaleString("de-DE")} % <span class="platz">#{t.platz_entdeckt}</span></td>
              <td>{t.werte.streak_tage} / {t.werte.laengste_streak}</td>
              <td>{t.werte.notizen}</td>
              <td>{t.werte.gespeichert}</td>
              <td>{t.werte.kalendertage}</td>
              <td>{#if t.raetsel?.gespielt}{t.raetsel.geloest} von {t.raetsel.gespielt}{#if t.raetsel.versuche}{" "}<span class="leise">· Ø {t.raetsel.versuche.toLocaleString("de-DE", { maximumFractionDigits: 1 })} · Serie {t.raetsel.laengste}</span>{/if}{:else}–{/if}</td>
              <td>{t.werte.meistgelesen[0]?.titel ?? "–"}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    <p class="leise klein">Streak: Tage mit mindestens 5 Minuten / längste Folge. Plätze: #1 ist vorn, Gleichstand teilt sich den Platz.</p>
  {:else if !fehler}
    <p class="leise">Lädt …</p>
  {/if}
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
  .reihe {
    display: flex;
    gap: var(--abstand-3);
    align-items: center;
    flex-wrap: wrap;
  }
  .tabelle {
    overflow-x: auto;
  }
  table {
    border-collapse: collapse;
    font-variant-numeric: tabular-nums;
    width: 100%;
  }
  th,
  td {
    text-align: left;
    padding: 0.25rem 0.6rem 0.25rem 0;
    border-bottom: var(--rahmen) solid var(--rand);
    white-space: nowrap;
  }
  .platz {
    color: var(--akzent-text);
    font-size: var(--text-klein);
  }
</style>
