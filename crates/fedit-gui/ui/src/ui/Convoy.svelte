<!-- What the army shares: everything in storage by type, and one weapon to work on. -->
<script lang="ts">
  import type { Forged } from "../lib/engine";
  import { KINDS, MOST, plain, PLAIN } from "../lib/game";
  import { app, go } from "../lib/store.svelte";
  import Bench from "./Bench.svelte";
  import Field from "./Field.svelte";
  import Icon from "./Icon.svelte";
  import Pick from "./Pick.svelte";

  const usesIn = (world: typeof app.now) =>
    new Map(world.convoy.map(({ item, uses }) => [item, uses]));
  const uses = $derived(usesIn(app.now));
  const was = $derived(usesIn(app.saved));
  // A row keeps its place when its uses reach 0, until the save.
  const rows = $derived(
    [...app.items.values()].filter(({ id }) => uses.get(id) || was.get(id)),
  );
  const isFound = (name: string, kind: string) =>
    [name, ...(KINDS[kind] ?? [])].some((text) => plain(text).includes(plain(app.find)));
  const groups = $derived(
    Object.entries(KINDS)
      .map(([kind, [, title]]) => ({
        title,
        items: rows.filter((item) => item.kind === kind && isFound(item.name, kind)),
      }))
      .filter((group) => group.items.length),
  );
  const nameOf = (weapon: Forged) => weapon.forge.name || app.itemOf(weapon.item).name;
  const forged = $derived(
    app.now.forged.filter((weapon) =>
      isFound(`${nameOf(weapon)} ${app.itemOf(weapon.item).name}`, app.itemOf(weapon.item).kind),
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
  async function make(item: number) {
    const known = new Set(app.now.forged.map(({ position }) => position));
    const isMade = await app.change({ do: "forgeStored", item, forge: { ...PLAIN, might: 1 } });
    if (isMade) open = app.now.forged.find(({ position }) => !known.has(position))?.position ?? -1;
  }
  const copies = (each: number, all: number) =>
    each > 1 && all > each ? `×${Math.ceil(all / each)}` : "";
</script>

<div class="page">
  <div class="paper">
    <div class="scroll">
      <section class="forge">
        <div class="head"><h2>Forged weapons</h2><span class="quiet end">{app.now.forged.length} of {MOST.forged}</span></div>
        {#if app.now.forged.length}
          <div class="made">
            {#each forged as weapon (weapon.position)}<button class={["one", { on: open === weapon.position }]} aria-expanded={weapon.uses ? open === weapon.position : undefined} onclick={() => show(weapon)}><Icon item={weapon.item} size={32} /><span>{nameOf(weapon)}<small class="quiet">{owners(weapon)}</small></span></button>{/each}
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
      <div class="groups">
        {#each groups as { title, items } (title)}
          <section>
            <div class="head"><h2>{title}</h2></div>
            <div data-group>
              {#each items as item (item.id)}
                {@const all = uses.get(item.id) ?? 0}
                <div class={["row", { gone: !all }]}>
                  <Icon item={item.id} size={32} /><span class="name">{item.name}</span>
                  {#if item.forgeable && all}<button class="quiet do" onclick={() => make(item.id)}>Forge</button>{/if}
                  <span class="quiet num times">{copies(item.uses, all)}</span>
                  <Field id="cv{item.id}" label={item.name} bare value={all} was={was.get(item.id) ?? 0} max={MOST.stored} onset={(to) => app.change({ do: "store", item: item.id, to })} />
                </div>
              {/each}
            </div>
          </section>
        {:else}<p class="quiet">{app.find ? `Nothing called “${app.find}”.` : "The convoy is empty."}</p>{/each}
      </div>
    </div>
    {#if app.pick}<Pick pick={app.pick} />{/if}
  </div>
</div>

<style>
  .page { height: 100%; padding: 64px 10px 10px; }
  .paper { position: relative; height: 100%; border-radius: 20px; background: var(--paper); box-shadow: var(--lift); overflow: clip; animation: rise 0.45s var(--out); }
  .scroll { height: 100%; overflow-y: auto; overscroll-behavior: contain; scrollbar-width: none; padding: 30px 40px 100px; }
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
  .groups { columns: 290px auto; column-gap: 48px; }
  .groups section { break-inside: avoid; padding-bottom: 28px; }
  .row { --size: 15px; display: flex; align-items: center; gap: 10px; height: 40px; }
  .row :global(.f) { --hover: transparent; justify-content: flex-end; min-width: 30px; }
  .row :global(.f b), .row :global(.f input) { letter-spacing: -0.01em; }
  .row :global(.f:hover b) { color: var(--mark); }
  .name { flex: 1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .gone .name, .gone > :global(.icon) { opacity: 0.4; }
  .do { opacity: 0; } .row:hover .do, .do:focus-visible { opacity: 1; }
  @media (pointer: coarse) { .do { opacity: 1; padding: 10px 4px; } .row { height: 46px; } }
  @media (max-width: 859px) { .page { padding: 60px 0 0; } .paper { border-radius: 22px 22px 0 0; } .scroll { padding: 24px 20px 110px; } }
</style>
