<!--
  A level you set by clicking how far it goes: forging, or a support. It is the
  same bar as under a number, cut into steps.
-->
<script lang="ts">
  let { value, was = value, count, limit = count, label, names, off = false, title, onset }: {
    value: number;
    /** The level in the file. */
    was?: number;
    count: number;
    /** The highest that can be chosen now. */
    limit?: number;
    label: string;
    names?: string[];
    off?: boolean;
    title?: string;
    onset: (value: number) => void;
  } = $props();
  let point = $state(0);
  const at = $derived(point || value);
  const looks = (i: number) => ({
    on: i < at,
    new: i < at && i >= Math.min(was, at) && !point,
    ghost: point > 0 && i >= value && i < point,
    less: point > 0 && i >= point && i < value,
  });
  function enter(e: PointerEvent, to: number) {
    if (e.pointerType === "mouse") point = to;
  }
  /** The step that is already the last goes down by one. */
  function choose(to: number) {
    onset(value === to ? to - 1 : to);
    point = 0;
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<span class={["steps", { off }]} {title} onpointerleave={() => (point = 0)}>
  {#each { length: count }, i}
    <button disabled={off || i >= limit} aria-label="{label}: {names?.[i] ?? i + 1}" aria-pressed={i < value} class={looks(i)} onpointerenter={(e) => enter(e, i + 1)} onclick={() => choose(i + 1)}><i style:--i={i}></i></button>
  {/each}
</span>

<style>
  .steps { position: relative; z-index: 1; display: flex; margin: 0 -1px; }
  button { flex: 1; padding: 9px 1px; margin: -5px 0 -9px; }
  button:first-child i { border-radius: 3px 1px 1px 3px; } button:last-child i { border-radius: 1px 3px 3px 1px; }
  i { display: block; height: 4px; border-radius: 1px; background: var(--line-2, var(--line)); transition: background 0.18s calc(var(--i) * 25ms), transform 0.35s var(--spring); }
  .on i, .less i { background: var(--mark); }
  .new i { background: repeating-linear-gradient(-60deg, var(--mark) 0 1.5px, var(--mark-2) 1.5px 4px); }
  .ghost i, .less i { opacity: 0.45; }
  button:hover:not(:disabled) i { transform: scaleY(1.7); }
  button:disabled { cursor: default; }
  .off i { opacity: 0.6; }
  @media (pointer: coarse) { button { padding: 16px 1px; margin: -10px 0 -14px; } i { height: 6px; } }
</style>
