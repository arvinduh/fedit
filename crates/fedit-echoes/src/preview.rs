//! The header the game shows on its file select screen.
//!
//! Owns keeping its play time, difficulty and mode the same as the campaign
//! block's, which is the copy this crate reads. The rest of the header isn't
//! read.

use std::array;

use fedit_save;

use crate::campaign;
use crate::edit::Edit;
use crate::error;
use crate::save::Save;

/// Length of the header.
pub const LEN: usize = 0xC0;

/// Offset of the play time in frames.
const FRAMES: usize = 0x05;

/// Offset of the campaign's flags, one of which is the mode.
const FLAGS: usize = 0x0A;

/// Offset of the difficulty.
const DIFFICULTY: usize = 0x0F;

/// Offset of the mode, which is here once more.
const MODE: usize = 0x10;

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

  /// Returns the header bytes.
  #[must_use]
  pub const fn bytes(&self) -> &[u8; LEN] {
    &self.bytes
  }

  /// Sets the play time.
  pub(crate) fn set_play_time(&mut self, time: fedit_save::PlayTime) {
    let stored = &mut self.bytes[FRAMES..FRAMES + 4];
    stored.copy_from_slice(&time.frames().to_le_bytes());
  }

  /// Sets the difficulty.
  pub(crate) const fn set_difficulty(
    &mut self,
    difficulty: campaign::Difficulty,
  ) {
    self.bytes[DIFFICULTY] = difficulty.number();
  }

  /// Sets the mode.
  pub(crate) const fn set_mode(&mut self, mode: campaign::Mode) {
    self.bytes[FLAGS] = mode.put_in_flags(self.bytes[FLAGS]);
    self.bytes[MODE] = Self::mode_number(mode);
  }

  /// Returns the number the header uses for a mode.
  const fn mode_number(mode: campaign::Mode) -> u8 {
    match mode {
      campaign::Mode::Casual => 0,
      campaign::Mode::Classic => 1,
    }
  }

  /// Names each value that differs from the campaign block's, with the edit
  /// that makes them the same.
  pub(crate) fn differences(&self, save: &Save) -> Vec<(&'static str, Edit)> {
    let frames = array::from_fn(|byte| self.bytes[FRAMES + byte]);
    let (time, difficulty) = (save.play_time(), save.difficulty());
    let (mode, flags) = (save.mode(), self.bytes[FLAGS]);
    let checks = [
      (
        u32::from_le_bytes(frames) == time.frames(),
        "play time",
        Edit::PlayTime(time),
      ),
      (
        self.bytes[DIFFICULTY] == difficulty.number(),
        "difficulty",
        Edit::Difficulty(difficulty),
      ),
      (
        mode.put_in_flags(flags) == flags
          && self.bytes[MODE] == Self::mode_number(mode),
        "mode",
        Edit::Mode(mode),
      ),
    ];
    let differ = checks.into_iter().filter(|(is_same, ..)| !is_same);
    differ.map(|(_, name, edit)| (name, edit)).collect()
  }
}
