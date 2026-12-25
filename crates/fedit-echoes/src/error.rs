//! Echoes save error definitions.
//!
//! Owns [`enum@Error`] for reading a chapter save.

use thiserror;

use fedit_compress;
use fedit_save;

/// Errors raised while reading an Echoes chapter save.
#[derive(Debug, thiserror::Error)]
pub enum Error {
  /// The container could not be unpacked.
  #[error(transparent)]
  Container(#[from] fedit_compress::Error),
  /// The block index could not be read.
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
  /// A block every chapter save has was missing.
  #[error("block {tag} is missing")]
  MissingBlock {
    /// Tag of the missing block.
    tag: fedit_save::Tag,
  },
  /// A block ended early, or went on after its contents.
  #[error("block {tag} is damaged: {source}")]
  Block {
    /// Tag of the damaged block.
    tag: fedit_save::Tag,
    /// What went wrong inside it.
    source: fedit_save::Error,
  },
  /// A block is marked with a layout other than the known one.
  #[error("block {tag} has layout {found}, but only {known} is known")]
  UnknownLayout {
    /// Tag of the block.
    tag: fedit_save::Tag,
    /// Layout the block is marked with.
    found: u8,
    /// Layout this crate reads.
    known: u8,
  },
  /// A field held a value with no known meaning.
  #[error("{field} has the unknown value {value}")]
  UnknownValue {
    /// Name of the field.
    field: &'static str,
    /// Value found.
    value: u8,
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
