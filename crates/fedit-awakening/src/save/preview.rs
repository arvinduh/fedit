//! The header the game shows on its file select screen.
//!
//! Owns the text and flags only the header has, and keeping the rest of it the
//! same as the campaign block. That block repeats the play time, mode and
//! difficulty, and is the copy that a [`Save`] reads.

use crate::save::Edit;
use crate::save::Error;
use crate::save::PlayTime;
use crate::save::Save;
use crate::save::campaign;
use crate::save::utils::text;

/// Length of the header.
pub const LEN: usize = 0xC0;

/// Offset of the play time in frames.
const FRAMES: usize = 0x01;

/// Offset of the campaign flags, which tell the mode.
const MODE_FLAGS: usize = 0x08;

/// Offset of the flags whose lowest bit marks Lunatic+.
const LUNATIC_PLUS: usize = 0x09;

/// Offset of the difficulty.
const DIFFICULTY: usize = 0x0D;

/// Where the player's name is.
const AVATAR_NAME: std::ops::Range<usize> = 0x10..0x2A;

/// The file select header of a save.
///
/// It can be read without unpacking the rest of the file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Preview {
  /// Header bytes.
  bytes: [u8; LEN],
}

impl Preview {
  /// Reads the header at the start of a save file.
  ///
  /// # Errors
  ///
  /// Returns [`Error::PreviewLength`] if there are fewer than [`LEN`] bytes.
  pub fn from_bytes(file: &[u8]) -> Result<Self, Error> {
    let bytes = file.first_chunk();
    let bytes = bytes.ok_or(Error::PreviewLength { len: file.len() })?;
    Ok(Self { bytes: *bytes })
  }

  /// Returns the player's name.
  #[must_use]
  pub fn avatar_name(&self) -> String {
    text::read_utf16le(&self.bytes[AVATAR_NAME])
  }

  /// Returns the short chapter label, such as "Chapter 7".
  #[must_use]
  pub fn chapter_label(&self) -> String {
    text::read_utf16le(&self.bytes[0x2A..0x4A])
  }

  /// Returns the chapter title.
  #[must_use]
  pub fn chapter_title(&self) -> String {
    text::read_utf16le(&self.bytes[0x4A..0x6A])
  }

  /// Returns the difficulty, or `None` if it isn't one fedit knows.
  #[must_use]
  pub const fn difficulty(&self) -> Option<campaign::Difficulty> {
    let is_plus = self.bytes[LUNATIC_PLUS] & 0x01 != 0;
    campaign::Difficulty::parse(self.bytes[DIFFICULTY], is_plus)
  }

  /// Returns what happens to units that fall in battle.
  #[must_use]
  pub const fn mode(&self) -> campaign::Mode {
    campaign::Mode::from_flags(self.bytes[MODE_FLAGS])
  }

  /// Returns the total play time.
  #[must_use]
  pub fn play_time(&self) -> PlayTime {
    let frames = std::array::from_fn(|byte| self.bytes[FRAMES + byte]);
    PlayTime::from_frames(u32::from_le_bytes(frames))
  }

  /// Returns the header bytes.
  pub(crate) const fn bytes(&self) -> &[u8; LEN] {
    &self.bytes
  }

  /// Sets the player's name.
  pub(crate) fn set_avatar_name(&mut self, name: &str) {
    text::write_utf16le(&mut self.bytes[AVATAR_NAME], name);
  }

  /// Sets the difficulty.
  pub(crate) const fn set_difficulty(
    &mut self,
    difficulty: campaign::Difficulty,
  ) {
    let (number, is_plus) = difficulty.stored();
    self.bytes[DIFFICULTY] = number;
    self.bytes[LUNATIC_PLUS] = self.bytes[LUNATIC_PLUS] & !0x01 | is_plus as u8;
  }

  /// Sets what happens to units that fall in battle.
  pub(crate) const fn set_mode(&mut self, mode: campaign::Mode) {
    self.bytes[MODE_FLAGS] = mode.write_to(self.bytes[MODE_FLAGS]);
  }

  /// Sets the total play time.
  pub(crate) fn set_play_time(&mut self, time: PlayTime) {
    self.bytes[FRAMES..FRAMES + 4]
      .copy_from_slice(&time.frames().to_le_bytes());
  }

  /// Names each value that differs from the campaign block's, with the edit
  /// that makes them the same.
  pub(crate) fn differences(&self, save: &Save) -> Vec<(&'static str, Edit)> {
    let (time, mode) = (save.play_time(), save.mode());
    let difficulty = save.difficulty();
    let same_difficulty = self.difficulty() == Some(difficulty);
    let checks = [
      (self.play_time() == time, "play time", Edit::PlayTime(time)),
      (self.mode() == mode, "mode", Edit::Mode(mode)),
      (same_difficulty, "difficulty", Edit::Difficulty(difficulty)),
    ];
    let differ = checks.into_iter().filter(|(is_same, ..)| !is_same);
    differ.map(|(_, name, edit)| (name, edit)).collect()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn values_are_read_from_their_offsets() {
    let mut raw = [0; LEN];
    raw[MODE_FLAGS] = 0x20;
    raw[DIFFICULTY] = 1;
    text::write_utf16le(&mut raw[0x10..0x2A], "Robin");
    text::write_utf16le(&mut raw[0x2A..0x4A], "Chapter 19");
    text::write_utf16le(&mut raw[0x4A..0x6A], "The Conqueror");
    let preview = Preview::from_bytes(&raw).expect("long enough");
    assert_eq!(
      preview.difficulty(),
      Some(campaign::Difficulty::Hard),
      "difficulty"
    );
    assert_eq!(preview.mode(), campaign::Mode::Classic, "mode");
    assert_eq!(preview.avatar_name(), "Robin", "name");
    assert_eq!(preview.chapter_label(), "Chapter 19", "label");
    assert_eq!(preview.chapter_title(), "The Conqueror", "title");
    assert!(Preview::from_bytes(&raw[1..]).is_err(), "one byte short");
  }

  #[test]
  fn values_can_be_replaced() {
    let mut preview = Preview { bytes: [0xFF; LEN] };
    for difficulty in campaign::Difficulty::ALL {
      preview.set_difficulty(difficulty);
      assert_eq!(preview.difficulty(), Some(difficulty), "difficulty");
    }
    preview.set_mode(campaign::Mode::Classic);
    assert_eq!(preview.mode(), campaign::Mode::Classic, "mode");
    preview.set_avatar_name("Chrom");
    assert_eq!(preview.avatar_name(), "Chrom", "name");
    preview.set_play_time(PlayTime::from_secs(5));
    assert_eq!(preview.play_time(), PlayTime::from_secs(5), "play time");
  }
}
