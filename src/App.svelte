<script lang="ts">
  import { ladeAppInfo, type AppInfo } from "./lib/kern";

  let info = $state<AppInfo | null>(null);
  let fehler = $state<string | null>(null);

  $effect(() => {
    ladeAppInfo()
      .then((i) => (info = i))
      .catch((e) => (fehler = String(e)));
  });
</script>

<main>
  <img src="/logo.png" alt="Kaiserreich-Logo" width="192" height="192" />
  <h1>{info?.name ?? "Kaiserreich"}</h1>
  {#if info}
    <p data-testid="version">Version {info.version}</p>
    <p class="leise">Das Grundgerüst steht. Der Rust-Kern antwortet.</p>
  {:else if fehler}
    <p role="alert">Der Kern antwortet nicht: {fehler}</p>
  {:else}
    <p class="leise">Lade …</p>
  {/if}
</main>

<style>
  main {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.5rem;
    text-align: center;
  }
  h1 {
    margin: 0.5rem 0 0;
    font-family: Georgia, "Times New Roman", serif;
    font-size: 2.5rem;
    font-weight: 600;
    letter-spacing: 0.04em;
    color: #d9b44a;
  }
  p {
    margin: 0;
  }
  .leise {
    opacity: 0.7;
  }
</style>
