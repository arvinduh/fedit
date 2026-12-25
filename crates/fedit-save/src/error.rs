//! Save layout error definitions.
//!
//! Owns [`enum@Error`] for the block index and byte reading.

use thiserror;

use crate::blocks;

/// Errors raised while reading or changing a save's layout.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Error {
  /// The payload did not start with the block index signature.
  #[error("save does not start with a block index")]
  InvalidMagic,
  /// The block index listed no blocks.
  #[error("block index lists no blocks")]
  NoBlocks,
  /// A listed offset does not leave room for a block at that position.
  #[error("block offset {offset:#x} is outside the save")]
  OffsetOutOfBounds {
    /// Offset as stored in the index.
    offset: usize,
  },
  /// A listed offset does not come after the one before it.
  #[error("block offset {offset:#x} is out of order")]
  OffsetOutOfOrder {
    /// Offset as stored in the index.
    offset: usize,
  },
  /// Two blocks share a tag, so a lookup by tag would be ambiguous.
  #[error("block {tag} is listed twice")]
  DuplicateBlock {
    /// Repeated tag.
    tag: blocks::Tag,
  },
  /// A block that the save needs was missing.
  #[error("block {tag} is missing")]
  MissingBlock {
    /// Tag of the missing block.
    tag: blocks::Tag,
  },
  /// A block is marked with a layout other than the known one.
  #[error("block {tag} has layout {found}, but only {known} is known")]
  UnknownLayout {
    /// Tag of the block.
    tag: blocks::Tag,
    /// Layout the block is marked with.
    found: u8,
    /// Layout that can be read.
    known: u8,
  },
  /// Bytes were looked for past the end of a block, or in its tag.
  #[error("block {tag} has no {count} bytes of data at offset {offset:#x}")]
  OutsideBlock {
    /// Tag of the block.
    tag: blocks::Tag,
    /// Offset from the start of the block.
    offset: usize,
    /// Number of bytes looked for.
    count: usize,
  },
  /// A block that stores its own position would have to move.
  #[error("block {tag} can't be moved, because it stores its own position")]
  FixedBlock {
    /// Tag of the block.
    tag: blocks::Tag,
  },
  /// A read asked for more bytes than are left.
  #[error("needed {wanted} bytes at offset {offset:#x}, but {left} are left")]
  Truncated {
    /// Offset of the read.
    offset: usize,
    /// Number of bytes asked for.
    wanted: usize,
    /// Number of bytes left.
    left: usize,
  },
  /// Bytes were left over after everything known had been read.
  #[error("{count} unread bytes at offset {offset:#x}")]
  TrailingBytes {
    /// Offset of the first unread byte.
    offset: usize,
    /// Number of unread bytes.
    count: usize,
  },
}
