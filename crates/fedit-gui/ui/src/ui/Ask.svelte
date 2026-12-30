<!-- What to do with unsaved changes before going somewhere they would be lost. -->
<script lang="ts">
  import { app } from "../lib/store.svelte";

  let dialog: HTMLDialogElement | undefined = $state();
  $effect(() => dialog?.showModal());

  function go(then: () => void) {
    app.asking = null;
    then();
  }
  async function save(then: () => void) {
    if (await app.save()) go(then);
    else app.asking = null;
  }
</script>

{#if app.asking}
  {@const then = app.asking}
  <dialog bind:this={dialog} aria-labelledby="ask" oncancel={() => (app.asking = null)}>
    <h2 id="ask">Save your changes first?</h2>
    <p class="quiet">{app.count} {app.count === 1 ? "change isn’t" : "changes aren’t"} in the file yet.</p>
    <div class="acts">
      <button onclick={() => go(then)}>Don’t save</button>
      <button onclick={() => (app.asking = null)}>Cancel</button>
      <!-- svelte-ignore a11y_autofocus -->
      <button class="save" autofocus onclick={() => save(then)}>Save</button>
    </div>
  </dialog>
{/if}

<style>
  dialog { margin: auto; width: 360px; padding: 24px; border: 0; border-radius: 20px; color: var(--ink); background: var(--paper); box-shadow: var(--lift); animation: rise 0.35s var(--out); }
  dialog::backdrop { background: rgb(0 0 0 / 0.28); animation: appear 0.2s var(--ease); }
  h2 { font-size: 17px; letter-spacing: -0.02em; } p { margin: 6px 0 22px; }
  .acts { display: flex; gap: 6px; }
  .acts button { height: 36px; padding: 0 14px; border-radius: 99px; font-weight: 550; color: var(--ink-2); }
  .acts button:first-child { margin: 0 auto 0 -14px; }
  .acts button:hover { color: var(--ink); background: var(--well); }
  .acts .save, .acts .save:hover { color: light-dark(#fff, oklch(from var(--tint) 0.2 0.03 h)); background: light-dark(var(--ink), oklch(from var(--tint) 0.93 min(c * 0.1, 0.014) h)); }
</style>
