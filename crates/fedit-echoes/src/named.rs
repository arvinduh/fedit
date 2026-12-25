//! IDs the save uses in place of names.
//!
//! An ID is a hash of an internal label, such as `PID_アルム` for Alm. Hashing a
//! label and finding the result in a real save shows that the ID and the label
//! belong together, and the tests repeat that for every label listed here.
//!
//! Each kind of thing gets two types. The ID type holds whatever is in the save,
//! so a value nobody has named yet is kept instead of being lost. The enum lists
//! every value with a known name, and can't hold any other.

/// Defines the ID type and the enum for one kind of thing.
macro_rules! named {
  (@label) => { None };
  (@label $label:literal) => { Some($label) };
  (
    $(#[$id_doc:meta])*
    $id:ident;

    $(#[$doc:meta])*
    $name:ident {
      $($variant:ident = $value:literal, $text:literal $(, $label:literal)?;)*
    }
  ) => {
    $(#[$id_doc])*
    ///
    /// Prints as its name, or as its digits if it has no known name.
    #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    pub struct $id(pub u64);

    impl $id {
      /// Returns what the ID stands for, if that is known.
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
          None => write!(f, "#{:016X}", self.0),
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
      /// Every value, in the order listed.
      pub const ALL: &'static [Self] = &[$(Self::$variant,)*];

      /// Returns the ID the save uses.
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

      /// Returns the internal label the ID is a hash of, if that is known.
      #[must_use]
      pub const fn label(self) -> Option<&'static str> {
        match self {
          $(Self::$variant => $crate::named::named!(@label $($label)?),)*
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
