//! The two armies the player leads.

/// One of the two armies the player leads.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Army {
  /// Led by Alm.
  Alm,
  /// Led by Celica.
  Celica,
}

impl Army {
  /// Reads the number the save uses for an army.
  pub(crate) const fn from_number(number: u8) -> Option<Self> {
    match number {
      1 => Some(Self::Alm),
      2 => Some(Self::Celica),
      _ => None,
    }
  }
}
