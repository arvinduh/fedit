<!-- The skills in use, out of all the unit has learned. In Echoes, its arts. -->
<script lang="ts">
  import { app } from "../lib/store.svelte";
  import Icon from "./Icon.svelte";

  const unit = $derived(app.unit);
  const count = $derived(app.catalog.equipped);
</script>

<section>
  {#if count}
    <div class="head"><h2>Skills</h2><button class="quiet end" disabled={unit.locked} onclick={() => app.choose({ kind: "learn" })}>{unit.learned.length} learned</button></div>
    <div class="five">
      {#each { length: count }, slot}
        {@const skill = unit.skills[slot]}
        {#if skill !== undefined}
          <button class={["tile", { fresh: app.before.skills[slot] !== skill }]} disabled={unit.locked} onclick={() => app.choose({ kind: "skill", slot })}>{#key skill}<span class="pop"><Icon {skill} size={40} /></span>{/key}<span class="name">{app.skillOf(skill).name}</span></button>
        {:else if slot === unit.skills.length && !unit.locked}<button class="tile empty" onclick={() => app.choose({ kind: "skill", slot })}><span class="hole">+</span><span class="name">Add skill</span></button>{/if}
      {/each}
    </div>
  {:else}
    <div class="head"><h2>Arts</h2></div>
    {#if unit.learned.length + unit.lessons.length}
      <div class="five">
        {#each unit.learned as skill, i (i)}<div class="tile"><Icon {skill} size={40} /><span class="name">{app.skillOf(skill).name}</span></div>{/each}
        {#each unit.lessons as { skill, progress }, i (i)}<div class="tile empty"><Icon {skill} size={40} /><span class="name">{app.skillOf(skill).name}<small>Learning, {progress} so far</small></span></div>{/each}
      </div>
    {:else}<p class="quiet">None learned yet.</p>{/if}
  {/if}
</section>

<style>
  .tile { display: flex; align-items: center; gap: 10px; padding: 6px; margin: -6px; border-radius: 12px; line-height: 1.25; transition: background 0.14s; }
  button.tile:hover { background: var(--well); }
  button.tile:active { transform: scale(0.97); }
  .pop { display: block; animation: pop 0.45s var(--spring); }
  @keyframes pop { from { transform: scale(0.6); opacity: 0; } }
  .fresh .name { color: var(--mark); }
  .empty { color: var(--ink-2); }
  small { display: block; font-size: 12px; }
  .hole { display: grid; place-items: center; width: 40px; height: 40px; flex: none; border-radius: 50%; font-size: 18px; background: var(--well); }
</style>
