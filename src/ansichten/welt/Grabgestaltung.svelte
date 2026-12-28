<script lang="ts">
  // Ein besonderes Grab einrichten (0.6.17), nur für die Spielleitung: Stein,
  // Szene, Zitate und Dinge. Ein weiteres Grab braucht so keine neue Version.
  import Artikelwahl from "../Artikelwahl.svelte";
  import Schreibfeld from "../bogen/Schreibfeld.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import { neueZeile } from "../../lib/bogen";
  import { fehlertext, waehleAktenbild, type Akte, type Gedenken } from "../../lib/kern";
  import { spielerwelt as welt } from "../../lib/spielerwelt.svelte";
  import Freigabebild from "./Freigabebild.svelte";
  import Sonderstein from "./Sonderstein.svelte";
  let { a, bereich, onaendere, onansehen, onfehler }: { a: Akte; bereich: string; onaendere: (d: Gedenken, was?: string) => Promise<boolean>; onansehen: () => void; onfehler: (f: string) => void } = $props();
  const d = $derived(a.gedenken ?? {});
  const setze = (neu: Partial<Gedenken>, was?: string) => onaendere({ ...d, ...neu }, was);
  const HOECHSTENS = { zitate: 2, dinge: 5 };
  type Liste = "zitate" | "dinge";
  const zeile = (l: Liste, id: string, neu: object) => setze({ [l]: (d[l] ?? []).map((x) => (x.id === id ? { ...x, ...neu } : x)) });
  const ohne = (l: Liste, id: string) => setze({ [l]: (d[l] ?? [] as { id: string }[]).filter((x) => x.id !== id) }, "Entfernt.");
  async function waehle(art: "stein" | "szene") {
    try {
      const b = await waehleAktenbild(art);
      if (b) await setze(art === "stein" ? { stein: b } : { szene: b }, "Bild gewählt.");
    } catch (e) {
      onfehler(fehlertext(e));
    }
  }
  $effect(() => {
    for (const x of d.dinge ?? []) if (x.artikel) welt.holeArtikel(x.artikel);
  });
  let sucht = $state<string | null>(null);
  // Beim Schieben sofort zu sehen, gespeichert erst beim Loslassen.
  const REGLER = [["mitte", "Links oder rechts", 500, 150, 850], ["oben", "Höhe", 105, 0, 700], ["breite", "Größe der Schrift", 800, 300, 1000]] as const;
  let schiebt = $state<Partial<Gedenken>>({});
  const probe = $derived({ ...d, ...schiebt });
</script>

<div class="gestaltung" role="group" aria-label={`Besonderes Grab von ${a.name}`}>
  <Schalter beschriftung="Für Spieler freigegeben" bind:an={() => !!d.frei, (v) => void setze({ frei: v }, v ? "Freigegeben. Beim nächsten Abgleich sehen es die Spieler." : "Nur noch du siehst es.")} />
  <p class="leise">Ohne Freigabe sehen Spieler hier einen gewöhnlichen Stein und erfahren nichts von der Gedenkseite. Verknüpfte Artikel sieht jeder nur, wenn er sie sehen darf, die Texte hier sehen alle.</p>
  <div class="bilder">
    <div class="stein"><Sonderstein g={{ id: a.id, bogen: a.bogen ?? "", name: a.name, bild: a.bild ?? "", artikel: a.artikel ?? "", todestag: a.todestag ?? "" }} d={probe} /></div>
    <div class="felder">
      <div class="knoepfe"><Knopf onclick={() => waehle("stein")}>{d.stein ? "Anderer Stein …" : "Stein wählen …"}</Knopf>{#if d.stein}<Knopf art="still" onclick={() => setze({ stein: "" }, "Stein entfernt.")}>Stein entfernen</Knopf>{/if}</div>
      <p class="leise">Hochformat 2:3 auf reinem Magenta, die App stellt ihn frei. Bilder mit eigener Durchsicht gehen auch.</p>
      {#if d.stein}
        {#each REGLER as [feld, name, sonst, von, bis] (feld)}
          <label class="regler"><span>{name}</span><input type="range" min={von} max={bis} step="5" value={d[feld] || sonst} oninput={(e) => (schiebt = { ...schiebt, [feld]: +e.currentTarget.value })} onchange={async (e) => { await setze({ [feld]: +e.currentTarget.value }); schiebt = {}; }} /></label>
        {/each}
      {/if}
      <div class="knoepfe"><Knopf onclick={() => waehle("szene")}>{d.szene ? "Andere Szene …" : "Szene wählen …"}</Knopf>{#if d.szene}<Knopf art="still" onclick={() => setze({ szene: "" }, "Szene entfernt.")}>Szene entfernen</Knopf>{/if}</div>
      {#if d.szene}<span class="szene"><Freigabebild art="hintergrund" bild={d.szene} /></span>{:else}<p class="leise">Querformat 16:9. Links liegt später der Text.</p>{/if}
    </div>
  </div>
  <h3>Zitate</h3>
  {#each d.zitate ?? [] as q (q.id)}
    <div class="eintrag">
      <Schreibfeld beschriftung="Zitat, ohne Anführungszeichen" text={q.text} onfertig={(t: string) => zeile("zitate", q.id, { text: t.trim() })} />
      <Schreibfeld einzeilig beschriftung="Von wem" text={q.quelle ?? ""} onfertig={(t: string) => zeile("zitate", q.id, { quelle: t.trim() })} />
      <Knopf art="still" onclick={() => ohne("zitate", q.id)}>Zitat entfernen</Knopf>
    </div>
  {/each}
  {#if (d.zitate?.length ?? 0) < HOECHSTENS.zitate}<div><Knopf onclick={() => setze({ zitate: [...(d.zitate ?? []), { id: neueZeile(), text: "" }] })}>Zitat hinzufügen</Knopf></div>{/if}
  <h3>Dinge aus dem Leben</h3>
  {#each d.dinge ?? [] as x (x.id)}
    <div class="eintrag">
      <Schreibfeld einzeilig beschriftung="Name" text={x.name} onfertig={async (t: string) => !t.trim() || (await zeile("dinge", x.id, { name: t.trim() }))} />
      <Schreibfeld einzeilig beschriftung="Ein Satz dazu" text={x.text ?? ""} onfertig={(t: string) => zeile("dinge", x.id, { text: t.trim() })} />
      <div class="knoepfe">
        {#if x.artikel}<span>Artikel: {welt.artikel[x.artikel]?.titel ?? "…"}</span><Knopf art="still" onclick={() => zeile("dinge", x.id, { artikel: "" })}>Lösen</Knopf>
        {:else if bereich}<Knopf art="still" onclick={() => (sucht = sucht === x.id ? null : x.id)}>Artikel verknüpfen</Knopf>{/if}
        <Knopf art="still" onclick={() => ohne("dinge", x.id)}>Ding entfernen</Knopf>
      </div>
      {#if sucht === x.id && bereich}<Artikelwahl {bereich} beschriftung={`Artikel zu „${x.name}“`} onwahl={(w) => { sucht = null; void zeile("dinge", x.id, { artikel: `${bereich}/${w.kennung}` }); }} />{/if}
    </div>
  {/each}
  {#if (d.dinge?.length ?? 0) < HOECHSTENS.dinge}<div><Knopf onclick={() => setze({ dinge: [...(d.dinge ?? []), { id: neueZeile(), name: "Neues Ding" }] })}>Ding hinzufügen</Knopf></div>{/if}
  {#if a.stand === "gefallen"}<div><Knopf onclick={onansehen}>Gedenkseite ansehen</Knopf></div>{/if}
</div>

<style>
  .gestaltung,
  .felder,
  .eintrag {
    display: grid;
    align-content: start;
    gap: var(--abstand-2);
  }
  .gestaltung {
    grid-column: 1 / -1;
    padding: var(--abstand-3);
    border: 1px solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .bilder {
    display: grid;
    grid-template-columns: minmax(8rem, 13rem) 1fr;
    gap: var(--abstand-4);
  }
  .szene {
    max-width: 18rem;
  }
  .regler input {
    accent-color: var(--akzent);
  }
  .regler {
    display: grid;
    grid-template-columns: 10rem 1fr;
    align-items: center;
  }
  .eintrag {
    padding-left: var(--abstand-3);
    border-left: 2px solid var(--rand);
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  h3,
  p {
    margin: 0;
  }
  .leise {
    color: var(--text-leise);
  }
</style>
