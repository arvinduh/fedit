<!-- Everyone at once: the army as it stands on the map, or a table to change many. -->
<script lang="ts" module>
  /** The army takes its places once, when a save opens. */
  let arrived = "";
</script>

<script lang="ts">
  import { changesOf } from "../lib/game";
  import { app, go } from "../lib/store.svelte";
  import Everyone from "./Everyone.svelte";
  import Sprite from "./Sprite.svelte";

  const save = $derived(`${app.folder}/${app.file}`);
  const arriving = $derived(arrived !== save);
  $effect(() => { arrived = save; });
  const isNew = (x: number) => changesOf(app.now.units[x], app.saved.units[x]) > 0;
  /** Everyone, or army by army. */
  const armies = $derived.by(() => {
    const names = app.catalog.armies;
    if (!names.length) return [{ name: "", units: app.found }];
    const of = (army: number | null) =>
      app.found.filter((x) => app.now.units[x].army === army);
    return [
      ...names.map((name, army) => ({ name, units: of(army) })),
      { name: "Not in an army", units: of(null) },
    ].filter(({ units }) => units.length);
  });
</script>

{#if app.table}<Everyone />{:else}
  <div class="army">
    {#key save}
      {#each armies as { name, units } (name)}
        {#if name}<h2>{name}</h2>{/if}
        <div class={["field", { arriving }]}>
          {#each units as x, n (x)}
            {@const unit = app.now.units[x]}
            <button class={["unit", { hit: app.find && x === app.found[0] }]} title={unit.note} style:--tint={app.tintOf(unit)} style:--n={n} onclick={() => go("unit", x)}>
              <span class="stand" data-walker={x}><Sprite {unit} live scale={3} /></span>
              <b>{unit.name}{#if isNew(x)}<i title="Not saved yet"></i>{/if}</b>
              <span class="quiet">{app.classOf(unit.class).name}<span class="num lv">{unit.level}</span></span>
            </button>
          {/each}
        </div>
      {/each}
      {#if !app.found.length}<p class="quiet">Nobody called “{app.find}”.</p>{/if}
    {/key}
    {#if !app.find}
      {#each app.now.away as { why, names } (why)}<p class="quiet note">{why}: {names.join(", ")}</p>{/each}
      {#if !app.pictures}<p class="quiet note">fedit doesn’t come with the game’s pictures. <button onclick={() => app.addArt()}>Add a folder of them</button></p>{/if}
    {/if}
  </div>
{/if}

<style>
  .army { height: 100%; overflow-y: auto; scrollbar-width: none; padding: 66px 32px 90px; mask-image: linear-gradient(transparent 44px, #000 72px); animation: appear 0.28s var(--ease); }
  .field { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); align-content: start; gap: 6px 10px; }
  .unit { position: relative; display: grid; justify-items: center; text-align: center; padding: 0 4px 12px; border-radius: 20px; line-height: 1.3; }
  /* The ground each one stands on, in their own color. */
  .unit::before { content: ""; position: absolute; top: 66px; left: 50%; width: 124px; height: 58px; translate: -50% 0; border-radius: 50%; background: radial-gradient(closest-side, light-dark(oklch(from var(--tint) 0.8 min(c * 0.75, 0.1) h), oklch(from var(--tint) 0.5 min(c * 0.9, 0.12) h)), transparent); opacity: 0.55; transition: opacity 0.3s, scale 0.6s var(--spring); }
  .stand { position: relative; display: block; margin-bottom: 4px; transition: transform 0.45s var(--spring); }
  .unit:hover::before, .hit::before { opacity: 1; scale: 1.35; }
  .unit:hover .stand, .hit .stand { transform: translateY(-8px); }
  .unit:active .stand { transform: translateY(0) scale(0.97); }
  .unit:focus-visible { outline-offset: -2px; border-radius: 20px; }
  b { position: relative; font-size: 15px; font-weight: 600; letter-spacing: -0.02em; }
  .quiet { white-space: nowrap; } .lv { margin-left: 6px; font-weight: 600; color: var(--ink); }
  i { position: absolute; top: 7px; right: -13px; width: 7px; height: 7px; border-radius: 50%; background: var(--mark); }
  h2 { margin: 26px 12px 2px; } h2:first-child { margin-top: 0; }
  .note { margin-top: 18px; text-align: center; } .note button { font-weight: 550; color: var(--mark); }
  .arriving .unit { animation: arrive 0.6s var(--spring) calc(var(--n) * 14ms) backwards; }
  @keyframes arrive { from { opacity: 0; transform: translateY(-18px); } }
  @media (max-width: 859px) { .army { padding: 52px 8px 110px; mask-image: linear-gradient(transparent 42px, #000 62px); } .field { grid-template-columns: repeat(3, 1fr); gap: 2px 0; } .unit { padding-inline: 0; } .quiet { font-size: 12px; } .lv { margin-left: 4px; } }
</style>
