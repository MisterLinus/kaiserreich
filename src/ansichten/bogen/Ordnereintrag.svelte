<script lang="ts">
  // Ein Eintrag aus den Ordnern eines Charakters. Er steht am Bogen und seit
  // 0.6.19 auch in einem eigenen Tab, beide Male mit demselben Baustein.
  import { untrack } from "svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { bogenliste } from "../../lib/bogenliste.svelte";
  import { fehlertext, liesBogen, speichereBogen, type Bogenseite } from "../../lib/kern";
  import { aendereSeite, ARTNAME, eigenerArtikel, felderVon, HILFE, mappen, nimmSeite, setzeEigenen, SPIELLEITUNG, uebergib } from "../../lib/mappen";
  import { seitenblick } from "../../lib/seitenblick.svelte";
  import { notizseite } from "../../lib/seiten";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Artikelwahl from "../Artikelwahl.svelte";
  import Fenster from "./Fenster.svelte";
  import Langtext from "./Langtext.svelte";
  import Schreibfeld from "./Schreibfeld.svelte";

  type Angaben = {
    blatt: Pick<Bogenblatt, "id" | "bogen" | "aendere">;
    seite: Bogenseite;
    kampagne?: boolean;
    /** Ein Artikel kann heute anders heißen als beim Anpinnen. */
    titel: string;
    /** Den Artikel dazu gibt es nicht mehr. */
    fehlt?: boolean;
    /** Er steht schon in seinem eigenen Tab. */
    eigenerTab?: boolean;
    onweg?: () => void;
    onmappe?: (m: string) => void;
  };
  let { blatt, seite: s, kampagne = false, titel, fehlt = false, eigenerTab = false, onweg, onmappe }: Angaben = $props();
  const z = holeZustand();
  const id = untrack(() => blatt.id);
  const b = $derived(blatt.bogen!);
  const leitung = $derived(z.darfRegeln);
  const fremd = $derived(!!b.besitzer && b.besitzer !== SPIELLEITUNG);
  const wem = $derived(bogenliste.besitzername(b.besitzer ?? ""));
  const welt = $derived(z.bereiche?.find((x) => x.art === "welt" && x.id)?.id);
  /** Nur lesen: Schriftstücke und Notizen der Spielleitung. */
  const fest = $derived(!leitung && (s.von === SPIELLEITUNG || s.art === "schriftstueck"));
  let weitergeben = $state(false);
  let an = $state<string[]>([]);
  let laeuft = $state(false);
  let gewartet = $state<string | null>(null);
  const aendere = (neu: Partial<Bogenseite>, was: string) => blatt.aendere((x) => aendereSeite(x, s.id, neu), was);
  function weg() {
    const { id, titel: name } = s;
    onweg?.();
    void blatt.aendere((x) => nimmSeite(x, id), `„${name}“ gelöscht`).then((ok) => ok && z.melde(`„${name}“ ist gelöscht. Strg+Z holt es zurück.`));
  }

  const andere = $derived((bogenliste.karten ?? []).filter((k) => k.id !== id && !k.problem));
  async function gibWeiter() {
    laeuft = true;
    gewartet = null;
    const ordner = mappen(b).find((m) => m.id === s.mappe)?.titel ?? "";
    let n = 0;
    try {
      for (const k of an) {
        const alt = (await liesBogen(k)).bogen;
        await speichereBogen(alt, uebergib(alt, s, ordner));
        n++;
      }
      weitergeben = false;
      z.melde(n === 1 ? "Ein weiterer Charakter hat es jetzt auch." : `${n} weitere Charaktere haben es jetzt auch.`);
    } catch (e) {
      gewartet = `Bei ${n} von ${an.length} hat es geklappt, dann nicht mehr: ${fehlertext(e)}`;
    }
    laeuft = false;
  }
</script>

{#snippet tabknopf()}<Knopf onclick={() => z.flaeche.imEigenenTab(notizseite(id, s.id))}>In eigenem Tab öffnen</Knopf>{/snippet}

<p class="leise art">{ARTNAME[s.art ?? ""] ?? "Text"}{s.von === SPIELLEITUNG ? " von der Spielleitung" : ""}</p>
{#if s.art === "artikel"}
  <h3>{titel}</h3>
  {#if fehlt}
    <Hinweis art="warnung" ruhig>Diesen Artikel gibt es im Wiki nicht mehr{leitung ? ", oder er liegt im Papierkorb" : ""}.</Hinweis>
  {:else if s.ziel}
    <div class="zeile"><Knopf art="haupt" onclick={() => seitenblick.zeige(s.ziel!)}>Lesen</Knopf></div>
    {#if !kampagne && (leitung || s.von !== SPIELLEITUNG)}<Schalter beschriftung={`Das ist der Artikel über ${b.name || "diesen Charakter"}`} bind:an={() => eigenerArtikel(b)?.id === s.id, (x) => void blatt.aendere((y) => setzeEigenen(y, s.id, x), "Artikel des Charakters geändert")} />{/if}
  {/if}
  {#if leitung && fremd && s.verdeckt}<Hinweis art="warnung" ruhig>{wem} darf diesen Artikel noch nicht sehen und erfährt auch nicht, dass er hier liegt. Sobald du ihn im Wiki freigibst, erscheint er von selbst.</Hinweis>{/if}
{:else if fest}
  <h3>{titel}</h3>
  {#each felderVon(s).filter(([, w]) => w) as [n, w] (n)}<p><strong>{n}:</strong> {w}</p>{/each}
  <Langtext fest text={s.text ?? ""} beschriftung={titel} onfertig={async () => {}} />
  {#if !kampagne && !eigenerTab}<div class="zeile fuss">{@render tabknopf()}</div>{/if}
{:else}
  {#if s.art === "schriftstueck"}
    <Schalter beschriftung="Noch geheim" bind:an={() => !!s.geheim, (x) => void aendere({ geheim: x }, x ? "Schriftstück zurückgenommen" : "Schriftstück übergeben")} />
    <p class="leise klein">{s.geheim ? `${fremd ? wem : "Der Spieler"} weiß noch nichts davon. Schalte es aus, um das Schriftstück zu übergeben.` : "Übergeben. Der Spieler kann es lesen, aber nicht ändern."}</p>
  {/if}
  <Schreibfeld einzeilig beschriftung={s.felder && "Volk" in s.felder ? "Name" : "Titel"} text={s.titel ?? ""} onfertig={(t) => aendere({ titel: t.trim() }, "Titel geändert")} />
  {#if felderVon(s).length}
    <div class="felder">
      {#each felderVon(s) as [n, w] (n)}<Schreibfeld einzeilig beschriftung={n} platzhalter={HILFE[n] ?? ""} text={w} onfertig={(t) => blatt.aendere((x) => aendereSeite(x, s.id, { felder: { ...x.seiten?.find((y) => y.id === s.id)?.felder, [n]: t.trim() } }), `${n} geändert`)} />{/each}
    </div>
  {/if}
  {#if s.felder && "Volk" in s.felder && welt}
    <div class="zeile">
      {#if s.ziel}<Knopf onclick={() => seitenblick.zeige(s.ziel!)}>Artikel im Wiki lesen</Knopf><Knopf art="still" onclick={() => aendere({ ziel: "" }, "Verweis gelöst")}>Verweis lösen</Knopf>
      {:else}<Artikelwahl bereich={welt} beschriftung="Artikel im Wiki dazu" platzhalter="Artikel im Wiki dazu …" onwahl={(a) => aendere({ ziel: `${welt}/${a.kennung}` }, "Artikel verbunden")} />{/if}
    </div>
  {/if}
  <Langtext text={s.text ?? ""} beschriftung={`Text: ${titel}`} onfertig={(t) => blatt.aendere((x) => aendereSeite(x, s.id, { text: t }), `„${titel}“ geändert`)} />
{/if}
{#if !fest || s.art === "artikel"}
  {#if !(s.art === "artikel" && !leitung && s.von === SPIELLEITUNG)}
    <div class="zeile fuss">
      {#if s.art !== "artikel" && !kampagne && !eigenerTab}{@render tabknopf()}{/if}
      <Auswahl nebenbei beschriftung="Ordner" moeglichkeiten={[{ wert: "", anzeige: "Ohne Ordner" }, ...mappen(b).map((m) => ({ wert: m.id, anzeige: m.titel || "Ohne Namen" }))]} bind:wert={() => (mappen(b).some((m) => m.id === s.mappe) ? s.mappe! : ""), (m) => { void aendere({ mappe: m }, "In anderen Ordner gelegt"); onmappe?.(m); }} />
      {#if leitung && andere.length}<Knopf onclick={() => ((an = []), (weitergeben = true))}>An weitere Charaktere geben</Knopf>{/if}
      <Knopf art="still" onclick={() => weg()}>Löschen</Knopf>
    </div>
  {/if}
{/if}
{#if weitergeben}
  <Fenster titel={`„${titel}“ weitergeben`} onschliessen={() => (weitergeben = false)}>
    {#if gewartet}<Hinweis art="fehler">{gewartet}</Hinweis>{/if}
    <p>Jeder bekommt eine eigene Abschrift{s.geheim ? ", die ebenfalls noch geheim ist" : ""}. Spätere Änderungen gelten nur hier.</p>
    {#each andere as k (k.id)}<label class="wahl"><input type="checkbox" value={k.id} bind:group={an} /> {k.name || "Ohne Namen"} <span class="leise">{bogenliste.besitzername(k.besitzer ?? "")}</span></label>{/each}
    {#snippet fuss()}
      <Knopf art="haupt" disabled={!an.length || laeuft} onclick={gibWeiter}>Weitergeben</Knopf>
      <Knopf art="still" onclick={() => (weitergeben = false)}>Abbrechen</Knopf>
    {/snippet}
  </Fenster>
{/if}

<style>
  h3,
  p {
    margin: 0;
  }
  .art {
    font-size: var(--text-klein);
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1);
  }
  .fuss {
    margin-top: var(--abstand-2);
  }
  .felder {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(9em, 1fr));
    gap: var(--abstand-2);
  }
  .wahl {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
  }
</style>
