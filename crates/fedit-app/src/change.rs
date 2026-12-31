//! The changes a screen can ask for, in the saves of any game.
//!
//! Each game makes them in its own way and refuses those it doesn't have. They
//! all go through the `edit` of the game's `Save`, so its rules decide whether a
//! change can be made. What a change takes care of beyond what it says is
//! written at each of them.

use crate::view;

/// One change to a save, as a screen asks for it.
///
/// Units, classes, items and skills are given by number, as in
/// [`view::World`]. `place` counts among the items that a unit carries. `store`
/// is a convoy, and `key` tells what is in it apart.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(tag = "do", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Change {
  /// Sets a stat, or the points gained in it. A total doesn't go below what the
  /// class and character add.
  Stat {
    /// The units.
    units: Vec<usize>,
    /// The stat.
    stat: usize,
    /// Its new value, which may be above the cap.
    to: u8,
  },
  /// Raises stats to their cap. Those already there or above stay.
  MaxStats {
    /// The units.
    units: Vec<usize>,
    /// One stat, or all of them.
    stat: Option<usize>,
  },
  /// Sets the level, up to the highest in each unit's class.
  Level {
    /// The units.
    units: Vec<usize>,
    /// The level.
    to: u8,
  },
  /// Sets the experience towards the next level.
  Exp {
    /// The units.
    units: Vec<usize>,
    /// The experience.
    to: u8,
  },
  /// Changes the class.
  ///
  /// The level goes down to the new class's highest if needed, and a weapon the
  /// class can't use isn't equipped anymore. In Awakening another one takes its
  /// place, and in Echoes it goes to the convoy of the unit's army. Going back to
  /// the old class brings both back.
  Class {
    /// The unit.
    unit: usize,
    /// The class.
    to: u16,
  },
  /// Sets the rank with a kind of weapon, from 0 for the lowest.
  Rank {
    /// The unit.
    unit: usize,
    /// The kind, as in the catalog.
    kind: usize,
    /// The rank.
    to: usize,
  },
  /// Sets how many battles a unit has fought.
  Battles {
    /// The unit.
    unit: usize,
    /// The number.
    to: u16,
  },
  /// Sets how many battles a unit has won.
  Victories {
    /// The unit.
    unit: usize,
    /// The number.
    to: u16,
  },
  /// Sets the extra movement from Boots.
  Boots {
    /// The unit.
    unit: usize,
    /// Tiles.
    to: u8,
  },
  /// Sets the uses left of an item.
  Uses {
    /// The unit.
    unit: usize,
    /// The item.
    place: usize,
    /// The uses.
    to: u16,
  },
  /// Refills every item to the uses of a new one.
  Refill {
    /// The units.
    units: Vec<usize>,
  },
  /// Gives a unit a new item. The one it replaces is gone, as with
  /// [`Self::Drop`].
  Give {
    /// The unit.
    unit: usize,
    /// The item to replace, or nothing to add one.
    place: Option<usize>,
    /// The new item.
    item: u16,
  },
  /// Takes an item away. In Echoes, one that has to stay in the save goes to the
  /// convoy.
  Drop {
    /// The unit.
    unit: usize,
    /// The item.
    place: usize,
  },
  /// Puts an item that a unit carries into the convoy of its army.
  Stow {
    /// The unit.
    unit: usize,
    /// The item.
    place: usize,
  },
  /// Hands a unit something from the convoy of its army. What it held goes there
  /// instead.
  Fetch {
    /// The unit.
    unit: usize,
    /// The item in the convoy.
    key: String,
  },
  /// Equips an item, or nothing. In Fates it moves to the first place.
  Equip {
    /// The unit.
    unit: usize,
    /// The item.
    place: Option<usize>,
  },
  /// Forges a carried weapon. Without a name or a difference it is plain again.
  Forge {
    /// The unit.
    unit: usize,
    /// The weapon.
    place: usize,
    /// Its name and stats.
    forge: view::Forge,
  },
  /// Teaches skills.
  Learn {
    /// The unit.
    unit: usize,
    /// The skills.
    skills: Vec<u16>,
  },
  /// Makes a unit forget a skill, which also takes it off.
  Forget {
    /// The unit.
    unit: usize,
    /// The skill.
    skill: u16,
  },
  /// Sets the skills that are equipped, and teaches those not learned.
  Skills {
    /// The unit.
    unit: usize,
    /// The skills, five at most.
    skills: Vec<u16>,
  },
  /// Sets the support rank of two units.
  ///
  /// A new marriage lowers the support with an earlier spouse to A. Paralogues
  /// that wait for a marriage open and close with it, as in the game, unless there
  /// is a battle. Below rank A, neither keeps rank A+ with the other.
  Bond {
    /// One unit.
    a: usize,
    /// The other.
    b: usize,
    /// The rank, from 0 for none to 4 for S.
    to: usize,
  },
  /// Gives a unit rank A+ with a friend, and rank A if they don't have that yet,
  /// or takes rank A+ away. The friend's own rank A+ stays as it is.
  Friend {
    /// The unit.
    unit: usize,
    /// The friend, or nobody.
    to: Option<usize>,
  },
  /// Adds a new item to a store.
  Stock {
    /// The store.
    store: usize,
    /// The item.
    item: u16,
  },
  /// Sets how many of an item a store has, which in Awakening are the uses of
  /// all of them together. 0 removes it.
  Store {
    /// The store.
    store: usize,
    /// What to change.
    key: String,
    /// The number.
    to: u16,
  },
  /// Sets the uses of each of an item in a store.
  StoreUses {
    /// The store.
    store: usize,
    /// What to change.
    key: String,
    /// The uses.
    to: u16,
  },
  /// Forges one weapon from a store. The others like it stay as they are.
  ForgeStored {
    /// The store.
    store: usize,
    /// The weapon.
    key: String,
    /// How to forge it.
    forge: view::Forge,
  },
  /// Changes a forged weapon in the convoy.
  Reforge {
    /// The forged weapon.
    position: usize,
    /// Its name and stats.
    forge: view::Forge,
  },
  /// Sets the uses of a forged weapon in the convoy. 0 removes it.
  StoreForged {
    /// The forged weapon.
    position: usize,
    /// The uses.
    to: u16,
  },
  /// Turns a forged weapon in the convoy back into what it was made from.
  Unforge {
    /// The forged weapon.
    position: usize,
  },
  /// Sets how much money of one kind there is.
  Money {
    /// The kind.
    money: view::Money,
    /// The amount.
    to: u32,
  },
  /// Sets the play time.
  Time {
    /// The time in seconds.
    to: u64,
  },
  /// Sets the difficulty.
  Difficulty {
    /// The difficulty, as in the catalog.
    to: usize,
  },
  /// Sets what happens to fallen units.
  Mode {
    /// The mode, as in the catalog.
    to: usize,
  },
  /// Opens or closes a paralogue.
  Paralogue {
    /// Its number.
    number: u8,
    /// Whether it can be played.
    open: bool,
  },
  /// Changes what the player chose for their avatar.
  Avatar {
    /// The new choices.
    to: view::Avatar,
  },
  /// Changes what every slot shares.
  Shared {
    /// The new state.
    to: view::Shared,
  },
  /// Makes the fix that is offered for a problem.
  Fix {
    /// The problem's place in [`view::World::problems`].
    problem: usize,
  },
}
