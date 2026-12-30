<!-- A number in the table. Enter goes down the column; shift-click takes a range. -->
<script lang="ts">
  import { tick } from "svelte";
  import { capOf, clamp, valueOf, type Key } from "../lib/game";
  import { app } from "../lib/store.svelte";
  import Count from "./Count.svelte";

  let { x, key }: { x: number; key: Key } = $props();
  const unit = $derived(app.now.units[x]);
  const value = $derived(valueOf(unit, key));
  const cap = $derived(capOf(unit, key));
  const over = $derived(cap === undefined ? 0 : Math.max(0, value - cap));
  const isFree = $derived(app.isFree(unit, key));
  /** Points gained aren't what the game shows, so they don't look like it. */
  const plus = $derived(typeof key === "number" && !app.catalog.totals);
  const id = $derived(`t${x}:${key}`);
  const typing = $derived(app.editing === id && isFree);
  const units = $derived(app.reach(x, key));
  const many = $derived(units.length > 1);
  let button: HTMLButtonElement | undefined = $state();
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
    const typed = Number(input.value);
    if (input.value !== "" && (many || typed !== value)) void app.set(units, key, typed);
  }
  function leave() {
    if (!typing) return;
    commit();
    app.editing = "";
  }
  async function stop() {
    app.editing = "";
    await tick();
    button?.focus();
  }
  function begin(at = x, first = "") {
    app.type(`t${at}:${key}`, first);
    app.range = { key, from: at, units: [at] };
  }
  function press(e: KeyboardEvent) {
    const isCommand = e.metaKey || e.ctrlKey;
    // The rest of the page would take these for its own.
    if (!isCommand) e.stopPropagation();
    const step = { ArrowUp: 1, ArrowDown: -1 }[e.key];
    if (step && input) {
      e.preventDefault();
      const [low, high] = app.bounds(x, key);
      const by = step * (e.shiftKey ? 10 : 1);
      input.value = String(clamp(Number(input.value) + by, low, Math.max(high, value)));
      input.select();
    } else if (e.key === "Enter") {
      e.preventDefault();
      const next = app.found[app.found.indexOf(x) + (e.shiftKey ? -1 : 1)];
      const isOne = !many;
      commit();
      if (isOne && next !== undefined && !app.now.units[next].locked) begin(next);
      else void stop();
    } else if (e.key === "Escape") {
      isDone = true;
      app.range = null;
      void stop();
    } else if (isCommand && ["s", "z", "k"].includes(e.key.toLowerCase())) {
      leave();
    }
  }
  /** Shift-click stretches the range from the cell you are in, and stays there. */
  function stretch(e: PointerEvent) {
    const range = app.range;
    if (!e.shiftKey || range?.key !== key) return;
    e.preventDefault();
    const ends = [app.found.indexOf(range.from), app.found.indexOf(x)];
    const units = app.found.slice(Math.min(...ends), Math.max(...ends) + 1);
    app.range = { ...range, units };
  }
  function digit(e: KeyboardEvent) {
    if (!/^\d$/.test(e.key) || e.metaKey || e.ctrlKey) return;
    e.preventDefault();
    e.stopPropagation();
    begin(x, e.key);
  }
  const clean = (e: Event & { currentTarget: HTMLInputElement }) => {
    e.currentTarget.value = e.currentTarget.value.replace(/\D/g, "");
  };
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class={["cell", "num", { typing, picked: app.range?.key === key && many, spare: over, top: value === cap, fresh: value !== valueOf(app.saved.units[x], key) }]} data-cell={id} title={over ? `${over} more than this class can use` : undefined} onpointerdown={stretch} onmousedown={(e) => e.shiftKey && e.preventDefault()}>
  {#if typing}<input bind:this={input} inputmode="numeric" maxlength="2" aria-label="{unit.name}, {app.keyName(key)}" onkeydown={press} onblur={leave} oninput={clean} />
  {:else if !isFree}<span class="off">{plus && value > 0 ? "+" : ""}{value - over}</span>
  {:else}<button bind:this={button} tabindex={x === app.found[0] ? 0 : -1} aria-label="{unit.name}, {app.keyName(key)} {value}" onclick={(e) => !e.shiftKey && begin()} onkeydown={digit}><Count value={value - over} {plus} /></button>{/if}
</div>

<style>
  .cell { height: 39px; padding: 3px 2px; }
  button, input { width: 100%; height: 100%; padding: 0 10px; border-radius: 8px; text-align: right; cursor: text; }
  .cell:hover button { background: var(--well); }
  .top button { font-weight: 600; }
  .fresh button { color: var(--mark); font-weight: 600; }
  .picked button, .picked:hover button, .picked input { background: color-mix(in oklab, var(--mark) 13%, transparent); }
  .picked { padding-block: 0; } .picked button, .picked input { border-radius: 0; }
  .typing input { box-shadow: inset 0 0 0 1.5px var(--mark); }
  .off { display: block; padding: 6px 10px; text-align: right; color: var(--ink-2); }
  .spare button { text-decoration: underline 1.5px var(--bad); text-underline-offset: 3px; }
</style>
