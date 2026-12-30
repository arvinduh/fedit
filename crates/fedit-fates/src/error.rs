//! Fates save error definitions.
//!
//! Owns [`enum@Error`] for reading and editing a chapter save.

use thiserror;

use fedit_compress;
use fedit_save;

use crate::character;
use crate::check;
use crate::class;
use crate::item;
use crate::roster;
use crate::skill;
use crate::stat;
use crate::unit;
use crate::weapon_name;

/// Errors raised while reading or editing a Fates chapter save.
#[derive(Debug, thiserror::Error)]
pub enum Error {
  /// The container could not be unpacked.
  #[error(transparent)]
  Container(#[from] fedit_compress::Error),
  /// The block index, or a block in it, could not be opened.
  #[error(transparent)]
  Index(#[from] fedit_save::Error),
  /// The save belongs to another game.
  #[error("this is a {found} save, not a Fire Emblem Fates one")]
  WrongGame {
    /// Game that wrote the save.
    found: fedit_save::Game,
  },
  /// The save doesn't belong to any game that can be recognized.
  #[error("this is not a save from a known game")]
  UnknownGame,
  /// The file is `Global` or another one that isn't a playthrough.
  #[error("this file is not a chapter save")]
  NotChapterSave,
  /// The save was made in the middle of a battle.
  #[error("saves made during a battle are not supported yet")]
  BattleSave,
  /// The preview header had the wrong length.
  #[error("preview header is {len} bytes long")]
  PreviewLength {
    /// Length found.
    len: usize,
  },
  /// A block ended early, or went on after its contents.
  #[error("block {tag} is damaged: {source}")]
  Block {
    /// Tag of the damaged block.
    tag: fedit_save::Tag,
    /// What went wrong inside it.
    source: fedit_save::Error,
  },
  /// A field held a value with no known meaning.
  #[error("{field} has the unknown value {value}")]
  UnknownValue {
    /// Name of the field.
    field: &'static str,
    /// Value found.
    value: u8,
  },
  /// Two lists of units are for the same group.
  #[error("the group {group} is in the save twice")]
  RepeatedGroup {
    /// The group.
    group: roster::Group,
  },
  /// Writing the save without a change would give another file.
  #[error("the save holds something fedit doesn't understand")]
  Unaccounted,
  /// The edit breaks a rule, or can't be stored.
  #[error(transparent)]
  Rejected(#[from] check::Rejected),
  /// No unit is the character that was looked for.
  #[error("{character} is not in this save")]
  NotInSave {
    /// Character looked for.
    character: character::Character,
  },
  /// More than one unit is the character that was looked for.
  #[error("{count} units in this save are {character}")]
  SeveralUnits {
    /// Character looked for.
    character: character::Character,
    /// Number of units that are.
    count: usize,
  },
  /// A unit has no numbers for supports.
  ///
  /// It comes from elsewhere, like the avatars of other players, or it isn't one
  /// that supports anyone.
  #[error("{unit} has no supports in this save")]
  NoSupports {
    /// Name of the unit.
    unit: String,
  },
  /// No unit is clearly the player's own avatar.
  #[error("the player's avatar is not in this save")]
  AvatarNotFound,
  /// The avatar's name was empty, too long or contained a null character.
  #[error("avatar name must be 1 to {max} characters long")]
  InvalidName {
    /// Longest name there is room for, in UTF-16 units.
    max: usize,
  },
  /// Two characters can't support each other.
  #[error("{a} and {b} can't support each other")]
  CannotSupport {
    /// One of the two.
    a: character::Character,
    /// The other one.
    b: character::Character,
  },
  /// Friends and siblings have no rank S.
  #[error("{a} and {b} can't marry")]
  CannotMarry {
    /// One of the two.
    a: character::Character,
    /// The other one.
    b: character::Character,
  },
  /// Only friends of the same gender have rank A+, and none with Corrin.
  #[error("{a} and {b} can't reach rank A+")]
  CannotReachAPlus {
    /// One of the two.
    a: character::Character,
    /// The other one.
    b: character::Character,
  },
  /// Where a save keeps the support between two characters is not known.
  #[error("fedit doesn't know where a save keeps the support of {a} and {b}")]
  UnknownSupport {
    /// One of the two.
    a: character::Character,
    /// The other one.
    b: character::Character,
  },
  /// The story of this save has no paralogue with this number.
  #[error("there is no paralogue {number} in this story")]
  NoSuchParalogue {
    /// The paralogue's number.
    number: u8,
  },
  /// An edit was for a unit that isn't in the save.
  #[error("there is no unit at {id}")]
  NoSuchUnit {
    /// Where the unit was looked for.
    id: roster::UnitId,
  },
  /// An edit would promote a unit that isn't in a base class, or to a class
  /// that isn't an advanced one.
  #[error(
    "{unit} can't promote from {from} to {class}. \
     Only a base class promotes, and only to an advanced one"
  )]
  CannotPromote {
    /// Name of the unit.
    unit: String,
    /// The unit's class.
    from: class::ClassId,
    /// The class it can't promote to.
    class: class::Class,
  },
  /// An edit would equip skill 0, which stands for an empty slot.
  #[error("skill 0 is an empty slot, so it can't be equipped or learned")]
  NotASkill,
  /// An edit would teach a skill that the save has no place for.
  #[error("{skill} belongs to one character, so nobody can learn it")]
  PersonalSkill {
    /// The skill.
    skill: skill::SkillId,
  },
  /// An edit would raise a stat by more than the save can store.
  #[error("{points} points in {stat} are more than a save can store")]
  TooManyPoints {
    /// The stat.
    stat: stat::StatKind,
    /// Number of points gained.
    points: u8,
  },
  /// An edit would equip more skills than there are slots.
  #[error("{count} skills don't fit in {} slots", unit::EQUIPPED_SKILLS_LEN)]
  TooManySkills {
    /// Number of skills.
    count: usize,
  },
  /// An edit would forge something that isn't a known weapon, or to a level
  /// that can't be stored.
  #[error("{unit} has nothing in slot {slot} that can be forged to +{level}")]
  CannotForge {
    /// Name of the unit.
    unit: String,
    /// The inventory slot, from 0.
    slot: usize,
    /// The new forge level.
    level: u8,
  },
  /// An edit would forge an item that isn't a known weapon, or to a level that
  /// can't be stored.
  #[error("{item} can't be forged to +{level}")]
  CannotForgeItem {
    /// The item.
    item: item::ItemId,
    /// The new forge level.
    level: u8,
  },
  /// An edit was for an inventory slot that is empty or doesn't exist.
  #[error("{unit} has nothing in slot {slot}")]
  EmptySlot {
    /// Name of the unit.
    unit: String,
    /// The inventory slot, from 0.
    slot: usize,
  },
  /// An edit would give an item to a unit that has no room for it.
  #[error("{unit} carries as many items as there are slots")]
  InventoryFull {
    /// Name of the unit.
    unit: String,
  },
  /// An edit would give a unit an item with more uses than it can store.
  #[error("{uses} uses are more than the {max} that a unit's item can have")]
  TooManyUses {
    /// Uses of the item.
    uses: u8,
    /// Most uses there can be.
    max: u8,
  },
  /// An edit would change the uses of an item that isn't known to have any.
  #[error("{item} doesn't count its uses")]
  NoUses {
    /// The item.
    item: item::ItemId,
  },
  /// An edit would name something that isn't a known weapon, or give it a name
  /// that can't be stored.
  #[error("{item} can't be given that name")]
  CannotName {
    /// The item.
    item: item::ItemId,
  },
  /// An edit would add a custom name to a save that has no number left for one.
  #[error("the save has no room for another custom name")]
  TooManyNames,
  /// An edit was for a convoy entry that doesn't exist.
  #[error("the convoy has no entry {entry}")]
  NoSuchEntry {
    /// Place in the convoy, from 0.
    entry: usize,
  },
  /// An edit would store more of an item than the save has room for.
  #[error("the save has no room for another {item} in the convoy")]
  ConvoyFull {
    /// The item.
    item: item::ItemId,
  },
  /// An edit would add an item with a custom name that isn't in the save.
  ///
  /// Such an item comes from another save, or from an earlier edit that took the
  /// last one with its name.
  #[error("the custom name of {item} is not in this save")]
  NoSuchName {
    /// The item.
    item: item::ItemId,
    /// The number of its name.
    name: weapon_name::WeaponNameId,
  },
}
