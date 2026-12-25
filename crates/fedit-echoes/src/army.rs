//! The two armies the player leads.

use std::fmt;

/// One of the two armies the player leads.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Army {
  /// Led by Alm.
  Alm,
  /// Led by Celica.
  Celica,
}

impl fmt::Display for Army {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.pad(match self {
      Self::Alm => "Alm",
      Self::Celica => "Celica",
    })
  }
}

impl Army {
  /// Both armies, in the order the save keeps them.
  pub const ALL: [Self; 2] = [Self::Alm, Self::Celica];

  /// Returns the number the save uses.
  pub(crate) const fn number(self) -> u8 {
    match self {
      Self::Alm => 1,
      Self::Celica => 2,
    }
  }

  /// Reads the number the save uses for an army.
  pub(crate) const fn from_number(number: u8) -> Option<Self> {
    match number {
      1 => Some(Self::Alm),
      2 => Some(Self::Celica),
      _ => None,
    }
  }
}
