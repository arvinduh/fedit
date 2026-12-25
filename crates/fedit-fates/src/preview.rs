//! The header the game shows on its file select screen.
//!
//! Owns the text and flags only the header has. The play time, chapter,
//! difficulty and route are repeated in the campaign block, which is the copy
//! this crate reads.

use fedit_save::text;

use crate::error;

/// Length of the header.
pub const LEN: usize = 0xC0;

/// The file select header of a save.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Preview {
  /// Header bytes.
  bytes: [u8; LEN],
}

impl Preview {
  /// Reads a header.
  pub(crate) fn parse(bytes: &[u8]) -> Result<Self, error::Error> {
    let len = bytes.len();
    let bytes = bytes
      .try_into()
      .map_err(|_| error::Error::PreviewLength { len })?;
    Ok(Self { bytes })
  }

  /// Returns the player's name.
  #[must_use]
  pub fn avatar_name(&self) -> String {
    text::read_utf16le(&self.bytes[0x0F..0x27])
  }

  /// Returns the short chapter label, such as "Chapter 7".
  #[must_use]
  pub fn chapter_label(&self) -> String {
    text::read_utf16le(&self.bytes[0x29..0x49])
  }

  /// Returns the chapter title.
  #[must_use]
  pub fn chapter_title(&self) -> String {
    text::read_utf16le(&self.bytes[0x49..0xBF])
  }

  /// Returns whether the save was made while preparing for a battle.
  #[must_use]
  pub const fn is_battle_prep(&self) -> bool {
    self.bytes[0x0D] & 0x01 != 0
  }
}
