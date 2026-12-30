//! Rebuilding a payload from its parts.
//!
//! A game's crate turns the blocks it understands into its own types. The
//! [`Frame`] is everything else: the index, the order of the blocks, and the
//! blocks nothing understands yet. So each byte of a save is held once, either
//! by a type that knows what it means or here.

use crate::blocks;
use crate::error;

/// A payload without the blocks that a game's crate writes itself.
///
/// Where the blocks were isn't part of it, because that follows from their sizes.
/// So two of these are equal if they build the same payload from the same
/// blocks.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Frame {
  /// The index, with zeros for where the blocks are, and the padding after it.
  index: Vec<u8>,
  /// Length of the preview header in front of the payload.
  preview_len: usize,
  /// Every block, in file order.
  slots: Vec<Slot>,
}

/// One block's place in a payload.
#[derive(Clone, Debug, Eq, PartialEq)]
struct Slot {
  /// The block's name.
  tag: blocks::Tag,
  /// Where the block was in the file, if it stores that itself.
  position: Option<[u8; 4]>,
  /// The whole block, or `None` if a game's crate writes it.
  bytes: Option<Vec<u8>>,
}

impl Frame {
  /// Keeps everything but the blocks in `written`, which the caller has read
  /// and will write itself.
  ///
  /// # Errors
  ///
  /// Fails if one of them doesn't exist.
  pub fn new(
    index: &blocks::BlockIndex,
    written: &[blocks::Tag],
  ) -> Result<Self, error::Error> {
    for &tag in written {
      index.require(tag)?;
    }
    let mut kept = index.index_bytes().to_vec();
    let mut offset = index.preview_len() + kept.len();
    let mut slots = Vec::new();
    for (block, entry) in index.blocks().zip(entries(&mut kept)) {
      let (tag, bytes) = (block.tag(), block.bytes());
      let position = stored(offset)?;
      // Blocks known to store their own position all have it at their end.
      let has_position = bytes.last_chunk() == Some(&position);
      slots.push(Slot {
        tag,
        position: has_position.then_some(position),
        bytes: (!written.contains(&tag)).then(|| bytes.to_vec()),
      });
      *entry = [0; 4];
      offset += bytes.len();
    }
    Ok(Self {
      index: kept,
      preview_len: index.preview_len(),
      slots,
    })
  }

  /// Returns the blocks that nothing understands yet, in file order.
  pub fn blocks(&self) -> impl Iterator<Item = (blocks::Tag, &[u8])> {
    let slots = self.slots.iter();
    slots.filter_map(|slot| Some((slot.tag, slot.bytes.as_deref()?)))
  }

  /// Returns the bytes of a block that nothing understands in full, tag
  /// included, to change the parts that are understood.
  pub fn block_mut(&mut self, tag: blocks::Tag) -> Option<&mut [u8]> {
    let mut slots = self.slots.iter_mut();
    slots.find(|slot| slot.tag == tag)?.bytes.as_deref_mut()
  }

  /// Builds the payload with the blocks that a game's crate has written, tags
  /// included.
  ///
  /// They can have another size than before. Later blocks move to make room, and
  /// the index is updated to match.
  ///
  /// # Errors
  ///
  /// Fails if a block is missing or has no place, or if a block that stores its
  /// own position would have to move.
  pub fn build(
    &self,
    written: &[(blocks::Tag, Vec<u8>)],
  ) -> Result<Vec<u8>, error::Error> {
    let is_written = |slot: &&Slot| slot.bytes.is_none();
    for &(tag, _) in written {
      let mut slots = self.slots.iter().filter(is_written);
      if !slots.any(|slot| slot.tag == tag) {
        return Err(error::Error::MissingBlock { tag });
      }
    }
    let mut index = self.index.clone();
    let mut data = Vec::new();
    for (slot, entry) in self.slots.iter().zip(entries(&mut index)) {
      let tag = slot.tag;
      let given = || written.iter().find(|(name, _)| *name == tag);
      let bytes = slot.bytes.as_ref().or_else(|| Some(&given()?.1));
      let bytes = bytes.ok_or(error::Error::MissingBlock { tag })?;
      *entry = stored(self.preview_len + self.index.len() + data.len())?;
      if slot.position.is_some_and(|position| position != *entry) {
        return Err(error::Error::FixedBlock { tag });
      }
      data.extend_from_slice(bytes);
    }
    Ok([index, data].concat())
  }
}

/// Returns the parts of an index that say where the blocks are.
fn entries(index: &mut [u8]) -> impl Iterator<Item = &mut [u8; 4]> {
  let (words, _) = index.as_chunks_mut();
  // The first word is the signature.
  words.iter_mut().skip(1)
}

/// Returns an offset in the file as the index stores it.
fn stored(offset: usize) -> Result<[u8; 4], error::Error> {
  let stored = u32::try_from(offset);
  let stored =
    stored.map_err(|_| error::Error::OffsetOutOfBounds { offset })?;
  Ok(stored.to_le_bytes())
}

#[cfg(test)]
mod tests {
  use super::*;

  const A: blocks::Tag = blocks::Tag(*b"AAAA");
  const B: blocks::Tag = blocks::Tag(*b"BBBB");
  const C: blocks::Tag = blocks::Tag(*b"CCCC");

  /// Builds a payload with three blocks, behind a preview of 8 bytes.
  fn payload(offsets: [u32; 3], data: &[u8]) -> Vec<u8> {
    let mut payload = b"EDNI".to_vec();
    payload.extend(offsets.iter().flat_map(|offset| offset.to_le_bytes()));
    payload.extend([0, 0, 0, 0, 7, 7]);
    payload.extend(data);
    payload
  }

  /// Returns the frame of a payload.
  fn frame(payload: Vec<u8>, written: &[blocks::Tag]) -> Frame {
    let index = blocks::BlockIndex::parse(payload, 8).expect("valid index");
    Frame::new(&index, written).expect("blocks exist")
  }

  #[test]
  fn the_same_blocks_give_the_same_payload() {
    let whole = payload([30, 36, 42], b"AAAA12BBBB34CCCC56");
    let frame = frame(whole.clone(), &[B]);
    let raw: Vec<_> = frame.blocks().collect();
    let expected = [(A, &b"AAAA12"[..]), (C, b"CCCC56")];
    assert_eq!(raw, expected, "blocks that nobody writes");
    let built = frame.build(&[(B, b"BBBB34".to_vec())]);
    assert_eq!(built, Ok(whole), "every byte is back");
  }

  #[test]
  fn later_blocks_make_room() {
    let whole = payload([30, 36, 42], b"AAAA12BBBB34CCCC56");
    let frame = frame(whole, &[B]);
    let bigger = frame.build(&[(B, b"BBBB3456".to_vec())]);
    let expected = payload([30, 36, 44], b"AAAA12BBBB3456CCCC56");
    assert_eq!(bigger, Ok(expected.clone()), "only the last block moved");
    let moved = self::frame(expected, &[B]);
    assert_eq!(moved, frame, "where blocks are makes no difference");
  }

  #[test]
  fn part_of_a_kept_block_can_change() {
    let whole = payload([30, 36, 42], b"AAAA12BBBB34CCCC56");
    let mut frame = frame(whole, &[B]);
    assert_eq!(frame.block_mut(B), None, "its own type changes it");
    let kept = frame.block_mut(C).expect("it is kept");
    kept[4] = b'7';
    let built = frame.build(&[(B, b"BBBB34".to_vec())]);
    let expected = payload([30, 36, 42], b"AAAA12BBBB34CCCC76");
    assert_eq!(built, Ok(expected), "nothing else changed");
  }

  #[test]
  fn every_written_block_has_to_be_there_once() {
    let whole = payload([30, 36, 42], b"AAAA12BBBB34CCCC56");
    let index = blocks::BlockIndex::parse(whole.clone(), 8);
    let index = index.expect("valid index");
    let gone = blocks::Tag(*b"DDDD");
    let missing = |tag| error::Error::MissingBlock { tag };
    let no_place = Frame::new(&index, &[gone]);
    assert_eq!(no_place, Err(missing(gone)), "not in the save");
    let frame = frame(whole, &[B]);
    assert_eq!(frame.build(&[]), Err(missing(B)), "not written");
    let block = |tag: blocks::Tag| (tag, tag.0.to_vec());
    let extra = frame.build(&[block(B), block(A)]);
    assert_eq!(extra, Err(missing(A)), "already kept as it was");
  }

  #[test]
  fn a_block_that_stores_its_position_stays_put() {
    // Both the last block and the one in the middle end with their position.
    let whole = payload([30, 36, 44], b"AAAA12BBBB\x24\0\0\0CCCC\x2C\0\0\0");
    let frame = frame(whole, &[A, B]);
    let middle = (B, b"BBBB\x24\0\0\0".to_vec());
    let same = frame.build(&[(A, b"AAAA34".to_vec()), middle.clone()]);
    let expected = payload([30, 36, 44], b"AAAA34BBBB\x24\0\0\0CCCC\x2C\0\0\0");
    assert_eq!(same, Ok(expected), "nothing moves");
    let moved = frame.build(&[(A, b"AAAA".to_vec()), middle]);
    let fixed = |tag| Err(error::Error::FixedBlock { tag });
    assert_eq!(moved, fixed(B), "a written block would move");
    let shorter = [(A, b"AAAA12".to_vec()), (B, b"BBBB".to_vec())];
    assert_eq!(frame.build(&shorter), fixed(C), "a kept block would move");
  }
}
