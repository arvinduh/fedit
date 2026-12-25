//! Save layout error definitions.
//!
//! Owns [`enum@Error`] for the block index and byte reading.

use thiserror;

use crate::blocks;

/// Errors raised while reading a save's layout.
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
