//! In-game elapsed play time duration and formatting.
//!
//! Counts frames, as the game does, without 24-hour wrap-around.

use std::fmt;

/// Frames the game counts for each second of play.
const FRAMES_PER_SECOND: u32 = 60;

/// In-game elapsed play time.
///
/// Saves count it in frames. Everything shown to a person is in whole seconds.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct PlayTime {
  /// Frames elapsed.
  frames: u32,
}

impl PlayTime {
  /// Longest play time a save can be given: 999:59:59.
  pub const MAX: Self = Self::from_frames(1000 * 3600 * FRAMES_PER_SECOND - 1);

  /// Creates a `PlayTime` from the number of frames that a save stores.
  #[must_use]
  pub const fn from_frames(frames: u32) -> Self {
    Self { frames }
  }

  /// Returns the number of frames elapsed, as a save stores it.
  #[must_use]
  pub const fn frames(self) -> u32 {
    self.frames
  }

  /// Creates a `PlayTime` from total seconds elapsed.
  ///
  /// More than a save can store becomes the most it can store, which is above
  /// [`Self::MAX`].
  #[must_use]
  pub const fn from_secs(secs: u64) -> Self {
    let frames = secs.saturating_mul(FRAMES_PER_SECOND as u64);
    if frames > u32::MAX as u64 {
      return Self::from_frames(u32::MAX);
    }
    #[expect(clippy::cast_possible_truncation, reason = "checked above")]
    Self::from_frames(frames as u32)
  }

  /// Returns total elapsed seconds.
  #[must_use]
  pub const fn as_secs(self) -> u64 {
    (self.frames / FRAMES_PER_SECOND) as u64
  }

  /// Returns total hours elapsed.
  #[must_use]
  pub const fn hours(self) -> u64 {
    self.as_secs() / 3600
  }

  /// Returns minutes component (0..=59).
  #[must_use]
  pub const fn minutes(self) -> u8 {
    ((self.as_secs() % 3600) / 60) as u8
  }

  /// Returns seconds component (0..=59).
  #[must_use]
  pub const fn seconds(self) -> u8 {
    (self.as_secs() % 60) as u8
  }
}

impl fmt::Display for PlayTime {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(
      f,
      "{:02}:{:02}:{:02}",
      self.hours(),
      self.minutes(),
      self.seconds()
    )
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_play_time_formatting() {
    assert_eq!(PlayTime::from_secs(0).to_string(), "00:00:00");
    assert_eq!(PlayTime::from_secs(75).to_string(), "00:01:15");
    assert_eq!(PlayTime::from_secs(3661).to_string(), "01:01:01");
    assert_eq!(PlayTime::from_secs(360_000).to_string(), "100:00:00");
    assert_eq!(PlayTime::MAX.to_string(), "999:59:59");
  }

  #[test]
  fn test_play_time_counts_frames() {
    let time = PlayTime::from_frames(730_995);
    assert_eq!(time.to_string(), "03:23:03");
    assert_eq!(time.frames(), 730_995);
    assert_eq!(PlayTime::from_secs(75).frames(), 4500);
    assert!(PlayTime::from_secs(u64::MAX) > PlayTime::MAX);
  }
}
