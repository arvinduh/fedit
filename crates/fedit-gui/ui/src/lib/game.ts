/** Names and formulas of the game. Its rules are the engine's. */
import type { Bond, Forge, Item, Unit, World } from "./engine";

export const STATS = [
  "HP", "Strength", "Magic", "Skill", "Speed", "Luck", "Defense", "Resistance",
];
export const SHORT = ["HP", "Str", "Mag", "Skl", "Spd", "Lck", "Def", "Res"];
/** A number on a unit: level, experience, or a stat by index. */
export type Key = "level" | "exp" | number;
export const keyName = (key: Key) =>
  key === "level" ? "Level" : key === "exp" ? "Exp" : STATS[key];

/** Kinds of weapon that have a rank, in the engine's order. */
export const RANKED = ["sword", "lance", "axe", "bow", "tome", "staff"];
export const LETTERS = ["E", "D", "C", "B", "A"];
export const SUPPORTS = ["C", "B", "A", "S"];
/** Marriage. */
export const S = 4;

/** Kinds of item: what one is called, and what many are. */
export const KINDS: Record<string, [one: string, many: string]> = {
  sword: ["Sword", "Swords"],
  lance: ["Lance", "Lances"],
  axe: ["Axe", "Axes"],
  bow: ["Bow", "Bows"],
  tome: ["Tome", "Tomes"],
  staff: ["Staff", "Staves"],
  stone: ["Stone", "Stones"],
  stat_booster: ["Stat booster", "Stat boosters"],
  seal: ["Seal", "Seals"],
  consumable: ["Supply", "Supplies"],
  valuable: ["Gold bar", "Gold bars"],
  unknown: ["Item", "Other items"],
};

/** The most a screen offers. The engine has the last word. */
export const MOST = {
  gold: 999_999,
  renown: 999_999,
  hours: 999,
  uses: 99,
  stored: 4095,
  boots: 20,
  forged: 150,
  carried: 5,
  skills: 5,
  name: 12,
  weaponName: 18,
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
  Math.min(unit.stats[stat], unit.caps[stat]);
export const lowOf = (unit: Unit, key: Key) =>
  typeof key === "number" ? unit.lows[key] : key === "level" ? 1 : 0;
export const highOf = (unit: Unit, key: Key) =>
  typeof key === "number"
    ? unit.caps[key]
    : key === "level"
      ? unit.maxLevel
      : 99;
export const canMax = (unit: Unit) =>
  !unit.locked && unit.stats.some((value, i) => value < unit.caps[i]);

/** The forge shop: five steps for each number, eight in all. */
export type Part = "might" | "hit" | "crit";
export const PARTS: [Part, string][] = [
  ["might", "Might"], ["hit", "Hit"], ["crit", "Crit"],
];
export const STEP: Record<Part, number> = { might: 1, hit: 5, crit: 3 };
export const MOST_STEPS = { part: 5, all: 8 };
export const PLAIN: Forge = { name: "", might: 0, hit: 0, crit: 0 };
export const steps = (forge: Forge | null | undefined, part: Part) =>
  Math.max(0, Math.floor((forge?.[part] ?? 0) / STEP[part]));
export const allSteps = (forge: Forge | null) =>
  steps(forge, "might") + steps(forge, "hit") + steps(forge, "crit");
export const partOf = (item: Item, forge: Forge | null, part: Part) =>
  item[part] + (forge?.[part] ?? 0);

const MAGIC = ["Levin Sword", "Bolt Axe", "Shockstick"];
/** Attack and hit from the weapon rank, from E to A. */
const BONUS: Record<string, [attack: number, hit: number][]> = {
  sword: [[0, 0], [0, 0], [1, 0], [2, 0], [3, 0]],
  axe: [[0, 0], [0, 0], [0, 5], [0, 10], [1, 10]],
  other: [[0, 0], [0, 0], [1, 0], [1, 5], [2, 5]],
};
export interface Fight { attack: number; hit: number; crit: number; avoid: number }
/** What a unit does in battle with a weapon, before supports and skills. */
export function fight(unit: Unit, item: Item, forge: Forge | null): Fight {
  const [, strength, magic, skill, speed, luck] = unit.stats.map((_, i) =>
    counted(unit, i),
  );
  const rank = unit.ranks[RANKED.indexOf(item.kind)];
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

/** The supports of one unit, seen from their side. */
export const bondsOf = (world: World, unit: number) =>
  world.bonds
    .filter((bond) => bond.a === unit || bond.b === unit)
    .map((bond) => ({ ...bond, other: bond.a === unit ? bond.b : bond.a }));
const between = (bonds: Bond[]) =>
  new Map(bonds.map((bond) => [`${bond.a}-${bond.b}`, bond.rank]));

const equal = (a: unknown, b: unknown) =>
  a === b || JSON.stringify(a) === JSON.stringify(b);
const differ = (a: readonly unknown[], b: readonly unknown[]) =>
  Array.from({ length: Math.max(a.length, b.length) }).filter(
    (_, i) => !equal(a[i], b[i]),
  ).length;
const values = (of: object | null) => Object.values(of ?? {});

/** Counts what a person changed on one unit, not what followed from it. */
export function changesOf(now: Unit, was: Unit): number {
  if (now === was) return 0;
  const gained = (unit: Unit) =>
    unit.stats.map((value, i) => value - unit.lows[i]);
  const weapon = (unit: Unit) =>
    unit.equipped === null ? null : unit.items[unit.equipped]?.item;
  const hasNewItems = !equal(now.items, was.items);
  const hasNewClass = now.class !== was.class;
  return (
    differ([now.class, now.exp, now.boots], [was.class, was.exp, was.boots]) +
    (hasNewClass || now.level === was.level ? 0 : 1) +
    differ(gained(now), gained(was)) +
    differ(now.ranks, was.ranks) +
    differ(now.items, was.items) +
    (hasNewItems || hasNewClass || weapon(now) === weapon(was) ? 0 : 1) +
    differ(now.skills, was.skills) +
    (equal(now.learned, was.learned) ? 0 : 1)
  );
}

/** Counts what a person changed in the save. */
export function changes(now: World, was: World): number {
  const uses = (world: World) =>
    new Map(world.convoy.map(({ item, uses }) => [item, uses]));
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
    c.gold, c.renown, c.seconds, c.difficulty, c.casual,
    ...c.paralogues.map((paralogue) => paralogue.open),
  ];
  return (
    now.units.reduce((n, unit, i) => n + changesOf(unit, was.units[i]), 0) +
    inMaps(between(now.bonds), between(was.bonds)) +
    inMaps(uses(now), uses(was)) +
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
