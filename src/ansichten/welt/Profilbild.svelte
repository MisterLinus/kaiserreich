<script lang="ts">
  // Das runde Profilbild eines Spielers (0.6.27), überall gleich: mit seinem
  // Ausschnitt und seinem Rahmen, sonst der Anfangsbuchstabe.
  import type { Auswahlbild, Bildmitte, Spielersicht } from "../../lib/kern";
  import { KLEINSTER_RAHMEN, lageVon, rahmenlage } from "../../lib/profilbild";
  import { spielerwelt as welt } from "../../lib/spielerwelt.svelte";
  import { freierRahmen } from "../../lib/stein";
  import Figur from "./Figur.svelte";

  type Props = { s?: Spielersicht | null; name?: string; /** Durchmesser in Punkten bei normaler Schrift. */ groesse: number; /** Ohne Rahmen ein feiner Ring. */ ring?: boolean; /** Statt des gespeicherten, für die Vorschau. */ ausschnitt?: Bildmitte | null; rahmen?: Auswahlbild | null };
  let { s = null, name = s?.name ?? "", groesse, ring = false, ausschnitt = s?.profil.ausschnitt ?? null, rahmen }: Props = $props();
  const p = $derived(s?.profil);
  const datei = $derived(groesse < KLEINSTER_RAHMEN ? "" : rahmen === undefined ? (p?.rahmen ?? "") : (rahmen?.bild ?? ""));
  const oeffnung = $derived(rahmen ? rahmen.oeffnung : p?.oeffnung);
  let frei = $state.raw<string | null>(null);
  $effect(() => {
    if (datei) welt.holeBild("", datei);
  });
  $effect(() => {
    const roh = welt.bild("", datei);
    frei = null;
    if (!roh) return;
    let gilt = true;
    void freierRahmen(roh).then((r) => gilt && (frei = r?.src ?? null));
    return () => void (gilt = false);
  });
  const gerahmt = $derived(!!frei && !!oeffnung);
</script>

<span class="profilbild" class:gerahmt class:ring={ring && !gerahmt} style:width={`${groesse / 16}rem`} style:height={`${groesse / 16}rem`} style:font-size={`${groesse / 48}rem`}>
  <span class="kreis">{#key `${p?.bilddatei} ${p?.bild}`}<Figur rund wer={p?.bildwer ?? ""} {name} bild={p?.bilddatei} artikel={p?.bild} lage={lageVon(ausschnitt)} />{/key}</span>
  {#if gerahmt}<img src={frei} alt="" draggable="false" style={rahmenlage(oeffnung!)} />{/if}
</span>

<style>
  .profilbild {
    position: relative;
    display: inline-block;
    flex: none;
    line-height: 1;
  }
  .kreis {
    position: absolute;
    inset: 0;
    box-sizing: border-box;
  }
  .gerahmt .kreis {
    inset: 6%;
  }
  .ring .kreis {
    padding: 3px;
    border: 2px solid var(--rand);
    border-radius: 50%;
  }
  img {
    position: absolute;
    max-width: none;
    height: auto;
    pointer-events: none;
  }
</style>
