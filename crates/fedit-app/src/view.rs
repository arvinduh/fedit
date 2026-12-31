//! A save as plain data for a screen to show, whichever game it is from.
//!
//! Units are numbered in an order that never changes while a save is open,
//! because adding and removing units is disabled. Classes, items and skills are
//! numbered as in the game's [`Catalog`](crate::Catalog).

use fedit_save::problem;

use crate::error;

/// Everything in a save that a screen shows.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct World {
  /// The player's units.
  pub units: Vec<Unit>,
  /// Units that aren't with the army, by what became of them.
  pub away: Vec<Away>,
  /// Pairs of units that can support each other.
  pub bonds: Vec<Bond>,
  /// The convoy, or that of each army.
  pub stores: Vec<Store>,
  /// Forged weapons that the save keeps a list of.
  pub forged: Vec<Forged>,
  /// The playthrough itself.
  pub campaign: Campaign,
  /// What the player chose for their avatar.
  pub avatar: Option<Avatar>,
  /// What every slot shares, if the folder has the file for it.
  pub shared: Option<Shared>,
  /// What is wrong with the save. A stat above its cap is not listed.
  pub problems: Vec<Problem>,
}

/// A unit.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Unit {
  /// Name of the character's picture files.
  pub character: String,
  /// Name, which the player chose for their avatar.
  pub name: String,
  /// Whether the unit is a woman.
  pub female: bool,
  /// The army it is in, for a game with more than one.
  pub army: Option<usize>,
  /// Class, by number.
  pub class: u16,
  /// Classes the character can have through normal play. If fedit doesn't know
  /// them, only those tied to other characters are left out.
  pub classes: Vec<u16>,
  /// Whether fedit knows them.
  pub knows_classes: bool,
  /// Level.
  pub level: u8,
  /// Highest level it can reach now.
  pub max_level: u8,
  /// Experience towards the next level.
  pub exp: u8,
  /// Most experience it can have at its level.
  pub max_exp: u8,
  /// The stats, as in the catalog: totals with points above the cap, or only the
  /// points gained.
  pub stats: Vec<i16>,
  /// Lowest value of each stat.
  pub lows: Vec<i16>,
  /// Highest value of each stat that the game counts, or none if fedit doesn't
  /// know them.
  pub caps: Vec<i16>,
  /// Points of each stat that come from statues, on top of the others.
  pub statues: Vec<i16>,
  /// HP it has now, where the stats aren't totals.
  pub hp: Option<u8>,
  /// How far it can move, for a game in which Boots add to that.
  pub movement: Option<Movement>,
  /// Battles fought.
  pub battles: u16,
  /// Battles won.
  pub victories: u16,
  /// How often it fell in battle, for a game that counts it.
  pub falls: Option<u16>,
  /// Rank with each kind of weapon in the catalog, from 0 for the lowest.
  pub ranks: Vec<u8>,
  /// Items carried.
  pub items: Vec<Item>,
  /// Place of the equipped one among them.
  pub equipped: Option<usize>,
  /// Equipped skills, by number.
  pub skills: Vec<u16>,
  /// Learned skills, by number.
  pub learned: Vec<u16>,
  /// Skills it is still learning.
  pub lessons: Vec<Lesson>,
  /// Father and mother of a child, as far as the save says.
  pub parents: Vec<Parent>,
  /// Hair color, for a character the player made.
  pub hair: Option<String>,
  /// What else sets it apart, such as being a copy from another player.
  pub note: Option<&'static str>,
  /// Whether the unit is on the battle map, where it can't be changed.
  pub locked: bool,
}

/// How far a unit can move.
#[derive(Clone, Copy, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Movement {
  /// Tiles, if fedit knows how many a class can move.
  pub tiles: Option<u8>,
  /// Tiles of that from Boots.
  pub boots: u8,
}

/// A skill that a unit is learning.
#[derive(Clone, Copy, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lesson {
  /// The skill, by number.
  pub skill: u16,
  /// Progress so far. A save doesn't say how much is needed.
  pub progress: u8,
}

/// One parent of a child.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Parent {
  /// Name.
  pub name: String,
  /// Whether this is the mother.
  pub mother: bool,
  /// The parent's number, if in the army.
  pub unit: Option<usize>,
}

/// Units that aren't with the army.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Away {
  /// What became of them, such as "Fallen".
  pub why: &'static str,
  /// Their names.
  pub names: Vec<String>,
}

/// An item that a unit carries.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
  /// The item, or what a forged weapon was made from, by number.
  pub item: u16,
  /// Uses left, or 0 if it has none to count.
  pub uses: u16,
  /// How it was forged.
  pub forge: Option<Forge>,
}

/// How a weapon was forged. A game uses either the level or the three numbers.
#[derive(
  Clone, Debug, Default, Eq, PartialEq, serde::Deserialize, serde::Serialize,
)]
#[serde(default, rename_all = "camelCase")]
pub struct Forge {
  /// Name, or nothing if it has the name of what it was made from.
  pub name: String,
  /// Added might.
  pub might: i8,
  /// Added hit rate.
  pub hit: i8,
  /// Added critical rate.
  pub crit: i8,
  /// How often it was forged.
  pub level: u8,
}

/// Items in storage.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Store {
  /// What there is.
  pub items: Vec<Stored>,
  /// How much of its room is taken, if it has a limit.
  pub room: Option<Room>,
}

/// How full a store is.
#[derive(Clone, Copy, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Room {
  /// Items it holds.
  pub taken: usize,
  /// Most items it can hold.
  pub all: usize,
}

/// One kind of item in storage.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stored {
  /// What tells it apart from everything else in the store.
  pub key: String,
  /// The item, by number.
  pub item: u16,
  /// Uses left of each, or 0 if it has none to count.
  pub uses: u16,
  /// How it was forged.
  pub forge: Option<Forge>,
  /// Whether the player gave it a name, so that there can't be more of it.
  pub named: bool,
  /// How many there are, or in Awakening the uses of all of them together.
  pub count: u16,
}

/// A forged weapon, wherever it is.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Forged {
  /// Place in the save's list of forged weapons, which it keeps.
  pub position: usize,
  /// What it was made from, by number.
  pub item: u16,
  /// How it was forged.
  pub forge: Forge,
  /// Uses of the one in the convoy, or 0.
  pub uses: u16,
  /// Numbers of the units that carry one.
  pub carriers: Vec<usize>,
}

/// The support between two units.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bond {
  /// Number of one unit.
  pub a: usize,
  /// Number of the other.
  pub b: usize,
  /// Rank, from 0 for none to 4 for S.
  pub rank: u8,
  /// Highest rank the two can ever have.
  pub top: u8,
  /// Highest rank they can have now.
  pub limit: u8,
  /// Why that isn't the highest one.
  pub limited: Option<String>,
  /// For friends who can have rank A+ in Fates, whether `a` has it with `b`, and
  /// `b` with `a`. Each unit has it with one friend at most.
  pub plus: Option<[bool; 2]>,
  /// Name of their child, if the child has joined.
  pub child: Option<String>,
  /// Why the rank can't change.
  pub held: Option<String>,
}

/// The playthrough.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Campaign {
  /// How far the story is, such as "Chapter 19".
  pub chapter: String,
  /// The chapter's title.
  pub title: String,
  /// Which story it is, for a game with several.
  pub route: Option<&'static str>,
  /// Money of each kind the player has.
  pub purses: Vec<Purse>,
  /// Play time in seconds.
  pub seconds: u64,
  /// Difficulty, as in the catalog. One that isn't there can't be chosen.
  pub difficulty: u8,
  /// Its name.
  pub difficulty_name: &'static str,
  /// Why the difficulty can't change.
  pub difficulty_held: Option<&'static str>,
  /// What happens to fallen units, as in the catalog, if fedit can tell.
  pub mode: Option<u8>,
  /// Why the mode can't change.
  pub mode_held: Option<&'static str>,
  /// Why no paralogue can be opened or closed.
  pub paralogues_held: Option<&'static str>,
  /// Paralogues that a playthrough opens by itself.
  pub paralogues: Vec<Paralogue>,
  /// Numbers that can only be looked at.
  pub facts: Vec<Fact>,
  /// Chapters that were won, in order.
  pub cleared: Vec<Fact>,
}

/// A kind of money.
#[derive(
  Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize,
)]
#[serde(rename_all = "camelCase")]
pub enum Money {
  /// Gold.
  Gold,
  /// Renown.
  Renown,
  /// Gold marks that both armies share.
  GoldMarks,
  /// Silver marks that both armies share.
  SilverMarks,
}

/// Money of one kind.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Purse {
  /// The kind.
  pub money: Money,
  /// What the game calls it.
  pub name: &'static str,
  /// How much there is.
  pub amount: u32,
  /// The most there can be.
  pub most: u32,
}

/// Something about the playthrough, in words.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Fact {
  /// What it is about.
  pub name: String,
  /// What there is to say.
  pub value: String,
}

/// A paralogue.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Paralogue {
  /// Number.
  pub number: u8,
  /// Title.
  pub title: &'static str,
  /// Name of the child who joins.
  pub child: Option<&'static str>,
  /// Whether it can be played.
  pub open: bool,
  /// Whether it was won.
  pub done: bool,
  /// What has to happen before it can be opened.
  pub held: Option<String>,
}

/// What the player chose for their avatar.
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Avatar {
  /// Number of the unit. A change can't set it.
  #[serde(default)]
  pub unit: usize,
  /// Name.
  pub name: String,
  /// Build, from 0.
  pub build: u8,
  /// Face, from 0.
  pub face: u8,
  /// Hair style, from 0.
  pub hair: u8,
  /// Hair color, such as "#ffffff".
  pub color: String,
  /// Hair decoration, from 0 for none, if the avatar can have one.
  pub decoration: Option<u8>,
  /// Voice, from 0.
  pub voice: u8,
  /// Month of birth, from 1.
  pub month: u8,
  /// Day of birth, from 1.
  pub day: u8,
  /// Stat the avatar is good at, by number.
  pub asset: Option<usize>,
  /// Stat the avatar is bad at, by number.
  pub flaw: Option<usize>,
}

/// What every slot shares.
#[derive(Clone, Copy, Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shared {
  /// Whether the game was finished once.
  pub cleared: bool,
  /// Whether Lunatic+ can be chosen for a new game.
  pub lunatic_plus: bool,
  /// Whether the voices are Japanese.
  pub japanese: bool,
}

/// Something wrong with the save.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Problem {
  /// What it is about.
  pub subject: String,
  /// What is wrong.
  pub detail: String,
  /// What would solve it, if fedit can do that.
  pub fix: Option<String>,
}

impl Problem {
  /// Describes a problem that a game's crate found.
  pub(crate) fn new<R, E>(problem: &problem::Problem<R, E>) -> Self {
    let fix = problem.fixes.first();
    Self {
      subject: error::without_place(&problem.subject).to_string(),
      detail: error::typeset(&problem.detail),
      fix: fix.map(|fix| error::capitalize(&fix.description)),
    }
  }
}

impl Away {
  /// Lists units by what became of them, without what became of nobody.
  pub(crate) fn list(all: impl IntoIterator<Item = Self>) -> Vec<Self> {
    all.into_iter().filter(|of| !of.names.is_empty()).collect()
  }
}

/// Says why a child's parents can't part, nor marry anyone else.
pub(crate) fn stay_married(child: &str) -> String {
  format!("{child} has joined, so {child}’s parents stay married.")
}

/// Returns the rank that weapon experience stands for, from 0 for the lowest,
/// where `starts` lists the experience at which each one begins.
pub(crate) fn rank_of(exp: u8, starts: &[u8]) -> u8 {
  let reached = starts.iter().skip(1).filter(|&&from| exp >= from);
  u8::try_from(reached.count()).unwrap_or(0)
}
