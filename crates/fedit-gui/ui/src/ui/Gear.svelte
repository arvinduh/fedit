<!-- What a unit carries: the five slots, and a bench for the one you are on. -->
<script lang="ts">
  import Plus from "@lucide/svelte/icons/plus";
  import { isArm, KINDS, origins } from "../lib/game";
  import { app } from "../lib/store.svelte";
  import Bench from "./Bench.svelte";
  import Icon from "./Icon.svelte";

  const x = $derived(app.sel);
  const unit = $derived(app.shown);
  const place = $derived(app.slot);
  const held = $derived(unit.items[place]);
  const uses = $derived(app.classOf(unit.class).uses);
  const ranks = $derived(
    app.catalog.ranked.map((name, kind) => ({ name, kind })).filter(({ name }) => uses.includes(name)),
  );
  const letters = $derived(app.catalog.ranks);
  const canRanks = $derived(app.can("ranks") && !unit.locked);
  const canUse = (item: number) => uses.includes(app.itemOf(item).kind);
  const old = $derived(origins(unit.items, app.before.items));
  const isNew = (at: number) =>
    JSON.stringify(unit.items[at]) !== JSON.stringify(old[at]);
  const isEquipped = $derived(unit.equipped === place);
  /** In Fates only the class says who can equip what. The rest is up to you. */
  const isUntested = $derived(
    isEquipped && !app.itemOf(held.item).power &&
      app.before.items[app.before.equipped ?? -1]?.item !== held.item,
  );
  const lostArt = $derived(held && app.itemOf(held.item).lostArt);
  async function equip() {
    const [who, to] = [x, isEquipped ? null : place];
    await app.change({ do: "equip", unit: who, place: to });
    // It may have moved to the front.
    if (to !== null) app.places[who] = app.now.units[who].equipped ?? to;
  }
</script>

<section>
  <div class="head">
    <h2>{app.catalog.carried > 1 ? "Weapons and items" : "Item"}</h2>
    {#each ranks as { name, kind } (name)}
      {@const label = `${KINDS[name][0]} rank`}
      <label class={["rank", "quiet", { fresh: unit.ranks[kind] !== app.before.ranks[kind] }]} title={label}><Icon type={name} size={16} />{KINDS[name][0]}<b>{letters[unit.ranks[kind]]}</b>
        {#if canRanks}<select aria-label={label} value={unit.ranks[kind]} onchange={(e) => app.change({ do: "rank", unit: x, kind, to: Number(e.currentTarget.value) })}>{#each letters as letter, rank (letter)}<option value={rank}>{letter}</option>{/each}</select>{/if}</label>
    {/each}
    {#if app.isWorn(app.unit)}<button class="quiet end" onclick={() => app.change({ do: "refill", units: [x] })}>Refill all</button>{/if}
  </div>
  <div class={["gear", { none: !held, one: held && app.catalog.carried === 1 }]}>
    <div class="slots" style:--at={place}>
      {#if held}<span class="thumb"></span>{/if}
      {#each unit.items as held, at (at)}
        {@const { item } = held}
        <button class={["slot", { on: at === place, dim: isArm(app.itemOf(item)) && !canUse(item), fresh: isNew(at) }]} aria-current={at === place} onclick={() => (app.places[x] = at)}>
          <Icon {item} size={32} /><span class="name">{app.nameOf(held)}</span>
          {#if unit.equipped === at}<i title="Equipped">E</i>{/if}
        </button>
      {/each}
      {#if app.hasRoom(unit)}<button class="slot add" onclick={() => app.choose({ kind: "item", slot: unit.items.length })}><Plus size={16} />Add item</button>{/if}
    </div>
    {#if held}
      <div class={["detail", { first: place === 0 }]}>
        {#key `${place}:${held.item}`}
          <Bench id="{x}i{place}" {held} was={old[place]} {unit} equipped={isEquipped} off={unit.locked} onforge={(forge) => app.change({ do: "forge", unit: x, place, forge })} onuses={(to) => app.change({ do: "uses", unit: x, place, to })}>
            {#snippet actions()}
              {#if app.can("equip") && canUse(held.item) && app.itemOf(held.item).weapon}<button class="chip" onclick={equip}>{isEquipped ? "Unequip" : "Equip"}</button>{/if}
              <button class="chip" onclick={() => app.choose({ kind: "item", slot: place })}>Swap</button>
              {#if app.can("stow") && unit.army !== null}<button class="chip" onclick={() => app.change({ do: "stow", unit: x, place })}>To convoy</button>{/if}
              {#if app.itemOf(held.item).supply !== "kept"}<button class="chip" onclick={() => app.change({ do: "drop", unit: x, place })}>Remove</button>{/if}
            {/snippet}
          </Bench>
          {#if isUntested}<p class="quiet untested">fedit can’t tell if {unit.name}’s rank is high enough for it.</p>{/if}
          {#if lostArt && isNew(place)}<p class="quiet untested">It also teaches {lostArt}, which fedit can’t add to {unit.name}’s arts.</p>{/if}
        {/key}
      </div>
    {/if}
  </div>
</section>

<style>
  .rank { position: relative; display: inline-flex; align-items: center; gap: 5px; margin-left: 12px; }
  .rank:first-of-type { margin-left: 14px; }
  .rank b { font-weight: 600; color: var(--ink); }
  .rank:hover b, .rank.fresh b { color: var(--mark); }
  .rank select { position: absolute; inset: -8px -6px; opacity: 0; cursor: pointer; appearance: none; }
  .rank:focus-within { outline: 2px solid var(--mark); outline-offset: 4px; border-radius: 4px; }
  .gear { display: grid; grid-template-columns: minmax(190px, 5fr) 9fr; min-height: 220px; }
  .none, .one { min-height: 0; }
  .one .slots { display: none; } .one .detail { grid-column: 1 / -1; border-radius: 14px; }
  .untested { margin-top: 14px; }
  .slots { --h: 44px; position: relative; padding: 0; }
  .slot { position: relative; display: flex; align-items: center; gap: 10px; width: 100%; height: var(--h); padding: 0 12px 0 8px; border-radius: 10px 0 0 10px; color: var(--ink-2); transition: color 0.14s; }
  .slot:hover, .on { color: var(--ink); }
  .on { font-weight: 550; }
  .thumb { position: absolute; inset: 0 0 auto; height: var(--h); border-radius: 10px 0 0 10px; background: var(--well); transform: translateY(calc(var(--at) * var(--h))); transition: transform 0.42s var(--spring); }
  .name { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .fresh .name { color: var(--mark); }
  .dim :global(.icon) { opacity: 0.45; }
  .slot i { margin-left: auto; font: 600 10px/16px "Inter Variable"; width: 16px; text-align: center; border-radius: 4px; color: var(--paper); background: var(--mark); }
  .add { padding-left: 16px; gap: 18px; }
  .detail { padding: 18px 20px; border-radius: 14px; background: var(--well); }
  .first { border-top-left-radius: 0; }
  .detail > :global(.bench) { animation: appear 0.22s var(--ease); }
  @media (max-width: 859px) {
    .gear { grid-template-columns: 1fr; }
    .slots { --h: 46px; margin: 0 -8px; }
    .thumb, .slot { border-radius: 12px; }
    .detail { margin-top: 10px; padding: 16px; border-radius: 14px; }
  }
</style>
