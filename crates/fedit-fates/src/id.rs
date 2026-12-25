//! Numbers the save uses in place of names.
//!
//! Each kind has its own type, so an item can't be passed off as a class.

use std::fmt;

/// Defines a number type that stands for one kind of thing.
macro_rules! id {
  ($(#[$doc:meta])* $name:ident, $raw:ty) => {
    $(#[$doc])*
    #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    pub struct $name(pub $raw);

    impl fmt::Display for $name {
      fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
      }
    }
  };
}

id! {
  /// A character.
  CharacterId, u16
}
id! {
  /// A class.
  ClassId, u8
}
id! {
  /// An item or weapon. Zero marks an empty slot.
  ItemId, u16
}
id! {
  /// A skill. Zero marks an empty slot.
  SkillId, u16
}
id! {
  /// A chapter.
  ChapterId, u8
}
id! {
  /// A name the player gave a forged weapon.
  WeaponNameId, u8
}

impl WeaponNameId {
  /// Reads the reference an item holds.
  ///
  /// Items store the name's number plus two, and zero for no name. What one
  /// means isn't known, so it counts as no name too.
  #[must_use]
  pub(crate) const fn from_reference(reference: u8) -> Option<Self> {
    match reference.checked_sub(2) {
      Some(id) => Some(Self(id)),
      None => None,
    }
  }
}
