<!--
  Who a unit is close to. A bond goes from C to S, and S is a marriage. In Fates,
  a unit can have rank A+ with one friend.
-->
<script lang="ts">
  import Heart from "@lucide/svelte/icons/heart";
  import { untrack } from "svelte";
  import { A, bondsOf, type Side } from "../lib/game";
  import { app, go } from "../lib/store.svelte";
  import Face from "./Face.svelte";
  import Steps from "./Steps.svelte";

  const x = untrack(() => app.sel);
  const was = $derived(new Map(bondsOf(app.saved, x).map((bond) => [bond.other, bond.step])));
  // In the order of the file, so that nothing jumps while you edit.
  const bonds = $derived(
    bondsOf(app.now, x).sort((a, b) => (was.get(b.other) ?? 0) - (was.get(a.other) ?? 0)),
  );
  const parents = $derived(app.unit.parents);
  function set({ other, isFriend, step }: Side, to: number) {
    if (isFriend && to > A) app.change({ do: "friend", unit: x, to: other });
    else if (isFriend && to === A && step > A) app.change({ do: "friend", unit: x, to: null });
    else app.change({ do: "bond", a: x, b: other, to });
  }
</script>

{#snippet face(other: number)}
  {@const unit = app.now.units[other]}
  <button class="face" aria-label="Open {unit.name}" style:--tint={app.tintOf(unit)} onclick={() => go("unit", other)}><Face character={unit.character} name={unit.name} /></button>
{/snippet}

{#if bonds.length || parents.length}
  <section>
    <div class="head"><h2>Bonds</h2></div>
    <div class="five">
      {#each parents as parent, i (i)}
        <div class="bond">
          {#if parent.unit === null}<span class="face"><Face name={parent.name} /></span>{:else}{@render face(parent.unit)}{/if}
          <div><span class="name">{parent.name}</span><span class="quiet">{parent.mother ? "Mother" : "Father"}</span></div>
        </div>
      {/each}
      {#each bonds as bond (bond.other)}
        {@const { other, names, step, steps, limit, isMarried, child, held } = bond}
        {@const unit = app.now.units[other]}
        <div class={["bond", { none: !step }]}>
          {@render face(other)}
          <div>
            <span class="name">{unit.name}{#if isMarried}<Heart size={12} fill="currentColor" strokeWidth={0} />{:else if step}<b>{names[step - 1]}</b>{/if}</span>
            {#if child}<span class="quiet" title={held}>{child}’s {unit.female ? "mother" : "father"}</span>
            {:else}<Steps label="Support with {unit.name}" {names} count={steps} {limit} off={!!held} title={held ?? undefined} value={step} was={was.get(other)} onset={(to) => set(bond, to)} />{/if}
          </div>
        </div>
      {/each}
    </div>
  </section>
{/if}

<style>
  .five { row-gap: 18px; }
  .bond { display: flex; align-items: center; gap: 10px; }
  .bond > div { flex: 1; } .bond > span.face { cursor: default; }
  .bond .quiet { display: block; line-height: 17px; font-size: 12px; white-space: nowrap; }
  .face { flex: none; width: 40px; height: 40px; border-radius: 50%; background: light-dark(oklch(from var(--tint) 0.9 min(c * 0.4, 0.05) h), oklch(from var(--tint) 0.4 min(c * 0.6, 0.07) h)); transition: opacity 0.2s, transform 0.35s var(--spring); }
  .face:hover { transform: scale(1.08); }
  .none .face { opacity: 0.55; } .none:hover .face { opacity: 1; }
  .name { display: flex; align-items: center; gap: 5px; line-height: 19px; }
  .none .name { color: var(--ink-2); }
  .name b { font-size: 12px; font-weight: 650; color: var(--mark); }
  .name :global(svg) { color: var(--mark); animation: beat 0.5s var(--spring); }
  @keyframes beat { from { transform: scale(0); } }
</style>
