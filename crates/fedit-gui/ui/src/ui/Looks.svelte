<!-- Robin is the player's own, so Robin alone has these. -->
<script lang="ts">
  import type { Avatar } from "../lib/engine";
  import { MOST } from "../lib/game";
  import { app } from "../lib/store.svelte";

  let { avatar }: { avatar: Avatar } = $props();
  const was = $derived(app.saved.avatar ?? avatar);
  const off = $derived(app.unit.locked);
  const set = (change: Partial<Avatar>) =>
    app.change((now) => now.avatar && { do: "avatar", to: { ...now.avatar, ...change } });

  const stats = $derived(app.catalog.stats.map(({ name }) => name));
  const LISTS = [["Build", "build", 3], ["Face", "face", 5], ["Hair", "hair", 5], ["Voice", "voice", 3]] as const;
  const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
  /** A leap year, so that February 29 can be chosen. */
  const YEAR = 2024;
  const daysIn = (month: number) => new Date(YEAR, month, 0).getDate();
  const numbered = (names: string[], from = 0) =>
    names.map((name, i): [number, string] => [i + from, name]);
  const days = $derived(Array.from({ length: daysIn(avatar.month) }, (_, i) => String(i + 1)));

  type Listed = "asset" | "flaw" | "month" | "day";
  function choose(key: Listed, value: number) {
    // The new month may be shorter.
    const day = Math.min(avatar.day, daysIn(value));
    void set(key === "month" ? { month: value, day } : { [key]: value });
  }
  function rename(e: Event & { currentTarget: HTMLInputElement }) {
    const name = e.currentTarget.value.trim();
    if (name) void set({ name });
    else e.currentTarget.value = avatar.name;
  }
  function key(e: KeyboardEvent & { currentTarget: HTMLInputElement }) {
    e.stopPropagation();
    if (e.key === "Escape") e.currentTarget.value = avatar.name;
    if (e.key === "Escape" || e.key === "Enter") e.currentTarget.blur();
  }
</script>

{#snippet pick(label: string, key: Listed, options: [number, string][])}
  <label class={["pick", { fresh: avatar[key] !== was[key] }]}><span class="quiet">{label}</span><b>{options.find(([value]) => value === avatar[key])?.[1] ?? "None"}</b>
    <select aria-label={label || "Day"} disabled={off} value={avatar[key]} onchange={(e) => choose(key, Number(e.currentTarget.value))}>{#each options as [value, name] (value)}<option {value}>{name}</option>{/each}</select></label>
{/snippet}

<section>
  <div class="head"><h2>Avatar</h2></div>
  <div class="grid">
    <label class={["pick", "text", { fresh: avatar.name !== was.name }]}><span class="quiet">Name</span><input value={avatar.name} disabled={off} maxlength={MOST.name} spellcheck="false" autocomplete="off" onkeydown={key} onchange={rename} /></label>
    {@render pick("Asset", "asset", numbered(stats))}
    {@render pick("Flaw", "flaw", numbered(stats))}
    <div class="two">{@render pick("Birthday", "month", numbered(MONTHS, 1))}{@render pick("", "day", numbered(days, 1))}</div>
    {#each LISTS as [label, key, count] (key)}
      <div class={["pick", { wide: count > 3 }]}><span class="quiet">{label}</span><div class="dots" role="radiogroup" aria-label={label}>{#each { length: count }, i}<button role="radio" disabled={off} aria-checked={avatar[key] === i} onclick={() => set({ [key]: i })}>{i + 1}</button>{/each}
        {#if key === "hair"}<label class="swatch" style:background={avatar.color} title="Hair color"><input type="color" disabled={off} value={avatar.color} onchange={(e) => set({ color: e.currentTarget.value })} aria-label="Hair color" /></label>{/if}</div></div>
    {/each}
  </div>
</section>

<style>
  .grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 22px 28px; }
  .pick { position: relative; display: block; }
  .pick > .quiet { display: block; line-height: 19px; min-height: 19px; }
  .pick b, .text input { display: block; width: 100%; font-size: 17px; line-height: 28px; font-weight: 600; letter-spacing: -0.02em; }
  .text input:focus { box-shadow: 0 2px 0 var(--mark); }
  .pick:hover b, .fresh b, .fresh input { color: var(--mark); }
  select, input[type="color"] { position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; cursor: pointer; }
  .pick:focus-within:has(select, [type="color"]) { outline: 2px solid var(--mark); outline-offset: 4px; border-radius: 4px; }
  .two { display: flex; gap: 8px; }
  .dots { display: flex; gap: 2px; margin: 1px -8px 0; }
  .dots button { width: 28px; height: 28px; border-radius: 8px; text-align: center; font-weight: 550; color: var(--ink-2); transition: background 0.14s, color 0.14s; }
  .dots button:hover { color: var(--ink); background: var(--well); }
  .dots [aria-checked="true"] { color: var(--mark); font-weight: 650; background: var(--well); }
  .swatch { position: relative; width: 24px; height: 24px; margin: 2px 0 0 6px; border-radius: 50%; box-shadow: inset 0 0 0 1px rgb(0 0 0 / 0.12); }
  @media (max-width: 859px) { .grid { grid-template-columns: 1fr 1fr; gap: 20px; grid-auto-flow: dense; } .wide { grid-column: 1 / -1; } .dots button { width: 40px; height: 40px; } .swatch { width: 36px; height: 36px; margin-left: 12px; } }
</style>
