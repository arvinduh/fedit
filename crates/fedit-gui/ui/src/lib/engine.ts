/**
 * What the engine says and takes. These mirror the types of the `fedit-app`
 * crate (`view.rs`, `catalog.rs`, `change.rs`), which knows all the rules.
 */
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

/** How a weapon was forged. A game has either the level or the three numbers. */
export interface Forge {
  name: string;
  might: number;
  hit: number;
  crit: number;
  level: number;
}
/** An item someone carries. A forged weapon names what it was made from. */
export interface Carried { item: number; uses: number; forge: Forge | null }
export interface Parent { name: string; mother: boolean; unit: number | null }

export interface Unit {
  /** Name of the character's pictures. */
  character: string;
  name: string;
  female: boolean;
  /** The army it is in, for a game with more than one. */
  army: number | null;
  class: number;
  /** Classes the character can have through normal play. If the engine doesn't
      know them, only those tied to other characters are left out. */
  classes: number[];
  knowsClasses: boolean;
  level: number;
  maxLevel: number;
  exp: number;
  maxExp: number;
  /** As in the catalog: totals with points above the cap, or points gained. */
  stats: number[];
  lows: number[];
  /** Empty if the engine doesn't know them. */
  caps: number[];
  /** Points from statues, on top of the others. */
  statues: number[];
  /** HP it has now, where the stats aren't totals. */
  hp: number | null;
  movement: { tiles: number | null; boots: number } | null;
  battles: number;
  victories: number;
  /** How often it fell, for a game that counts it. */
  falls: number | null;
  /** Rank with each kind in the catalog, from 0 for the lowest. */
  ranks: number[];
  items: Carried[];
  equipped: number | null;
  skills: number[];
  learned: number[];
  lessons: { skill: number; progress: number }[];
  parents: Parent[];
  /** Hair color of a character the player made. */
  hair: string | null;
  /** What else sets it apart, such as being a copy from another player. */
  note: string | null;
  /** On the battle map, where fedit can't change anything yet. */
  locked: boolean;
}

/** Units that aren't with the army, and why. */
export interface Away { why: string; names: string[] }
export interface Stored extends Carried {
  /** What tells it apart from everything else in the store. */
  key: string;
  /** Whether the player gave it a name, so that there can't be more of it. */
  named: boolean;
  /** How many there are. In Awakening, the uses of all of them together. */
  count: number;
}
export interface Store {
  items: Stored[];
  room: { taken: number; all: number } | null;
}
export interface Forged {
  position: number;
  item: number;
  forge: Forge;
  /** Uses of the one in the convoy, or 0. */
  uses: number;
  carriers: number[];
}
export interface Bond {
  a: number;
  b: number;
  rank: number;
  /** Highest rank the two can ever have, and the highest they can have now. */
  top: number;
  limit: number;
  /** Why they can't have the highest one now. */
  limited: string | null;
  /** For friends who can have rank A+: whether `a` has it with `b`, and back. */
  plus: [boolean, boolean] | null;
  child: string | null;
  held: string | null;
}
export interface Paralogue {
  number: number;
  title: string;
  child: string | null;
  open: boolean;
  done: boolean;
  held: string | null;
}
export type Money = "gold" | "renown" | "goldMarks" | "silverMarks";
export interface Purse { money: Money; name: string; amount: number; most: number }
export interface Fact { name: string; value: string }
export interface Campaign {
  chapter: string;
  title: string;
  route: string | null;
  purses: Purse[];
  seconds: number;
  /** As in the catalog. One that isn't there can't be chosen. */
  difficulty: number;
  difficultyName: string;
  mode: number | null;
  difficultyHeld: string | null;
  modeHeld: string | null;
  paraloguesHeld: string | null;
  paralogues: Paralogue[];
  facts: Fact[];
  /** Chapters that were won. */
  cleared: Fact[];
}
export interface Avatar {
  /** Number of the unit. */
  unit: number;
  name: string;
  build: number;
  face: number;
  hair: number;
  color: string;
  /** From 0 for none, or null if the avatar can't have one. */
  decoration: number | null;
  voice: number;
  month: number;
  day: number;
  asset: number | null;
  flaw: number | null;
}
export interface Shared {
  cleared: boolean;
  lunaticPlus: boolean;
  japanese: boolean;
}
export interface Problem { subject: string; detail: string; fix: string | null }

export interface World {
  units: Unit[];
  away: Away[];
  bonds: Bond[];
  /** The convoy, or that of each army. */
  stores: Store[];
  forged: Forged[];
  campaign: Campaign;
  avatar: Avatar | null;
  shared: Shared | null;
  problems: Problem[];
}
export interface Slot {
  file: string;
  label: string;
  name: string;
  chapter: string;
  time: string;
}
export interface View {
  folder: string;
  file: string;
  slots: Slot[];
  now: World;
  /** Only sent after opening and saving. */
  saved: World | null;
  changed: boolean;
  undo: boolean;
  redo: boolean;
}

/** What the engine can change only in some games. */
export type Ability =
  | "stats" | "ranks" | "class" | "equip" | "uses" | "stow" | "forgeNames"
  | "lessons" | "battles" | "time";
export interface Stat { name: string; short: string }
export interface Class {
  id: number;
  name: string;
  slug: string;
  male: boolean;
  female: boolean;
  uses: string[];
}
export interface Item {
  id: number;
  name: string;
  slug: string;
  kind: string;
  /** Uses of a new one, or 0 if it never breaks. */
  uses: number;
  /** What it does in battle, if the engine knows. */
  power: { might: number; hit: number; crit: number } | null;
  /** Whether it can be equipped, which in Fates staves can't. */
  weapon: boolean;
  /** Whether a unit can carry it. */
  portable: boolean;
  forgeable: boolean;
  /** How often it can be forged, where that is all there is to it. */
  forgeLevels: number;
  /** Whether it can be given out and taken away, only taken away, or neither. */
  supply: "free" | "limited" | "kept";
  /** The only character who can use it. */
  owner: string | null;
  /** An art it teaches, but that the engine can't add to a unit's. */
  lostArt: string | null;
}
export interface Skill { id: number; name: string; slug: string; free: boolean }
export type Game = "awakening" | "fates" | "echoes";
/** Names and numbers of the open save's game. */
/** What the player can choose for their avatar. */
export interface Looks {
  /** What the game calls the stats the avatar is good and bad at. */
  traits: [string, string];
  builds: number;
  faces: number;
  hairs: number;
  /** With none as the first. */
  decorations: number;
  voices: number;
  /** What to know when the name changes. */
  onRename: string | null;
}

export interface Catalog {
  game: Game;
  can: Ability[];
  stats: Stat[];
  /** Whether the stats are totals. If not, they are only the points gained. */
  totals: boolean;
  /** The most that a stat can be set to. */
  statLimit: number;
  /** Kinds of weapon that have a rank, and the ranks, lowest first. */
  ranked: string[];
  ranks: string[];
  armies: string[];
  difficulties: string[];
  modes: string[];
  /** The most tiles that Boots can add. */
  boots: number;
  /** The most a unit can carry and equip, and a store can have of one item. */
  carried: number;
  equipped: number;
  stored: number;
  /** Most letters in the name of a forged weapon. */
  forgeNameLen: number;
  looks: Looks | null;
  classes: Class[];
  /** What a player should know who changes a class, because the game does more. */
  onClass: string | null;
  items: Item[];
  skills: Skill[];
}

export type Kind = "portraits" | "faces" | "sprites" | "items" | "skills";
export interface Size { width: number; height: number }
/** Pictures by folder, such as "faces" or "fates/faces", then by name. */
export type Art = Record<string, Record<string, Size>>;

/** What opening a save gives. */
export interface Opened extends View { catalog: Catalog }

/** Everything that can be changed. The engine refuses what the game can't take. */
export type Change =
  | { do: "stat"; units: number[]; stat: number; to: number }
  | { do: "maxStats"; units: number[]; stat: number | null }
  | { do: "level" | "exp"; units: number[]; to: number }
  | { do: "class" | "boots" | "battles" | "victories"; unit: number; to: number }
  | { do: "rank"; unit: number; kind: number; to: number }
  | { do: "uses"; unit: number; place: number; to: number }
  | { do: "refill"; units: number[] }
  | { do: "give"; unit: number; place: number | null; item: number }
  | { do: "drop" | "stow"; unit: number; place: number }
  | { do: "fetch"; unit: number; key: string }
  | { do: "equip"; unit: number; place: number | null }
  | { do: "forge"; unit: number; place: number; forge: Forge }
  | { do: "learn" | "skills"; unit: number; skills: number[] }
  | { do: "forget"; unit: number; skill: number }
  | { do: "bond"; a: number; b: number; to: number }
  | { do: "friend"; unit: number; to: number | null }
  | { do: "stock"; store: number; item: number }
  | { do: "store" | "storeUses"; store: number; key: string; to: number }
  | { do: "forgeStored"; store: number; key: string; forge: Forge }
  | { do: "reforge"; position: number; forge: Forge }
  | { do: "storeForged"; position: number; to: number }
  | { do: "unforge"; position: number }
  | { do: "money"; money: Money; to: number }
  | { do: "time" | "difficulty" | "mode"; to: number }
  | { do: "paralogue"; number: number; open: boolean }
  | { do: "avatar"; to: Avatar }
  | { do: "shared"; to: Shared }
  | { do: "fix"; problem: number };

/** Each of these fails with a sentence for the person. */
export const engine = {
  pictures: () => invoke<Art>("pictures"),
  open: (path: string) => invoke<Opened>("open", { path }),
  change: (change: Change) => invoke<View>("change", { change }),
  preview: (unit: number, to: number) =>
    invoke<Unit>("preview", { unit, class: to }),
  undo: () => invoke<View>("undo"),
  redo: () => invoke<View>("redo"),
  save: () => invoke<View>("save"),
  pickFolder: (title: string) =>
    invoke<string | null>("pick_folder", { title }),
  addArt: (path: string) => invoke<Art>("add_art", { path }),
  close: () => invoke<void>("close"),
  /** A folder or file was dropped on the window. */
  onDrop: (then: (path: string) => void) =>
    listen<{ paths: string[] }>("tauri://drag-drop", ({ payload }) => {
      const path = payload.paths[0];
      if (path) then(path);
    }),
  /** The window wants to close while there are unsaved changes. */
  onLeave: (then: () => void) => listen("leave", then),
  /** Where the pictures are served from. */
  art: () => convertFileSrc("", "art"),
};
