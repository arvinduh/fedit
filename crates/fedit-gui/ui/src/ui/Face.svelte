<!-- A small picture of a character, or their initial. -->
<script lang="ts">
  import { app } from "../lib/store.svelte";
  let { character = "", name }: { character?: string; name: string } = $props();
  const picture = $derived(app.face(character));
</script>

<span class="face">
  {#if picture}<img src={picture.src} alt="" draggable="false" />{:else}<b aria-hidden="true">{name[0]}</b>{/if}
</span>

<style>
  .face { display: grid; place-items: center; width: 100%; height: 100%; overflow: hidden; border-radius: inherit; }
  img { width: 100%; height: 100%; object-fit: cover; object-position: top; }
  b { font-size: 16px; font-weight: 650; color: light-dark(oklch(from var(--tint) 0.42 min(max(c, 0.07), 0.14) h), oklch(from var(--tint) 0.9 min(c * 0.4, 0.05) h)); }
</style>
