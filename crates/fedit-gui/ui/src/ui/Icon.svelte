<!-- An item, weapon type or skill. Drawn plainly if there is no picture of it. -->
<script lang="ts">
  import Apple from "@lucide/svelte/icons/apple";
  import Axe from "@lucide/svelte/icons/axe";
  import Book from "@lucide/svelte/icons/book";
  import Bow from "@lucide/svelte/icons/bow-arrow";
  import Chevrons from "@lucide/svelte/icons/chevrons-up";
  import Circle from "@lucide/svelte/icons/circle-dot";
  import Coins from "@lucide/svelte/icons/coins";
  import Flask from "@lucide/svelte/icons/flask-conical";
  import Diamond from "@lucide/svelte/icons/diamond";
  import Gem from "@lucide/svelte/icons/gem";
  import Package from "@lucide/svelte/icons/package";
  import Slash from "@lucide/svelte/icons/move-up-right";
  import Gift from "@lucide/svelte/icons/gift";
  import Scroll from "@lucide/svelte/icons/scroll-text";
  import Shield from "@lucide/svelte/icons/shield";
  import Sparkle from "@lucide/svelte/icons/sparkle";
  import Star from "@lucide/svelte/icons/star";
  import Stamp from "@lucide/svelte/icons/stamp";
  import Sword from "@lucide/svelte/icons/sword";
  import Wand from "@lucide/svelte/icons/wand";
  import { app } from "../lib/store.svelte";

  let { item, skill, type, size = 24 }: {
    item?: number;
    skill?: number;
    type?: string;
    size?: number;
  } = $props();

  const LOOKS: Record<string, typeof Axe> = {
    sword: Sword, lance: Slash, axe: Axe, bow: Bow, tome: Book, staff: Wand,
    stone: Gem, stat_booster: Chevrons, seal: Stamp, consumable: Flask,
    valuable: Coins, skill: Sparkle, shuriken: Star, dragonstone: Gem,
    beaststone: Gem, tonic: Flask, scroll: Scroll, shield: Shield, ring: Circle,
    keepsake: Gift, food: Apple, shard: Diamond,
  };
  const kind = $derived(
    skill !== undefined
      ? "skill"
      : (type ?? app.itemOf(item ?? 0).kind),
  );
  const picture = $derived(
    skill !== undefined
      ? app.picture("skills", app.skillOf(skill).slug)
      : type !== undefined
        ? app.picture("items", type)
        : app.picture("items", app.itemOf(item ?? 0).slug) ??
          app.picture("items", kind),
  );
  const Look = $derived(LOOKS[kind] ?? Package);
</script>

<span class={["icon", { round: kind === "skill" }]} style:--px="{size}px" aria-hidden="true">
  {#if picture}
    <img src={picture.src} class={{ pixels: kind !== "skill" }} alt="" draggable="false" />
  {:else}<Look size={size * 0.62} strokeWidth={1.8} />{/if}
</span>

<style>
  .icon { display: grid; place-items: center; flex: none; width: var(--px); height: var(--px); border-radius: 26%; color: var(--mark); }
  .icon:not(:has(img)) { background: color-mix(in oklab, var(--mark) 11%, transparent); }
  .round { border-radius: 50%; }
  img { width: 100%; height: 100%; object-fit: contain; }
  .pixels { image-rendering: pixelated; }
</style>
