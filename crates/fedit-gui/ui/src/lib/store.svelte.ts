/** What is open, where the person is, and everything they can do. */
import { tick } from "svelte";
import {
  engine,
  type Ability,
  type Art,
  type Catalog,
  type Change,
  type Class,
  type Item,
  type Forge,
  type Kind,
  type Opened,
  type Skill,
  type Slot,
  type Stored,
  type Unit,
  type View,
  type World,
} from "./engine";
import { capOf, changes, clamp, lowOf, plain, share, type Key } from "./game";
import { tintOf } from "./tints";

export type Place = "army" | "unit" | "convoy" | "save";
/** A choice being made: a class, or what goes in an item or skill slot. */
export type Pick =
  | { kind: "class" }
  | { kind: "learn" }
  | { kind: "convoy" }
  | { kind: "item" | "skill"; slot: number };
/** Neighboring cells in one column of the table. */
export interface Range { key: Key; from: number; units: number[] }

const NOTHING: World = {
  units: [],
  away: [],
  bonds: [],
  stores: [],
  forged: [],
  campaign: {
    chapter: "",
    title: "",
    route: null,
    purses: [],
    seconds: 0,
    difficulty: 0,
    difficultyName: "",
    mode: null,
    difficultyHeld: null,
    modeHeld: null,
    paraloguesHeld: null,
    paralogues: [],
    facts: [],
    cleared: [],
  },
  avatar: null,
  shared: null,
  problems: [],
};

const NO_CATALOG: Catalog = {
  game: "awakening",
  can: [],
  stats: [],
  totals: true,
  statLimit: 0,
  ranked: [],
  ranks: [],
  armies: [],
  difficulties: [],
  modes: [],
  boots: 0,
  carried: 0,
  equipped: 0,
  stored: 0,
  forgeNameLen: 0,
  looks: null,
  classes: [],
  onClass: null,
  items: [],
  skills: [],
};

const RECENT = "recent";
const MOST_RECENT = 5;
const SAVED_MS = 1500;
const MESSAGE_MS = 9000;

export const still = () =>
  matchMedia("(prefers-reduced-motion: reduce)").matches;

const KINDS_OF_PICTURE: Kind[] = ["portraits", "faces", "sprites", "items", "skills"];

const byId = <T extends { id: number }>(list: T[]) =>
  new Map(list.map((entry) => [entry.id, entry]));

function recent(): string[] {
  try {
    const list: unknown = JSON.parse(localStorage.getItem(RECENT) ?? "[]");
    return Array.isArray(list) ? list.filter((path) => typeof path === "string") : [];
  } catch {
    return [];
  }
}

class App {
  /** Whether the engine has answered, and whether a save is open. */
  ready = $state(false);
  open = $state(false);
  folder = $state("");
  file = $state("");
  slots = $state.raw<Slot[]>([]);
  recent = $state.raw(recent());
  /** The save as it is in the files, and with the changes. */
  saved = $state.raw(NOTHING);
  now = $state.raw(NOTHING);
  changed = $state(false);
  canUndo = $state(false);
  canRedo = $state(false);

  place = $state<Place>("army");
  /** The unit whose page is open, or was last. */
  sel = $state(0);
  /** Which way the last move between units went, for the portrait. */
  way = $state(0);
  table = $state(false);
  /** The convoy that is shown, for a game in which each army has its own. */
  store = $state(0);
  pick = $state.raw<Pick | null>(null);
  /** A class being pointed at but not chosen, and the unit as it would be. */
  pointed = $state<number | null>(null);
  trial = $state.raw<Unit | null>(null);
  /** Why the unit can't have the class, if it can't. */
  refusal = $state("");
  /** The item whose details are open, for each unit. */
  places = $state<Record<number, number>>({});
  /** The number being typed into, and the digit that started it. */
  editing = $state("");
  first = $state("");
  range = $state.raw<Range | null>(null);
  find = $state("");
  justSaved = $state(false);
  message = $state("");
  /** What to do once the person has decided about unsaved changes. */
  asking = $state.raw<(() => void) | null>(null);

  /** Names and numbers of the open save's game. */
  catalog = $state.raw(NO_CATALOG);
  classes = $derived(byId(this.catalog.classes));
  items = $derived(byId(this.catalog.items));
  skills = $derived(byId(this.catalog.skills));
  art = $state.raw<Art>({});

  unit = $derived(this.now.units[this.sel]);
  before = $derived(this.saved.units[this.sel]);
  /** The unit as shown: in the class being pointed at, if any. */
  shown = $derived(this.trial ?? this.unit);
  slot = $derived(
    clamp(
      this.places[this.sel] ?? this.unit?.equipped ?? 0,
      0,
      Math.max(0, (this.unit?.items.length ?? 0) - 1),
    ),
  );
  /** Units that fit the search, by name or class. */
  found = $derived.by(() => {
    const text = plain(this.find);
    const all = this.now.units.map((_, x) => x);
    return all.filter((x) => {
      const unit = this.now.units[x];
      return (
        plain(unit.name).includes(text) ||
        plain(this.classOf(unit.class).name).startsWith(text)
      );
    });
  });
  count = $derived(Math.max(1, changes(this.now, this.saved)));
  /** How many pictures of this game the person has added. */
  pictures = $derived(
    KINDS_OF_PICTURE.reduce(
      (count, kind) => count + Object.keys(this.art[this.#folder(kind)] ?? {}).length,
      0,
    ),
  );

  #queue: Promise<unknown> = Promise.resolve();
  #base = "";
  #stamp = 0;
  #hush = 0;

  can = (what: Ability) => this.catalog.can.includes(what);
  classOf(id: number): Class {
    const none = { id, name: "Unknown class", slug: "", male: true, female: true };
    return this.classes.get(id) ?? { ...none, uses: [] };
  }
  itemOf(id: number): Item {
    const none = { id, name: "Unknown item", slug: "", kind: "unknown", uses: 0 };
    const not = { power: null, weapon: false, forgeable: false, forgeLevels: 0 };
    const rest = { portable: true, supply: "limited", owner: null, lostArt: null } as const;
    return this.items.get(id) ?? { ...none, ...not, ...rest };
  }
  skillOf(id: number): Skill {
    const name = this.catalog.equipped ? "Unknown skill" : "Unknown art";
    return this.skills.get(id) ?? { id, name, slug: "", free: false };
  }
  /** What an item is called: its own name, or that of what it was made from. */
  nameOf({ item, forge }: { item: number; forge: Forge | null }): string {
    const level = forge?.level ? ` +${forge.level}` : "";
    return forge?.name || this.itemOf(item).name + level;
  }
  keyName(key: Key): string {
    if (typeof key === "number") return this.catalog.stats[key].name;
    return key === "level" ? "Level" : "Exp";
  }
  tintOf = (unit: Unit) => tintOf(this.catalog.game, unit.character, unit.hair);
  /** The other games have a folder of their own for the same kinds. */
  #folder(kind: Kind): string {
    const { game } = this.catalog;
    return game === "awakening" ? kind : `${game}/${kind}`;
  }
  /** Finds a picture that the person has added. */
  picture(kind: Kind, name: string) {
    const folder = this.#folder(kind);
    const size = this.art[folder]?.[name];
    return size && { ...size, src: `${this.#base}${folder}/${name}?${this.#stamp}` };
  }

  /** Finds a small picture of a character, or takes the large one. */
  face = (character: string) =>
    this.picture("faces", character) ?? this.picture("portraits", character);

  async start() {
    this.#base = engine.art();
    this.art = await engine.pictures();
    void engine.onDrop((path) => this.leave(() => this.load(path)));
    void engine.onLeave(() => this.leave(() => void engine.close()));
    if (this.recent[0]) await this.load(this.recent[0], true);
    this.ready = true;
  }
  /** Opens a folder or a save. */
  async load(path: string, quietly = false) {
    this.close();
    const isOpen = await this.#ask(() => engine.open(path), quietly);
    if (!isOpen) {
      this.#remember(this.recent.filter((other) => other !== path));
      return;
    }
    this.sel = 0;
    this.store = 0;
    this.places = {};
    this.range = null;
    this.find = "";
    // Another slot of the same folder leaves the person where they chose it.
    if (!this.open || this.place !== "save") this.place = "army";
    this.open = true;
    const others = this.recent.filter((other) => other !== this.folder);
    this.#remember([this.folder, ...others].slice(0, MOST_RECENT));
  }
  #remember(list: string[]) {
    this.recent = list;
    localStorage.setItem(RECENT, JSON.stringify(list));
  }
  async browse() {
    const path = await engine.pickFolder("Open a folder of saves");
    if (path) this.leave(() => this.load(path));
  }
  async addArt() {
    const path = await engine.pickFolder("Add a folder of pictures");
    if (!path) return;
    try {
      this.art = await engine.addArt(path);
      this.#stamp++;
    } catch (reason) {
      this.tell(String(reason));
    }
  }
  /** Goes somewhere else, after asking about changes that would be lost. */
  leave(then: () => void) {
    this.close();
    if (this.changed) this.asking = then;
    else then();
  }

  /**
   * Asks the engine for something, one thing at a time and in order. Says why
   * if it can't be done. Returns whether it was.
   */
  #ask(act: () => Promise<Opened | View | null>, quietly = false): Promise<boolean> {
    const done = this.#queue.then(act).then(
      (view) => {
        if (view) this.#show(view);
        return true;
      },
      (reason) => {
        if (!quietly) this.tell(String(reason));
        return false;
      },
    );
    this.#queue = done;
    return done;
  }
  #show(view: Opened | View) {
    if ("catalog" in view) this.catalog = view.catalog;
    this.now = share(this.now, view.now);
    // The files hold what is shown now, unless there were changes.
    if (view.saved) this.saved = share(this.now, view.saved);
    this.folder = view.folder;
    this.file = view.file;
    this.slots = view.slots;
    this.changed = view.changed;
    this.canUndo = view.undo;
    this.canRedo = view.redo;
    if (this.sel >= this.now.units.length) this.sel = 0;
  }

  /** Makes a change. A function sees the save as it is once its turn comes. */
  change(change: Change | ((now: World) => Change | null)): Promise<boolean> {
    this.justSaved = false;
    return this.#ask(async () => {
      const what = typeof change === "function" ? change(this.now) : change;
      return what && engine.change(what);
    });
  }
  undo = () => this.#ask(engine.undo);
  redo = () => this.#ask(engine.redo);
  save = async () => {
    if (!this.changed) return true;
    const isSaved = await this.#ask(engine.save);
    if (isSaved) {
      this.justSaved = true;
      setTimeout(() => (this.justSaved = false), SAVED_MS);
    }
    return isSaved;
  };
  tell(message: string) {
    this.message = message;
    clearTimeout(this.#hush);
    this.#hush = window.setTimeout(() => (this.message = ""), MESSAGE_MS);
  }

  close() {
    this.pick = null;
    this.editing = "";
    void this.point(null);
  }
  choose(pick: Pick) {
    this.close();
    this.pick = pick;
  }
  type(id: string, first = "") {
    this.pick = null;
    void this.point(null);
    this.first = first;
    this.editing = id;
  }
  /** Shows the unit as it would be in a class, without changing it. */
  async point(id: number | null) {
    this.pointed = id;
    if (id === null || id === this.unit?.class) {
      this.trial = null;
      this.refusal = "";
      return;
    }
    const unit = this.sel;
    const [trial, refusal] = await engine.preview(unit, id).then(
      (trial) => [trial, ""] as const,
      (reason) => [null, String(reason)] as const,
    );
    if (this.pointed !== id || this.sel !== unit) return;
    this.trial = trial;
    this.refusal = refusal;
  }

  /** The units a change to this cell reaches: the range, if it is in it. */
  reach(x: number, key: Key): number[] {
    const range = this.range;
    return range?.key === key && range.units.includes(x) ? range.units : [x];
  }
  /** Sets a number. Stats may go past the cap; level and exp may not. */
  set(units: number[], key: Key, to: number) {
    const free = units.filter((x) => !this.now.units[x].locked);
    if (typeof key === "number") {
      return this.change({ do: "stat", units: free, stat: key, to });
    }
    return this.change({ do: key, units: free, to });
  }
  /** Whether a number of a unit can be changed. */
  isFree = (unit: Unit, key: Key) =>
    !unit.locked && (typeof key !== "number" || this.can("stats"));
  /** Raises a number to its highest, without lowering any. */
  async raise(units: number[], key: Key) {
    const free = units.filter((x) => !this.now.units[x].locked);
    if (typeof key === "number") {
      return this.change({ do: "maxStats", units: free, stat: key });
    }
    const all = free.map((x) => capOf(this.now.units[x], key) ?? 0);
    return this.change({ do: key, units: free, to: Math.max(...all) });
  }
  /** The lowest a number can be, and the highest it should be. */
  bounds(x: number, key: Key): [low: number, high: number] {
    const unit = this.now.units[x];
    return [lowOf(unit, key), capOf(unit, key) ?? this.catalog.statLimit];
  }
  /** Units that fedit can change. */
  free = $derived(
    this.now.units.flatMap((unit, x) => (unit.locked ? [] : [x])),
  );
  /** Whether a unit carries something that isn't as good as new. */
  isWorn(unit: Unit): boolean {
    const isWorn = unit.items.some(({ item, uses }) => uses < this.itemOf(item).uses);
    return isWorn && !unit.locked && this.can("uses");
  }
  #places = $derived(new Map(this.catalog.items.map(({ id }, i) => [id, i])));
  /** Puts what a store holds in the order of the catalog, then by forging. */
  inOrder = (a: Stored, b: Stored) => {
    const place = ({ item }: Stored) => this.#places.get(item) ?? this.#places.size;
    const level = ({ forge }: Stored) => forge?.level ?? 0;
    return place(a) - place(b) || level(a) - level(b);
  };
  hasRoom = (unit: Unit) =>
    unit.items.length < this.catalog.carried && !unit.locked;
}
export const app = new App();

/** Moves between places. The sprite you pick walks over to its page. */
export function go(place: Place, x = app.sel) {
  if (place === app.place && x === app.sel) return;
  const step = () => {
    app.close();
    app.range = null;
    app.find = "";
    const isStep = app.place === "unit" && place === "unit";
    app.way = isStep ? Math.sign(x - app.sel) : 0;
    app.sel = x;
    app.place = place;
  };
  const from = walker(x)?.getBoundingClientRect();
  const isWalk = place !== app.place && !still();
  step();
  if (from && isWalk) void tick().then(() => walk(x, from));
}

/** The sprite that stands for a unit on this screen. */
const walker = (x: number) =>
  document.querySelector<HTMLElement>(`[data-walker="${x}"]`);

/**
 * Takes a sprite from where it was to where it is now. A copy makes the way,
 * above everything else, because the real one can't leave its place.
 */
function walk(x: number, from: DOMRect) {
  const sprite = walker(x);
  if (!sprite) return;
  sprite.scrollIntoView({ block: "nearest" });
  const to = sprite.getBoundingClientRect();
  const copy = sprite.cloneNode(true) as HTMLElement;
  const [left, top] = [`${to.left}px`, `${to.top}px`];
  Object.assign(copy.style, { position: "fixed", zIndex: 10, margin: 0, left, top });
  Object.assign(copy.style, { transformOrigin: "0 0", pointerEvents: "none" });
  document.body.append(copy);
  sprite.style.visibility = "hidden";
  const [dx, dy] = [from.left - to.left, from.top - to.top];
  const start = `translate(${dx}px, ${dy}px) scale(${from.width / to.width})`;
  const way = copy.animate([{ transform: start }, { transform: "none" }], {
    duration: 500,
    easing: "cubic-bezier(0.16, 1, 0.3, 1)",
  });
  way.onfinish = () => {
    copy.remove();
    sprite.style.visibility = "";
  };
}
