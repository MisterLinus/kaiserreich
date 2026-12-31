<script lang="ts">
  // Die Leiste des Arbeitsbereichs „Pen & Paper“ (0.6.1). Sie steht dort, wo
  // sonst die Seitenleiste des Wikis ist. Spieler sehen darin ihre Charaktere
  // und das Regelbuch, alles andere nur die Spielleitung (0.6.4).
  import { untrack } from "svelte";
  import Artikelwahl from "../ansichten/Artikelwahl.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { seitenblick } from "../lib/seitenblick.svelte";
  import { bogenansicht as wie, setzeBogenansicht } from "../lib/bogenansicht.svelte";
  import { bogenordner } from "../lib/bogenordner.svelte";
  import { leistenname } from "../lib/bogen";
  import { bogenliste as alle } from "../lib/bogenliste.svelte";
  import { live } from "../lib/live.svelte";
  import { AKTEN, VERGLEICH, blogseite, bogenseite, CHARAKTERE, friedhofseite, leseWeltseite, profilseite, SPIELER, SPIELTERMINE, KAMPAGNEN, kampagnenseite, leseBlogseite, leseBogenseite, leseKampagnenseite, SPIELERREGELN, REGELPROBE, REGELVERWALTUNG, REGELWERK } from "../lib/seiten";
  import { gehoertIn, LEISTENLISTEN } from "../lib/regelwerk";
  import { regelbuch as buch } from "../lib/regelbuch.svelte";
  import { kampagnen } from "../lib/kampagnen.svelte";
  import { neues } from "../lib/neues.svelte";
  import { kurzTag, teile } from "../lib/spieltermine";
  import { spielerwelt as welten } from "../lib/spielerwelt.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const hier = $derived(z.flaeche.aktiveSeite);
  const welt = $derived(z.bereiche?.find((b) => b.art === "welt" && b.id)?.id);
  const zahl = (liste: string) => buch.eintraege.filter((e) => gehoertIn(e, liste)).length;
  $effect(() => alle.oeffne(untrack(() => z.darfRegeln)));
  $effect(() => kampagnen.oeffne());
  $effect(() => untrack(() => live.beginne()));
  $effect(() => welten.oeffne());
  const ich = $derived(welten.meins());
  $effect(() => {
    if (!welten.stand?.nachrufe?.length) return;
    const neu = untrack(() => welten.neueNachrufe());
    if (neu.length) z.melde(`${neu.map((n) => n.name).join(", ")} ${neu.length === 1 ? "ist" : "sind"} gefallen.`, { text: "Zum Friedhof", tu: () => z.flaeche.zeige(friedhofseite(neu[0].konto)) }, "info");
  });
  const naechster = $derived(teile(welten.stand?.termine ?? []).kommend.find((t) => t.datum));
  const weltseite = $derived(leseWeltseite(hier));
  const dieKampagnen = $derived([...(kampagnen.stand?.kampagnen ?? []), ...(kampagnen.stand?.sichten ?? [])].filter((k) => k.stand !== "beendet" || leseKampagnenseite(hier) === k.id));
  $effect(() => {
    for (const k of dieKampagnen) kampagnen.hole(k.id, k.aussehen?.zeichen);
  });
  /** Wie viel dort seit dem letzten Besuch dazukam, nur bei Spielern (0.6.23). */
  const neuIn = (id: string) => { const s = kampagnen.stand?.sichten.find((x) => x.id === id); return s ? neues.in(s).length : 0; };
  /** Die eigenen Charaktere, die in dieser Kampagne sitzen. */
  const dort = (id: string) => (z.darfRegeln ? [] : lesbar.filter((k) => k.kampagnen?.some((x) => x.startsWith(`${id}/`)) && kampagnen.stand?.sichten.some((s) => s.id === id && s.plaetze.some((p) => p.mein))));
  /** Die Blogs einer Kampagne, in denen etwas steht, dazu immer der eigene (0.6.9). */
  const blogs = (id: string) => {
    const s = kampagnen.stand?.sichten.find((x) => x.id === id);
    const alle = kampagnen.stand?.blogs?.[id] ?? s?.blogs ?? [];
    const mein = !!s?.plaetze.some((p) => p.mein) || alle.some((b) => b.mein);
    return [...(mein ? [{ id: "mein", name: "Mein Blog" }] : []), ...alle.filter((b) => !b.mein)];
  };
  const imBlog = $derived(leseBlogseite(hier));
  let blogsAuf = $state<Record<string, boolean>>({});
  const offen = $derived(leseBogenseite(hier)?.id);
  const lesbar = $derived((alle.karten ?? []).filter((k) => !k.problem && k.zustand !== "gefallen"));
  /** Ohne Namen steht dort Volk, Klasse und bei der Spielleitung der Besitzer (0.6.18). */
  const heisst = (k: (typeof lesbar)[number]) => leistenname(k, buch.finde, z.darfRegeln ? alle.besitzername(k.besitzer) : "");
  const namenlos = $derived(lesbar.some((k) => !k.name.trim()));
  $effect(() => (namenlos ? buch.oeffne() : undefined));
  const inLeiste = $derived(lesbar.filter((k) => !wie.versteckt.includes(k.id)));
  const verstecke = (id: string) => setzeBogenansicht({ versteckt: [...wie.versteckt, id] });
  function zeigeListe(id: string) {
    buch.suche = "";
    buch.liste = id;
    buch.gewaehlt = null;
    z.flaeche.zeige(REGELWERK);
  }
</script>

<nav class="leistengemalt" aria-label="Pen &amp; Paper">
  <button type="button" onclick={() => z.verlassePenPaper()}><span class="zeichen"><Zeichen name="links" /></span><span class="name">Zurück zum Wiki</span></button>
  <h2>Pen &amp; Paper</h2>
  {#if welt}<div class="suche"><Artikelwahl bereich={welt} beschriftung="Im Wiki nachschlagen" platzhalter="Im Wiki nachschlagen …" onwahl={(a) => seitenblick.zeige(`${welt}/${a.kennung}`)} /></div>{/if}
  <div class="ordner">
    <button type="button" aria-current={hier === CHARAKTERE || (offen && (wie.zu || !inLeiste.some((k) => k.id === offen))) ? "page" : undefined} onclick={() => z.flaeche.zeige(CHARAKTERE)}><span class="zeichen"><Zeichen name="person" /></span><span class="name">Charaktere</span></button>
    {#if lesbar.length}<button type="button" class="klappe" aria-expanded={!wie.zu} aria-label="Charaktere in der Leiste" title={wie.zu ? "Ausklappen" : "Einklappen"} onclick={() => setzeBogenansicht({ zu: !wie.zu })}><span class="pfeil" class:zu={wie.zu}><Zeichen name="rechts" /></span></button>{/if}
  </div>
  {#if !wie.zu && lesbar.length}
    <ul class="charaktere">
      {#each inLeiste as k (k.id)}
        <li>
          <button type="button" class="klein" aria-current={offen === k.id ? "page" : undefined} title={heisst(k)} onclick={() => z.flaeche.zeige(bogenseite(k.id))}><span class="name">{heisst(k)}</span></button>
          <button type="button" class="weg" aria-label={`${heisst(k)} in der Leiste ausblenden`} title="Hier ausblenden. Zurück geht es unter „Charaktere“." onclick={() => verstecke(k.id)}>×</button>
        </li>
        {#if offen === k.id}
          {#each bogenordner.ordner[k.id] ?? [] as m (m.id)}
            <li class="unterordner"><button type="button" class="klein" onclick={() => { bogenordner.zeige(k.id, m.id); z.flaeche.zeige(bogenseite(k.id)); }}><span class="zeichen"><Zeichen name="ordner" /></span><span class="name">{m.titel}</span>{#if m.neu}<span class="zusatz">neu</span>{:else if m.zahl}<span class="zusatz">{m.zahl}</span>{/if}</button></li>
          {/each}
        {/if}
      {/each}
      {#if lesbar.length > inLeiste.length}<li><button type="button" class="klein leise" onclick={() => z.flaeche.zeige(CHARAKTERE)}><span class="name">{lesbar.length - inLeiste.length} ausgeblendet</span></button></li>{/if}
    </ul>
  {/if}
  {#if welten.stand?.spieler?.length}
    <button type="button" aria-current={hier === SPIELER || (weltseite && weltseite.art !== "fest" && weltseite.id !== ich?.konto) ? "page" : undefined} onclick={() => z.flaeche.zeige(SPIELER)}><span class="zeichen"><Zeichen name="person" /></span><span class="name">Spieler</span></button>
    <ul class="charaktere">
      {#if ich}
        <li><button type="button" class="klein" aria-current={weltseite?.art === "profil" && weltseite.id === ich.konto ? "page" : undefined} onclick={() => z.flaeche.zeige(profilseite(ich.konto))}><span class="name">Mein Profil</span></button></li>
        <li><button type="button" class="klein" aria-current={(weltseite?.art === "friedhof" || weltseite?.art === "gedenken") && weltseite.id === ich.konto ? "page" : undefined} onclick={() => z.flaeche.zeige(friedhofseite(ich.konto))}><span class="name">Mein Friedhof</span></button></li>
      {:else if z.darfRegeln}
        <li><button type="button" class="klein" aria-current={hier === AKTEN ? "page" : undefined} onclick={() => z.flaeche.zeige(AKTEN)}><span class="name">Akten</span></button></li>
      {/if}
    </ul>
  {/if}
  {#if z.darfRegeln || dieKampagnen.length}
    <button type="button" aria-current={hier === KAMPAGNEN ? "page" : undefined} onclick={() => z.flaeche.zeige(KAMPAGNEN)}><span class="zeichen"><Zeichen name="tafel" /></span><span class="name">Kampagnen</span></button>
    <ul class="charaktere kampagnen">
      {#each dieKampagnen as k (k.id)}
        {@const zeichen = kampagnen.datei(k.id, k.aussehen?.zeichen)}
        {@const neu = neuIn(k.id)}
        <li><button type="button" class="klein" aria-current={leseKampagnenseite(hier) === k.id ? "page" : undefined} title={k.name || undefined} onclick={() => z.flaeche.zeige(kampagnenseite(k.id))}>{#if zeichen}<img src={zeichen} alt="" />{/if}<span class="name">{k.name || "Ohne Namen"}</span>{#if neu}<span class="zusatz" title="Neues in dieser Kampagne">{neu} neu</span>{/if}</button></li>
        {#each dort(k.id) as c (c.id)}
          <li class="unterordner"><button type="button" class="klein" title={heisst(c)} onclick={() => z.flaeche.zeige(bogenseite(c.id))}><span class="zeichen"><Zeichen name="person" /></span><span class="name">{heisst(c)}</span></button></li>
          {#each bogenordner.ordner[c.id] ?? [] as m (m.id)}
            <li class="unterordner tiefer"><button type="button" class="klein" onclick={() => { bogenordner.zeige(c.id, m.id); z.flaeche.zeige(bogenseite(c.id)); }}><span class="zeichen"><Zeichen name="ordner" /></span><span class="name">{m.titel}</span>{#if m.neu}<span class="zusatz">neu</span>{:else if m.zahl}<span class="zusatz">{m.zahl}</span>{/if}</button></li>
          {/each}
        {/each}
        {@const b = blogs(k.id)}
        {#if b.length}
          {@const auf = blogsAuf[k.id] ?? imBlog?.kampagne === k.id}
          <li class="unterordner"><button type="button" class="klein" aria-expanded={auf} onclick={() => (blogsAuf[k.id] = !auf)}><span class="zeichen"><Zeichen name="sprechblase" /></span><span class="name">Blogs</span><span class="zusatz">{b.length}</span></button></li>
          {#if auf}{#each b as x (x.id)}<li class="unterordner tiefer"><button type="button" class="klein" title={x.name || undefined} aria-current={imBlog?.kampagne === k.id && imBlog.id === x.id ? "page" : undefined} onclick={() => z.flaeche.zeige(blogseite(k.id, x.id))}><span class="name">{x.name || "Ohne Namen"}</span></button></li>{/each}{/if}
        {/if}
      {/each}
    </ul>
  {/if}
  {#if z.darfRegeln || welten.stand?.termine?.length || hier === SPIELTERMINE}<button type="button" aria-current={hier === SPIELTERMINE ? "page" : undefined} onclick={() => z.flaeche.zeige(SPIELTERMINE)}><span class="zeichen"><Zeichen name="kalender" /></span><span class="name">Spieltermine</span>{#if naechster}<span class="zusatz">{kurzTag(naechster)}</span>{/if}</button>{/if}
  <button type="button" aria-current={hier === REGELWERK && !buch.liste ? "page" : undefined} onclick={() => zeigeListe("")}><span class="zeichen"><Zeichen name="buch" /></span><span class="name">Regelbuch</span></button>
  {#if buch.eintraege.length}
    <ul class="charaktere">
      {#each LEISTENLISTEN as [l, titel] (l)}
        <li><button type="button" class="klein" aria-current={hier === REGELWERK && (buch.liste === l || (l === "klasse" && buch.liste === "unterklasse")) ? "page" : undefined} onclick={() => zeigeListe(l)}><span class="name">{titel}</span><span class="zusatz">{zahl(l)}</span></button></li>
      {/each}
    </ul>
  {/if}
  {#if !z.darfRegeln}
    <button type="button" aria-current={hier === SPIELERREGELN ? "page" : undefined} onclick={() => z.flaeche.zeige(SPIELERREGELN)}><span class="zeichen"><Zeichen name="liste" /></span><span class="name">Meine Regeln</span></button>
  {:else}
  <button type="button" aria-current={hier === REGELPROBE ? "page" : undefined} onclick={() => z.flaeche.zeige(REGELPROBE)}><span class="zeichen"><Zeichen name="wuerfel" /></span><span class="name">Rechenprobe</span></button>
  <button type="button" aria-current={hier === VERGLEICH ? "page" : undefined} onclick={() => z.flaeche.zeige(VERGLEICH)}><span class="zeichen"><Zeichen name="balken" /></span><span class="name">Vergleichen</span></button>
  <button type="button" aria-current={hier === REGELVERWALTUNG ? "page" : undefined} onclick={() => z.flaeche.zeige(REGELVERWALTUNG)}>
    <span class="zeichen"><Zeichen name="stift" /></span><span class="name">Regeln ändern</span>{#if buch.offen}<span class="zusatz" title="Änderungen im Entwurf">{buch.offen}</span>{/if}
  </button>
  {/if}
  {#if alle.reise?.moeglich}
    <p class="live" role="status" title={live.an ? "Was andere ändern, steht in wenigen Sekunden hier, und umgekehrt." : "Gerade sieht die App alle 30 Sekunden nach."}><span class="punkt" class:an={live.an} aria-hidden="true"></span>{live.an ? "Live verbunden" : "Abgleich alle 30 Sekunden"}</p>
  {/if}
</nav>

<style>
  .live {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin: var(--abstand-3) 0 0;
    padding: 0 var(--abstand-2);
    font-size: 0.85em;
    opacity: 0.85;
  }
  .punkt {
    width: 0.6em;
    height: 0.6em;
    border: 1px solid currentColor;
    border-radius: 50%;
  }
  .punkt.an {
    background: currentColor;
  }
  nav {
    flex: none;
    width: min(var(--seitenleiste), 45vw);
    padding: var(--abstand-3) var(--abstand-2) var(--abstand-4);
    overflow-y: auto;
    background: var(--leistengrund);
    border-right: 3px double color-mix(in oklab, var(--akzent) 70%, var(--rand));
    font-family: var(--schrift-foliant);
  }
  h2 {
    margin: var(--abstand-4) var(--abstand-2) var(--abstand-1);
    padding-bottom: var(--abstand-1);
    border-bottom: var(--rahmen) solid color-mix(in oklab, var(--akzent) 55%, transparent);
    font: inherit;
    font-weight: 700;
    letter-spacing: 0.05em;
    color: var(--akzent-text);
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  button {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    width: 100%;
    min-height: 2.35rem;
    padding: var(--abstand-1) var(--abstand-3);
    border: 0;
    border-radius: var(--ecke-1);
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: 1.02rem;
    text-align: left;
    cursor: pointer;
    transition: background var(--tempo);
  }
  .ordner,
  .charaktere li {
    display: flex;
    align-items: center;
  }
  .charaktere {
    padding-left: var(--abstand-5);
  }
  .ordner .klappe,
  .charaktere .weg {
    flex: none;
    justify-content: center;
    width: 2rem;
    padding: 0;
  }
  .pfeil {
    display: inline-flex;
    transform: rotate(90deg);
    transition: transform var(--tempo);
  }
  .pfeil.zu {
    transform: none;
  }
  .weg {
    color: var(--text-leise);
    opacity: 0;
  }
  li:hover .weg,
  .weg:focus-visible {
    opacity: 1;
  }
  button.klein {
    min-height: 2.1rem;
    font-size: 0.96rem;
  }
  button:hover {
    background: color-mix(in oklab, var(--akzent) 12%, transparent);
  }
  button[aria-current] {
    background: linear-gradient(90deg, color-mix(in oklab, var(--akzent) 24%, transparent), color-mix(in oklab, var(--akzent) 6%, transparent));
    box-shadow: inset 3px 0 0 var(--akzent);
    font-weight: 600;
  }
  .name {
    flex: 1;
    min-width: 0;
  }
  /* Höchstens zwei Zeilen, der ganze Name steht beim Darüberfahren (0.6.18). */
  .charaktere .name {
    display: -webkit-box;
    overflow: hidden;
    overflow-wrap: anywhere;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }
  .zeichen {
    display: inline-flex;
    color: var(--akzent);
  }
  .charaktere .unterordner {
    padding-left: var(--abstand-4);
  }
  .charaktere .tiefer {
    padding-left: calc(2 * var(--abstand-4));
  }
  .kampagnen img {
    flex: none;
    width: 1.5rem;
    height: 1.5rem;
    object-fit: contain;
  }
  .suche {
    margin-bottom: var(--abstand-2);
  }
  /* So schmal wie ein Handy: oben quer statt links hoch, ohne die Listen. */
  @media (max-width: 40rem) {
    nav {
      display: flex;
      align-items: center;
      flex: none;
      overflow-x: auto;
      width: auto;
      padding: var(--abstand-1);
      border-right: 0;
      border-bottom: 3px double color-mix(in oklab, var(--akzent) 70%, var(--rand));
    }
    nav h2,
    nav .suche,
    nav .charaktere,
    nav .klappe {
      display: none;
    }
    nav .live {
      flex: none;
      order: -1;
      margin: 0;
      font-size: 0;
    }
    nav .live .punkt {
      width: 0.7rem;
      height: 0.7rem;
    }
    nav button {
      width: auto;
      white-space: nowrap;
      padding-inline: var(--abstand-2);
    }
  }
  .zusatz {
    font-size: var(--text-klein);
    color: var(--text-leise);
    font-variant-numeric: tabular-nums;
  }
</style>
