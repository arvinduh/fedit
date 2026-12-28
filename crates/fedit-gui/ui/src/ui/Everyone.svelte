<!-- Everyone in a table. Click a cell to change one, a column name to change all. -->
<script lang="ts">
  import { canMax, keyName, SHORT, type Key } from "../lib/game";
  import { app, go } from "../lib/store.svelte";
  import Cell from "./Cell.svelte";
  import Sprite from "./Sprite.svelte";

  const KEYS: Key[] = ["level", 0, 1, 2, 3, 4, 5, 6, 7];
  const range = $derived(app.range && app.range.units.length > 1 ? app.range : null);
  const units = $derived(app.now.units);
  const whose = $derived(
    range?.units.length === units.length ? "Everyone" : `${range?.units.length} units`,
  );

  function column(key: Key) {
    const [first] = app.found;
    if (first === undefined) return;
    app.type(`t${first}:${key}`);
    app.range = { key, from: first, units: app.found };
  }
  function raise() {
    const { units, key } = range!;
    app.editing = "";
    void app.raise(units, key);
  }
</script>

<div class="all">
  <div class="sheet">
    <div class="acts quiet">
      {#if range}<span>{whose}’s {keyName(range.key)}</span><button class="quiet" onpointerdown={(e) => e.preventDefault()} onclick={raise}>Max</button>
      {:else}
        <span>Click a column name to change everyone</span>
        {#if units.some(canMax)}<button class="quiet" onclick={() => app.change({ do: "maxStats", units: app.free, stat: null })}>Max all stats</button>{/if}
        {#if units.some((unit) => app.isWorn(unit))}<button class="quiet" onclick={() => app.change({ do: "refill", units: app.free })}>Refill all weapons</button>{/if}
      {/if}
    </div>
    <div class="scroll">
      <table>
        <thead><tr><th class="who"><span class="sr">Unit</span></th><th class="cls">Class</th>
          {#each KEYS as key (key)}<th><button aria-label="Change everyone’s {keyName(key)}" onclick={() => column(key)}>{typeof key === "number" ? SHORT[key] : keyName(key)}</button></th>{/each}</tr></thead>
        <tbody>
          {#each app.found as x (x)}
            {@const unit = units[x]}
            <tr>
              <th class="who" scope="row"><button onclick={() => go("unit", x)}><Sprite {unit} />{unit.name}</button></th>
              <td class={["cls", { fresh: unit.class !== app.saved.units[x].class }]}>{app.classOf(unit.class).name}</td>
              {#each KEYS as key (key)}<td><Cell {x} {key} /></td>{/each}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  </div>
</div>

<style>
  .all { height: 100%; padding: 64px 10px 10px; animation: appear 0.2s var(--ease); }
  .sheet { height: 100%; display: flex; flex-direction: column; border-radius: 20px; background: var(--paper); box-shadow: var(--lift); overflow: clip; }
  .acts { display: flex; gap: 22px; align-items: center; height: 48px; flex: none; padding: 0 28px; }
  .acts span { margin-right: auto; }
  .scroll { flex: 1; min-height: 0; overflow: auto; overscroll-behavior: contain; scrollbar-width: none; padding: 0 18px 80px; }
  table { width: 100%; border-collapse: separate; border-spacing: 0; table-layout: fixed; }
  thead th { position: sticky; top: 0; z-index: 2; height: 34px; background: var(--paper); border-bottom: 1px solid var(--line); font-weight: 400; font-size: 13px; color: var(--ink-2); text-align: left; }
  thead button { width: 100%; height: 100%; padding-right: 12px; text-align: right; }
  thead button:hover { color: var(--mark); }
  tbody th, td { padding: 0; border-bottom: 1px solid var(--line); font-weight: 400; text-align: left; white-space: nowrap; }
  tbody tr:last-child > * { border: 0; }
  .who { width: 168px; } .cls { width: 140px; color: var(--ink-2); }
  thead .cls { font-size: 13px; }
  .who button { display: flex; align-items: center; gap: 2px; width: 100%; height: 39px; font-weight: 600; letter-spacing: -0.01em; }
  .who button:hover { color: var(--mark); }
  .who :global(.sprite) { margin: -8px 0 -4px -2px; }
  .fresh { color: var(--mark); }
  @media (max-width: 859px) {
    .all { padding: 60px 0 0; } .sheet { border-radius: 22px 22px 0 0; }
    .acts { padding: 0 20px; } .acts span { display: none; } .acts { justify-content: space-between; }
    .scroll { padding: 0 12px 90px; }
    table { min-width: 660px; } .cls { display: none; }
    .who { position: sticky; left: -12px; z-index: 1; width: 138px; background: var(--paper); } thead .who { z-index: 3; }
  }
</style>
