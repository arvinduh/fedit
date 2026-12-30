<!-- The playthrough itself, the slots around it, and what they all share. -->
<script lang="ts">
  import Check from "@lucide/svelte/icons/check";
  import type { Paralogue, Shared } from "../lib/engine";
  import { MOST } from "../lib/game";
  import { app } from "../lib/store.svelte";
  import Choice from "./Choice.svelte";
  import Field from "./Field.svelte";

  const now = $derived(app.now.campaign);
  const was = $derived(app.saved.campaign);
  const shared = $derived(app.now.shared);
  const canTime = $derived(app.can("time"));
  const HOUR = 3600;
  const hours = (seconds: number) => Math.floor(seconds / HOUR);
  const minutes = (seconds: number) => Math.floor((seconds % HOUR) / 60);
  const pass = (seconds: number) =>
    app.change((world) => ({ do: "time", to: world.campaign.seconds + seconds }));

  const { game, difficulties, modes, armies } = $derived(app.catalog);
  const about = $derived(
    [now.title, now.route, now.difficultyName, modes[now.mode ?? -1]],
  );
  /** The leads stand for the whole save, the last one in front. */
  const CAST: Record<string, string[]> = {
    awakening: ["chrom", "lucina", "robin"],
    Birthright: ["ryoma", "azura", "corrin"],
    Conquest: ["xander", "azura", "corrin"],
    Revelation: ["xander", "ryoma", "corrin"],
    echoes: ["celica", "alm"],
  };
  const cast = $derived(
    (CAST[now.route ?? ""] ?? CAST[game] ?? []).flatMap((name) => {
      const unit = app.now.units.find(({ character }) => character.startsWith(name));
      return (unit && app.picture("portraits", unit.character)) ?? [];
    }),
  );
  const SHARED: [keyof Shared, string, string][] = [
    ["cleared", "Game cleared", "Opens the Theater and the Gallery"],
    ["lunaticPlus", "Lunatic+ unlocked", "Can be chosen for a new game"],
    ["japanese", "Japanese voices", ""],
  ];
  const share = (key: keyof Shared) =>
    app.change(({ shared }) => shared && { do: "shared", to: { ...shared, [key]: !shared[key] } });

  const stateOf = ({ child, done, open, held }: Paralogue) => {
    const state = done ? "done" : open ? "open" : (held ?? "closed");
    const text = [child, state].filter(Boolean).join(", ");
    return text[0].toUpperCase() + text.slice(1);
  };
</script>

{#snippet choose(label: string, names: string[], at: number, was: number, held: string | null, onset: (to: number) => void)}
  <div class="choice"><span class="quiet">{label}</span><Choice {label} {names} {at} {was} {held} {onset} /></div>
{/snippet}

<div class="page">
  <div class="title">
    <h1>{now.chapter}</h1><p class="quiet">{about.filter(Boolean).join(", ")}</p>
    <div class={["cast", { two: cast.length === 2 }]} aria-hidden="true">{#each cast as { src }, n (src)}<img {src} alt="" style:--n={n} />{/each}</div>
  </div>
  <div class="paper"><div class="scroll">
    {#if app.now.problems.length}
      <section>
        <div class="head"><h2>Problems in this save</h2></div>
        {#each app.now.problems as { subject, detail, fix }, problem (problem)}
          <div class="problem"><p><b>{subject}</b> {detail}</p>{#if fix}<button title={fix} onclick={() => app.change({ do: "fix", problem })}>Fix</button>{/if}</div>
        {/each}
      </section>
    {/if}
    <section>
      <div class="head"><h2>Save slots</h2><span class="quiet path" title={app.folder}>&lrm;{app.folder}</span><button class="end" onclick={() => app.browse()}>Open another folder</button></div>
      <div class="slots">
        {#each app.slots as { file, label, name, chapter, time } (file)}
          <button class="slot" aria-current={file === app.file} onclick={() => file !== app.file && app.leave(() => app.load(`${app.folder}/${file}`))}><b>{label}</b><span class="quiet num">{time}</span><small class="quiet">{[name, chapter].filter(Boolean).join(", ")}</small></button>
        {/each}
      </div>
    </section>
    <section>
      <div class="head"><h2>Playthrough</h2></div>
      <div class="nums" data-group>
        {#each now.purses as { money, name, amount, most }, i (money)}
          <Field id={money} label={name} value={amount} was={was.purses[i]?.amount} max={most} onset={(to) => app.change({ do: "money", money, to })} />
        {/each}
        <div class="time"><Field id="hours" label="Play time" value={hours(now.seconds)} was={hours(was.seconds)} max={MOST.hours} unit="h" off={!canTime} onset={(to) => pass((to - hours(now.seconds)) * HOUR)} /><Field id="minutes" label="" value={minutes(now.seconds)} was={minutes(was.seconds)} max={59} unit="min" off={!canTime} onset={(to) => pass((to - minutes(now.seconds)) * 60)} /></div>
        {#each now.facts as { name, value } (name)}<div class="still"><span class="quiet">{name}</span><b class="num">{value}</b></div>{/each}
      </div>
      {#if armies.length && !now.purses.length}<p class="quiet held">Each army has its own marks until the two join. fedit can’t change those yet.</p>{/if}
      <div class="choices">
        {#if difficulties[now.difficulty]}{@render choose("Difficulty", difficulties, now.difficulty, was.difficulty, now.difficultyHeld, (to) => app.change({ do: "difficulty", to }))}{/if}
        {#if now.mode !== null}{@render choose("Mode", modes, now.mode, was.mode ?? now.mode, now.modeHeld, (to) => app.change({ do: "mode", to }))}{/if}
      </div>
      {#each [now.difficultyHeld, now.modeHeld].filter(Boolean) as held (held)}<p class="quiet held">{held}</p>{/each}
    </section>
    {#if now.paralogues.length}<section>
      <div class="head"><h2>Paralogues</h2>{#if now.paraloguesHeld}<span class="quiet">{now.paraloguesHeld}</span>{/if}</div>
      <div class="para">
        {#each now.paralogues as paralogue, i (paralogue.number)}
          {@const { number, title, open, done, held } = paralogue}
          <button class={["p", { on: open || done, fresh: open !== was.paralogues[i].open }]} disabled={done || !!held || !!now.paraloguesHeld} aria-pressed={open || done} onclick={() => app.change({ do: "paralogue", number, open: !open })}>
            <b class="num">{number}</b><span>{title}<small class="quiet">{stateOf(paralogue)}</small></span>
            {#if done}<Check size={15} strokeWidth={2.5} />{/if}
          </button>
        {/each}
      </div>
    </section>{/if}
    {#if now.cleared.length}
      <section>
        <div class="head"><h2>Chapters won</h2></div>
        <div class="won">{#each now.cleared as { name, value }, i (i)}<div>{name}<span class="quiet num">{value}</span></div>{/each}</div>
      </section>
    {/if}
    {#if shared}
      <section>
        <div class="head"><h2>Shared by every save slot</h2></div>
        <div class="shared">
          {#each SHARED as [key, label, note] (key)}
            <button class={{ fresh: shared[key] !== app.saved.shared?.[key] }} role="switch" aria-checked={shared[key]} onclick={() => share(key)}><span>{label}{#if note}<small class="quiet">{note}</small>{/if}</span><i></i></button>
          {/each}
        </div>
      </section>
    {/if}
    <section>
      <div class="head"><h2>The game’s pictures</h2><span class="quiet path">{#if app.pictures}&lrm;{app.pictures} added{/if}</span><button class="end" onclick={() => app.addArt()}>Add a folder</button></div>
      {#if !app.pictures}<p class="quiet">fedit doesn’t come with any. It uses the sprites, portraits and icons in a folder you add.</p>{/if}
    </section>
  </div></div>
</div>

<style>
  .page { height: 100%; display: grid; grid-template-columns: clamp(330px, 34vw, 500px) minmax(0, 1fr); grid-template-rows: minmax(0, 1fr); background: radial-gradient(28% 48% at 17% 54%, var(--glow), transparent), linear-gradient(transparent 45%, var(--deep)); }
  .title { position: relative; overflow: clip; padding: 76px 28px 0 32px; }
  .title > * { position: relative; z-index: 1; } .title .cast { z-index: 0; } .title p { margin-top: 10px; font-size: 16px; font-weight: 550; }
  .title .cast { position: absolute; inset: auto 0 0; height: 62%; }
  .cast img { position: absolute; bottom: 0; height: 88%; left: 50%; animation: join 0.7s var(--out) calc(var(--n) * 70ms) backwards; }
  .cast img:nth-child(1) { transform: translateX(-98%); } .cast img:nth-child(2) { height: 80%; transform: translateX(-6%); } .cast img:nth-child(3) { height: 86%; transform: translateX(-64%); filter: drop-shadow(0 0 22px var(--shade)); }
  .two img:nth-child(1) { transform: translateX(-88%); } .two img:nth-child(2) { height: 86%; transform: translateX(-22%); filter: drop-shadow(0 0 22px var(--shade)); }
  @keyframes join { from { opacity: 0; translate: 0 40px; } } h1 { font-size: clamp(44px, 4.6vw, 64px); white-space: nowrap; animation: rise 0.45s var(--out); }
  .paper { margin: 10px 10px 10px 0; border-radius: 20px; background: var(--paper); box-shadow: var(--lift); overflow: clip; animation: rise 0.45s var(--out); }
  .scroll { height: 100%; overflow-y: auto; scrollbar-width: none; padding: 30px 40px 80px; }
  section { max-width: 860px; margin: 0 auto 40px; }
  .head { min-height: 22px; margin-bottom: 14px; }
  .nums { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 24px 32px; }
  .time { display: flex; gap: 14px; }
  .still span { display: block; line-height: 19px; } .still b { font-size: 30px; line-height: 1.2; font-weight: 600; letter-spacing: -0.035em; }
  .won { display: grid; grid-template-columns: repeat(auto-fill, minmax(215px, 1fr)); gap: 0 32px; }
  .won div { display: flex; justify-content: space-between; align-items: center; height: 32px; border-bottom: 1px solid var(--line); }
  .choices { display: flex; flex-wrap: wrap; gap: 24px 32px; margin-top: 18px; }
  .choice .quiet { display: block; margin-bottom: 6px; }
  .para { display: grid; grid-template-columns: repeat(auto-fill, minmax(215px, 1fr)); gap: 4px 12px; margin: 0 -10px; }
  .p { display: flex; align-items: center; gap: 10px; height: 48px; padding: 0 10px; border-radius: 10px; transition: background 0.14s; }
  .p:hover:not(:disabled) { background: var(--well); } .p:disabled { cursor: default; }
  .p b { width: 24px; font-size: 19px; font-weight: 600; letter-spacing: -0.03em; color: var(--ink-2); }
  .p.on b, .p.on :global(svg) { color: var(--mark); } .p:disabled b { opacity: 0.45; } .p :global(svg) { margin-left: auto; flex: none; color: var(--ink-2); }
  .p span { line-height: 1.25; } small { display: block; font-size: 12px; font-weight: 400; }
  .shared { display: grid; max-width: 460px; }
  .shared button { display: flex; align-items: center; justify-content: space-between; min-height: 50px; line-height: 1.3; }
  .shared i { position: relative; width: 40px; height: 24px; flex: none; border-radius: 99px; background: var(--line); transition: background 0.25s; }
  .shared i::after { content: ""; position: absolute; inset: 2px auto 2px 2px; width: 20px; border-radius: 50%; background: #fff; box-shadow: 0 1px 3px rgb(0 0 0 / 0.25); transition: transform 0.42s var(--spring); }
  .shared [aria-checked="true"] i { background: var(--mark); } .shared [aria-checked="true"] i::after { transform: translateX(16px); }
  .shared .fresh > span { color: var(--mark); } .p.fresh > span { color: var(--mark); }
  @media (max-width: 859px) {
    .page { display: flex; flex-direction: column; } .title { padding: 60px 20px 18px; height: 236px; flex: none; } .title .cast { inset: auto -34px 0 40%; height: 164px; } h1 { font-size: 40px; } .title p { max-width: 46%; }
    .paper { flex: 1; min-height: 0; margin: 0; border-radius: 22px 22px 0 0; } .scroll { padding: 24px 20px 110px; }
    .nums { grid-template-columns: 1fr 1fr; gap: 20px 18px; } .para { grid-template-columns: 1fr; gap: 2px; } .choice { width: 100%; }
  }
  .slots { display: grid; grid-template-columns: repeat(auto-fill, minmax(215px, 1fr)); gap: 4px 12px; margin: 0 -12px; }
  .slot { position: relative; padding: 9px 12px; border-radius: 12px; line-height: 1.35; transition: background 0.14s; }
  .slot:hover { background: var(--well); } .slot[aria-current="true"] { background: var(--well); }
  .slot b { font-weight: 600; } .slot[aria-current="true"] b { color: var(--mark); }
  .slot .num { float: right; }
  .end { margin-left: auto; } .head { display: flex; align-items: baseline; gap: 18px; }
  .path { flex: 1; text-align: right; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; direction: rtl; }
  .head button { color: var(--mark); font-weight: 550; white-space: nowrap; }
  .problem { display: flex; align-items: center; gap: 16px; min-height: 46px; line-height: 1.35; } .problem p { flex: 1; } .problem b { font-weight: 600; }
  .problem button { color: var(--mark); font-weight: 550; } .held { margin-top: 10px; }
  .p:disabled.on b { opacity: 1; }
</style>
