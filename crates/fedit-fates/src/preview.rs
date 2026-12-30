//! The header the game shows on its file select screen.
//!
//! Owns the text and flags only the header has, and keeping the rest of it the
//! same as the campaign block. That block repeats the play time, chapter, mode,
//! difficulty and route, and is the copy this crate reads. The avatar's name is
//! repeated in the unit's record.

use std::array;
use std::ops;

use fedit_save;
use fedit_save::text;

use crate::campaign;
use crate::edit::Edit;
use crate::error;
use crate::save::Save;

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

/// Place of the avatar's name, without the null that always follows it.
const AVATAR_NAME: ops::Range<usize> = 0x0F..0x27;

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
    text::read_utf16le(&self.bytes[AVATAR_NAME])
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

  /// Sets the play time.
  pub(crate) fn set_play_time(&mut self, time: fedit_save::PlayTime) {
    let stored = &mut self.bytes[FRAMES..FRAMES + 4];
    stored.copy_from_slice(&time.frames().to_le_bytes());
  }

  /// Sets the avatar's name.
  pub(crate) fn set_avatar_name(&mut self, name: &str) {
    text::write_utf16le(&mut self.bytes[AVATAR_NAME], name);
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

  /// Names each value that differs from the campaign block's, with the edit
  /// that makes them the same if there is one.
  pub(crate) fn differences(
    &self,
    save: &Save,
  ) -> Vec<(&'static str, Option<Edit>)> {
    let frames = array::from_fn(|byte| self.bytes[FRAMES + byte]);
    let time = save.play_time();
    let (mode, difficulty) = (save.mode(), save.difficulty());
    let checks = [
      (
        u32::from_le_bytes(frames) == time.frames(),
        "play time",
        Some(Edit::PlayTime(time)),
      ),
      (self.bytes[CHAPTER] == save.chapter().0, "chapter", None),
      (
        self.bytes[MODE] == mode.flags(),
        "mode",
        Some(Edit::Mode(mode)),
      ),
      (self.bytes[ROUTE] == save.route().number(), "route", None),
      (
        self.bytes[DIFFICULTY] == difficulty.number(),
        "difficulty",
        Some(Edit::Difficulty(difficulty)),
      ),
    ];
    let differ = checks.into_iter().filter(|(is_same, ..)| !is_same);
    differ.map(|(_, name, edit)| (name, edit)).collect()
  }
}
