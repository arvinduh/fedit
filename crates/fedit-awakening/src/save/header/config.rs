//! Domain identifier types and game configuration enumerations.
//!
//! Owns typed difficulty and mode configurations for save slots.

use std::fmt;

/// Game difficulty setting.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Difficulty {
  /// Normal difficulty.
  Normal = 0,
  /// Hard difficulty.
  Hard = 1,
  /// Lunatic difficulty.
  Lunatic = 2,
  /// Lunatic+ difficulty.
  LunaticPlus = 3,
}

impl Difficulty {
  /// Converts a raw byte to a difficulty variant.
  #[must_use]
  pub(crate) const fn from_raw(raw: u8) -> Option<Self> {
    match raw {
      0 => Some(Self::Normal),
      1 => Some(Self::Hard),
      2 => Some(Self::Lunatic),
      3 => Some(Self::LunaticPlus),
      _ => None,
    }
  }
}

/// Permanent death gameplay mode.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameMode {
  /// Classic mode with permanent unit death.
  Classic = 0,
  /// Casual mode with unit revival after chapter victory.
  Casual = 1,
}

/// Bit of a save's campaign flags that is set in Casual mode.
const CASUAL_FLAG: u8 = 0x04;

impl GameMode {
  /// Reads the mode from the campaign flags.
  pub(crate) const fn from_flags(flags: u8) -> Self {
    if flags & CASUAL_FLAG == 0 {
      Self::Classic
    } else {
      Self::Casual
    }
  }

  /// Returns the campaign flags with this mode set.
  pub(crate) const fn write_to(self, flags: u8) -> u8 {
    match self {
      Self::Classic => flags & !CASUAL_FLAG,
      Self::Casual => flags | CASUAL_FLAG,
    }
  }
}

impl fmt::Display for Difficulty {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Normal => write!(f, "Normal"),
      Self::Hard => write!(f, "Hard"),
      Self::Lunatic => write!(f, "Lunatic"),
      Self::LunaticPlus => write!(f, "Lunatic+"),
    }
  }
}

impl fmt::Display for GameMode {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Classic => write!(f, "Classic"),
      Self::Casual => write!(f, "Casual"),
    }
  }
}
