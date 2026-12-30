<!-- A number that counts to its new value when it changes. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { still } from "../lib/store.svelte";

  let { value, jump = false, plus = false }: {
    value: number;
    jump?: boolean;
    /** Whether it is something gained, which is written as "+3". */
    plus?: boolean;
  } = $props();
  const MS = 380;
  const write = (number: number) =>
    (plus && number > 0 ? "+" : "") + number.toLocaleString("en");
  let element: HTMLSpanElement;
  let shown = untrack(() => value);

  $effect(() => {
    const to = value;
    const from = shown;
    if (from === to || untrack(() => jump) || still()) {
      shown = to;
      element.textContent = write(to);
      return;
    }
    const start = performance.now();
    let frame = requestAnimationFrame(function step(now) {
      const done = Math.max(0, Math.min(1, (now - start) / MS));
      shown = done === 1 ? to : from + (to - from) * (1 - (1 - done) ** 3);
      element.textContent = write(Math.round(shown));
      if (done < 1) frame = requestAnimationFrame(step);
    });
    return () => cancelAnimationFrame(frame);
  });
</script>

<span bind:this={element}>{untrack(() => write(value))}</span>
