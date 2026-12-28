<script lang="ts">
  // Der Raum, in dem ein Spieler für seine Fraktion entscheidet (0.6.14).
  // Was die anderen tun, kommt hier erst an, wenn das Blatt offen liegt.
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { bringeVorlageEin, fehlertext, gibStimmeAb, nimmVorlageZurueck, type Blattsicht, type Eigenabgabe, type Eigenvorlage, type Kampagnensicht } from "../../lib/kern";
  import { eigenerStand, stimmwort, wartet } from "../../lib/unterschriften";

  let { sicht: k, abgaben, vorlagen, eigen, onneu }: { sicht: Kampagnensicht; abgaben: Eigenabgabe[]; vorlagen: Eigenvorlage[]; /** Beim Spieler selbst, nicht in der Vorschau. */ eigen: boolean; onneu: () => Promise<unknown> } = $props();
  const tage = $derived(k.start?.tage ?? []);
  const blaetter = $derived(k.blaetter ?? []);
  let gewaehlt = $state<string | null>(null);
  const b = $derived(blaetter.find((x) => x.id === gewaehlt) ?? (gewaehlt === "vorlage" ? null : (blaetter.find((x) => !x.aufgedeckt) ?? blaetter[0] ?? null)));
  const meins = $derived(b ? eigenerStand(b, abgaben) : null);
  let aendert = $state(false);
  let bedingt = $state(false);
  let text = $state("");
  let laeuft = $state(false);
  let fehler = $state<string | null>(null);
  const waehle = (id: string) => ((gewaehlt = id), (aendert = bedingt = false), (fehler = null));
  async function tu(was: () => Promise<unknown>) {
    if (laeuft) return false;
    laeuft = true;
    fehler = null;
    try {
      await was();
      await onneu();
      aendert = bedingt = false;
      return true;
    } catch (e) {
      fehler = fehlertext(e);
      return false;
    } finally {
      laeuft = false;
    }
  }
  const gib = (stand: string, wortlaut = "") => tu(() => gibStimmeAb(k.id, b!.id, stand, wortlaut));
  const beginne = () => ((text = meins?.stand === "bedingung" ? meins.text : (b?.text ?? "")), (bedingt = true));
  const stelle = (x: Blattsicht) => (x.aufgedeckt ? "liegt offen" : !x.mein ? "liegt aus" : wartet(x, abgaben) ? "wartet auf euch" : "abgegeben");
  const GRUPPEN = [
    { stand: "unterschrieben", titel: "Unterschrieben" },
    { stand: "bedingung", titel: "Unter Bedingung" },
    { stand: "abgelehnt", titel: "Leere Zeile" },
    { stand: "gestrichen", titel: "Gestrichen" },
    { stand: "", titel: "Noch offen" },
  ];
  // Eigene Vorlagen
  let vorlage = $state("");
  let vname = $state("");
  let vtext = $state("");
  const antwort = (id: string) => k.antworten?.find((a) => a.id === id);
  const abTag = $derived(tage.find((t) => t.id === k.antraege_ab)?.name);
  async function reicheEin() {
    if (await tu(() => bringeVorlageEin(k.id, vorlage, vname, vtext))) vorlage = vname = vtext = "";
  }
</script>

<section>
  <h3>Raum der Unterschriften</h3>
  <p>Hier ist jeder für sich. Was die anderen tun, erfahrt ihr erst, wenn das Blatt offen liegt.</p>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <div class="zwei">
    <div class="liste" role="group" aria-label="Blätter">
      {#each blaetter as x (x.id)}
        <button type="button" class:nachtrag={!!x.zu} aria-current={b?.id === x.id ? "true" : undefined} onclick={() => waehle(x.id)}><span>{x.nummer ? `${x.nummer}. ` : ""}{x.name}</span><small>{x.zu ? "Nachtrag, " : ""}{stelle(x)}</small></button>
      {:else}<p class="leise">Noch liegt kein Blatt aus.</p>{/each}
      {#if k.antraege}<button type="button" disabled={!k.antraege_offen && !vorlagen.length} aria-current={gewaehlt === "vorlage" ? "true" : undefined} onclick={() => waehle("vorlage")}><span>Eigene Vorlage einbringen</span><small>{k.antraege_offen ? "" : abTag ? `ab ${abTag}` : "noch nicht"}</small></button>{/if}
    </div>
    {#if gewaehlt === "vorlage"}
      <div class="blatt">
        <h4>Eigene Vorlage</h4>
        {#each vorlagen as v (v.id)}
          {@const a = antwort(v.id)}
          <article>
            <strong>{v.name}</strong><p class="wortlaut klein">{v.text}</p>
            <p class="leise">{a?.stand === "ausgelegt" ? "Liegt aus." : a ? `Zurückgegeben${a.text ? `: ${a.text}` : "."}` : "Liegt bei deiner Spielleitung."}</p>
            {#if eigen && !a}<div class="wahl"><Knopf onclick={() => ((vorlage = v.id), (vname = v.name ?? ""), (vtext = v.text ?? ""))}>Ändern</Knopf><Knopf art="still" disabled={laeuft} onclick={() => tu(() => nimmVorlageZurueck(k.id, v.id))}>Zurückziehen</Knopf></div>{/if}
          </article>
        {/each}
        {#if k.antraege_offen}
          <p>Deine Spielleitung sieht die Vorlage zuerst. Sie legt sie aus oder gibt sie dir zurück.</p>
          <Textfeld beschriftung="Name" bind:wert={vname} />
          <label>Wortlaut<textarea rows="6" bind:value={vtext}></textarea></label>
          <div class="wahl"><Knopf art="haupt" disabled={!eigen || laeuft || !vname.trim() || !vtext.trim()} onclick={reicheEin}>{vorlage ? "Änderung einreichen" : "Einreichen"}</Knopf>{#if vorlage}<Knopf art="still" onclick={() => (vorlage = vname = vtext = "")}>Abbrechen</Knopf>{/if}</div>
        {/if}
      </div>
    {:else if b && meins}
      {@const macht = k.fraktionen.find((f) => f.id === b.von)?.name}
      <div class="blatt">
        {#if b.zu}<p class="leise">Nachtrag zu „{blaetter.find((x) => x.id === b.zu)?.name ?? "einem anderen Blatt"}“. Er wird getrennt unterschrieben.</p>{/if}
        <h4>{b.name}</h4>
        {#if macht}<p class="leise">Eingebracht von: {macht}</p>{/if}
        <p class="wortlaut">{b.text}</p>
        {#each b.frueher ?? [] as f, i (i)}<details><summary>Früherer Wortlaut{(b.frueher?.length ?? 0) > 1 ? ` ${i + 1}` : ""}</summary><p class="wortlaut klein">{f}</p></details>{/each}
        {#if b.aufgedeckt}
          <dl>
            {#each GRUPPEN as g (g.stand)}
              {@const wer = (b.stimmen ?? []).filter((s) => s.stand === g.stand)}
              {#if wer.length}
                <dt>{g.titel} ({wer.length})</dt>
                <dd>{#if g.stand === "bedingung"}{#each wer as s (s.fraktion)}<p><strong>{s.name}:</strong> „{s.text}“{s.alt ? " (zum alten Wortlaut)" : ""}</p>{/each}{:else}{wer.map((s) => `${s.name}${s.alt ? " (für den alten Wortlaut)" : ""}`).join(", ")}{/if}</dd>
              {/if}
            {/each}
          </dl>
        {/if}
        {#if !b.mein}<p class="leise">Dein Platz unterschreibt hier nicht.</p>
        {:else if bedingt}
          <label>Wir unterschreiben, wenn der Text so lautet:<textarea rows="6" bind:value={text}></textarea></label>
          <div class="wahl"><Knopf art="haupt" disabled={!eigen || laeuft || !text.trim()} onclick={() => gib("bedingung", text)}>Bedingung abgeben</Knopf><Knopf art="still" onclick={() => (bedingt = false)}>Abbrechen</Knopf></div>
        {:else if meins.stand && !aendert}
          <p role="status"><strong>{b.aufgedeckt ? "Eure Entscheidung" : "Abgegeben"}: {stimmwort(meins.stand)}</strong>{meins.text ? `, mit eurem Wortlaut: „${meins.text}“` : ""}</p>
          {#if meins.alt}<Hinweis art="warnung" ruhig>Der Wortlaut hat sich seitdem geändert. Eure Entscheidung galt dem alten.</Hinweis>{/if}
          {#if meins.unterwegs}<p class="leise">Sie ist unterwegs zu deiner Spielleitung. Du musst nichts weiter tun.</p>{/if}
          {#if !b.aufgedeckt}<p>Das Blatt liegt verdeckt, bis deine Spielleitung es aufdeckt.</p>{/if}
          <div class="wahl">
            {#if b.aufgedeckt && meins.stand === "gestrichen"}<Knopf disabled={!eigen || laeuft} onclick={() => gib("unterschrieben")}>Streichung zurücknehmen</Knopf>
            {:else if b.aufgedeckt && meins.stand === "unterschrieben"}
              {#if meins.alt}<Knopf art="haupt" disabled={!eigen || laeuft} onclick={() => gib("unterschrieben")}>Neuen Wortlaut unterschreiben</Knopf>{/if}
              <Knopf disabled={!eigen || laeuft} onclick={() => gib("gestrichen")}>Unsere Unterschrift streichen</Knopf><Knopf disabled={!eigen || laeuft} onclick={beginne}>Änderung verlangen</Knopf>
            {:else}<Knopf disabled={!eigen || laeuft} onclick={() => (aendert = true)}>Entscheidung ändern</Knopf>{/if}
          </div>
        {:else}
          {#if meins.fremd}<Hinweis ruhig>Für euch ist hier schon etwas eingetragen, aber nicht von dir. Entscheidest du selbst, gilt deine Entscheidung.</Hinweis>{/if}
          <div class="wahl">
            <Knopf art="haupt" disabled={!eigen || laeuft} onclick={() => gib("unterschrieben")}>Unterschreiben</Knopf>
            <Knopf disabled={!eigen || laeuft} onclick={beginne}>Unter Bedingung</Knopf>
            {#if !b.aufgedeckt || meins.stand !== "abgelehnt"}<Knopf disabled={!eigen || laeuft} onclick={() => gib("abgelehnt")}>Zeile leer lassen</Knopf>{/if}
            {#if aendert}{#if !b.aufgedeckt}<Knopf art="still" disabled={!eigen || laeuft} onclick={() => gib("")}>Zurücknehmen</Knopf>{/if}<Knopf art="still" onclick={() => (aendert = false)}>Abbrechen</Knopf>{/if}
          </div>
        {/if}
      </div>
    {/if}
  </div>
</section>

<style>
  section,
  .blatt,
  article,
  label {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    min-width: 0;
  }
  h3,
  h4,
  p {
    margin: 0;
  }
  h4 {
    font-family: var(--k-schrift);
    font-size: 1.5rem;
    font-weight: 400;
  }
  .zwei {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 2fr);
    align-items: start;
    gap: var(--abstand-5);
  }
  .liste button {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0 var(--abstand-3);
    width: 100%;
    min-height: var(--ziel);
    padding: var(--abstand-2);
    border: 0;
    border-bottom: var(--rahmen) solid var(--k-linie);
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .liste button:disabled {
    cursor: default;
    opacity: 0.7;
  }
  .liste .nachtrag {
    padding-left: var(--abstand-5);
  }
  .liste [aria-current="true"] {
    background: var(--bogen-feld);
    color: var(--k-ton);
    font-weight: 700;
  }
  small {
    font-size: var(--text-klein);
    font-weight: 400;
    color: var(--text-leise);
  }
  .blatt {
    padding: var(--abstand-2);
    border: var(--k-tor) solid var(--k-linie);
    border-image: var(--k-rahmen) 25% / var(--k-tor) stretch;
    background: var(--bogen-feld) padding-box;
  }
  .wortlaut {
    font-size: 1.25rem;
    line-height: 1.45;
    white-space: pre-line;
    overflow-wrap: anywhere;
  }
  .wortlaut.klein {
    font-size: inherit;
  }
  .wahl {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  article {
    gap: var(--abstand-2);
    padding-bottom: var(--abstand-3);
    border-bottom: var(--rahmen) solid var(--k-linie);
  }
  textarea {
    width: 100%;
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--k-linie);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: inherit;
    font: inherit;
  }
  dl {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: var(--abstand-2) var(--abstand-4);
    margin: 0;
  }
  dt {
    font-weight: 700;
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
  @media (max-width: 760px) {
    .zwei,
    dl {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
