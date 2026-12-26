<script lang="ts">
  // Der Prüfknopf (0.6.2): was nicht passt und wo es vermutlich liegt.
  // Er ändert nichts und sperrt nichts.
  import { untrack } from "svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { schrittZu, type Schrittkennung } from "../../lib/bogen";
  import { fehlertext, pruefeBogen, type Bogen, type Bogenbefund, type Bogenbericht } from "../../lib/kern";

  let { bogen, sofort = false, onschritt }: { bogen: Bogen; /** Gleich beim Öffnen prüfen (0.6.3). */ sofort?: boolean; onschritt: (s: Schrittkennung) => void } = $props();
  let bericht = $state.raw<Bogenbericht | null>(null);
  let geprueft = $state.raw<Bogen | null>(null);
  let fehler = $state<string | null>(null);
  let rechnet = $state(false);

  export async function pruefe() {
    rechnet = true;
    fehler = null;
    try {
      const stand = bogen;
      bericht = await pruefeBogen(stand.id);
      geprueft = stand;
    } catch (e) {
      fehler = fehlertext(e);
    }
    rechnet = false;
  }
  $effect(() => {
    if (sofort) untrack(() => void pruefe());
  });
  const GRUPPEN: { id: Bogenbefund["gruppe"]; titel: string; satz: string }[] = [
    { id: "fehler", titel: "Passt nicht", satz: "Nach den Regeln geht das so nicht auf." },
    { id: "grenze", titel: "Nicht erreichbar", satz: "Dieser Wert ist mit den Regeln nicht zu schaffen." },
    { id: "offen", titel: "Noch offen", satz: "Das ist kein Fehler, hier fehlt nur noch etwas." },
    { id: "abweichung", titel: "Bewusst abweichend", satz: "Freie Einträge mit ihrem Grund. Das sind keine Fehler." },
  ];
  // Eine Folge, deren Ursache nicht dabeisteht, steht für sich.
  const befunde = $derived((bericht?.befunde ?? []).map((b, _, alle) => (b.folge_von && !alle.some((x) => x !== b && !x.folge_von && x.stelle === b.folge_von) ? { ...b, folge_von: "" } : b)));
  const teile = $derived(GRUPPEN.map((g) => ({ ...g, befunde: befunde.filter((b) => b.gruppe === g.id) })).filter((g) => ursachen(g.befunde).length));
  const sauber = $derived(!!bericht && !bericht.befunde.some((b) => b.gruppe === "fehler" || b.gruppe === "grenze"));
  const schritt = (stelle: string) => schrittZu(stelle);
  /** Die eigentlichen Fehler, und darunter eingeklappt, was nur daraus folgt. */
  const ursachen = (alle: Bogenbefund[]) => alle.filter((b) => !b.folge_von);
  const folgen = (alle: Bogenbefund[], b: Bogenbefund) => alle.filter((f) => f.folge_von && f.folge_von === b.stelle && f !== b);
</script>

<div class="kopf">
  <Knopf art="haupt" disabled={rechnet} onclick={pruefe}>{rechnet ? "Prüft …" : bericht ? "Noch einmal prüfen" : "Bogen prüfen"}</Knopf>
  <p class="leise">Rechnet alles nach den Grundregeln nach. Es wird nichts geändert und nichts gesperrt.</p>
</div>
<div aria-live="polite">
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#if bericht && geprueft !== bogen}<p class="leise">Seit dieser Prüfung hat sich der Bogen geändert.</p>{/if}
  {#if sauber}<Hinweis art="erfolg" ruhig>{teile.some((t) => t.id === "offen") ? "Kein Fehler. Unten steht, was noch fehlt." : "Kein Fehler, alles geht auf."}</Hinweis>{/if}
  {#each teile as g (g.id)}
    <section class={g.id}>
      <h3>{g.titel} ({ursachen(g.befunde).length})</h3>
      <p class="leise">{g.satz}</p>
      <ul>
        {#each ursachen(g.befunde) as b, i (i)}
          {@const daraus = folgen(befunde, b)}
          <li>
            <span>{b.text}</span>
            {#if !b.vermutungen.length && schritt(b.stelle) && g.id !== "abweichung"}<Knopf art="still" onclick={() => onschritt(schritt(b.stelle)!)}>Dort ändern</Knopf>{/if}
            {#if b.vermutungen.length}
              <ol class="vermutungen" aria-label="Woran es liegen kann">
                {#each b.vermutungen as v, n (n)}
                  <li>
                    <span><strong class:sicher={v.sicher}>{v.sicher ? "Sicher" : "Vermutet"}:</strong> {v.text}</span>
                    {#if schritt(v.stelle)}<Knopf art="still" onclick={() => onschritt(schritt(v.stelle)!)}>Dort ändern</Knopf>{/if}
                  </li>
                {/each}
              </ol>
            {/if}
            {#if daraus.length}
              <details class="folgen">
                <summary>{daraus.length === 1 ? "Eine Folge davon" : `${daraus.length} Folgen davon`}</summary>
                <ul>{#each daraus as f, n (n)}<li><span>{f.text}</span></li>{/each}</ul>
              </details>
            {/if}
          </li>
        {/each}
      </ul>
    </section>
  {/each}
  {#if bericht?.ungeprueft.length}
    <details>
      <summary>Was die Prüfung nicht beurteilen kann ({bericht.ungeprueft.length})</summary>
      <ul>{#each bericht.ungeprueft as u, i (i)}<li>{u}</li>{/each}</ul>
    </details>
  {/if}
</div>

<style>
  .kopf {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  .kopf p {
    flex: 1 1 14rem;
  }
  p,
  h3 {
    margin: 0;
  }
  section {
    margin-top: var(--abstand-3);
    padding-left: var(--abstand-3);
    border-left: 4px solid var(--bogen-linie);
  }
  .fehler,
  .grenze {
    border-left-color: var(--gefahr);
  }
  h3 {
    font-size: var(--text-gross);
  }
  ul {
    margin: var(--abstand-1) 0 0;
    padding: 0;
    list-style: none;
  }
  details {
    margin-top: var(--abstand-3);
  }
  summary {
    cursor: pointer;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-1) var(--abstand-3);
    padding: var(--abstand-1) 0;
  }
  li > span {
    flex: 1 1 14rem;
  }
  .vermutungen,
  .folgen {
    flex-basis: 100%;
    margin: 0;
    padding: 0 0 0 var(--abstand-3);
  }
  .vermutungen strong {
    color: var(--akzent-text);
  }
  .vermutungen .sicher {
    color: var(--gefahr);
  }
</style>
