//! The block index at the front of every decompressed save.
//!
//! A payload is an index, then blocks laid end to end. Each block starts with a
//! four-byte tag and runs to the start of the next one. Parsing keeps the
//! payload whole, so blocks nothing understands yet are never lost.
//!
//! Blocks can't be resized here on purpose. Fates' `80KL` block stores its own
//! position in the file at its start and end, so moving it would need a fix in
//! that block as well as in the index.

use std::fmt;
use std::ops;

use crate::cursor;
use crate::error;

/// Signature at the start of the index.
const MAGIC: [u8; 4] = *b"EDNI";

/// Four-byte name at the start of a block.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Tag(pub [u8; 4]);

impl fmt::Display for Tag {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "\"{}\"", self.0.escape_ascii())
  }
}

/// One block of a save.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Block<'a> {
  /// The block's name.
  tag: Tag,
  /// The whole block, tag included.
  bytes: &'a [u8],
}

impl<'a> Block<'a> {
  /// Returns the block's name.
  #[must_use]
  pub const fn tag(&self) -> Tag {
    self.tag
  }

  /// Returns the whole block, tag included.
  #[must_use]
  pub const fn bytes(&self) -> &'a [u8] {
    self.bytes
  }
}

/// A decompressed payload split into its blocks.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BlockIndex {
  /// The payload as it was given.
  payload: Vec<u8>,
  /// Where each block is, in file order.
  blocks: Vec<(Tag, ops::Range<usize>)>,
}

impl BlockIndex {
  /// Reads the index of a decompressed payload.
  ///
  /// Stored offsets count from the start of the file, so `preview_len` is the
  /// length of the preview header in front of the payload.
  ///
  /// # Errors
  ///
  /// Fails if the index is missing, lists nothing, or has an offset that is
  /// out of bounds, out of order or leads to a tag seen before.
  pub fn parse(
    payload: Vec<u8>,
    preview_len: usize,
  ) -> Result<Self, error::Error> {
    let mut cursor = cursor::Cursor::new(&payload);
    if cursor.array() != Ok(MAGIC) {
      return Err(error::Error::InvalidMagic);
    }
    let mut starts: Vec<(Tag, usize)> = Vec::new();
    // The index ends at a zero, or where the first block starts.
    while starts
      .first()
      .is_none_or(|&(_, start)| cursor.offset() < start)
    {
      let offset = cursor.u32()? as usize;
      if offset == 0 {
        break;
      }
      let out_of_bounds = error::Error::OffsetOutOfBounds { offset };
      let start = offset.checked_sub(preview_len).ok_or(out_of_bounds)?;
      let tag = payload
        .get(start..)
        .and_then(|rest| rest.first_chunk())
        .map(|&tag| Tag(tag))
        .ok_or(out_of_bounds)?;
      // A block needs room for its tag, and can't start inside the index.
      let earliest = starts
        .last()
        .map_or(cursor.offset(), |&(_, previous)| previous + 4);
      if start < earliest {
        return Err(error::Error::OffsetOutOfOrder { offset });
      }
      if starts.iter().any(|&(seen, _)| seen == tag) {
        return Err(error::Error::DuplicateBlock { tag });
      }
      starts.push((tag, start));
    }
    if starts.is_empty() {
      return Err(error::Error::NoBlocks);
    }
    let ends = starts
      .iter()
      .skip(1)
      .map(|&(_, start)| start)
      .chain([payload.len()]);
    let blocks = starts
      .iter()
      .zip(ends)
      .map(|(&(tag, start), end)| (tag, start..end))
      .collect();
    Ok(Self { payload, blocks })
  }

  /// Returns the whole payload, unchanged.
  #[must_use]
  pub fn payload(&self) -> &[u8] {
    &self.payload
  }

  /// Returns the bytes in front of the first block: the index itself, and the
  /// padding after it.
  #[must_use]
  pub fn index_bytes(&self) -> &[u8] {
    let end = self.blocks.first().map_or(0, |(_, range)| range.start);
    &self.payload[..end]
  }

  /// Returns every block in file order.
  pub fn blocks(&self) -> impl Iterator<Item = Block<'_>> {
    self.blocks.iter().map(|(tag, range)| Block {
      tag: *tag,
      bytes: &self.payload[range.clone()],
    })
  }

  /// Finds a block by its tag.
  #[must_use]
  pub fn get(&self, tag: Tag) -> Option<Block<'_>> {
    self.blocks().find(|block| block.tag == tag)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  /// Builds a payload with this index, then this data.
  fn payload(offsets: &[u32], data: &[u8]) -> Vec<u8> {
    let mut payload = MAGIC.to_vec();
    payload.extend(offsets.iter().flat_map(|offset| offset.to_le_bytes()));
    payload.extend(data);
    payload
  }

  #[test]
  fn blocks_run_to_the_next_block() {
    let bytes = payload(&[16, 22, 0], b"AAAA12BBBB");
    let index = BlockIndex::parse(bytes.clone(), 0).expect("valid index");
    let blocks: Vec<&[u8]> = index.blocks().map(|b| b.bytes()).collect();
    assert_eq!(blocks, [&b"AAAA12"[..], b"BBBB"], "blocks");
    assert_eq!(index.index_bytes(), &bytes[..16], "index");
    assert_eq!(index.payload(), bytes, "payload is kept");
  }

  #[test]
  fn offsets_count_the_preview() {
    let index = BlockIndex::parse(payload(&[0xC0 + 12, 0], b"AAAA"), 0xC0)
      .expect("valid index");
    let block = index.get(Tag(*b"AAAA")).expect("block is listed");
    assert_eq!(block.bytes(), b"AAAA", "found behind the preview");
  }

  #[test]
  fn a_full_index_needs_no_zero_to_end_it() {
    let index = BlockIndex::parse(payload(&[12, 16], b"AAAABBBB"), 0)
      .expect("valid index");
    assert_eq!(index.blocks().count(), 2, "the first block ends the index");
  }

  #[test]
  fn bad_indexes_are_refused() {
    use error::Error::{
      DuplicateBlock, InvalidMagic, NoBlocks, OffsetOutOfBounds,
      OffsetOutOfOrder, Truncated,
    };
    let parse = |offsets: &[u32], data: &[u8]| {
      BlockIndex::parse(payload(offsets, data), 4)
    };
    assert_eq!(
      BlockIndex::parse(b"RESU".to_vec(), 0),
      Err(InvalidMagic),
      "wrong signature"
    );
    assert_eq!(BlockIndex::parse(vec![], 0), Err(InvalidMagic), "empty");
    assert_eq!(parse(&[0], b"AAAA"), Err(NoBlocks), "nothing listed");
    assert!(
      matches!(parse(&[], b""), Err(Truncated { .. })),
      "index cut short"
    );
    assert_eq!(
      parse(&[3, 0], b"AAAA"),
      Err(OffsetOutOfBounds { offset: 3 }),
      "inside the preview"
    );
    assert_eq!(
      parse(&[17, 0], b"AAAA"),
      Err(OffsetOutOfBounds { offset: 17 }),
      "no room for a tag"
    );
    assert_eq!(
      parse(&[8, 0], b"AAAA"),
      Err(OffsetOutOfOrder { offset: 8 }),
      "inside the index"
    );
    assert_eq!(
      parse(&[24, 20, 0], b"AAAABBBB"),
      Err(OffsetOutOfOrder { offset: 20 }),
      "backwards"
    );
    assert_eq!(
      parse(&[20, 24, 0], b"AAAAAAAA"),
      Err(DuplicateBlock { tag: Tag(*b"AAAA") }),
      "same tag twice"
    );
  }

  #[test]
  fn tags_print_without_control_characters() {
    assert_eq!(
      Tag(*b"\0PAM").to_string(),
      "\"\\x00PAM\"",
      "null is escaped"
    );
  }
}
