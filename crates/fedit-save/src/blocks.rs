//! The block index at the front of every decompressed save.
//!
//! A payload is an index, then blocks laid end to end. Each block starts with a
//! four-byte tag and runs to the start of the next one. Parsing keeps the
//! payload whole, so blocks nothing understands yet are never lost.
//!
//! An index can be changed in two ways only, and neither can break it:
//! [`BlockIndex::write`] overwrites data inside a block, and
//! [`BlockIndex::payload_with`] builds a new payload around blocks of another
//! size.

use std::fmt;
use std::ops;

use crate::cursor;
use crate::error;

/// Signature at the start of the index.
const MAGIC: [u8; 4] = *b"EDNI";

/// Size of an index entry, which is also the size of a tag.
const WORD: usize = 4;

/// Blocks that store their own position in the file, so moving one would need a
/// change inside it too. This one is in Fates saves.
const FIXED_BLOCKS: [Tag; 1] = [Tag(*b"80KL")];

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
  /// The payload, index included.
  payload: Vec<u8>,
  /// Length of the preview header in front of the payload.
  preview_len: usize,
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
    // The index ends at a zero, or when the first block leaves no room for
    // another entry.
    while starts
      .first()
      .is_none_or(|&(_, start)| cursor.offset() + WORD <= start)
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
        .map_or(cursor.offset(), |&(_, previous)| previous + WORD);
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
    Ok(Self {
      payload,
      preview_len,
      blocks,
    })
  }

  /// Returns the whole payload.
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

  /// Finds a block by its tag, where a save without it is damaged.
  ///
  /// # Errors
  ///
  /// Fails if there is no such block.
  pub fn require(&self, tag: Tag) -> Result<Block<'_>, error::Error> {
    self.get(tag).ok_or(error::Error::MissingBlock { tag })
  }

  /// Starts reading a block that has a layout number after its tag.
  ///
  /// The cursor's offsets count from the start of the block.
  ///
  /// # Errors
  ///
  /// Fails if there is no such block, or it has a layout other than `known`.
  pub fn open(
    &self,
    tag: Tag,
    known: u8,
  ) -> Result<cursor::Cursor<'_>, error::Error> {
    let mut cursor = cursor::Cursor::new(self.require(tag)?.bytes());
    cursor.take(WORD)?;
    let found = cursor.u8()?;
    if found == known {
      Ok(cursor)
    } else {
      Err(error::Error::UnknownLayout { tag, found, known })
    }
  }

  /// Overwrites data inside a block, at an offset from the block's start.
  ///
  /// The block keeps its tag, its size and its position.
  ///
  /// # Errors
  ///
  /// Fails and changes nothing if there is no such block, or if the bytes would
  /// touch its tag or go past its end.
  pub fn write(
    &mut self,
    tag: Tag,
    offset: usize,
    bytes: &[u8],
  ) -> Result<(), error::Error> {
    let (_, range) = self
      .blocks
      .iter()
      .find(|(name, _)| *name == tag)
      .ok_or(error::Error::MissingBlock { tag })?;
    let count = bytes.len();
    let target = self.payload[range.clone()]
      .get_mut(offset..)
      .and_then(|rest| rest.get_mut(..count))
      .filter(|_| offset >= WORD)
      .ok_or(error::Error::OutsideBlock { tag, offset, count })?;
    target.copy_from_slice(bytes);
    Ok(())
  }

  /// Builds a payload with some blocks replaced by others, tag included, that
  /// can have another size.
  ///
  /// Later blocks move to make room, and the index is updated to match. The
  /// result has to be parsed again, so it is checked like any other payload.
  ///
  /// # Errors
  ///
  /// Fails if one of the blocks doesn't exist, or if a block that stores its
  /// own position would have to move.
  pub fn payload_with(
    &self,
    replaced: &[(Tag, Vec<u8>)],
  ) -> Result<Vec<u8>, error::Error> {
    for &(tag, _) in replaced {
      self.require(tag)?;
    }
    let mut index = self.index_bytes().to_vec();
    let mut data = Vec::new();
    let (words, _) = index.as_chunks_mut::<WORD>();
    // The first word is the signature.
    let entries = words.iter_mut().skip(1);
    for (block, entry) in self.blocks().zip(entries) {
      let offset = self.preview_len + self.index_bytes().len() + data.len();
      let stored = u32::try_from(offset)
        .map_err(|_| error::Error::OffsetOutOfBounds { offset })?
        .to_le_bytes();
      if *entry != stored && FIXED_BLOCKS.contains(&block.tag) {
        return Err(error::Error::FixedBlock { tag: block.tag });
      }
      *entry = stored;
      let bytes = replaced
        .iter()
        .find(|(tag, _)| *tag == block.tag)
        .map_or(block.bytes, |(_, bytes)| bytes);
      data.extend_from_slice(bytes);
    }
    Ok([index, data].concat())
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
    let index =
      BlockIndex::parse(payload(&[10], b"??AAAA"), 0).expect("valid index");
    assert_eq!(index.blocks().count(), 1, "no room for a second entry");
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
  fn a_block_that_is_needed_is_named_when_missing() {
    let index = BlockIndex::parse(payload(&[12, 0], b"AAAA\x02"), 0)
      .expect("valid index");
    let (here, gone) = (Tag(*b"AAAA"), Tag(*b"BBBB"));
    let missing = error::Error::MissingBlock { tag: gone };
    assert_eq!(index.require(gone), Err(missing), "not in the index");
    assert_eq!(index.open(gone, 2).err(), Some(missing), "can't be opened");
    let layout = error::Error::UnknownLayout {
      tag: here,
      found: 2,
      known: 3,
    };
    assert_eq!(index.open(here, 3).err(), Some(layout), "another layout");
    let cursor = index.open(here, 2).expect("known layout");
    assert_eq!(cursor.offset(), 5, "after the tag and layout");
  }

  #[test]
  fn writing_stays_inside_the_data_of_a_block() {
    let bytes = payload(&[16, 22, 0], b"AAAA12BBBB34");
    let mut index = BlockIndex::parse(bytes.clone(), 0).expect("valid index");
    let tag = Tag(*b"AAAA");
    for (offset, data) in [
      (3, &b"x"[..]),
      (4, b"xyz"),
      (6, b"x"),
      (7, b""),
      (usize::MAX, b"x"),
    ] {
      let count = data.len();
      assert_eq!(
        index.write(tag, offset, data),
        Err(error::Error::OutsideBlock { tag, offset, count }),
        "{count} bytes at {offset}"
      );
    }
    let gone = Tag(*b"CCCC");
    assert_eq!(
      index.write(gone, 4, b"x"),
      Err(error::Error::MissingBlock { tag: gone }),
      "no such block"
    );
    assert_eq!(index.payload(), bytes, "refused writes change nothing");
    index.write(tag, 5, b"x").expect("last byte of the block");
    let expected = payload(&[16, 22, 0], b"AAAA1xBBBB34");
    assert_eq!(index.payload(), expected, "one byte changed");
  }

  #[test]
  fn replacing_a_block_moves_the_later_ones() {
    let bytes = payload(&[24, 30, 36, 0, 7], b"AAAA12BBBB34CCCC56");
    let index = BlockIndex::parse(bytes.clone(), 0).expect("valid index");
    let same = index.payload_with(&[]).expect("nothing replaced");
    assert_eq!(same, bytes, "every byte is kept");

    let bigger = index
      .payload_with(&[(Tag(*b"BBBB"), b"BBBB3456".to_vec())])
      .expect("replaced block");
    let expected = payload(&[24, 30, 38, 0, 7], b"AAAA12BBBB3456CCCC56");
    assert_eq!(bigger, expected, "only the last block moved");

    let gone = Tag(*b"DDDD");
    assert_eq!(
      index.payload_with(&[(gone, vec![])]),
      Err(error::Error::MissingBlock { tag: gone }),
      "no such block"
    );
  }

  #[test]
  fn replacing_a_block_counts_the_preview() {
    let index =
      BlockIndex::parse(payload(&[0xC0 + 16, 0xC0 + 20, 0], b"AAAABBBB"), 0xC0)
        .expect("valid index");
    let bigger = index
      .payload_with(&[(Tag(*b"AAAA"), b"AAAA1".to_vec())])
      .expect("replaced block");
    let expected = payload(&[0xC0 + 16, 0xC0 + 21, 0], b"AAAA1BBBB");
    assert_eq!(bigger, expected, "offsets still count the preview");
  }

  #[test]
  fn a_block_that_stores_its_position_stays_put() {
    let index = BlockIndex::parse(payload(&[16, 22, 0], b"AAAA1280KL34"), 0)
      .expect("valid index");
    let tag = Tag(*b"80KL");
    assert_eq!(
      index.payload_with(&[(Tag(*b"AAAA"), b"AAAA".to_vec())]),
      Err(error::Error::FixedBlock { tag }),
      "it would move"
    );
    let same_size = index.payload_with(&[(Tag(*b"AAAA"), b"AAAA99".to_vec())]);
    let expected = payload(&[16, 22, 0], b"AAAA9980KL34");
    assert_eq!(same_size, Ok(expected), "nothing moves");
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
