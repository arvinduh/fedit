<!-- What the army shares: everything in storage by type, and one weapon to work on. -->
<script lang="ts">
  import type { Forge, Forged, Stored } from "../lib/engine";
  import { KINDS, MOST, plain, PLAIN } from "../lib/game";
  import { app, go } from "../lib/store.svelte";
  import Bench from "./Bench.svelte";
  import Choice from "./Choice.svelte";
  import Field from "./Field.svelte";
  import Icon from "./Icon.svelte";
  import Pick from "./Pick.svelte";

  const { armies, forgeLevels, stored: most } = $derived(app.catalog);
  /** Whether the save keeps a list of forged weapons, which are one of a kind. */
  const hasList = $derived(app.catalog.game === "awakening");
  const room = $derived(app.now.stores[app.store]?.room);

  type Row = Stored & { was: number };
  const rowsIn = (world: typeof app.now) =>
    new Map(world.stores[app.store]?.items.map((row) => [row.key, row]));
  const now = $derived(rowsIn(app.now));
  const was = $derived(rowsIn(app.saved));
  const places = $derived(new Map(app.catalog.items.map(({ id }, i) => [id, i])));
  const placeOf = ({ item }: Stored) => places.get(item) ?? places.size;
  /** Whether forging has made something else of all that was in a row. */
  const isRemade = (row: Stored) =>
    [...now.values()].some(({ key, item }) => item === row.item && !was.has(key));
  /** Whether it can come back once there is none left. */
  const canReturn = ({ item, uses, forge }: Stored) =>
    hasList ||
    (!forge?.name && uses === app.itemOf(item).uses && (!forge || forgeLevels > 0));
  // A row keeps its place when there is nothing left in it, until the save.
  const rows = $derived(
    [...new Map([...was, ...now]).values()]
      .filter((row) => now.has(row.key) || (canReturn(row) && !isRemade(row)))
      .map((row): Row => ({
        ...row,
        count: now.get(row.key)?.count ?? 0,
        was: was.get(row.key)?.count ?? 0,
      }))
      .sort((a, b) =>
        placeOf(a) - placeOf(b) || (a.forge?.level ?? 0) - (b.forge?.level ?? 0),
      ),
  );
  const isFound = (name: string, kind: string) =>
    [name, ...(KINDS[kind] ?? [])].some((text) => plain(text).includes(plain(app.find)));
  const kindOf = ({ item }: { item: number }) => app.itemOf(item).kind;
  const groups = $derived(
    Object.entries(KINDS)
      .map(([kind, [, title]]) => ({
        title,
        rows: rows.filter((row) => kindOf(row) === kind && isFound(app.nameOf(row), kind)),
      }))
      .filter((group) => group.rows.length),
  );
  const forged = $derived(
    app.now.forged.filter((weapon) =>
      isFound(`${app.nameOf(weapon)} ${app.itemOf(weapon.item).name}`, kindOf(weapon)),
    ),
  );

  let open = $state(-1);
  const weapon = $derived(app.now.forged.find(({ position, uses }) => position === open && uses));
  const before = $derived(app.saved.forged.find(({ position }) => position === open));

  /** Who has it, in a few words. */
  function owners({ uses, carriers }: Forged) {
    const names = carriers.map((x) => app.now.units[x].name);
    return uses ? "In the convoy" : names.length > 1 ? `${names.length} units have it` : `${names[0]} has it`;
  }
  /** Goes to the weapon wherever it is. */
  function show({ position, uses, item, forge, carriers }: Forged) {
    if (uses) {
      open = open === position ? -1 : position;
      return;
    }
    const x = carriers[0];
    const place = app.now.units[x].items.findIndex(
      (held) => held.item === item && held.forge?.name === forge.name,
    );
    app.places[x] = Math.max(0, place);
    go("unit", x);
  }
  async function make({ key }: Row) {
    const known = new Set(app.now.forged.map(({ position }) => position));
    const forge = { ...PLAIN, might: 1 };
    const isMade = await app.change({ do: "forgeStored", store: app.store, key, forge });
    if (isMade) open = app.now.forged.find(({ position }) => !known.has(position))?.position ?? -1;
  }
  /** What the number of a row leaves out. */
  function about({ item, uses, count }: Row) {
    const full = app.itemOf(item).uses;
    if (!hasList) return uses < full ? `${uses} ${uses === 1 ? "use" : "uses"} left` : "";
    return full > 1 && count > full ? `×${Math.ceil(count / full)}` : "";
  }

  /** The weapon on the bench that hangs below its row, where forging has only
      levels. */
  let bench = $state<{ key: string; left: number; top: number } | null>(null);
  const held = $derived(bench ? now.get(bench.key) : undefined);
  const WIDTH = 400;
  let scroll: HTMLElement;
  function hang({ key }: Row, button: HTMLElement) {
    if (bench?.key === key) {
      bench = null;
      return;
    }
    const row = button.closest(".row")!.getBoundingClientRect();
    const all = scroll.getBoundingClientRect();
    const left = Math.min(row.left - all.left - 8, all.width - WIDTH - 20);
    const top = row.bottom - all.top + scroll.scrollTop;
    bench = { key, left: Math.max(12, left), top };
  }
  async function forgeOne(forge: Forge) {
    if (!held || !bench) return;
    const [{ item }, { key }] = [held, bench];
    const isMade = await app.change({ do: "forgeStored", store: app.store, key, forge });
    const made = [...now.values()].find(
      (row) => row.item === item && (row.forge?.level ?? 0) === forge.level &&
        (row.forge?.name ?? "") === forge.name,
    );
    if (isMade && bench && made) bench.key = made.key;
  }
  function leave(e: Event) {
    const isInside = e.target instanceof Element && e.target.closest(".hang, .do");
    if (!isInside) bench = null;
  }
</script>

<svelte:window onpointerdown={leave} onresize={() => (bench = null)} onkeydown={(e) => e.key === "Escape" && (bench = null)} />

<div class="page">
  <div class="paper">
    <div class="scroll" bind:this={scroll}>
      {#if hasList}<section class="forge">
        <div class="head"><h2>Forged weapons</h2><span class="quiet end">{app.now.forged.length} of {MOST.forged}</span></div>
        {#if app.now.forged.length}
          <div class="made">
            {#each forged as weapon (weapon.position)}<button class={["one", { on: open === weapon.position }]} aria-expanded={weapon.uses ? open === weapon.position : undefined} onclick={() => show(weapon)}><Icon item={weapon.item} size={32} /><span>{app.nameOf(weapon)}<small class="quiet">{owners(weapon)}</small></span></button>{/each}
          </div>
          {#if weapon}
            <div class="detail">
              {#key open}
                <Bench id="c{open}" held={weapon} was={before} onforge={(forge) => app.change({ do: "reforge", position: open, forge })} onuses={(to) => app.change({ do: "storeForged", position: open, to })}>
                  {#snippet actions()}
                    <button class="chip" onclick={() => app.change({ do: "unforge", position: open })}>Undo the forging</button>
                    <button class="chip" onclick={() => app.change({ do: "storeForged", position: open, to: 0 })}>Remove</button>
                  {/snippet}
                </Bench>
              {/key}
            </div>
          {/if}
        {:else}<p class="quiet">None yet. Forge a weapon below, or one that a unit carries.</p>{/if}
      </section>
      {:else}
        <div class="head whose">
          {#if armies.length}<Choice label="Whose convoy" names={armies} at={app.store} onset={(to) => { app.store = to; bench = null; }} />{:else}<h2>Convoy</h2>{/if}
          {#if room}<span class="quiet num end">{room.taken} of {room.all}</span>{/if}
        </div>
      {/if}
      <div class="groups">
        {#each groups as { title, rows } (title)}
          <section>
            <div class="head"><h2>{title}</h2></div>
            <div data-group>
              {#each rows as row (row.key)}
                {@const item = app.itemOf(row.item)}
                {@const name = app.nameOf(row)}
                <div class={["row", { gone: !row.count, on: bench?.key === row.key }]}>
                  <Icon item={row.item} size={32} /><span class="name">{name}</span>
                  {#if item.forgeable && row.count && app.can("forge")}<button class="quiet do" aria-expanded={forgeLevels ? bench?.key === row.key : undefined} onclick={(e) => (forgeLevels ? hang(row, e.currentTarget) : make(row))}>Forge</button>
                  {:else if !hasList && row.uses < item.uses && app.can("uses")}<button class="quiet do" onclick={() => app.change({ do: "storeUses", store: app.store, key: row.key, to: item.uses })}>Refill</button>{/if}
                  <span class="quiet num times">{about(row)}</span>
                  <Field id="cv{row.key}" label={name} bare value={row.count} was={row.was} max={item.free && !row.forge?.name ? most : row.count} onset={(to) => app.change({ do: "store", store: app.store, key: row.key, to })} />
                </div>
              {/each}
            </div>
          </section>
        {:else}<p class="quiet">{app.find ? `Nothing called “${app.find}”.` : "The convoy is empty."}</p>{/each}
      </div>
      {#if bench && held}
        <div class="detail hang" style:left="{bench.left}px" style:top="{bench.top}px" style:width="{WIDTH}px">
          <Bench id="hang" {held} was={was.get(bench.key) ?? { ...held, forge: null }} onforge={forgeOne} onuses={(to) => app.change({ do: "storeUses", store: app.store, key: held.key, to })} />
          {#if held.count > 1 && !held.forge?.name}<p class="quiet">Forges one of the {held.count}.</p>{/if}
        </div>
      {/if}
    </div>
    {#if app.pick}<Pick pick={app.pick} />{/if}
  </div>
</div>

<style>
  .page { height: 100%; padding: 64px 10px 10px; }
  .paper { position: relative; height: 100%; border-radius: 20px; background: var(--paper); box-shadow: var(--lift); overflow: clip; animation: rise 0.45s var(--out); }
  .scroll { position: relative; height: 100%; overflow-y: auto; overscroll-behavior: contain; scrollbar-width: none; padding: 30px 40px 100px; }
  .page :global(.head) { display: flex; align-items: center; min-height: 22px; margin-bottom: 10px; }
  .page :global(.end) { margin-left: auto; }
  .page :global(.chip) { height: 28px; padding: 0 9px; border-radius: 8px; font-size: 13px; color: var(--ink-2); white-space: nowrap; transition: background 0.14s, color 0.14s; }
  .page :global(.chip:hover) { background: color-mix(in oklab, var(--mark) 12%, transparent); color: var(--ink); }
  .forge { margin-bottom: 34px; }
  .made { display: grid; grid-template-columns: repeat(auto-fill, minmax(200px, 1fr)); gap: 4px 12px; margin: 0 -8px; }
  .one { display: flex; align-items: center; gap: 10px; padding: 8px; border-radius: 12px; font-weight: 550; }
  .one:hover, .one.on { background: var(--well); }
  small { display: block; font-size: 12px; font-weight: 400; }
  .detail { max-width: 620px; margin-top: 12px; padding: 18px 20px; border-radius: 14px; background: var(--well); animation: rise 0.35s var(--out); }
  .page .whose { margin-bottom: 22px; }
  .detail.hang { position: absolute; z-index: 4; max-width: calc(100% - 24px); margin: 0; background: var(--paper); box-shadow: 0 0 0 1px var(--line), 0 18px 48px -12px var(--shade), 0 2px 8px var(--shade); }
  .hang > p { margin-top: 14px; }
  .groups { columns: 290px auto; column-gap: 48px; }
  .groups section { break-inside: avoid; padding-bottom: 28px; }
  .row { --size: 15px; display: flex; align-items: center; gap: 10px; height: 40px; }
  .row :global(.f) { --hover: transparent; justify-content: flex-end; min-width: 30px; }
  .row :global(.f b), .row :global(.f input) { letter-spacing: -0.01em; }
  .row :global(.f:hover b) { color: var(--mark); }
  .name { flex: 1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .gone .name, .gone > :global(.icon) { opacity: 0.4; }
  .do { opacity: 0; } .row:hover .do, .row.on .do, .do:focus-visible { opacity: 1; } .row.on .do { color: var(--mark); }
  @media (pointer: coarse) { .do { opacity: 1; padding: 10px 4px; } .row { height: 46px; } }
  @media (max-width: 859px) { .page { padding: 60px 0 0; } .paper { border-radius: 22px 22px 0 0; } .scroll { padding: 24px 20px 110px; } }
</style>
