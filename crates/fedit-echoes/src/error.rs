//! Echoes save error definitions.
//!
//! Owns [`enum@Error`] for reading and editing a chapter save.

use thiserror;

use fedit_compress;
use fedit_save;

use crate::army;
use crate::character;
use crate::check;
use crate::class;
use crate::item;
use crate::roster;
use crate::stat;

/// Errors raised while reading or editing an Echoes chapter save.
#[derive(Debug, thiserror::Error)]
pub enum Error {
  /// The container could not be unpacked.
  #[error(transparent)]
  Container(#[from] fedit_compress::Error),
  /// The block index, or a block in it, could not be opened.
  #[error(transparent)]
  Index(#[from] fedit_save::Error),
  /// The save belongs to another game.
  #[error("this is a {found} save, not a Fire Emblem Echoes one")]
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
  /// An edit would raise a stat by more than the save can store.
  #[error("{points} points in {stat} are more than a save can store")]
  TooManyPoints {
    /// The stat.
    stat: stat::StatKind,
    /// Number of points gained.
    points: u8,
  },
  /// An edit would put money in the shared purse before there is one.
  #[error("the two armies don't share a purse yet")]
  NoJointPurse,
  /// Two characters have no support conversations.
  #[error("{a} and {b} can't support each other")]
  CannotSupport {
    /// One character.
    a: character::Character,
    /// The other one.
    b: character::Character,
  },
  /// An edit would marry two characters, which the save has no rank for.
  #[error("{a} and {b} can't marry, because rank A is the highest in Echoes")]
  CannotMarry {
    /// One character.
    a: character::Character,
    /// The other one.
    b: character::Character,
  },
  /// Two characters only support each other in downloadable content that the
  /// save knows nothing about.
  #[error(
    "{a} and {b} only support each other in downloadable content that this \
     save doesn't have"
  )]
  NoSupportRecord {
    /// One character.
    a: character::Character,
    /// The other one.
    b: character::Character,
  },
  /// An edit would promote a unit to a class that its own one doesn't lead to.
  #[error("{unit} can't promote from {from} to {class}")]
  CannotPromote {
    /// Name of the unit.
    unit: String,
    /// The unit's class.
    from: class::ClassId,
    /// The class it can't promote to.
    class: class::Class,
  },
  /// An edit was for something a unit doesn't hold.
  #[error("{unit} holds nothing in slot {slot}")]
  NothingHeld {
    /// Name of the unit.
    unit: String,
    /// The slot, from 0.
    slot: usize,
  },
  /// An edit would give an item to a unit that already holds one.
  #[error("{unit} already holds an item, and has no room for another")]
  InventoryFull {
    /// Name of the unit.
    unit: String,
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
  /// An edit was for a convoy slot that is empty or doesn't exist.
  #[error("{army}'s convoy has nothing in slot {slot}")]
  EmptySlot {
    /// Whose convoy it is.
    army: army::Army,
    /// The slot, from 0.
    slot: usize,
  },
  /// An edit would add an item to a convoy that has no empty slot.
  #[error("{army}'s convoy is full")]
  ConvoyFull {
    /// Whose convoy it is.
    army: army::Army,
  },
}

/// Checks a value that is the same in every known save.
///
/// Parts of a block carry a layout number of their own. Finding another number
/// means that the rest of the block can't be read safely.
pub(crate) const fn expect(
  field: &'static str,
  value: u8,
  known: u8,
) -> Result<(), Error> {
  if value == known {
    Ok(())
  } else {
    Err(Error::UnknownValue { field, value })
  }
}
