<!--
  A unit on the map, at a whole multiple of its pixels and with both feet on
  the ground. Pictures belong to a class and a character, or to a class alone.
  Without one, such as in Echoes, the character's face stands in, or for a class
  to choose the weapon it uses.
-->
<script lang="ts">
  import type { Unit } from "../lib/engine";
  import { app } from "../lib/store.svelte";
  import Icon from "./Icon.svelte";

  let { unit, as, live = false, scale = 1 }: {
    unit: Unit;
    as?: number;
    live?: boolean;
    scale?: number;
  } = $props();

  const cls = $derived(app.classOf(as ?? unit.class));
  const slug = $derived(cls.slug);
  const picture = $derived(
    app.picture("sprites", `${slug}_${unit.character}`) ??
      app.picture("sprites", `${slug}_${unit.female ? "f" : "m"}`),
  );
  const face = $derived(app.face(unit.character));
  const letter = $derived((live && scale > 2 ? unit.name : cls.name)[0]);
  // A picture that isn't pixel art is as high as the pixel art would be.
  const HIGHEST = 40;
  const size = $derived(
    picture && Math.min(1, HIGHEST / picture.height) * scale,
  );

  /** An animation stands still once it is drawn. */
  function first(canvas: HTMLCanvasElement, src: string) {
    const draw = (from: string) => {
      const image = new Image();
      image.onload = () => {
        canvas.width = image.naturalWidth;
        canvas.height = image.naturalHeight;
        canvas.getContext("2d")?.drawImage(image, 0, 0);
      };
      image.src = from;
    };
    draw(src);
    return { update: draw };
  }
</script>

<span class="sprite" style:--s={scale} aria-hidden="true">
  {#if !picture || !size}<b>{#if as !== undefined}<Icon type={cls.uses[0] ?? "tome"} size={26 * scale} />{:else if face}<img class="face" src={face.src} alt="" draggable="false" />{:else}{letter}{/if}</b>
  {:else if live}<img src={picture.src} width={picture.width * size} height={picture.height * size} alt="" draggable="false" />
  {:else}<canvas use:first={picture.src} style:width="{picture.width * size}px" style:height="{picture.height * size}px"></canvas>{/if}
</span>

<style>
  .sprite { position: relative; display: flex; flex: none; justify-content: center; align-items: flex-end; width: calc(44px * var(--s)); height: calc(40px * var(--s)); padding-bottom: calc(3px * var(--s)); }
  img, canvas { flex: none; max-width: none; image-rendering: pixelated; }
  .face { width: 100%; height: 100%; object-fit: cover; object-position: top; image-rendering: auto; }
  b :global(.icon:not(:has(img))) { background: none; }
  b { display: grid; place-items: center; overflow: hidden; width: calc(26px * var(--s)); height: calc(26px * var(--s)); border-radius: 50%; font-size: calc(11px * var(--s)); font-weight: 650; letter-spacing: -0.03em; line-height: 1; color: light-dark(oklch(from var(--tint) 0.42 min(max(c, 0.07), 0.14) h), oklch(from var(--tint) 0.9 min(c * 0.4, 0.05) h)); background: light-dark(oklch(from var(--tint) 0.88 min(c * 0.4, 0.05) h), oklch(from var(--tint) 0.42 min(c * 0.6, 0.07) h)); }
</style>
