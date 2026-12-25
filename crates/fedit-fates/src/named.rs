//! Numbers the save uses in place of names.
//!
//! Each kind of thing gets two types. The number type holds whatever is in the
//! save, so a value nobody has named yet is kept instead of being lost. The
//! enum lists every value with a known name, and can't hold any other.

/// Defines the number type and the enum for one kind of thing.
macro_rules! named {
  (
    $(#[$id_doc:meta])*
    $id:ident($raw:ty);

    $(#[$doc:meta])*
    $name:ident {
      $($variant:ident = $value:literal, $text:literal;)*
    }
  ) => {
    $(#[$id_doc])*
    ///
    /// Prints as its name, or as its number if it has no known name.
    #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    pub struct $id(pub $raw);

    impl $id {
      /// Returns what the number stands for, if that is known.
      #[must_use]
      pub const fn known(self) -> Option<$name> {
        match self.0 {
          $($value => Some($name::$variant),)*
          _ => None,
        }
      }
    }

    impl std::fmt::Display for $id {
      fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.known() {
          Some(known) => std::fmt::Display::fmt(&known, f),
          None => write!(f, "#{}", self.0),
        }
      }
    }

    impl From<$name> for $id {
      fn from(known: $name) -> Self {
        known.id()
      }
    }

    $(#[$doc])*
    #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
    pub enum $name {
      $(#[doc = concat!($text, ".")] $variant,)*
    }

    impl $name {
      /// Every value, lowest number first.
      pub const ALL: &'static [Self] = &[$(Self::$variant,)*];

      /// Returns the number the save uses.
      #[must_use]
      pub const fn id(self) -> $id {
        match self {
          $(Self::$variant => $id($value),)*
        }
      }

      /// Returns the English name.
      ///
      /// Several values can share a name, such as a class's male and female
      /// versions.
      #[must_use]
      pub const fn name(self) -> &'static str {
        match self {
          $(Self::$variant => $text,)*
        }
      }
    }

    impl std::fmt::Display for $name {
      fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.name())
      }
    }
  };
}

pub(crate) use named;
