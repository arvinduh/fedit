<!--
  One item with room to work on it. A weapon shows what it is made of on the
  first line and, right below each number, what the unit does with it.
-->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Carried, Forge, Unit } from "../lib/engine";
  import { allSteps, fight, isArm, KINDS, MOST, MOST_STEPS, partOf, PARTS, PLAIN, STEP, steps, type Part } from "../lib/game";
  import { app } from "../lib/store.svelte";
  import Count from "./Count.svelte";
  import Field from "./Field.svelte";
  import Icon from "./Icon.svelte";
  import Steps from "./Steps.svelte";

  let { id, held, was, unit, equipped = false, off = false, onforge, onuses, actions }: {
    id: string;
    held: Carried;
    /** What was here in the file. */
    was?: Carried;
    /** Who carries it, if anyone. */
    unit?: Unit;
    equipped?: boolean;
    off?: boolean;
    onforge: (forge: Forge) => void;
    onuses: (uses: number) => void;
    actions?: Snippet;
  } = $props();

  const item = $derived(app.itemOf(held.item));
  const forge = $derived(held.forge);
  const old = $derived(was?.item === held.item ? was : undefined);
  const isWeapon = $derived(item.weapon && item.kind !== "staff");
  const isUsable = $derived(!unit || app.classOf(unit.class).uses.includes(item.kind));
  const isForgeable = $derived(item.forgeable && !off);
  /** Whether a weapon is forged by steps for each number, or as a whole. */
  const hasParts = $derived(isWeapon && item.power !== null);
  const levels = $derived(app.catalog.forgeLevels);
  const upgrades = $derived(allSteps(forge) + (forge?.level ?? 0));
  const rank = $derived(unit?.ranks[app.catalog.ranked.indexOf(item.kind)]);
  const result = $derived(unit && hasParts && isUsable ? fight(unit, item, forge, rank) : null);
  const title = $derived(forge?.name || item.name);
  /** Where forging has levels, only a weapon that has one can get a name. */
  const canName = $derived(
    isForgeable && app.can("forgeNames") && (!levels || !!forge?.level),
  );
  const HIGHEST: Record<Part, number> = { might: 99, hit: 150, crit: 100 };
  const RESULTS = [["attack", "Attack"], ["hit", "Hit rate"], ["crit", "Crit rate"], ["avoid", "Avoid"]] as const;
  const note = $derived(
    [
      forge?.name ? item.name : (KINDS[item.kind] ?? KINDS.unknown)[0],
      equipped ? "Equipped" : isArm(item) && !isUsable ? "This class can’t use it" : "",
      isWeapon && !item.forgeable && app.can("forge") ? "Can’t be forged" : "",
    ].filter(Boolean).join("\u2002·\u2002"),
  );
  const change = (to: Partial<Forge>) =>
    onforge({ ...PLAIN, ...forge, ...to, ...(to.level === 0 && { name: "" }) });

  // The weapon catches the light when it gets better.
  let shine = $state(0);
  let last = 0;
  $effect(() => {
    if (upgrades > last) shine++;
    last = upgrades;
  });

  let name = $state<HTMLInputElement>();
  const reset = () => { if (name) name.value = title; };
  $effect(() => {
    void title;
    if (document.activeElement !== name) reset();
  });
  function rename() {
    const typed = name!.value.trim();
    change({ name: typed === item.name ? "" : typed });
  }
  function key(e: KeyboardEvent) {
    e.stopPropagation();
    if (e.key === "Escape") reset();
    if (e.key === "Escape" || e.key === "Enter") name?.blur();
  }
</script>

<div class="bench" data-group>
  <header>
    {#key shine}<span class={["art", { shine }]}><Icon item={held.item} size={48} /></span>{/key}
    <div class="who">
      {#if canName}
        <input class={{ made: forge }} bind:this={name} maxlength={app.catalog.forgeNameLen} size={Math.max(6, title.length)} aria-label="Name of this {item.name}" spellcheck="false" autocomplete="off" onchange={rename} onblur={reset} onkeydown={key} />
      {:else}<strong class={{ made: forge }}>{app.nameOf(held)}</strong>{/if}
      <span class="quiet">{note}</span>
    </div>
    {#if !off}<div class="acts">{@render actions?.()}</div>{/if}
  </header>

  <div class="parts">
    {#if hasParts}
      {#each PARTS as [part, label] (part)}
        {@const value = partOf(item, forge, part)}
        <div class="part">
          {#if isForgeable}
            <Field id="{id}{part}" {label} {value} was={old ? partOf(item, old.forge, part) : value} max={HIGHEST[part]} onset={(to) => change({ [part]: to - partOf(item, null, part) })} />
            <Steps label="Forge {label}" count={MOST_STEPS.part} value={steps(forge, part)} was={steps(old?.forge, part)} onset={(to) => change({ [part]: to * STEP[part] })} />
          {:else}<div class="still"><span class="quiet">{label}</span><b class="num">{value}</b></div>{/if}
        </div>
      {/each}
    {/if}
    {#if isWeapon && item.forgeable && levels}
      <div class="part wide">
        <Field id="{id}level" label="Forged" value={forge?.level ?? 0} was={old ? (old.forge?.level ?? 0) : undefined} plus max={levels} {off} onset={(level) => change({ level })} />
        <Steps label="Forge" count={levels} value={forge?.level ?? 0} was={old?.forge?.level ?? 0} {off} onset={(level) => change({ level })} />
      </div>
    {/if}
    <div class="part">
      {#if item.uses}<Field id="{id}uses" label="Uses" value={held.uses} was={old?.uses} cap={item.uses} min={1} max={MOST.uses} off={off || !app.can("uses")} onset={onuses} />
      {:else if hasParts}<div class="still"><span class="quiet">Uses</span><b>∞</b></div>{/if}
    </div>
  </div>

  {#if result}
    <div class="parts fight" aria-label="In battle, before supports and skills">
      {#each RESULTS as [part, label] (part)}<div class="quiet">{label}<b class="num"><Count value={result[part]} /></b></div>{/each}
    </div>
  {/if}
  {#if hasParts && upgrades > MOST_STEPS.all}<p class="warn">The shop stops at {MOST_STEPS.all} upgrades. This has {upgrades}.</p>{/if}
</div>

<style>
  .bench { --size: 24px; --line-2: light-dark(oklch(from var(--tint) 0.88 min(c * 0.12, 0.016) h), oklch(from var(--tint) 0.4 min(c * 0.2, 0.022) h)); display: flex; flex-direction: column; gap: 18px; }
  header { display: flex; align-items: center; gap: 12px; }
  .art { position: relative; flex: none; margin: -4px 0; }
  .art.shine { animation: hit 0.5s var(--spring); }
  .art.shine::after { content: ""; position: absolute; inset: 0; background: linear-gradient(115deg, transparent 38%, rgb(255 255 255 / 0.95) 50%, transparent 62%) 150% 0 / 260% 100% no-repeat; mix-blend-mode: soft-light; animation: glint 0.6s var(--ease); }
  @keyframes hit { 0% { transform: rotate(-14deg) scale(1.18); } }
  @keyframes glint { to { background-position: -60% 0; } }
  .who { flex: 1; display: grid; }
  strong, .who input { font-size: 17px; font-weight: 600; letter-spacing: -0.02em; line-height: 1.35; max-width: 100%; text-overflow: ellipsis; }
  .who input { justify-self: start; margin: 0 -5px; padding: 0 5px; border-radius: 5px; }
  .who input:hover { background: var(--line-2); } .who input:focus { background: var(--paper); box-shadow: 0 0 0 1.5px var(--mark); }
  .made { color: var(--mark); }
  .who .quiet { white-space: nowrap; }
  .acts { display: flex; gap: 4px; align-self: flex-start; }
  .parts { display: grid; grid-template-columns: repeat(4, 1fr); gap: 20px; }
  .part { display: grid; align-content: start; } .wide { grid-column: span 2; } .parts:not(:has(.part > *)) { display: none; }
  .part :global(.steps) { margin-top: -7px; }
  .still span { display: block; line-height: 19px; }
  .still b { display: block; font-size: 24px; line-height: 1.2; font-weight: 600; letter-spacing: -0.035em; }
  .fight { padding-top: 14px; border-top: 1px solid var(--line-2); }
  .fight b { margin-left: 7px; font-weight: 600; color: var(--ink); }
  @media (max-width: 1140px) { .fight b { display: block; margin: 0; font-size: 16px; } header { flex-wrap: wrap; row-gap: 8px; } .acts { order: 3; width: calc(100% + 18px); margin: 0 -9px -6px; } }
  @media (max-width: 859px) {
    header { flex-wrap: wrap; } .acts { order: 3; width: 100%; gap: 8px; margin: 2px 0 0; } .acts > :global(*) { flex: 1; text-align: center; }
    .parts { gap: 14px; }
  }
  .warn { font-size: 13px; color: var(--bad); margin-top: -6px; }
</style>
