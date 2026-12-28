//! Fates save error definitions.
//!
//! Owns [`enum@Error`] for reading and editing a chapter save.

use thiserror;

use fedit_compress;
use fedit_save;

use crate::character;
use crate::check;
use crate::roster;
use crate::unit;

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
  /// An edit was for a unit that isn't in the save.
  #[error("there is no unit at {id}")]
  NoSuchUnit {
    /// Where the unit was looked for.
    id: roster::UnitId,
  },
  /// An edit would equip skill 0, which stands for an empty slot.
  #[error("skill 0 is an empty slot, so it can't be equipped")]
  NotASkill,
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
}
