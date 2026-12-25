//! The header the game shows on its file select screen.
//!
//! Owns the text and flags only the header has, and keeping the rest of it the
//! same as the campaign block. That block repeats the play time, chapter, mode,
//! difficulty and route, and is the copy this crate reads.

use fedit_save::text;

use crate::campaign;
use crate::error;

/// Length of the header.
pub const LEN: usize = 0xC0;

/// Offset of the play time in frames.
const FRAMES: usize = 0x01;

/// Offset of the chapter.
const CHAPTER: usize = 0x05;

/// Offset of the mode.
const MODE: usize = 0x06;

/// Offset of the route.
const ROUTE: usize = 0x0B;

/// Offset of the difficulty.
const DIFFICULTY: usize = 0x0C;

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

  /// Returns the header bytes.
  pub(crate) const fn bytes(&self) -> &[u8; LEN] {
    &self.bytes
  }

  /// Sets the mode.
  pub(crate) const fn set_mode(&mut self, mode: campaign::Mode) {
    self.bytes[MODE] = mode.flags();
  }

  /// Sets the difficulty.
  pub(crate) const fn set_difficulty(
    &mut self,
    difficulty: campaign::Difficulty,
  ) {
    self.bytes[DIFFICULTY] = difficulty.number();
  }

  /// Names the first value that differs from the campaign block's.
  pub(crate) fn difference(
    &self,
    campaign: &campaign::Campaign,
  ) -> Option<&'static str> {
    let frames = std::array::from_fn(|byte| self.bytes[FRAMES + byte]);
    let same = [
      ("play time", u32::from_le_bytes(frames) == campaign.frames()),
      ("chapter", self.bytes[CHAPTER] == campaign.chapter().0),
      ("mode", self.bytes[MODE] == campaign.mode().flags()),
      ("route", self.bytes[ROUTE] == campaign.route().number()),
      (
        "difficulty",
        self.bytes[DIFFICULTY] == campaign.difficulty().number(),
      ),
    ];
    same.iter().find(|(_, same)| !same).map(|(name, _)| *name)
  }
}
