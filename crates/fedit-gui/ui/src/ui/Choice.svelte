<!-- One of a few, side by side. The thumb slides to the one that is chosen. -->
<script lang="ts">
  let { label, names, at, was = at, held = null, onset }: {
    label: string;
    names: string[];
    at: number;
    /** The one in the file. */
    was?: number;
    /** Why it can't change. */
    held?: string | null;
    onset: (to: number) => void;
  } = $props();
</script>

<div class="seg" role="radiogroup" aria-label={label} title={held} style:--at={at} style:--n={names.length}>
  <span class={["thumb", { fresh: at !== was }]}></span>
  {#each names as name, i (name)}<button role="radio" disabled={!!held} aria-checked={at === i} onclick={() => onset(i)}>{name}</button>{/each}
</div>

<style>
  .seg { position: relative; display: grid; grid-template-columns: repeat(var(--n), minmax(86px, 1fr)); padding: 3px; border-radius: 12px; background: var(--well); }
  button { position: relative; height: 32px; padding: 0 12px; text-align: center; color: var(--ink-2); transition: color 0.2s; }
  [aria-checked="true"] { color: var(--ink); font-weight: 600; }
  .thumb { position: absolute; inset: 3px auto 3px 3px; width: calc((100% - 6px) / var(--n)); border-radius: 9px; background: light-dark(var(--paper), var(--line)); box-shadow: 0 1px 3px var(--shade); transform: translateX(calc(var(--at) * 100%)); transition: transform 0.42s var(--spring); }
  .thumb.fresh { box-shadow: 0 0 0 1.5px var(--mark); }
  @media (max-width: 859px) { .seg { width: 100%; grid-template-columns: repeat(var(--n), 1fr); } button { height: 40px; padding: 0 4px; } }
</style>
