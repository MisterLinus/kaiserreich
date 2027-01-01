<script lang="ts">
  // „Spiele“ (0.6.24): was es heute gibt und was immer geht, mit Stand.
  import { onMount, untrack } from "svelte";
  import Spielkopf from "../ansichten/spiele/Spielkopf.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import kaiserle from "../design/wiki/raetsel/kopf.webp";
  import blind from "../design/wiki/spiele/blind.webp";
  import hoeher from "../design/wiki/spiele/hoeher.webp";
  import raten from "../design/wiki/spiele/raten.webp";
  import kopf from "../design/wiki/spiele/spiele.webp";
  import zeitstrahl from "../design/wiki/spiele/zeitstrahl.webp";
  import { ladeRaetselvorrat, ladeSpiele, type Raetselvorrat, type Spiellage, type Tageszeile } from "../lib/kern";
  import { reichtBis, SPIELBILD, tagInWorten, Tagesspiel } from "../lib/spiele.svelte";
  import { raetselseite, SPIELE, spieleseite, wikieinstellungen } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();
  const t = untrack(() => new Tagesspiel(bereich, () => ladeSpiele(bereich)));
  $effect(() => {
    void z.schutz;
    untrack(() => t.lade());
  });
  onMount(() => t.wache());

  // Die Spielleitung erfährt zehn Tage vorher, dass neue Rätsel nötig sind (0.6.25).
  let vorrat = $state<Raetselvorrat | null>(null);
  $effect(() => {
    vorrat = null;
    if (!z.darfVerwalten) return;
    let gilt = true;
    ladeRaetselvorrat(bereich).then((v) => gilt && (vorrat = v ?? null), () => {});
    return () => (gilt = false);
  });
  const knapp = $derived(vorrat ? (["jahr", "vierer"] as const).filter((a) => vorrat![a].warnen).map((a) => `${SPIELE[a]}: ${reichtBis(vorrat![a])}`) : []);

  const LAGE: Record<Spiellage, string> = { fehlt: "heute nicht da", offen: "offen", angefangen: "angefangen", fertig: "fertig" };
  const s = $derived(t.seite?.spiele);
  const stand = (x: Tageszeile, was: string) => (x.lage === "angefangen" || (x.lage === "fertig" && was === "richtig") ? `${x.erledigt} von ${x.von} ${was}` : "");
  const heute = $derived(
    s
      ? [
          { seite: raetselseite(bereich), bild: kaiserle, name: "Kaiserle", text: "Ein Charakter und ein Ort, je fünf Versuche.", lage: s.kaiserle.lage, stand: stand(s.kaiserle, "beendet") },
          { seite: spieleseite(bereich, "hoeher"), bild: hoeher, name: SPIELE.hoeher, text: "Zwanzig Artikel im Vergleich, bis zum ersten Fehler.", lage: s.hoeher.lage, stand: stand(s.hoeher, "richtig") },
          { seite: spieleseite(bereich, "raten"), bild: raten, name: SPIELE.raten, text: "Drei Bilder, drei Stufen, je ein Versuch.", lage: s.raten.lage, stand: stand(s.raten, "beendet") },
          { seite: spieleseite(bereich, "wettlauf"), bild: SPIELBILD.wettlauf, name: SPIELE.wettlauf, text: "Nur über Verweise vom Start zum Ziel.", lage: s.wettlauf.lage, stand: s.wettlauf.lage === "angefangen" ? `${s.wettlauf.erledigt} ${s.wettlauf.erledigt === 1 ? "Stufe" : "Stufen"}` : "" },
          { seite: spieleseite(bereich, "jahr"), bild: SPIELBILD.jahr, name: SPIELE.jahr, text: "Fünf Ereignisse. Wann war das?", lage: s.jahr.lage, stand: stand(s.jahr, "beantwortet") },
          { seite: spieleseite(bereich, "vierer"), bild: SPIELBILD.vierer, name: SPIELE.vierer, text: "Sechzehn Namen, vier Gruppen, höchstens vier Fehler.", lage: s.vierer.lage, stand: stand(s.vierer, "gefunden") },
        ]
      : [],
  );
  const immer = $derived(
    s
      ? [
          { seite: spieleseite(bereich, "zeitstrahl"), bild: zeitstrahl, name: SPIELE.zeitstrahl, text: "Was war früher? Bis zum ersten Fehler.", lage: null, stand: [s.zeitstrahl.rekord ? `Rekord ${s.zeitstrahl.rekord}` : "", s.zeitstrahl.laeuft ? "eine Runde läuft" : ""].filter(Boolean).join(", ") },
          { seite: spieleseite(bereich, "blind"), bild: blind, name: SPIELE.blind, text: "Ordnen, ohne zu wissen, was noch kommt.", lage: null, stand: [s.blind_listen ? `${s.blind_listen} ${s.blind_listen === 1 ? "Liste" : "Listen"}` : "", s.blind_laeuft ? "eine Runde läuft" : ""].filter(Boolean).join(", ") },
        ]
      : [],
  );
  const tage = (n: number) => `${n} ${n === 1 ? "Tag" : "Tage"}`;
  function gehe(seite: string, e: MouseEvent) {
    if (e.ctrlKey || e.button === 1) z.flaeche.oeffne(seite);
    else z.flaeche.zeige(seite);
  }
</script>

{#snippet kacheln(liste: { seite: string; bild: string; name: string; text: string; lage: Spiellage | null; stand: string }[])}
  <ul>
    {#each liste as k (k.seite)}
      <li>
        <button type="button" class="kachel" onclick={(e) => gehe(k.seite, e)} onauxclick={(e) => e.button === 1 && gehe(k.seite, e)}>
          <img src={k.bild} alt="" draggable="false" />
          <span class="text">
            <strong>{k.name}</strong>
            <span class="leise klein">{k.text}</span>
            {#if k.lage || k.stand}
              <span class="stand">
                {#if k.lage}<span class="lage {k.lage}">{k.lage === "fertig" ? "✓ " : ""}{LAGE[k.lage]}</span>{/if}
                {k.stand}
              </span>
            {/if}
          </span>
        </button>
      </li>
    {/each}
  </ul>
{/snippet}

<div class="seite">
  <Spielkopf {bereich} bild={kopf} titel="Spiele" start>
    {#if t.seite}<p>{tagInWorten(t.seite.tag)}</p>{/if}
    {#if s}
      <p>{s.serie ? `Deine Serie: ${tage(s.serie)}` : "Spiel heute und beginne eine Serie."}</p>
      {#if s.laengste > s.serie}<p>Längste Serie: {tage(s.laengste)}</p>{/if}
    {/if}
  </Spielkopf>
  {#if t.fehler}<Hinweis art="fehler">{t.fehler}</Hinweis>{/if}
  {#if knapp.length}
    <Hinweis art="warnung">Zeit für neue Rätsel. {knapp.join(" ")} <button type="button" class="link" onclick={(e) => gehe(wikieinstellungen(bereich), e)}>Zu den Wiki-Einstellungen</button></Hinweis>
  {/if}
  {#if s}
    <section aria-labelledby="spiele-heute">
      <h2 id="spiele-heute">Heute</h2>
      {@render kacheln(heute)}
      <p class="leise klein">Neue Spiele gibt es um Mitternacht deutscher Zeit. Zur Serie zählt jeder Tag, an dem du mindestens eines davon beendest.</p>
    </section>
    <section aria-labelledby="spiele-immer">
      <h2 id="spiele-immer">Jederzeit</h2>
      {@render kacheln(immer)}
    </section>
  {:else if t.seite}
    <Hinweis>Hier sind noch keine Spiele angekommen. Sie kommen mit dem nächsten Abgleich.</Hinweis>
  {/if}
</div>

<style>
  .seite,
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-5);
  }
  section {
    gap: var(--abstand-3);
  }
  h2,
  p {
    margin: 0;
  }
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 17rem), 1fr));
    gap: var(--abstand-4);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
  }
  .kachel {
    display: flex;
    flex: 1;
    flex-direction: column;
    padding: 0;
    overflow: hidden;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    color: var(--text);
    box-shadow: var(--schatten-1);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: border-color var(--tempo);
  }
  .kachel:hover {
    border-color: var(--akzent);
    background: var(--flaeche-2);
  }
  /* Rechts sitzen die Figuren; die dunkle Fläche links braucht hier keinen Platz. */
  img {
    display: block;
    width: 100%;
    aspect-ratio: 2 / 1;
    object-fit: cover;
    object-position: right top;
  }
  .text {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--abstand-1);
    padding: var(--abstand-3) var(--abstand-4) var(--abstand-4);
  }
  strong {
    font-family: var(--schrift-titel);
    font-size: var(--text-gross);
  }
  .link {
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-decoration: underline;
    cursor: pointer;
  }
  .stand {
    margin-top: auto;
    padding-top: var(--abstand-2);
  }
  .lage {
    margin-right: var(--abstand-2);
    font-weight: 600;
  }
  .fertig {
    color: var(--erfolg);
  }
  .angefangen {
    color: var(--warnung);
  }
</style>
