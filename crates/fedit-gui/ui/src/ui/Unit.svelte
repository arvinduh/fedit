<!--
  One unit. The character has the room, with who they are at a glance; the paper
  beside them has what they can do, what they carry, know, and who they love.
-->
<script lang="ts">
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import { canMax, MOST, type Key } from "../lib/game";
  import { app } from "../lib/store.svelte";
  import Bonds from "./Bonds.svelte";
  import Field from "./Field.svelte";
  import Gear from "./Gear.svelte";
  import Looks from "./Looks.svelte";
  import Pick from "./Pick.svelte";
  import Skills from "./Skills.svelte";
  import Sprite from "./Sprite.svelte";

  const x = $derived(app.sel);
  /** The unit as shown, as it is, and as it is in the file. */
  const unit = $derived(app.shown);
  const now = $derived(app.unit);
  const was = $derived(app.before);
  const isTrial = $derived(app.trial !== null);
  const off = $derived(now.locked);
  const portrait = $derived(app.picture("portraits", unit.character));
  const avatar = $derived(app.now.avatar?.unit === x ? app.now.avatar : null);
  const className = $derived(app.classOf(unit.class).name);
  const isPicking = $derived(app.pick?.kind === "class");
  /** What hits and moves, then what keeps the unit alive. */
  const ORDERS = {
    awakening: [1, 2, 3, 4, 0, 5, 6, 7],
    fates: [1, 2, 3, 4, 0, 5, 6, 7],
    echoes: [1, 2, 3, 7, 0, 4, 5, 6],
  };
  const { game, stats, totals } = $derived(app.catalog);
  const canStats = $derived(app.can("stats"));
  const isRaised = $derived(now.stats.some((points, i) => points > was.stats[i]));
  const canBattles = $derived(app.can("battles"));
  const statue = (points: number) => (points ? `+${points} from statues` : "");
  const LONG = 8;
  const set = (key: Key) => (to: number) => void app.set([x], key, to);

  /** The sprite flashes the way it does in the game when the class changes. */
  let last = { x: -1, class: -1 };
  function hasTurned() {
    const has = last.x === x && last.class !== unit.class;
    last = { x, class: unit.class };
    return has;
  }

  let paper: HTMLElement | undefined = $state();
  $effect(() => {
    void x;
    paper?.scrollTo({ top: 0 });
  });
  $effect(() => {
    if (isPicking) paper?.scrollTo({ top: 0, behavior: "smooth" });
  });
</script>

<article class={{ picking: app.pick }}>
  <div class="stage">
    <div class="who" data-group>
      {#key x}<div class="name"><h1 class={{ long: unit.name.length > LONG }}>{unit.name}</h1></div>{/key}
      {#if unit.note}<p class="quiet">{unit.note}</p>{/if}
      <div class="line">
        <button class={["class", { fresh: unit.class !== was.class }]} disabled={off || !app.can("class")} aria-expanded={isPicking} aria-label="Class: {className}" onclick={() => (isPicking ? app.close() : app.choose({ kind: "class" }))}>
          {#key `${x}:${unit.class}`}<span class={["stand", { turned: hasTurned() }]} data-walker={x}><Sprite {unit} live scale={2} /></span>{/key}
          <span>{className}{#if !off && app.can("class")}<ChevronDown size={15} strokeWidth={2.2} />{/if}</span>
        </button>
        <div class="level">
          <svg viewBox="0 0 64 64" aria-hidden="true"><circle cx="32" cy="32" r="29" /><circle class="xp" cx="32" cy="32" r="29" pathLength="100" stroke-dasharray="{unit.exp} 100" /></svg>
          {#key x}<Field id="{x}:level" label="Level" bare value={unit.level} was={was.level} min={1} max={unit.maxLevel} jump={isTrial} {off} onset={set("level")} />{/key}
        </div>
      </div>
      <div class="xpn">{#key x}<Field id="{x}:exp" label="Exp" bare value={unit.exp} was={was.exp} max={unit.maxExp} unit="exp" {off} onset={set("exp")} />{/key}</div>
    </div>
    {#key x}
      <div class="hero" style:--way={app.way} style:--up={app.way ? "0px" : "48px"} style:--ratio={portrait ? portrait.width / portrait.height : 1}>
        {#if portrait}<img src={portrait.src} alt={unit.name} draggable="false" />{:else}<span class="letter" aria-hidden="true">{unit.name[0]}</span>{/if}
      </div>
    {/key}
  </div>

  <div class="paper">
    <div class="scroll" bind:this={paper} inert={app.pick !== null && !isPicking}>
      <section>
        {#if off}<p class="quiet locked">{now.name} is on the battle map, where fedit can’t change units yet.</p>{/if}
        <div class="head"><h2>{totals ? "Stats" : "Points gained"}</h2>{#if !totals}<span class="quiet hint">{isRaised ? "fedit can’t tell if this is more than the class allows." : "A save holds only these, not the totals the game shows."}</span>{/if}{#if canMax(now) && !isTrial}<button class="quiet end" onclick={() => app.change({ do: "maxStats", units: [x], stat: null })}>Max all</button>{/if}</div>
        <div class="stats" data-group>
          {#each ORDERS[game] as stat (stat)}
            {#key x}<Field id="{x}:{stat}" label={stats[stat].name} value={unit.stats[stat]} was={(isTrial ? now : was).stats[stat]} cap={unit.caps[stat]} min={unit.lows[stat]} max={app.catalog.statLimit} spare plus={!totals} unit={statue(unit.statues[stat])} jump={isTrial} off={off || !canStats} onset={set(stat)} />{/key}
          {/each}
        </div>
      </section>
      {#key x}
        <div class="rest">
          <Gear /><Skills /><Bonds />
          {#if avatar && app.catalog.looks}<Looks {avatar} looks={app.catalog.looks} />{/if}
          <section>
            <div class="head"><h2>On the field</h2></div>
            <div class="stats small" data-group>
              {#if now.movement}<Field id="{x}:boots" label="Boots" value={now.movement.boots} was={was.movement?.boots} max={app.catalog.boots} unit={unit.movement?.tiles ? `moves ${unit.movement.tiles}` : ""} {off} onset={(to) => app.change({ do: "boots", unit: x, to })} />{/if}
              {#if unit.hp !== null}<Field id="{x}:hp" label="HP now" value={unit.hp} was={was.hp ?? 0} jump={isTrial} off onset={() => {}} />{/if}
              <Field id="{x}:battles" label="Battles" value={now.battles} was={was.battles} max={MOST.battles} off={off || !canBattles} onset={(to) => app.change({ do: "battles", unit: x, to })} />
              <Field id="{x}:victories" label="Wins" value={now.victories} was={was.victories} max={MOST.battles} off={off || !canBattles} onset={(to) => app.change({ do: "victories", unit: x, to })} />
              {#if unit.falls !== null}<Field id="{x}:falls" label="Falls" value={unit.falls} was={was.falls ?? 0} off onset={() => {}} />{/if}
            </div>
          </section>
        </div>
      {/key}
    </div>
    {#if app.pick}{#key app.pick}<Pick pick={app.pick} />{/key}{/if}
  </div>
</article>

<style>
  article { height: 100%; display: grid; grid-template-columns: clamp(330px, 34vw, 500px) minmax(0, 1fr); grid-template-rows: minmax(0, 1fr); background: radial-gradient(28% 48% at 17% 52%, var(--glow), transparent), linear-gradient(transparent 45%, var(--deep)); }
  .stage { position: relative; overflow: clip; }
  .who { position: relative; z-index: 2; padding: 76px 28px 0 32px; }
  .name { animation: slide 0.5s var(--out); }
  h1 { font-size: clamp(44px, 4.6vw, 64px); margin-left: -0.05em; white-space: nowrap; }
  h1.long { font-size: clamp(38px, 4vw, 56px); }
  .line { display: flex; align-items: center; justify-content: space-between; margin-top: 2px; }
  .class { display: flex; align-items: center; gap: 0; margin-left: -20px; font-size: 16px; font-weight: 550; letter-spacing: -0.015em; }
  .class > span:last-child { display: flex; align-items: center; gap: 4px; }
  .class :global(svg) { color: var(--ink-2); transition: transform 0.35s var(--spring); margin-top: 1px; }
  .class:hover:not(:disabled) :global(svg) { transform: translateY(2px); }
  .class[aria-expanded="true"] :global(svg) { transform: rotate(180deg); }
  .class.fresh { color: var(--mark); }
  .stand { display: block; margin: -14px -8px -2px 0; }
  .turned { animation: change 0.5s var(--ease); }
  @keyframes change { 0% { filter: brightness(0) invert(1); transform: scale(0.86); } 45% { filter: brightness(0) invert(1); transform: scale(1.12); } }
  .level { position: relative; flex: none; display: grid; place-items: center; width: 60px; height: 60px; --size: 25px; }
  .level svg { position: absolute; inset: 0; transform: rotate(-90deg); fill: none; stroke-width: 3; stroke: color-mix(in oklab, var(--mark) 16%, transparent); }
  .xp { stroke: var(--mark); stroke-linecap: round; transition: stroke-dasharray 0.7s var(--spring); }
  .level :global(.f), .xpn :global(.f) { --hover: transparent; }
  .level :global(.f:hover b), .xpn :global(.f:hover b) { color: var(--mark); }
  .level :global(.hit::before) { inset: -16px; border-radius: 50%; }
  .xpn { --size: 13px; position: absolute; right: 28px; width: 60px; margin-top: 3px; display: flex; justify-content: center; }
  .xpn :global(b), .xpn :global(input) { letter-spacing: 0; font-weight: 500; color: var(--ink-2); }
  .xpn :global(.unit) { margin-left: 3px; }
  .hero { position: absolute; z-index: 1; inset: auto 0 0; height: min(calc(100% - 214px), calc(clamp(330px, 34vw, 500px) * 1.2 / var(--ratio))); display: flex; justify-content: center; animation: enter 0.6s var(--out); }
  /* Without a portrait, the first letter of the name has the room. */
  .letter { position: absolute; bottom: -0.2em; font-size: min(70vh, 34vw); font-weight: 700; line-height: 1; color: light-dark(oklch(from var(--tint) 0.8 min(c * 0.6, 0.08) h), oklch(from var(--tint) 0.36 min(c * 0.7, 0.09) h)); mask-image: linear-gradient(#000 40%, transparent 92%); }
  .hero img { height: 100%; width: auto; max-width: none; mask-image: linear-gradient(transparent, #000 5%, #000 82%, rgb(0 0 0 / 0.86)); }
  @keyframes enter { from { opacity: 0; transform: translate(calc(var(--way) * 70px), var(--up)); } }
  @keyframes slide { from { opacity: 0; transform: translateX(calc(var(--way, 0) * 24px)); } }

  .paper { position: relative; margin: 10px 10px 10px 0; border-radius: 20px; background: var(--paper); box-shadow: var(--lift); overflow: clip; z-index: 3; animation: rise 0.45s var(--out); }
  .scroll { height: 100%; overflow-y: auto; overscroll-behavior: contain; scrollbar-width: none; padding: 30px 40px 40px; }
  .scroll > section, .rest { max-width: 860px; margin-inline: auto; }
  .rest { display: grid; gap: 40px; margin-top: 40px; }
  article :global(.head) { display: flex; align-items: center; min-height: 22px; margin-bottom: 14px; }
  article :global(.head h2) { flex: none; }
  article :global(.end) { margin-left: auto; }
  article :global(.five) { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: 14px 18px; }
  article :global(.chip) { position: relative; height: 28px; padding: 0 9px; border-radius: 8px; font-size: 13px; color: var(--ink-2); transition: background 0.14s, color 0.14s, transform 0.35s var(--spring); }
  article :global(.chip:hover) { background: color-mix(in oklab, var(--mark) 12%, transparent); color: var(--ink); }
  article :global(.chip:active) { transform: scale(0.94); }
  .stats { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 24px 32px; }
  .small { --size: 22px; }
  .locked { margin: 0 auto 22px; }
  .hint { margin-left: 12px; }
  .class:disabled { cursor: default; }

  @media (max-width: 1140px) { article :global(.five) { grid-template-columns: repeat(auto-fill, minmax(136px, 1fr)); } .scroll { padding-inline: 28px; } .stats { column-gap: 22px; } }
  @media (max-width: 859px) {
    article { display: block; position: absolute; inset: 58px 0 0; height: auto; background: radial-gradient(60% 200px at 74% 130px, var(--glow), transparent), linear-gradient(transparent, var(--deep) 270px); overflow-y: auto; overscroll-behavior: contain; scrollbar-width: none; }
    .stage { position: sticky; top: 0; height: 262px; }
    .who { padding: 4px 20px 0; }
    h1, h1.long { font-size: 40px; }
    .line { justify-content: flex-start; margin-top: 4px; }
    .class { order: 2; margin-left: 0; flex-direction: column; align-items: flex-start; gap: 0; }
    .line { flex-direction: column; align-items: flex-start; gap: 10px; }
    .stand { margin: -10px 0 0 -20px; }
    .level { order: 3; }
    .xpn { left: 90px; right: auto; margin-top: -40px; justify-content: flex-start; }
    .hero { inset: auto -34px 0 auto; height: 256px; width: 270px; } .letter { font-size: 260px; }
    .paper { margin: -18px 0 0; min-height: calc(100% - 244px); border-radius: 22px 22px 0 0; overflow: visible; }
    .scroll { height: auto; overflow: visible; padding: 24px 20px 110px; }
    .stats { gap: 20px 18px; --size: 25px; } .stats :global(.unit) { width: min-content; white-space: normal; font-size: 12px; line-height: 1.15; }
    .small { --size: 20px; }
    .rest { gap: 34px; margin-top: 34px; }
    article :global(.five) { grid-template-columns: 1fr 1fr; gap: 18px 20px; }
    article :global(.chip) { height: 34px; padding: 0 10px; margin-top: -4px; background: color-mix(in oklab, var(--mark) 8%, transparent); }
  }
</style>
