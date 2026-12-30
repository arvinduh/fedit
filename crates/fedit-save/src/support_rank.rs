//! How far the support between two characters has come.
//!
//! The ranks are the same in all three games, except that _Echoes_ has no S.
//! How many points each one takes is up to the game's crate.

use std::fmt;

/// Support ranks between character pairs, lowest first.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum SupportRank {
  /// No active support rank.
  None = 0,
  /// Rank C support.
  C = 1,
  /// Rank B support.
  B = 2,
  /// Rank A support.
  A = 3,
  /// Rank S support (marriage / romantic union).
  S = 4,
}

impl SupportRank {
  /// All ranks, lowest first.
  pub const ALL: [Self; 5] = [Self::None, Self::C, Self::B, Self::A, Self::S];
}

impl fmt::Display for SupportRank {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.pad(match self {
      Self::None => "None",
      Self::C => "C",
      Self::B => "B",
      Self::A => "A",
      Self::S => "S",
    })
  }
}
