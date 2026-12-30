<!--
  A number you can change. Click it and type; Enter goes to the next one in the
  same group. The bar shows how close it is to its cap, hatched where the change
  isn't saved yet. Clicking the cap sets the number to it.
-->
<script lang="ts">
  import { tick } from "svelte";
  import { clamp } from "../lib/game";
  import { app } from "../lib/store.svelte";
  import Count from "./Count.svelte";

  let {
    id, label, value, was = value, cap, min = 0, max = cap ?? 99,
    meter = cap !== undefined, spare = false, jump = false, bare = false,
    plus = false, off = false, unit = "", onset,
  }: {
    id: string;
    label: string;
    value: number;
    /** The number in the file. */
    was?: number;
    cap?: number;
    min?: number;
    max?: number;
    meter?: boolean;
    /** Whether what is above the cap is kept but doesn't count. */
    spare?: boolean;
    /** Whether to show a new number at once instead of counting to it. */
    jump?: boolean;
    bare?: boolean;
    /** Whether it is something gained, which is written as "+3". */
    plus?: boolean;
    off?: boolean;
    unit?: string;
    onset: (value: number) => void;
  } = $props();

  const over = $derived(cap === undefined ? 0 : Math.max(0, value - cap));
  const counts = $derived(spare ? value - over : value);
  const share = (of: number) => clamp((100 * of) / Math.max(1, cap ?? max), 0, 100);
  const from = $derived(Math.min(share(value), share(was)));
  const typing = $derived(app.editing === id && !off);
  const title = $derived(
    !over
      ? undefined
      : spare
        ? `${over} more than this class can use. fedit keeps them for a class with a higher cap.`
        : `More than the usual ${cap}`,
  );
  let box: HTMLElement | undefined = $state();
  let input: HTMLInputElement | undefined = $state();
  /** Whether what was typed has been used or thrown away. */
  let isDone = false;

  $effect(() => {
    if (!typing || !input) return;
    isDone = false;
    input.value = app.first || String(value);
    input.focus({ preventScroll: true });
    if (!app.first) input.select();
  });
  function commit() {
    if (isDone || !input) return;
    isDone = true;
    const typed = clamp(Number(input.value), min, max);
    if (input.value !== "" && typed !== value) onset(typed);
  }
  function leave() {
    if (!typing) return;
    commit();
    app.editing = "";
  }
  async function stop() {
    app.editing = "";
    await tick();
    box?.querySelector("button")?.focus();
  }
  function next(by: number) {
    const group = box?.closest("[data-group]");
    const all = [...(group?.querySelectorAll<HTMLElement>("[data-f]") ?? [])];
    return all[all.indexOf(box!) + by]?.dataset.f;
  }
  function key(e: KeyboardEvent) {
    const isCommand = e.metaKey || e.ctrlKey;
    // The rest of the page would take these for its own.
    if (!isCommand) e.stopPropagation();
    const step = { ArrowUp: 1, ArrowDown: -1 }[e.key];
    if (step && input) {
      e.preventDefault();
      const by = step * (e.shiftKey ? 10 : 1);
      const highest = Math.max(cap ?? max, value);
      input.value = String(clamp(Number(input.value) + by, min, highest));
      input.select();
    } else if (e.key === "Enter" || e.key === "Tab") {
      e.preventDefault();
      commit();
      const to = next(e.shiftKey ? -1 : 1);
      if (to) app.type(to);
      else void stop();
    } else if (e.key === "Escape") {
      isDone = true;
      void stop();
    } else if (isCommand && ["s", "z", "k"].includes(e.key.toLowerCase())) {
      leave();
    }
  }
  function digit(e: KeyboardEvent) {
    if (!/^\d$/.test(e.key) || e.metaKey || e.ctrlKey) return;
    e.preventDefault();
    e.stopPropagation();
    app.type(id, e.key);
  }
  const clean = (e: Event & { currentTarget: HTMLInputElement }) => {
    e.currentTarget.value = e.currentTarget.value.replace(/\D/g, "");
  };
  function fill(e: Event) {
    e.stopPropagation();
    isDone = true;
    app.editing = "";
    if (cap !== undefined) onset(cap);
  }
</script>

{#snippet shown()}<span class="label">{label}</span><b class="num"><Count value={counts} {jump} {plus} /></b>{#if unit}<span class="unit">{unit}</span>{/if}{/snippet}

<div class={["f", { typing, off, over: over && !spare, fresh: value !== was, bare }]} data-f={off ? undefined : id} bind:this={box} {title}>
  {#if typing}
    <label class="hit"><span class="label">{label}</span><input bind:this={input} class="num" style:width="{Math.max(2, String(max).length)}ch" inputmode="numeric" maxlength={String(max).length} aria-label={label} onkeydown={key} onblur={leave} oninput={clean} /></label>
  {:else if off}<span class="hit">{@render shown()}</span>
  {:else}<button class="hit" onclick={() => app.type(id)} onkeydown={digit}>{@render shown()}</button>{/if}
  {#if cap !== undefined}
    {#if value === cap || (over && spare && !typing)}<span class="cap max">max</span>
    {:else if off}<span class="cap num">/ {cap}</span>
    {:else}
      <button class="cap num" tabindex="-1" aria-label="Set {label} to {cap}" onpointerdown={(e) => typing && e.preventDefault()} onclick={fill}><span class="at">/ {cap}</span><span class="to">{over ? "Cap" : "Max"}</span></button>
    {/if}
    {#if over && spare && !typing}<span class="spare num">+{over}</span>{/if}
  {/if}
  {#if meter}<span class="bar"><i style:width="{from}%"></i><i class="new" style:left="{from}%" style:width="{Math.abs(share(value) - share(was))}%"></i></span>{/if}
</div>

<style>
  .f { position: relative; display: flex; align-items: baseline; padding: 19px 0 10px; }
  .f::before { content: "\200b"; width: 0; font-size: var(--size, 30px); line-height: 1.2; }
  .hit { display: block; white-space: nowrap; } button.hit, label.hit { cursor: text; }
  .hit::before { content: ""; position: absolute; inset: -6px -10px -4px; border-radius: 10px; transition: background 0.14s; }
  .f:not(.off):hover .hit::before { background: var(--hover, color-mix(in oklab, var(--mark) 5%, transparent)); }
  .hit:focus-visible { outline: 0; }
  .hit:focus-visible::before { outline: 2px solid var(--mark); }
  .label { position: absolute; top: 0; left: 0; font-size: 13px; line-height: 19px; color: var(--ink-2); transition: color 0.12s; }
  .f:not(.off):hover .label, .typing .label { color: var(--ink); }
  b, input { position: relative; font-size: var(--size, 30px); line-height: 1.2; height: 1.2em; font-weight: 600; letter-spacing: -0.035em; }
  .unit { position: relative; margin-left: 5px; font-size: 13px; color: var(--ink-2); }
  .fresh b { color: var(--mark); }
  .over b, .over .cap { color: var(--bad); }
  .cap { position: relative; display: grid; margin-left: 5px; font-size: 13px; color: var(--ink-2); }
  .cap > * { grid-area: 1 / 1; transition: opacity 0.12s, transform 0.3s var(--spring); }
  button.cap::before { content: ""; position: absolute; inset: -14px -12px -12px -5px; }
  .to { opacity: 0; transform: translateY(5px); color: var(--mark); font-weight: 600; }
  button.cap:hover .to, .typing .to { opacity: 1; transform: none; }
  button.cap:hover .at, .typing .at { opacity: 0; transform: translateY(-5px); }
  .max { color: var(--mark); font-weight: 600; pointer-events: none; }
  .spare { position: relative; margin-left: 5px; font-size: 13px; color: var(--bad); }
  .bar { position: absolute; inset: auto 0 0; height: 3px; border-radius: 3px; overflow: clip; background: var(--line-2, var(--line)); pointer-events: none; }
  .bar i { position: absolute; inset: 0 auto 0 0; background: var(--mark); transition: width 0.55s var(--spring), left 0.55s var(--spring), background 0.3s; }
  .bar .new { background: repeating-linear-gradient(-60deg, var(--mark) 0 1.5px, var(--mark-2) 1.5px 4px); }
  .over .bar i { background: var(--bad); }
  .bare { padding-bottom: 0; }
  .bare:not(.top) { padding-top: 0; }
  .bare .label { width: 1px; overflow: hidden; clip-path: inset(50%); }
  @media (pointer: coarse) { input { font-size: var(--size, 30px) !important; } }
</style>
