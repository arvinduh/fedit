/**
 * What the engine says and takes. These mirror the types of the `fedit-app`
 * crate (`view.rs`, `catalog.rs`, `change.rs`), which knows all the rules.
 */
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export interface Forge { name: string; might: number; hit: number; crit: number }
/** An item someone carries. A forged weapon names what it was made from. */
export interface Carried { item: number; uses: number; forge: Forge | null }
export interface Parent { name: string; mother: boolean; unit: number | null }

export interface Unit {
  /** Name of the character's pictures. */
  character: string;
  name: string;
  female: boolean;
  class: number;
  /** Classes the character can have through normal play. If the engine doesn't
      know them, only those tied to other characters are left out. */
  classes: number[];
  knowsClasses: boolean;
  level: number;
  maxLevel: number;
  exp: number;
  /** HP, Str, Mag, Skl, Spd, Lck, Def, Res, with points above the cap. */
  stats: number[];
  lows: number[];
  caps: number[];
  movement: number;
  boots: number;
  battles: number;
  victories: number;
  /** Rank with each of `RANKED`, from 0 for E. */
  ranks: number[];
  items: Carried[];
  equipped: number | null;
  skills: number[];
  learned: number[];
  parents: Parent[];
  /** Hair color of a character the player made. */
  hair: string | null;
  /** On the battle map, where fedit can't change anything yet. */
  locked: boolean;
}

export interface Stored { item: number; uses: number }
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
export interface Campaign {
  chapter: string;
  title: string;
  gold: number;
  renown: number;
  seconds: number;
  /** 0 for Normal to 3 for Lunatic+. */
  difficulty: number;
  casual: boolean;
  difficultyHeld: string | null;
  modeHeld: string | null;
  paraloguesHeld: string | null;
  paralogues: Paralogue[];
}
export interface Avatar {
  name: string;
  build: number;
  face: number;
  hair: number;
  color: string;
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
  fallen: string[];
  bonds: Bond[];
  convoy: Stored[];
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
  might: number;
  hit: number;
  crit: number;
  weapon: boolean;
  forgeable: boolean;
}
export interface Skill { id: number; name: string; slug: string }
export interface Catalog { classes: Class[]; items: Item[]; skills: Skill[] }

export type Kind = "portraits" | "faces" | "sprites" | "items" | "skills";
export interface Size { width: number; height: number }
export type Art = Record<Kind, Record<string, Size>>;

/** Everything that can be changed. The engine refuses what the game can't take. */
export type Change =
  | { do: "stat"; units: number[]; stat: number; to: number }
  | { do: "maxStats"; units: number[]; stat: number | null }
  | { do: "level" | "exp"; units: number[]; to: number }
  | { do: "class" | "boots"; unit: number; to: number }
  | { do: "rank"; unit: number; kind: number; to: number }
  | { do: "uses"; unit: number; place: number; to: number }
  | { do: "refill"; units: number[] }
  | { do: "give"; unit: number; place: number | null; item: number }
  | { do: "drop"; unit: number; place: number }
  | { do: "equip"; unit: number; place: number | null }
  | { do: "forge"; unit: number; place: number; forge: Forge }
  | { do: "learn" | "skills"; unit: number; skills: number[] }
  | { do: "forget"; unit: number; skill: number }
  | { do: "bond"; a: number; b: number; to: number }
  | { do: "store"; item: number; to: number }
  | { do: "forgeStored"; item: number; forge: Forge }
  | { do: "reforge"; position: number; forge: Forge }
  | { do: "storeForged"; position: number; to: number }
  | { do: "unforge"; position: number }
  | { do: "gold" | "renown" | "time" | "difficulty"; to: number }
  | { do: "casual"; to: boolean }
  | { do: "paralogue"; number: number; open: boolean }
  | { do: "avatar"; to: Avatar }
  | { do: "shared"; to: Shared }
  | { do: "fix"; problem: number };

/** Each of these fails with a sentence for the person. */
export const engine = {
  start: () => invoke<{ catalog: Catalog; art: Art }>("start"),
  open: (path: string) => invoke<View>("open", { path }),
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
