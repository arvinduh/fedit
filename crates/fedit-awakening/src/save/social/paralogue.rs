//! World map paralogue progression and child parentage associations.
//!
//! Tracks paralogue completion states and which chapter each paralogue waits for.
//! Whether a state suits the rest of the save is up to [`crate::check`].

use thiserror;

use crate::save::roster::unit::character;

/// Errors that can occur when updating paralogue progression.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Error {
  /// Character is not a canonical child unit with variable parentage.
  #[error("character '{child}' does not have variable parentage")]
  NotAChildCharacter {
    /// Non-child character.
    child: character::Character,
  },
}

/// Progression state of a world map stage or paralogue node.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParalogueState {
  /// Stage is locked and hidden on the world map.
  Locked,
  /// Stage has been completed and cleared.
  Completed,
  /// Stage is unlocked and available for battle.
  Unlocked,
}

impl ParalogueState {
  /// Converts a raw byte value into a [`ParalogueState`].
  #[must_use]
  pub(crate) const fn from_raw(raw: u8) -> Self {
    match raw {
      1 => Self::Completed,
      2 => Self::Unlocked,
      _ => Self::Locked,
    }
  }

  /// Converts a [`ParalogueState`] variant into its raw byte representation.
  #[must_use]
  pub(crate) const fn raw_id(self) -> u8 {
    match self {
      Self::Locked => 0,
      Self::Completed => 1,
      Self::Unlocked => 2,
    }
  }
}

/// What a paralogue is waiting for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum ParalogueNeed {
  /// Nothing: the story has reached it.
  Nothing,
  /// The reason why it can't be open yet.
  Missing(String),
  /// It opens with something that the save doesn't tell.
  Unknown,
}

/// Returns the story chapter that has to be won before a paralogue opens.
///
/// Those with a child also need the child's parents to be married. The ones
/// after 17 open with `SpotPass` data instead, so they have no chapter.
pub(crate) const fn chapter_before(paralogue: u8) -> Option<u8> {
  match paralogue {
    1 => Some(3),
    2 => Some(5),
    3 => Some(7),
    4 => Some(9),
    5..=16 => Some(13),
    17 => Some(18),
    _ => None,
  }
}
