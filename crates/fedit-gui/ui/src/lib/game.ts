/** Names and formulas of the games. Their rules are the engine's. */
import type {
  Bond, Carried, Forge, Item, Paralogue, Store, Unit, World,
} from "./engine";

/** A number on a unit: level, experience, or a stat by index. */
export type Key = "level" | "exp" | number;

/** Ranks of a support. S is a marriage, and some friends reach A+ instead. */
export const SUPPORTS = ["C", "B", "A", "S"];
export const FRIENDS = ["C", "B", "A", "A+"];
export const A = 3;
export const S = 4;

/** Kinds of item, in the order of a list: what one is called, and what many are. */
export const KINDS: Record<string, [one: string, many: string]> = {
  sword: ["Sword", "Swords"],
  lance: ["Lance", "Lances"],
  axe: ["Axe", "Axes"],
  shuriken: ["Hidden weapon", "Hidden weapons"],
  bow: ["Bow", "Bows"],
  tome: ["Tome", "Tomes"],
  staff: ["Staff", "Staves"],
  stone: ["Stone", "Stones"],
  dragonstone: ["Dragonstone", "Dragonstones"],
  beaststone: ["Beaststone", "Beaststones"],
  shield: ["Shield", "Shields"],
  ring: ["Ring", "Rings"],
  keepsake: ["Keepsake", "Keepsakes"],
  stat_booster: ["Stat booster", "Stat boosters"],
  seal: ["Seal", "Seals"],
  scroll: ["Skill scroll", "Skill scrolls"],
  consumable: ["Supply", "Supplies"],
  tonic: ["Tonic", "Tonics"],
  food: ["Food", "Food"],
  shard: ["Shard", "Shards"],
  valuable: ["Gold bar", "Gold bars"],
  unknown: ["Item", "Other items"],
};

/** The most a screen offers. The engine has the last word. */
export const MOST = {
  hours: 999,
  uses: 99,
  boots: 20,
  battles: 9999,
  forged: 150,
  name: 12,
};

export const clamp = (value: number, low: number, high: number) =>
  Math.max(low, Math.min(high, value));
/** Text as someone would type it in a search. */
export const plain = (text: string) =>
  text.toLowerCase().replace(/['’.]/g, "").trim();

export const valueOf = (unit: Unit, key: Key) =>
  typeof key === "number" ? unit.stats[key] : unit[key];
/** What the game counts: points above a class's cap wait for a better class. */
export const counted = (unit: Unit, stat: number) =>
  Math.min(unit.stats[stat], unit.caps[stat] ?? Infinity);
export const lowOf = (unit: Unit, key: Key) =>
  typeof key === "number" ? unit.lows[key] : key === "level" ? 1 : 0;
/** The highest a number should be, or nothing if the engine doesn't know. */
export const capOf = (unit: Unit, key: Key): number | undefined =>
  typeof key === "number"
    ? unit.caps[key]
    : key === "level"
      ? unit.maxLevel
      : unit.maxExp;
export const canMax = (unit: Unit) =>
  !unit.locked && unit.stats.some((value, i) => value < unit.caps[i]);

/** The forge shop: five steps for each number, eight in all. */
export type Part = "might" | "hit" | "crit";
export const PARTS: [Part, string][] = [
  ["might", "Might"], ["hit", "Hit"], ["crit", "Crit"],
];
export const STEP: Record<Part, number> = { might: 1, hit: 5, crit: 3 };
export const MOST_STEPS = { part: 5, all: 8 };
export const PLAIN: Forge = { name: "", might: 0, hit: 0, crit: 0, level: 0 };
export const steps = (forge: Forge | null | undefined, part: Part) =>
  Math.max(0, Math.floor((forge?.[part] ?? 0) / STEP[part]));
export const allSteps = (forge: Forge | null) =>
  steps(forge, "might") + steps(forge, "hit") + steps(forge, "crit");
/** Whether an item is a weapon or a staff, which only some classes can use. */
export const isArm = ({ weapon, kind }: Item) => weapon || kind === "staff";
export const partOf = (item: Item, forge: Forge | null, part: Part) =>
  (item.power?.[part] ?? 0) + (forge?.[part] ?? 0);

const MAGIC = ["Levin Sword", "Bolt Axe", "Shockstick"];
/** Attack and hit from the weapon rank, from E to A. */
const BONUS: Record<string, [attack: number, hit: number][]> = {
  sword: [[0, 0], [0, 0], [1, 0], [2, 0], [3, 0]],
  axe: [[0, 0], [0, 0], [0, 5], [0, 10], [1, 10]],
  other: [[0, 0], [0, 0], [1, 0], [1, 5], [2, 5]],
};
export interface Fight { attack: number; hit: number; crit: number; avoid: number }
/** What an Awakening unit does in battle with a weapon, before supports and
    skills. `rank` is from 0 for E. */
export function fight(
  unit: Unit,
  item: Item,
  forge: Forge | null,
  rank: number | undefined,
): Fight {
  const [, strength, magic, skill, speed, luck] = unit.stats.map((_, i) =>
    counted(unit, i),
  );
  const [attack, hit] =
    rank === undefined ? [0, 0] : (BONUS[item.kind] ?? BONUS.other)[rank];
  const isMagic = item.kind === "tome" || MAGIC.includes(item.name);
  return {
    attack: (isMagic ? magic : strength) + partOf(item, forge, "might") + attack,
    hit: partOf(item, forge, "hit") + Math.floor((skill * 3 + luck) / 2) + hit,
    crit: partOf(item, forge, "crit") + Math.floor(skill / 2),
    avoid: Math.floor((speed * 3 + luck) / 2),
  };
}

/** The supports of one unit, seen from their side. Rank A+ is a step after A. */
export const bondsOf = (world: World, unit: number) =>
  world.bonds
    .filter((bond) => bond.a === unit || bond.b === unit)
    .map((bond) => {
      const { a, b, rank, top, limit, limited, plus, child, held } = bond;
      const isMine = plus?.[a === unit ? 0 : 1];
      return {
        other: a === unit ? b : a,
        isFriend: plus !== null,
        names: plus ? FRIENDS : SUPPORTS,
        step: isMine ? A + 1 : rank,
        steps: plus ? A + 1 : top,
        limit: plus ? A + 1 : limit,
        isMarried: rank === S,
        child,
        held,
        why: held ?? limited ?? undefined,
      };
    });
export type Side = ReturnType<typeof bondsOf>[number];
/** Finds the supports that differ, without a marriage that a new one ended. */
function changedBonds(now: Bond[], was: Bond[]) {
  const old = new Map(was.map((bond) => [`${bond.a}-${bond.b}`, bond]));
  const before = ({ a, b }: Bond) => old.get(`${a}-${b}`);
  const wed = now.filter((bond) => bond.rank === S && before(bond)?.rank !== S);
  const isLeft = ({ a, b }: Bond) =>
    wed.some((pair) => [a, b].some((unit) => unit === pair.a || unit === pair.b));
  return now.filter((bond) => {
    const [is, had] = [bond, before(bond)];
    const hasEnded = had?.rank === S && is.rank === A && isLeft(bond);
    return !hasEnded && !equal([is.rank, is.plus], [had?.rank, had?.plus]);
  });
}
/** Finds the paralogues that someone opened or closed. The others follow from a
    marriage: what they wait for has changed. */
const changedParalogues = (now: Paralogue[], was: Paralogue[]) =>
  now.filter(({ open, held }, i) => open !== was[i].open && !(open ? was[i].held : held));

const equal = (a: unknown, b: unknown) =>
  a === b || JSON.stringify(a) === JSON.stringify(b);
const differ = (a: readonly unknown[], b: readonly unknown[]) =>
  Array.from({ length: Math.max(a.length, b.length) }).filter(
    (_, i) => !equal(a[i], b[i]),
  ).length;
const values = (of: object | null) => Object.values(of ?? {});

/**
 * Finds what each item was in the file. Items can move, so what is still the
 * same comes first, then what is still of the same kind.
 */
export function origins(now: Carried[], was: Carried[]) {
  const left: (Carried | null)[] = [...was];
  const take = (is: (old: Carried) => boolean) => {
    const at = left.findIndex((old) => old && is(old));
    return at < 0 ? undefined : left.splice(at, 1, null)[0]!;
  };
  const same = now.map((held) => take((old) => equal(old, held)));
  return now.map((held, i) => same[i] ?? take((old) => old.item === held.item));
}

/** Counts what a person changed on one unit, not what followed from it. */
export function changesOf(now: Unit, was: Unit): number {
  if (now === was) return 0;
  const gained = (unit: Unit) =>
    unit.stats.map((value, i) => value - unit.lows[i]);
  const weapon = (unit: Unit) =>
    unit.equipped === null ? null : unit.items[unit.equipped]?.item;
  const old = origins(now.items, was.items);
  const newItems =
    now.items.filter((held, i) => !equal(held, old[i])).length +
    Math.max(0, was.items.length - now.items.length);
  // A weapon that came or went takes what is equipped with it.
  const has = (unit: Unit, item?: number | null) =>
    item === null || unit.items.some((held) => held.item === item);
  const hasSwitched =
    weapon(now) !== weapon(was) && has(was, weapon(now)) && has(now, weapon(was));
  const hasNewClass = now.class !== was.class;
  // At the highest level of the new class there is no EXP to keep.
  const hasLostExp = hasNewClass && now.exp === now.maxExp;
  const plainOnes = (unit: Unit) => [
    unit.class, hasLostExp || unit.exp, unit.movement?.boots, unit.battles, unit.victories,
  ];
  return (
    differ(plainOnes(now), plainOnes(was)) +
    (hasNewClass || now.level === was.level ? 0 : 1) +
    differ(gained(now), gained(was)) +
    differ(now.ranks, was.ranks) +
    newItems +
    (hasNewClass || !hasSwitched ? 0 : 1) +
    differ(now.skills, was.skills) +
    (equal(now.learned, was.learned) ? 0 : 1)
  );
}

/** Counts what a person changed in the save. */
export function changes(now: World, was: World): number {
  // By item, because forging one of several makes a row of its own.
  const inStore = (store?: Store) => {
    const rows = new Map<number, string[]>();
    for (const { item, key, uses, count } of store?.items ?? []) {
      rows.set(item, [...(rows.get(item) ?? []), `${key} ${uses} ${count}`].sort());
    }
    return rows;
  };
  const forged = (world: World) =>
    new Map(
      world.forged
        .filter((weapon) => weapon.uses)
        .map(({ position, uses, forge }) => [position, { uses, forge }]),
    );
  const inMaps = <K, V>(a: Map<K, V>, b: Map<K, V>) =>
    [...new Set([...a.keys(), ...b.keys()])].filter(
      (key) => !equal(a.get(key), b.get(key)),
    ).length;
  const campaign = ({ campaign: c }: World) => [
    c.seconds, c.difficulty, c.mode,
    ...c.purses.map((purse) => purse.amount),
  ];
  return (
    now.units.reduce((n, unit, i) => n + changesOf(unit, was.units[i]), 0) +
    changedBonds(now.bonds, was.bonds).length +
    changedParalogues(now.campaign.paralogues, was.campaign.paralogues).length +
    now.stores.reduce(
      (n, store, i) => n + inMaps(inStore(store), inStore(was.stores[i])),
      0,
    ) +
    inMaps(forged(now), forged(was)) +
    differ(campaign(now), campaign(was)) +
    differ(values(now.avatar), values(was.avatar)) +
    differ(values(now.shared), values(was.shared))
  );
}

/**
 * Keeps every part of the old value that the new one repeats, so that only
 * what changed is drawn again.
 */
export function share<T>(old: T, next: T): T {
  if (
    !old || !next || typeof old !== "object" || typeof next !== "object" ||
    Array.isArray(old) !== Array.isArray(next)
  ) {
    return next;
  }
  let same = Object.keys(old).length === Object.keys(next).length;
  for (const key of Object.keys(next) as (keyof T)[]) {
    next[key] = share(old[key], next[key]);
    same &&= next[key] === old[key];
  }
  return same ? old : next;
}
