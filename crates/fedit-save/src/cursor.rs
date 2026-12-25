//! Bounds-checked reading of little-endian save data.
//!
//! Every read either returns the bytes asked for or an error, so a damaged save
//! can't cause a panic or be read past its end.

use crate::error;

/// Reads a byte slice from front to back.
#[derive(Clone, Debug)]
pub struct Cursor<'a> {
  /// Bytes being read.
  bytes: &'a [u8],
  /// Offset of the next unread byte.
  offset: usize,
}

impl<'a> Cursor<'a> {
  /// Starts reading at the front of `bytes`.
  #[must_use]
  pub const fn new(bytes: &'a [u8]) -> Self {
    Self { bytes, offset: 0 }
  }

  /// Returns the offset of the next unread byte.
  #[must_use]
  pub const fn offset(&self) -> usize {
    self.offset
  }

  /// Reads the next `count` bytes.
  ///
  /// # Errors
  ///
  /// Fails if fewer than `count` bytes are left.
  pub fn take(&mut self, count: usize) -> Result<&'a [u8], error::Error> {
    let rest = &self.bytes[self.offset..];
    let taken = rest.get(..count).ok_or(error::Error::Truncated {
      offset: self.offset,
      wanted: count,
      left: rest.len(),
    })?;
    self.offset += count;
    Ok(taken)
  }

  /// Reads the next `N` bytes as an array.
  ///
  /// # Errors
  ///
  /// Fails if fewer than `N` bytes are left.
  pub fn array<const N: usize>(&mut self) -> Result<[u8; N], error::Error> {
    let mut array = [0; N];
    array.copy_from_slice(self.take(N)?);
    Ok(array)
  }

  /// Reads one byte.
  ///
  /// # Errors
  ///
  /// Fails if no bytes are left.
  pub fn u8(&mut self) -> Result<u8, error::Error> {
    self.array().map(u8::from_le_bytes)
  }

  /// Reads a 16-bit number.
  ///
  /// # Errors
  ///
  /// Fails if fewer than 2 bytes are left.
  pub fn u16(&mut self) -> Result<u16, error::Error> {
    self.array().map(u16::from_le_bytes)
  }

  /// Reads a 32-bit number.
  ///
  /// # Errors
  ///
  /// Fails if fewer than 4 bytes are left.
  pub fn u32(&mut self) -> Result<u32, error::Error> {
    self.array().map(u32::from_le_bytes)
  }

  /// Returns everything that hasn't been read.
  #[must_use]
  pub fn rest(self) -> &'a [u8] {
    &self.bytes[self.offset..]
  }

  /// Confirms that everything has been read.
  ///
  /// # Errors
  ///
  /// Fails if any bytes are left.
  pub const fn finish(self) -> Result<(), error::Error> {
    let count = self.bytes.len() - self.offset;
    if count == 0 {
      Ok(())
    } else {
      Err(error::Error::TrailingBytes {
        offset: self.offset,
        count,
      })
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn reads_little_endian_numbers_in_order() {
    let mut cursor = Cursor::new(&[1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(cursor.u8(), Ok(1), "one byte");
    assert_eq!(cursor.u16(), Ok(0x0302), "two bytes");
    assert_eq!(cursor.u32(), Ok(0x0706_0504), "four bytes");
    assert_eq!(cursor.finish(), Ok(()), "nothing left");
  }

  #[test]
  fn a_failed_read_takes_nothing() {
    let mut cursor = Cursor::new(&[1, 2, 3]);
    let error = error::Error::Truncated {
      offset: 0,
      wanted: 4,
      left: 3,
    };
    assert_eq!(cursor.u32(), Err(error), "too short");
    assert_eq!(cursor.take(3), Ok(&[1, 2, 3][..]), "bytes still there");
  }

  #[test]
  fn a_huge_read_fails_without_overflow() {
    let mut cursor = Cursor::new(&[1, 2, 3]);
    cursor.u8().expect("first byte");
    assert!(
      cursor.take(usize::MAX).is_err(),
      "more than any slice holds"
    );
  }

  #[test]
  fn finish_reports_unread_bytes() {
    let mut cursor = Cursor::new(&[1, 2, 3]);
    cursor.u8().expect("first byte");
    let error = error::Error::TrailingBytes {
      offset: 1,
      count: 2,
    };
    assert_eq!(cursor.finish(), Err(error), "two bytes unread");
  }
}
