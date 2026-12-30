<script lang="ts">
  import Check from "@lucide/svelte/icons/check";
  import ChevronLeft from "@lucide/svelte/icons/chevron-left";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import LayoutGrid from "@lucide/svelte/icons/layout-grid";
  import Search from "@lucide/svelte/icons/search";
  import Table from "@lucide/svelte/icons/table-2";
  import { onMount, tick } from "svelte";
  import { app, go, type Place } from "./lib/store.svelte";
  import { tintOf } from "./lib/tints";
  import Army from "./ui/Army.svelte";
  import Ask from "./ui/Ask.svelte";
  import Campaign from "./ui/Campaign.svelte";
  import Convoy from "./ui/Convoy.svelte";
  import Start from "./ui/Start.svelte";
  import Unit from "./ui/Unit.svelte";

  const PLACES: [Place, string][] = [["army", "Army"], ["convoy", "Convoy"], ["save", "Save"]];
  let find: HTMLInputElement | undefined = $state();
  const isArmy = $derived(app.place === "army");
  const placeholder = $derived(isArmy ? "Find a unit" : "Find an item");
  onMount(() => void app.start());

  /** The whole window is in the color of the unit it is about. */
  $effect(() => {
    const unit = app.unit;
    if (!unit) return;
    const tint = tintOf(unit.character, unit.hair);
    document.documentElement.style.setProperty("--tint", tint);
  });

  function step(by: number) {
    const count = app.now.units.length;
    go("unit", (app.sel + by + count) % count);
  }
  async function search(first = "") {
    if (app.place === "unit" || app.place === "save") go("army");
    await tick();
    if (first) app.find = first;
    find?.focus();
  }
  /** Goes back by one: a list, a range, or the page. */
  function back() {
    if (app.pick) app.close();
    else if (app.range) app.range = null;
    else if (app.place === "unit") go("army");
  }

  const COMMANDS: Record<string, (e: KeyboardEvent) => void> = {
    z: (e) => void (e.shiftKey ? app.redo() : app.undo()),
    y: () => void app.redo(),
    s: () => void app.save(),
    k: () => void search(),
    f: () => void search(),
    o: () => void app.browse(),
  };
  function key(e: KeyboardEvent) {
    if (!app.open || app.asking) return;
    if (e.metaKey || e.ctrlKey) {
      const command = COMMANDS[e.key.toLowerCase()];
      if (command) {
        e.preventDefault();
        command(e);
      }
      return;
    }
    if (e.key === "Escape") return back();
    const isTyping = e.target instanceof HTMLInputElement || e.target instanceof HTMLSelectElement;
    if (e.altKey || isTyping || app.pick) return;
    if (app.place === "unit" && (e.key === "ArrowLeft" || e.key === "ArrowRight")) {
      e.preventDefault();
      step(e.key === "ArrowRight" ? 1 : -1);
    } else if (/^\p{L}$/u.test(e.key) && app.place !== "save") {
      // Start typing a name anywhere and the army narrows to it.
      e.preventDefault();
      void search(e.key);
    }
  }
  function enter(e: KeyboardEvent) {
    if (!e.metaKey && !e.ctrlKey) e.stopPropagation();
    if (e.key === "Escape") {
      app.find = "";
      find?.blur();
    }
    const [first] = app.found;
    if (e.key === "Enter" && isArmy && first !== undefined) go("unit", first);
  }
</script>

<svelte:window onkeydown={key} />

<main>
  {#if app.open}
    <nav class={{ in: app.place === "unit" }}>
      {#each PLACES as [place, label] (place)}
        <button aria-current={app.place === place || (place === "army" && app.place === "unit")} onclick={() => go(place)}>{#if place === "army"}<ChevronLeft size={16} strokeWidth={2.4} />{/if}{label}{#if place === "save" && app.now.problems.length}<span class="dot" title="This save has problems"></span>{/if}</button>
      {/each}
    </nav>
    {#if app.place === "unit"}
      <div class="step"><button aria-label="Previous unit" onclick={() => step(-1)}><ChevronLeft size={18} /></button><button aria-label="Next unit" onclick={() => step(1)}><ChevronRight size={18} /></button></div>
    {:else if app.place !== "save"}
      <div class="tools">
        <label class="find"><Search size={14} /><input bind:this={find} bind:value={app.find} {placeholder} aria-label={placeholder} autocomplete="off" spellcheck="false" onkeydown={enter} /></label>
        {#if isArmy}
          <div class="seg" role="radiogroup" aria-label="View" style:--at={app.table ? 1 : 0}><span class="thumb"></span><button role="radio" aria-checked={!app.table} aria-label="Sprites" onclick={() => (app.table = false)}><LayoutGrid size={15} /></button><button role="radio" aria-checked={app.table} aria-label="Table" onclick={() => (app.table = true)}><Table size={15} /></button></div>
        {:else}<button class="add" onclick={() => app.choose({ kind: "convoy" })}>Add item</button>{/if}
      </div>
    {/if}

    {#if isArmy}<Army />{:else if app.place === "unit"}<Unit />{:else if app.place === "convoy"}<Convoy />{:else}<Campaign />{/if}

    {#if app.changed || app.justSaved}
      <div class={["pill", { left: app.place === "unit" || app.place === "save", done: !app.changed }]} role="status">
        {#if app.changed}<span class="num">{app.count} {app.count === 1 ? "change" : "changes"}</span><button onclick={app.undo}>Undo</button><button class="save" onclick={app.save}>Save</button>
        {:else}<span class="ok"><Check size={15} strokeWidth={2.6} />Saved</span>{/if}
      </div>
    {/if}
  {:else if app.ready}<Start />{/if}

  {#if app.message}<div class="message" role="alert"><button title="Dismiss" onclick={() => (app.message = "")}>{app.message}</button></div>{/if}
  <Ask />
</main>

<style>
  main { position: relative; height: 100%; overflow: clip; }
  nav, .step, .tools { position: absolute; z-index: 5; top: 16px; display: flex; align-items: center; }
  nav { left: 22px; gap: 4px; }
  nav button { display: flex; align-items: center; height: 32px; padding: 0 10px; border-radius: 9px; font-size: 15px; font-weight: 550; letter-spacing: -0.015em; color: var(--ink-2); transition: color 0.14s, background 0.14s; }
  nav button:hover { color: var(--ink); background: color-mix(in oklab, var(--mark) 8%, transparent); }
  nav [aria-current="true"] { color: var(--ink); }
  nav :global(svg) { width: 0; margin: 1px 0 0 -2px; opacity: 0; transition: width 0.35s var(--out), opacity 0.2s; }
  .in :global(svg) { width: 16px; opacity: 1; margin-right: 1px; }
  .step { left: calc(clamp(330px, 34vw, 500px) - 92px); }
  .step button { display: grid; place-items: center; width: 34px; height: 32px; border-radius: 9px; color: var(--ink-2); transition: color 0.14s, background 0.14s, transform 0.35s var(--spring); }
  .step button:hover { color: var(--ink); background: color-mix(in oklab, var(--mark) 8%, transparent); } .step button:active { transform: scale(0.86); }
  .tools { right: 32px; gap: 12px; }
  .find { display: flex; align-items: center; gap: 8px; height: 34px; padding: 0 12px; border-radius: 10px; color: var(--ink-2); background: var(--paper); box-shadow: var(--lift); cursor: text; }
  .find input { width: 150px; color: var(--ink); } .find:focus-within { box-shadow: 0 0 0 1.5px var(--mark); }
  .seg { position: relative; display: grid; grid-template-columns: 36px 36px; padding: 2px; border-radius: 10px; background: color-mix(in oklab, var(--mark) 9%, transparent); }
  .seg button { position: relative; display: grid; place-items: center; height: 30px; color: var(--ink-2); } .seg [aria-checked="true"] { color: var(--ink); }
  .thumb { position: absolute; inset: 2px auto 2px 2px; width: 36px; border-radius: 8px; background: var(--paper); box-shadow: 0 1px 3px var(--shade); transform: translateX(calc(var(--at) * 100%)); transition: transform 0.42s var(--spring); }
  .add { height: 34px; padding: 0 14px; border-radius: 10px; font-weight: 550; background: var(--paper); box-shadow: var(--lift); }
  .add:hover { color: var(--mark); }

  .pill { position: absolute; z-index: 9; bottom: 22px; left: 50%; display: flex; align-items: center; gap: 4px; height: 44px; padding: 0 5px 0 18px; border-radius: 99px; background: light-dark(var(--ink), oklch(from var(--tint) 0.93 min(c * 0.1, 0.014) h)); color: light-dark(#fff, oklch(from var(--tint) 0.2 0.03 h)); box-shadow: 0 12px 32px -8px var(--shade), 0 2px 6px var(--shade); transform: translateX(-50%); animation: pop 0.5s var(--spring); white-space: nowrap; }
  .pill.left { left: calc(clamp(330px, 34vw, 500px) / 2); }
  @keyframes pop { from { opacity: 0; transform: translateX(-50%) translateY(26px) scale(0.92); } }
  .pill span { font-weight: 500; } .pill button { height: 34px; padding: 0 13px; border-radius: 99px; font-weight: 550; opacity: 0.75; transition: opacity 0.14s, transform 0.35s var(--spring); } .pill button:hover { opacity: 1; } .pill button:active { transform: scale(0.94); }
  .pill .save { opacity: 1; background: light-dark(#fff, oklch(from var(--tint) 0.25 0.035 h)); color: light-dark(var(--ink), #fff); }
  .pill.done { padding: 0 20px 0 16px; animation: gone 0.35s var(--ease) 1.15s forwards; } .ok { display: flex; align-items: center; gap: 7px; }
  @keyframes gone { to { opacity: 0; transform: translateX(-50%) translateY(16px); } }
  .message { position: absolute; z-index: 30; bottom: 78px; left: 50%; max-width: min(560px, calc(100% - 32px)); border-radius: 14px; color: var(--ink); background: var(--paper); box-shadow: 0 0 0 1.5px var(--bad), 0 12px 32px -8px var(--shade); transform: translateX(-50%); animation: pop 0.5s var(--spring); }
  .message button { padding: 12px 18px; line-height: 1.4; }
  .dot { width: 7px; height: 7px; margin: 0 0 8px 3px; border-radius: 50%; background: var(--bad); }
  @media (max-width: 859px) {
    nav { left: 8px; top: 10px; } nav button { height: 40px; } .step { left: auto; right: 8px; top: 10px; } .step button { width: 42px; height: 40px; }
    .tools { right: 12px; top: 11px; gap: 8px; } .find { width: 38px; padding: 0 12px; transition: width 0.35s var(--out); } .find:focus-within, .find:has(input:not(:placeholder-shown)) { width: 190px; } .find input { width: 100%; } .find :global(svg) { flex: none; }
    .pill, .pill.left { left: 50%; bottom: max(18px, env(safe-area-inset-bottom)); height: 50px; } .pill button { height: 40px; }
    .step button { background: color-mix(in oklab, var(--paper) 50%, transparent); margin-left: 4px; }
  }
</style>
