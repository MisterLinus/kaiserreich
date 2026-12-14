<script lang="ts">
  import {
    fehlertext,
    ladeAppInfo,
    ladeArbeitsbereiche,
    ladeDatenort,
    legeArbeitsbereichAn,
    type AppInfo,
    type Arbeitsbereich,
    type Art,
    type Datenort,
    type Ortsart,
  } from "./lib/kern";

  const ORTSARTEN: Record<Ortsart, string> = {
    stick: "Stick-Modus: Die Daten liegen neben der App.",
    gewaehlt: "Selbst gewählter Ordner",
    standard: "Standardordner in deinen Dokumenten",
    vorgabe: "Testordner",
  };
  const ARTEN: Record<Art, string> = {
    welt: "Welt",
    kampagne: "Kampagne",
    schreibprojekt: "Schreibprojekt",
  };

  let info = $state<AppInfo | null>(null);
  let ort = $state<Datenort | null>(null);
  let bereiche = $state<Arbeitsbereich[]>([]);
  let fehler = $state<string | null>(null);

  let name = $state("");
  let art = $state<Art>("welt");
  let beschaeftigt = $state(false);
  let formularfehler = $state<string | null>(null);

  $effect(() => {
    Promise.all([ladeAppInfo(), ladeDatenort(), ladeArbeitsbereiche()])
      .then(([i, o, b]) => {
        info = i;
        ort = o;
        bereiche = b;
      })
      .catch((e) => (fehler = fehlertext(e)));
  });

  async function anlegen(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    formularfehler = null;
    beschaeftigt = true;
    try {
      await legeArbeitsbereichAn(name, art);
      name = "";
      bereiche = await ladeArbeitsbereiche();
    } catch (e) {
      formularfehler = fehlertext(e);
    } finally {
      beschaeftigt = false;
    }
  }
</script>

<main>
  <header>
    <img src="/logo.png" alt="Kaiserreich-Logo" width="96" height="96" />
    <div>
      <h1>{info?.name ?? "Kaiserreich"}</h1>
      {#if info}
        <p class="leise" data-testid="version">Version {info.version}</p>
      {/if}
    </div>
  </header>

  {#if fehler}
    <p role="alert">Der Kern antwortet nicht: {fehler}</p>
  {:else if !info || !ort}
    <p class="leise">Lade …</p>
  {:else}
    <section aria-labelledby="ort-titel">
      <h2 id="ort-titel">Datenordner</h2>
      <p data-testid="datenort"><code>{ort.pfad}</code></p>
      <p class="leise">{ORTSARTEN[ort.art]}</p>
    </section>

    <section aria-labelledby="bereiche-titel">
      <h2 id="bereiche-titel">Arbeitsbereiche</h2>
      {#if bereiche.length === 0}
        <p class="leise">Noch keiner vorhanden. Lege unten den ersten an.</p>
      {:else}
        <ul>
          {#each bereiche as bereich (bereich.ordner)}
            <li class:defekt={bereich.problem}>
              <strong>{bereich.name}</strong>
              {#if bereich.art}<span class="marke">{ARTEN[bereich.art]}</span>{/if}
              <span class="leise">Ordner „{bereich.ordner}“</span>
              {#if bereich.problem}<p role="note">{bereich.problem}</p>{/if}
            </li>
          {/each}
        </ul>
      {/if}

      <form onsubmit={anlegen}>
        <label>
          Name
          <input bind:value={name} placeholder="z. B. World of Empire" maxlength="100" required />
        </label>
        <label>
          Art
          <select bind:value={art}>
            {#each Object.entries(ARTEN) as [wert, anzeige] (wert)}
              <option value={wert}>{anzeige}</option>
            {/each}
          </select>
        </label>
        <button type="submit" disabled={beschaeftigt || name.trim() === ""}>Arbeitsbereich anlegen</button>
      </form>
      {#if formularfehler}
        <p role="alert">{formularfehler}</p>
      {/if}
    </section>
  {/if}
</main>

<style>
  main {
    max-width: 44rem;
    margin: 0 auto;
    padding: 2rem 1.5rem;
    display: flex;
    flex-direction: column;
    gap: 1.5rem;
  }
  header {
    display: flex;
    align-items: center;
    gap: 1rem;
  }
  h1 {
    margin: 0;
    font-family: Georgia, "Times New Roman", serif;
    font-size: 2.25rem;
    font-weight: 600;
    letter-spacing: 0.04em;
    color: #d9b44a;
  }
  h2 {
    margin: 0 0 0.5rem;
    font-size: 1.1rem;
    color: #d9b44a;
  }
  p {
    margin: 0.25rem 0;
  }
  section {
    padding: 1rem 1.25rem;
    border: 1px solid #3a322a;
    border-radius: 0.5rem;
    background: #1b1714;
  }
  code {
    font-family: Consolas, monospace;
    word-break: break-all;
  }
  ul {
    list-style: none;
    margin: 0 0 1rem;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }
  li {
    padding: 0.6rem 0.8rem;
    border-radius: 0.4rem;
    background: #241f1a;
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.6rem;
  }
  li.defekt {
    outline: 1px solid #a8452f;
  }
  li p {
    flex-basis: 100%;
    color: #e79a86;
  }
  .marke {
    padding: 0.05rem 0.5rem;
    border-radius: 1rem;
    background: #3a322a;
    font-size: 0.85rem;
  }
  form {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: 0.75rem;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    font-size: 0.9rem;
  }
  label:first-child {
    flex: 1 1 14rem;
  }
  input,
  select,
  button {
    font: inherit;
    min-height: 2.5rem;
    padding: 0 0.75rem;
    border-radius: 0.4rem;
    border: 1px solid #4a4036;
    background: #14110f;
    color: inherit;
  }
  button {
    background: #d9b44a;
    border-color: #d9b44a;
    color: #14110f;
    font-weight: 600;
    cursor: pointer;
  }
  button:disabled {
    opacity: 0.5;
    cursor: default;
  }
  :is(input, select, button):focus-visible {
    outline: 2px solid #f0d27a;
    outline-offset: 2px;
  }
  [role="alert"] {
    color: #e79a86;
  }
  .leise {
    opacity: 0.7;
  }
</style>
