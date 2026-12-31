<script lang="ts">
  // Eine fertige Kampagne einlesen (0.6.9): erst zeigen, was sich ändern
  // würde, dann nur übernehmen, was angehakt ist. Gelöscht wird nie etwas.
  import { SvelteSet } from "svelte/reactivity";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { kampagnen } from "../../lib/kampagnen.svelte";
  import { fehlertext, uebernimmLieferung, type Lieferung } from "../../lib/kern";
  import { kampagnenseite } from "../../lib/seiten";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Fenster from "../bogen/Fenster.svelte";

  let { lieferung: l, onschliessen }: { lieferung: Lieferung; onschliessen: () => void } = $props();
  const z = holeZustand();
  const v = $derived(l.vorschau);
  // svelte-ignore state_referenced_locally
  const an = new SvelteSet(l.vorschau.zeilen.filter((x) => x.an).map((x) => x.id));
  const gruppen = $derived([...new Set(v.zeilen.map((x) => x.gruppe))].map((name) => ({ name, zeilen: v.zeilen.filter((x) => x.gruppe === name) })));
  const fehlen = $derived(v.zeilen.filter((x) => !an.has(x.id)).length);
  const STATUS = { bestaetigt: "", vorschlag: "Vorschlag, noch nicht bestätigt", offen: "Noch offen" };
  const ziel = $derived(kampagnen.stand?.kampagnen.find((k) => k.id === l.kampagne)?.name);
  let laeuft = $state(false);
  let fehler = $state<string | null>(null);
  async function uebernimm() {
    laeuft = true;
    fehler = null;
    try {
      const id = await uebernimmLieferung(l.kampagne, l.ordner, [...an]);
      await kampagnen.lade();
      z.melde(`${an.size === 1 ? "Eine Angabe ist" : `${an.size} Angaben sind`} übernommen. Davor hat die App eine Sicherung angelegt.`);
      onschliessen();
      z.flaeche.zeige(kampagnenseite(id));
    } catch (e) {
      fehler = fehlertext(e);
      laeuft = false;
    }
  }
</script>

<Fenster titel={v.name ? `Lieferung: ${v.name}` : "Lieferung einlesen"} breit {onschliessen}>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <p>{l.kampagne ? `Geht in die Kampagne „${ziel || "Ohne Namen"}“.` : "Daraus entsteht eine neue Kampagne. Sie ist erst nur für dich sichtbar."} Übernommen wird, was angehakt ist. Gelöscht wird nichts.</p>
  {#if v.veraltet}<Hinweis art="warnung">Diese Lieferung beruht auf einem älteren Stand: Seit das Projekt gelesen hat, hat sich in der App etwas geändert. {v.zeilen.some((x) => x.geaendert) ? "Wo es dieselbe Stelle trifft, stehen beide Fassungen nebeneinander, und die Zeile ist nicht angehakt." : "Keine der Zeilen unten trifft eine Stelle, die du seither geändert hast."}</Hinweis>{/if}
  {#if v.maengel.length}
    <Hinweis art={v.geht ? "warnung" : "fehler"}>
      {v.geht ? "Das passt nicht und bleibt weg:" : "So lässt sich nichts übernehmen. Gib das an das Kampagnenprojekt zurück:"}
      <ul class="maengel">{#each v.maengel as m, i (i)}<li>{m}</li>{/each}</ul>
    </Hinweis>
  {/if}
  {#if v.geht}
    {#if v.gleich}<p class="leise">{v.gleich === 1 ? "Eine Angabe steht" : `${v.gleich} Angaben stehen`} hier schon genauso und fehlen in der Liste.</p>{/if}
    {#if fehlen}<Hinweis art="warnung" ruhig>{fehlen === 1 ? "Ein Vorschlag ist" : `${fehlen} Vorschläge sind`} nicht angehakt und {fehlen === 1 ? "bleibt" : "bleiben"} weg. Sieh {fehlen === 1 ? "ihn" : "sie"} dir unten an, bevor du übernimmst.</Hinweis>{/if}
    {#if !v.zeilen.length}<p><strong>Nichts Neues in dieser Lieferung.</strong></p>{/if}
    {#each gruppen as g (g.name)}
      <section>
        <header><h3>{g.name}</h3><Knopf art="still" onclick={() => { const alle = g.zeilen.every((x) => an.has(x.id)); for (const x of g.zeilen) if (alle) an.delete(x.id); else an.add(x.id); }}>{g.zeilen.every((x) => an.has(x.id)) ? "Keine davon" : "Alle davon"}</Knopf></header>
        {#each g.zeilen as x (x.id)}
          <div class="posten" class:aus={!an.has(x.id)}>
            <label><input type="checkbox" checked={an.has(x.id)} onchange={(e) => (e.currentTarget.checked ? an.add(x.id) : an.delete(x.id))} /> <strong>{x.titel || "Ohne Titel"}</strong> <span class="leise">{[x.neu ? "neu" : "geändert", STATUS[x.status], !an.has(x.id) && "nicht angehakt, bleibt weg"].filter(Boolean).join(" · ")}</span></label>
            {#if x.geaendert}
              <Hinweis art="warnung" ruhig>Diese Stelle hast du selbst geändert, seit das Projekt gelesen hat. Deshalb ist sie nicht angehakt: Entscheide, welche Fassung gilt.</Hinweis>
              <div class="vergleich"><div><span class="leise">Deine Fassung heute</span><p>{x.vorher || "leer"}</p></div><div><span class="leise">Vorschlag des Projekts</span><p>{x.nachher || "leer"}</p></div><div><span class="leise">Als das Projekt las</span><p>{x.damals || "leer"}</p></div></div>
            {:else}
            <details><summary>{x.neu ? "Ansehen" : "Vorher und nachher"}</summary>
              <div class="vergleich">{#if !x.neu}<div><span class="leise">Jetzt</span><p>{x.vorher}</p></div>{/if}<div><span class="leise">Aus der Lieferung</span><p>{x.nachher}</p></div></div>
            </details>
            {/if}
          </div>
        {/each}
      </section>
    {/each}
  {/if}
  {#if v.uebrig?.length}
    <details>
      <summary>{v.uebrig.length === 1 ? "Eine Angabe kommt" : `${v.uebrig.length} Angaben kommen`} nicht in die App, weil es dafür kein Feld gibt oder nur du sie eintragen kannst</summary>
      <dl class="uebrig">
        {#each v.uebrig as u (`${u.datei} ${u.feld}`)}
          <dt><strong>{u.feld || "Ganze Datei"}</strong> <span class="leise">{u.datei}</span></dt>
          {#each u.stellen as s, i (i)}<dd>{s}</dd>{/each}
        {/each}
      </dl>
    </details>
  {/if}
  {#each v.zettel as t (t.titel)}<details><summary>{t.titel} lesen (wird nicht übernommen)</summary><p class="roh">{t.text}</p></details>{/each}
  {#snippet fuss()}
    <Knopf art="haupt" disabled={laeuft || !v.geht || !an.size} onclick={uebernimm}>{laeuft ? "Sichert und übernimmt …" : `${an.size} übernehmen`}</Knopf>
    <Knopf art="still" disabled={laeuft} onclick={onschliessen}>Abbrechen</Knopf>
  {/snippet}
</Fenster>

<style>
  p,
  h3 {
    margin: 0;
  }
  header,
  label {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  header {
    justify-content: space-between;
    border-bottom: var(--rahmen) solid var(--bogen-linie, var(--rand));
  }
  label,
  summary {
    min-height: var(--ziel);
  }
  summary {
    line-height: var(--ziel);
    cursor: pointer;
  }
  .posten {
    padding: var(--abstand-1) 0;
  }
  .aus {
    padding-left: var(--abstand-3);
    border-left: 4px solid var(--warnung);
  }
  .posten details {
    padding-left: var(--abstand-5);
  }
  .vergleich {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(15rem, 1fr));
    gap: var(--abstand-3);
  }
  .vergleich p,
  .roh {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .uebrig {
    margin: 0;
  }
  .uebrig dt {
    margin-top: var(--abstand-2);
  }
  .uebrig dd {
    margin: 0 0 0 var(--abstand-4);
    overflow-wrap: anywhere;
  }
  .maengel {
    margin: var(--abstand-1) 0 0;
  }
</style>
