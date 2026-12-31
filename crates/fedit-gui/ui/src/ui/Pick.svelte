<!--
  Choosing a class, item or skill. It rises over the lower half of the paper, so
  the stats stay in view and show what a class would do before you take it.
-->
<script lang="ts">
  import Check from "@lucide/svelte/icons/check";
  import { onMount, tick, untrack } from "svelte";
  import type { Class, Item } from "../lib/engine";
  import { counted, isArm, KINDS, plain } from "../lib/game";
  import { app, type Pick } from "../lib/store.svelte";
  import Icon from "./Icon.svelte";
  import Sprite from "./Sprite.svelte";

  let { pick }: { pick: Pick } = $props();
  interface Option {
    id: string;
    name: string;
    /** Whether the unit has it, or could but doesn't. */
    on?: boolean;
    off?: boolean;
    class?: number;
    item?: number;
    skill?: number;
    note?: number[];
    count?: number;
    run: () => void;
  }
  interface Group { title: string; options: Option[] }

  const x = $derived(app.sel);
  const unit = $derived(app.unit);
  const slot = $derived("slot" in pick ? pick.slot : -1);
  const held = $derived(pick.kind === "item" ? unit.items[slot] : undefined);
  const heldName = $derived(held && app.nameOf(held));
  const equipped = $derived(pick.kind === "skill" ? unit.skills[slot] : undefined);
  const TITLES = {
    class: "Change class",
    item: "Choose an item",
    skill: "Choose a skill",
    learn: "Learned skills",
    convoy: "Add to the convoy",
  };
  const canTeach = $derived(app.can("lessons"));
  const NOUNS = {
    class: "class",
    item: "name or type",
    skill: "skill",
    learn: "skill",
    convoy: "name or type",
  };

  let text = $state("");
  let pointed = $state(-1);
  let list: HTMLElement;
  let input: HTMLInputElement;

  const has = (...names: string[]) =>
    names.some((name) => plain(name).includes(plain(text)));
  /** Does it, and closes the list. */
  const once = (act: () => void) => () => {
    act();
    app.close();
  };

  function classes(): Group[] {
    // Some units already have a class that nobody can change to.
    const all = [...app.classes.values()].filter(
      (cls) => (unit.female ? cls.female : cls.male) || cls.id === app.before.class,
    );
    const isUsual = ({ id }: Class) => unit.classes.includes(id);
    // Celica’s Priestess shares its name with that of others.
    const names = new Set(all.filter(isUsual).map((cls) => cls.name));
    const rest = all.filter(({ id, name }) => {
      const isNew = !names.has(name) || id === unit.class;
      return !unit.classes.includes(id) && isNew && names.add(name);
    });
    const options = (of: Class[]) =>
      of
        .filter((cls) => has(cls.name))
        .map((cls) => ({
          id: `c${cls.id}`,
          name: cls.name,
          class: cls.id,
          on: cls.id === unit.class,
          run: once(() => app.change({ do: "class", unit: x, to: cls.id })),
        }));
    const [mine, others] = unit.knowsClasses
      ? [`Open to ${unit.name}`, "Other classes"]
      : ["Classes", "Tied to other characters"];
    return [
      { title: mine, options: options(all.filter(isUsual)) },
      { title: others, options: options(rest) },
    ];
  }

  function items(): Group[] {
    const isConvoy = pick.kind === "convoy";
    const add = (item: Item) =>
      app.change({ do: "stock", store: app.store, item: item.id });
    const give = (item: Item) => {
      app.places[x] = slot;
      const place = held ? slot : null;
      return app.change({ do: "give", unit: x, place, item: item.id });
    };
    const noteOf = ({ kind, power }: Item) =>
      power && kind !== "staff" ? [power.might, power.hit, power.crit] : undefined;
    const option = (item: Item): Option => ({
      id: `i${item.id}`,
      name: item.name,
      item: item.id,
      note: item.weapon ? noteOf(item) : undefined,
      on: held?.item === item.id,
      run: once(() => (isConvoy ? add(item) : give(item))),
    });
    const all = app.catalog.items.filter(
      (item) => item.supply === "free" && has(item.name, ...(KINDS[item.kind] ?? [])),
    );
    const group = (title: string, fits: (item: Item) => boolean) => ({
      title,
      options: all.filter(fits).map(option),
    });
    if (isConvoy) {
      return Object.entries(KINDS).map(([kind, [, many]]) =>
        group(many, (item) => item.kind === kind),
      );
    }
    const { name, uses } = app.classOf(unit.class);
    const canUse = ({ kind, owner }: Item) =>
      uses.includes(kind) && (!owner || owner === unit.character);
    const news = [
      group(`${name} can use`, (item) => isArm(item) && canUse(item)),
      group("Other items", (item) => !isArm(item) && item.portable),
    ];
    // Without a choice of what is equipped, a unit equips all it is given.
    if (app.can("equip")) {
      news.push(group(`${name} can’t use`, (item) => isArm(item) && !canUse(item)));
    }
    if (!app.can("stow") || unit.army === null) return news;
    const stored = app.now.stores[unit.army].items
      .filter((row) => app.items.has(row.item))
      .map((row) => ({ row, of: app.itemOf(row.item), title: app.nameOf(row) }))
      .filter(({ of, title }) => has(title, ...(KINDS[of.kind] ?? [])))
      .filter(({ of }) => (isArm(of) ? canUse(of) : of.portable))
      .sort((a, b) => app.inOrder(a.row, b.row));
    const fetched = stored.map(({ row, title }): Option => ({
      id: `k${row.key}`,
      name: title,
      item: row.item,
      count: row.count,
      run: once(() => app.change({ do: "fetch", unit: x, key: row.key })),
    }));
    const [first, ...rest] = news;
    return [
      { title: `In ${app.catalog.armies[unit.army].replace("army", "convoy")}`, options: fetched },
      { ...first, title: "New weapons" },
      ...rest.map((group) => ({ ...group, title: "New items" })),
    ];
  }

  function lessons(): Group[] {
    const options = app.catalog.skills
      .filter(({ id, name, free }) => has(name) && ((free && canTeach) || unit.learned.includes(id)))
      .map(({ id, name }) => {
        const on = unit.learned.includes(id);
        const run = () =>
          canTeach &&
          app.change(
            on
              ? { do: "forget", unit: x, skill: id }
              : { do: "learn", unit: x, skills: [id] },
          );
        return { id: `s${id}`, name, skill: id, on, off: !on, run };
      });
    return [{ title: "", options }];
  }

  function skills(): Group[] {
    const equip = (id: number) => {
      // The list is gone by the time the change is made.
      const [who, place] = [x, slot];
      return app.change((now) => {
        const skills = now.units[who].skills.slice();
        skills[place] = id;
        return { do: "skills", unit: who, skills };
      });
    };
    const option = ({ id, name }: { id: number; name: string }) => ({
      id: `s${id}`,
      name,
      skill: id,
      on: equipped === id,
      run: once(() => equip(id)),
    });
    const all = app.catalog.skills.filter(
      ({ id, name }) => has(name) && (id === equipped || !unit.skills.includes(id)),
    );
    const isLearned = ({ id }: { id: number }) => unit.learned.includes(id);
    return [
      { title: "Learned", options: all.filter(isLearned).map(option) },
      {
        title: "Not learned yet, so choosing one teaches it too",
        options: all
          .filter((skill) => canTeach && skill.free && !isLearned(skill))
          .map(option),
      },
    ];
  }

  const untaught = $derived(
    app.catalog.skills
      .filter(({ id, free }) => free && !unit.learned.includes(id))
      .map(({ id }) => id),
  );

  const GROUPS = { class: classes, item: items, convoy: items, learn: lessons, skill: skills };
  const groups = $derived(GROUPS[pick.kind]().filter((group) => group.options.length));
  const flat = $derived(groups.flatMap((group) => group.options));
  const at = $derived(text && pointed < 0 ? 0 : Math.min(pointed, flat.length - 1));

  /** What a class change brings along, in a line. */
  const outcome = $derived.by(() => {
    if (pick.kind !== "class") return "";
    if (app.refusal) return app.refusal;
    const next = app.trial;
    const start = ["Points gained from leveling stay with them.", app.catalog.onClass];
    if (!next) return start.filter(Boolean).join(" ");
    const name = (of: typeof next) => {
      const item = of.equipped === null ? undefined : of.items[of.equipped];
      return item && app.nameOf(item);
    };
    // Where a unit equips all it holds, a weapon goes to the convoy and back.
    const [gone, back] = [unit, next].map(({ items }) => items[0] && app.nameOf(items[0]));
    const isMoved = app.can("stow") && gone !== back;
    const weapon = name(next);
    const old = name(unit);
    const names = app.catalog.stats.map((stat) => stat.name);
    const spare = names.filter((_, i) => next.stats[i] > counted(next, i));
    const parts = [
      weapon !== old && (weapon ? `Equips ${weapon}` : `Can’t use ${old}`),
      isMoved && (gone ? `Can’t use ${gone}, so it goes to the convoy` : `${back} comes back from the convoy`),
      next.level < unit.level && `Level ${next.level} is the highest`,
      spare.length &&
        `${spare.length > 2 ? `${spare.length} stats` : spare.join(" and ")} above the cap, which fedit keeps for a better class`,
    ];
    const stays = weapon ? `${weapon} stays equipped.` : (app.catalog.onClass ?? "");
    return parts.filter(Boolean).map((part) => `${part}.`).join(" ") || stays;
  });

  onMount(() => {
    if (matchMedia("(pointer: fine)").matches) input.focus({ preventScroll: true });
  });
  // Typing points at the first that fits.
  $effect(() => {
    const isSearch = text !== "";
    untrack(() => {
      pointed = -1;
      if (pick.kind === "class") {
        void app.point((isSearch && flat[0]?.class) || null);
      }
    });
  });
  function point(to: number) {
    pointed = to;
    if (pick.kind === "class") void app.point(flat[to]?.class ?? null);
  }

  /** The option above or below, by where things are on the screen: the groups
      have different lengths. */
  function nearest(options: HTMLElement[], from: HTMLElement, isDown: boolean) {
    const start = from.getBoundingClientRect();
    let [best, least] = [-1, Infinity];
    options.forEach((option, i) => {
      const box = option.getBoundingClientRect();
      const away = isDown ? box.top - start.top : start.top - box.top;
      const score = away * 4 + Math.abs(box.left - start.left);
      if (away > 4 && score < least) [best, least] = [i, score];
    });
    return best;
  }
  async function key(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.stopPropagation();
      app.close();
      return;
    }
    if (e.key === "Enter") {
      e.preventDefault();
      e.stopPropagation();
      flat[at]?.run();
      return;
    }
    const isSideways = /Left|Right/.test(e.key);
    if (!e.key.startsWith("Arrow") || (text && isSideways) || !flat.length) return;
    e.preventDefault();
    e.stopPropagation();
    const options = [...list.querySelectorAll<HTMLElement>("[role=option]")];
    if (!options[at]) {
      point(0);
      return;
    }
    const to = isSideways
      ? at + (e.key === "ArrowRight" ? 1 : -1)
      : nearest(options, options[at], e.key === "ArrowDown");
    if (to >= 0 && to < options.length) point(to);
    await tick();
    options[to]?.scrollIntoView({ block: "nearest" });
  }
</script>

<button class={["dim", { clear: pick.kind === "class" }]} aria-label="Close" tabindex="-1" onclick={() => app.close()}></button>
<div class={["pick", pick.kind]}>
  <div class="top">
    <h2>{heldName ? `Swap ${heldName}` : TITLES[pick.kind]}</h2>
    <input bind:this={input} bind:value={text} placeholder="Find a {NOUNS[pick.kind]}" aria-label="Find a {NOUNS[pick.kind]}" autocomplete="off" spellcheck="false" onkeydown={key} />
    {#if pick.kind === "learn" && canTeach && untaught.length}<button class="chip" onclick={() => app.change({ do: "learn", unit: x, skills: untaught })}>Learn all</button>{/if}
    {#if equipped !== undefined}<button class="chip" onclick={once(() => app.change({ do: "skills", unit: x, skills: unit.skills.filter((_, i) => i !== slot) }))}>Take off {app.skillOf(equipped).name}</button>{/if}
    <button class="chip" onclick={() => app.close()}>{pick.kind === "learn" ? "Done" : "Cancel"}</button>
  </div>
  {#if outcome}<p class="quiet effect">{outcome}</p>{/if}
  <div class="list" role="listbox" tabindex="-1" aria-label={TITLES[pick.kind]} bind:this={list} onpointerleave={() => pick.kind === "class" && point(-1)}>
    {#each groups as group (group.title)}
      {#if group.title}<h3 class="quiet">{group.title}{#if group.options.some((option) => option.note)}<span>Might, hit, crit</span>{/if}</h3>{/if}
      <div class="grid">
        {#each group.options as option (option.id)}
          {@const n = flat.indexOf(option)}
          <button class={["opt", { on: option.on, off: option.off }]} role="option" aria-selected={n === at} tabindex="-1" onpointerenter={(e) => e.pointerType === "mouse" && point(n)} onclick={option.run}>
            {#if option.class !== undefined}<Sprite {unit} as={option.class} live={n === at} scale={2} />{:else}<Icon item={option.item} skill={option.skill} size={32} />{/if}
            <span class="name">{option.name}</span>
            {#if option.on && pick.kind !== "class"}<Check size={15} strokeWidth={2.5} />{:else if (option.count ?? 1) > 1}<span class="note num">×{option.count}</span>{:else if option.note}<span class="note num">{#each option.note as value, i (i)}<i>{value}</i>{/each}</span>{/if}
          </button>
        {/each}
      </div>
    {:else}<p class="quiet none">Nothing called “{text}”.</p>{/each}
  </div>
</div>

<style>
  .dim { position: absolute; inset: 0; z-index: 7; background: linear-gradient(transparent, light-dark(rgb(255 255 255 / 0.5), rgb(0 0 0 / 0.35)) 40%); cursor: default; animation: appear 0.2s var(--ease); }
  .clear { background: none; }
  .pick { position: absolute; inset: 266px 0 0; z-index: 8; display: flex; flex-direction: column; border-radius: 20px 20px 0 0; background: var(--paper); box-shadow: 0 -1px 0 var(--line), 0 -24px 60px -20px var(--shade); animation: up 0.5s var(--out); }
  .item, .skill, .learn, .convoy { inset-block-start: 84px; }
  @keyframes up { from { transform: translateY(60px); opacity: 0; } }
  .top { display: flex; align-items: center; gap: 14px; padding: 18px 28px 0 40px; }
  input { flex: 0 1 240px; margin-left: auto; height: 32px; padding: 0 12px; border-radius: 9px; background: var(--well); transition: box-shadow 0.14s; }
  input:focus { box-shadow: 0 0 0 1.5px var(--mark); }
  .effect { padding: 6px 40px 0; }
  .list { position: relative; flex: 1; overflow-y: auto; overscroll-behavior: contain; scrollbar-width: none; padding: 4px 32px 32px; }
  h3 { display: flex; justify-content: space-between; padding: 16px 8px 8px; font-weight: 400; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 0 12px; }
  .class .grid { grid-template-columns: repeat(auto-fill, minmax(118px, 1fr)); gap: 4px; }
  .learn .grid { grid-template-columns: repeat(auto-fill, minmax(190px, 1fr)); padding-top: 10px; }
  .opt { display: flex; align-items: center; gap: 10px; height: 44px; padding: 0 10px 0 8px; border-radius: 10px; transition: transform 0.35s var(--spring); }
  .opt[aria-selected="true"] { background: var(--well); }
  .opt:active { transform: scale(0.97); }
  .opt > :global(svg) { margin-left: auto; color: var(--mark); flex: none; }
  .name { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; line-height: 1.5; }
  .on .name { font-weight: 600; color: var(--mark); }
  .note { display: flex; margin-left: auto; font-size: 13px; color: var(--ink-2); }
  .note i { font-style: normal; width: 30px; text-align: right; }
  .off :global(.icon) { opacity: 0.3; filter: grayscale(1); } .off .name { color: var(--ink-2); }
  .class .opt { flex-direction: column; justify-content: flex-end; gap: 4px; height: 118px; padding: 0 4px 10px; font-size: 13px; }
  .class .name { flex: none; max-width: 100%; }
  .none { padding: 24px 8px; }
  @media (max-width: 859px) {
    .dim { position: fixed; z-index: 20; background: rgb(0 0 0 / 0.28); }
    .pick, .item, .skill, .learn, .convoy { position: fixed; inset: 88px 0 0; z-index: 21; }
    .class { inset-block-start: 38vh; }
    @keyframes up { from { transform: translateY(100%); } }
    .top { flex-wrap: wrap; padding: 16px 20px 0; gap: 10px; } .top h2 { flex: 1; } .top input { order: 3; flex: 1 0 100%; height: 40px; }
    .effect { padding-inline: 20px; } .list { padding-inline: 12px; }
    .grid, .learn .grid { grid-template-columns: 1fr; } .class .grid { grid-template-columns: repeat(3, 1fr); }
    .opt { height: 48px; }
    .opt[aria-selected="true"]:not(:active) { background: none; }
  }
</style>
