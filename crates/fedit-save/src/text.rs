//! UTF-16LE text as the games store it.
//!
//! Owns reading of null-terminated names and titles.

use crate::cursor;
use crate::error;

/// Reads text up to the first null, or to the end if there is none.
///
/// A code unit that isn't valid text becomes U+FFFD.
#[must_use]
pub fn read_utf16le(bytes: &[u8]) -> String {
  let units: Vec<u16> = bytes
    .as_chunks::<2>()
    .0
    .iter()
    .map(|&unit| u16::from_le_bytes(unit))
    .take_while(|&unit| unit != 0)
    .collect();
  String::from_utf16_lossy(&units)
}

/// Reads text of unknown length, along with the null that ends it.
///
/// # Errors
///
/// Fails if the data ends before a null.
pub fn take_utf16le(
  cursor: &mut cursor::Cursor<'_>,
) -> Result<String, error::Error> {
  let mut units = Vec::new();
  loop {
    match cursor.u16()? {
      0 => return Ok(String::from_utf16_lossy(&units)),
      unit => units.push(unit),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn fixed_width_text_stops_at_the_null() {
    assert_eq!(read_utf16le(b"A\0b\0\0\0c\0"), "Ab", "null ends it");
    assert_eq!(read_utf16le(b"A\0b\0"), "Ab", "a full field has no null");
    assert_eq!(read_utf16le(&[0x00, 0xD8]), "\u{FFFD}", "lone surrogate");
  }

  #[test]
  fn variable_width_text_consumes_the_null() {
    let mut cursor = cursor::Cursor::new(b"A\0\0\0\x07");
    assert_eq!(take_utf16le(&mut cursor).as_deref(), Ok("A"), "text");
    assert_eq!(cursor.u8(), Ok(7), "next byte follows the null");
    let mut endless = cursor::Cursor::new(b"A\0b\0");
    assert!(take_utf16le(&mut endless).is_err(), "no null");
  }
}
