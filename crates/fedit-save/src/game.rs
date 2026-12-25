//! Telling the games apart.
//!
//! All the games use the same file names and container, so only the blocks
//! inside a save show which game wrote it.

use std::fmt;

use crate::blocks;

/// Blocks only Awakening writes: chapter and battle saves, then `Global`.
const AWAKENING: [blocks::Tag; 2] =
  [blocks::Tag(*b"PAMG"), blocks::Tag(*b"81GD")];

/// Blocks only Fates writes. Every chapter save holds two of these: `43AC`, and
/// `80KL` or `70KL`.
const FATES: [blocks::Tag; 3] = [
  blocks::Tag(*b"80KL"),
  blocks::Tag(*b"70KL"),
  blocks::Tag(*b"43AC"),
];

/// A game whose saves can be recognized.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Game {
  /// Fire Emblem Awakening.
  Awakening,
  /// Fire Emblem Fates: Birthright, Conquest or Revelation.
  Fates,
}

impl Game {
  /// Works out which game wrote a save.
  ///
  /// Returns `None` if no known game's blocks are present, or if blocks from
  /// more than one game are.
  #[must_use]
  pub fn detect(index: &blocks::BlockIndex) -> Option<Self> {
    let has_any =
      |tags: &[blocks::Tag]| tags.iter().any(|&tag| index.get(tag).is_some());
    match (has_any(&AWAKENING), has_any(&FATES)) {
      (true, false) => Some(Self::Awakening),
      (false, true) => Some(Self::Fates),
      _ => None,
    }
  }
}

impl fmt::Display for Game {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(match self {
      Self::Awakening => "Fire Emblem Awakening",
      Self::Fates => "Fire Emblem Fates",
    })
  }
}
