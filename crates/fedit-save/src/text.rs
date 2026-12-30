//! UTF-16LE text as the games store it.
//!
//! Owns reading and writing of null-terminated names and titles.

use std::fmt;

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

/// Writes text into a field of fixed size, with nulls after it.
///
/// Text that is too long is cut off, so its length has to be checked first.
pub fn write_utf16le(field: &mut [u8], text: &str) {
  field.fill(0);
  let places = field.as_chunks_mut::<2>().0;
  for (place, unit) in places.iter_mut().zip(text.encode_utf16()) {
    *place = unit.to_le_bytes();
  }
}

/// Text of any length, exactly as a save stores it.
///
/// Prints with U+FFFD in place of a code unit that isn't valid text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Text {
  /// Code units, without the null that ends them.
  units: Vec<u16>,
}

impl Text {
  /// Reads text of unknown length, along with the null that ends it.
  ///
  /// # Errors
  ///
  /// Fails if the data ends before a null.
  pub fn parse(cursor: &mut cursor::Cursor<'_>) -> Result<Self, error::Error> {
    let mut units = Vec::new();
    loop {
      match cursor.u16()? {
        0 => return Ok(Self { units }),
        unit => units.push(unit),
      }
    }
  }

  /// Creates text to store, or returns `None` if it contains a null.
  #[must_use]
  pub fn new(text: &str) -> Option<Self> {
    let units: Vec<u16> = text.encode_utf16().collect();
    (!units.contains(&0)).then_some(Self { units })
  }

  /// Writes the text and the null that ends it.
  pub fn write(&self, bytes: &mut Vec<u8>) {
    bytes.extend(self.units.iter().flat_map(|unit| unit.to_le_bytes()));
    bytes.extend([0, 0]);
  }
}

impl fmt::Display for Text {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.pad(&String::from_utf16_lossy(&self.units))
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
  fn fixed_width_text_fills_its_field() {
    let mut field = [7; 6];
    write_utf16le(&mut field, "A");
    assert_eq!(field, [b'A', 0, 0, 0, 0, 0], "nulls follow");
    write_utf16le(&mut field, "\u{e9}bcd");
    assert_eq!(field, [0xE9, 0, b'b', 0, b'c', 0], "the rest is cut off");
  }

  #[test]
  fn variable_width_text_consumes_the_null() {
    let mut cursor = cursor::Cursor::new(b"A\0\0\0\x07");
    let text = Text::parse(&mut cursor).expect("text ends with a null");
    assert_eq!(text.to_string(), "A", "text");
    assert_eq!(cursor.u8(), Ok(7), "next byte follows the null");
    let mut endless = cursor::Cursor::new(b"A\0b\0");
    assert!(Text::parse(&mut endless).is_err(), "no null");
  }

  #[test]
  fn text_can_be_created() {
    let text = Text::new("A\u{e9}").expect("it has no null");
    assert_eq!(text.to_string(), "A\u{e9}", "same text");
    let mut written = Vec::new();
    text.write(&mut written);
    assert_eq!(written, [b'A', 0, 0xE9, 0, 0, 0], "as it is stored");
    assert_eq!(Text::new("A\0b"), None, "a null would end it early");
  }

  #[test]
  fn text_is_written_as_it_was_read() {
    let stored = [b'A', 0, 0x00, 0xD8, 0, 0];
    let text = Text::parse(&mut cursor::Cursor::new(&stored));
    let text = text.expect("text ends with a null");
    assert_eq!(text.to_string(), "A\u{FFFD}", "lone surrogate");
    let mut written = Vec::new();
    text.write(&mut written);
    assert_eq!(written, stored, "but it isn't lost");
  }
}
