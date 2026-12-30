<!-- Before a save is open. -->
<script lang="ts">
  import { app } from "../lib/store.svelte";
  /** The folder's own name, then where it is. */
  const parts = (path: string) => {
    const at = Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\"));
    return [path.slice(at + 1), path.slice(0, at)];
  };
</script>

<div class="start">
  <h1>fedit</h1>
  <p class="quiet">Edits your saves from Fire Emblem Awakening, Fates and Echoes. It keeps a copy of a file before it changes it.</p>
  <button class="open" onclick={() => app.browse()}>Open a folder of saves</button>
  {#if app.recent.length}
    <div class="recent">
      {#each app.recent as path (path)}
        {@const [name, where] = parts(path)}
        <button title={path} onclick={() => app.load(path)}><b>{name}</b><span class="quiet">{where}</span></button>
      {/each}
    </div>
  {:else}<p class="quiet">You can also drop one here.</p>{/if}
</div>

<style>
  .start { height: 100%; display: grid; align-content: center; justify-items: center; gap: 14px; padding: 40px; text-align: center; background: radial-gradient(50% 60% at 50% 42%, var(--glow), transparent), linear-gradient(transparent 45%, var(--deep)); animation: appear 0.3s var(--ease); }
  h1 { font-size: 72px; animation: rise 0.5s var(--out); }
  p { max-width: 340px; font-size: 14px; }
  .open { height: 44px; margin: 14px 0 4px; padding: 0 22px; border-radius: 99px; font-size: 15px; font-weight: 550; color: light-dark(#fff, oklch(from var(--tint) 0.2 0.03 h)); background: light-dark(var(--ink), oklch(from var(--tint) 0.93 min(c * 0.1, 0.014) h)); transition: transform 0.35s var(--spring); }
  .open:hover { transform: scale(1.03); } .open:active { transform: scale(0.97); }
  .recent { display: grid; width: min(420px, 100%); margin-top: 18px; }
  .recent button { display: flex; align-items: baseline; gap: 12px; padding: 9px 14px; border-radius: 10px; }
  .recent button:hover { background: color-mix(in oklab, var(--mark) 8%, transparent); }
  .recent b { font-weight: 550; white-space: nowrap; }
  .recent span { flex: 1; text-align: right; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
</style>
