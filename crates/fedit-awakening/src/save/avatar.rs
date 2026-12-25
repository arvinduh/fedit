//! Avatar customization representation and serialization.
//!
//! Owns the `AvatarCustomization` model and read/write operations
//! for Robin's 392-byte `LogBlock` and preview header synchronizations.

use thiserror;

use crate::save::roster::unit::character;
use crate::save::utils::text;
use crate::save::{Error as SaveError, Save, roster};

pub(crate) mod rgb;

pub use rgb::Rgb;

/// Errors that can occur during avatar customization operations.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Error {
  /// Avatar block offset was out of bounds for the payload slice.
  #[error("avatar block offset out of bounds: {offset} > {len}")]
  OffsetOutOfBounds {
    /// Resolved offset.
    offset: usize,
    /// Slice length.
    len: usize,
  },
  /// Avatar name was empty, too long or contained a null character.
  #[error("avatar name must be 1 to {max} characters long")]
  InvalidName {
    /// Maximum length in UTF-16 units.
    max: usize,
  },
  /// Appearance or birthday value was outside its range.
  #[error("avatar {field} {value} is out of bounds [{min}..={max}]")]
  ValueOutOfBounds {
    /// Name of the changed attribute.
    field: &'static str,
    /// Provided value.
    value: u8,
    /// Minimum allowed.
    min: u8,
    /// Maximum allowed.
    max: u8,
  },
  /// The asset or flaw is not one of the eight stats.
  #[error("avatar {field} must be one of the eight stats")]
  UnknownStat {
    /// Name of the changed attribute.
    field: &'static str,
  },
}

/// Asset or flaw stat focus for Robin's avatar customization.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StatFocus {
  /// Hit Points focus.
  Hp,
  /// Strength combat focus.
  Strength,
  /// Magic combat focus.
  Magic,
  /// Skill combat focus.
  Skill,
  /// Speed combat focus.
  Speed,
  /// Luck combat focus.
  Luck,
  /// Defense combat focus.
  Defense,
  /// Resistance combat focus.
  Resistance,
  /// A stored value that stands for no stat. It can't be chosen.
  Unknown(u8),
}

impl StatFocus {
  /// Converts a raw byte to a [`StatFocus`].
  #[must_use]
  pub(crate) const fn from_raw(raw: u8) -> Self {
    match raw {
      1 => Self::Hp,
      2 => Self::Strength,
      3 => Self::Magic,
      4 => Self::Skill,
      5 => Self::Speed,
      6 => Self::Luck,
      7 => Self::Defense,
      8 => Self::Resistance,
      other => Self::Unknown(other),
    }
  }

  /// Converts a [`StatFocus`] to its raw byte ID.
  #[must_use]
  pub(crate) const fn raw_id(self) -> u8 {
    match self {
      Self::Hp => 1,
      Self::Strength => 2,
      Self::Magic => 3,
      Self::Skill => 4,
      Self::Speed => 5,
      Self::Luck => 6,
      Self::Defense => 7,
      Self::Resistance => 8,
      Self::Unknown(raw) => raw,
    }
  }

  /// Returns what the stat as an asset adds to each of the eight stats.
  #[must_use]
  pub const fn asset_additions(self) -> [i8; 8] {
    match self {
      Self::Hp => [5, 0, 0, 0, 0, 0, 0, 0],
      Self::Strength => [0, 2, 0, 0, 0, 0, 0, 0],
      Self::Magic => [0, 0, 2, 0, 0, 0, 0, 0],
      Self::Skill => [0, 0, 0, 2, 0, 0, 0, 0],
      Self::Speed => [0, 0, 0, 0, 2, 0, 0, 0],
      Self::Luck => [0, 0, 0, 0, 0, 4, 0, 0],
      Self::Defense => [0, 0, 0, 0, 0, 0, 2, 0],
      Self::Resistance => [0, 0, 0, 0, 0, 0, 0, 2],
      Self::Unknown(_) => [0; 8],
    }
  }

  /// Returns what the stat as a flaw takes from each of the eight stats, as
  /// negative numbers.
  #[must_use]
  pub const fn flaw_additions(self) -> [i8; 8] {
    match self {
      Self::Hp => [-3, 0, 0, 0, 0, 0, 0, 0],
      Self::Strength => [0, -1, 0, 0, 0, 0, 0, 0],
      Self::Magic => [0, 0, -1, 0, 0, 0, 0, 0],
      Self::Skill => [0, 0, 0, -1, 0, 0, 0, 0],
      Self::Speed => [0, 0, 0, 0, -1, 0, 0, 0],
      Self::Luck => [0, 0, 0, 0, 0, -2, 0, 0],
      Self::Defense => [0, 0, 0, 0, 0, 0, -1, 0],
      Self::Resistance => [0, 0, 0, 0, 0, 0, 0, -1],
      Self::Unknown(_) => [0; 8],
    }
  }

  /// Returns what the stat as an asset adds to the cap of each stat.
  #[must_use]
  pub const fn asset_modifiers(self) -> [i8; 8] {
    match self {
      Self::Hp => [0, 1, 1, 0, 0, 2, 2, 2],
      Self::Strength => [0, 4, 0, 2, 0, 0, 2, 0],
      Self::Magic => [0, 0, 4, 0, 2, 0, 0, 2],
      Self::Skill => [0, 2, 0, 4, 0, 0, 2, 0],
      Self::Speed => [0, 0, 0, 2, 4, 2, 0, 0],
      Self::Luck => [0, 2, 2, 0, 0, 4, 0, 0],
      Self::Defense => [0, 0, 0, 0, 0, 2, 4, 2],
      Self::Resistance => [0, 0, 2, 0, 2, 0, 0, 4],
      Self::Unknown(_) => [0; 8],
    }
  }

  /// Returns what the stat as a flaw takes from the cap of each stat, as
  /// negative numbers.
  #[must_use]
  pub const fn flaw_modifiers(self) -> [i8; 8] {
    match self {
      Self::Hp => [0, -1, -1, 0, 0, -1, -1, -1],
      Self::Strength => [0, -3, 0, -1, 0, 0, -1, 0],
      Self::Magic => [0, 0, -3, 0, -1, 0, 0, -1],
      Self::Skill => [0, -1, 0, -3, 0, 0, -1, 0],
      Self::Speed => [0, 0, 0, -1, -3, -1, 0, 0],
      Self::Luck => [0, -1, -1, 0, 0, -3, 0, 0],
      Self::Defense => [0, 0, 0, 0, 0, -1, -3, -1],
      Self::Resistance => [0, 0, -1, 0, -1, 0, 0, -3],
      Self::Unknown(_) => [0; 8],
    }
  }
}

/// Owned domain representation of Robin's avatar customization.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AvatarCustomization {
  /// Avatar display name (up to 12 UTF-16 characters).
  pub name: String,
  /// Biological gender.
  pub gender: character::Gender,
  /// Asset attribute boost.
  pub asset: StatFocus,
  /// Flaw attribute penalty.
  pub flaw: StatFocus,
  /// Body build variation index (0..=2).
  pub build: u8,
  /// Face variation index (0..=4).
  pub face: u8,
  /// Hair style variation index (0..=4).
  pub hair: u8,
  /// Hair color RGB value.
  pub hair_color: Rgb,
  /// Voice variation index (0..=2).
  pub voice: u8,
  /// Birthday month (1..=12).
  pub birthday_month: u8,
  /// Birthday day (1..=31).
  pub birthday_day: u8,
}

impl AvatarCustomization {
  /// Minimum byte length for an avatar `LogBlock` slice.
  pub const LOG_BLOCK_LEN: usize = 392;

  /// Maximum avatar name length in UTF-16 units.
  pub const MAX_NAME_LEN: usize = 12;

  /// Checks every attribute that differs from `current`.
  ///
  /// Values already in the save are accepted, so an unusual save can still be
  /// edited.
  fn validate_changes(&self, current: &Self) -> Result<(), Error> {
    let len = self.name.encode_utf16().count();
    if self.name != current.name
      && (len == 0 || len > Self::MAX_NAME_LEN || self.name.contains('\0'))
    {
      return Err(Error::InvalidName {
        max: Self::MAX_NAME_LEN,
      });
    }
    for (field, new, old) in [
      ("asset", self.asset, current.asset),
      ("flaw", self.flaw, current.flaw),
    ] {
      if new != old && matches!(new, StatFocus::Unknown(_)) {
        return Err(Error::UnknownStat { field });
      }
    }
    let days = match self.birthday_month {
      2 => 29,
      4 | 6 | 9 | 11 => 30,
      _ => 31,
    };
    let birthday_changed = (self.birthday_month, self.birthday_day)
      != (current.birthday_month, current.birthday_day);
    let checks = [
      ("build", self.build, self.build != current.build, 0, 2),
      ("face", self.face, self.face != current.face, 0, 4),
      ("hair", self.hair, self.hair != current.hair, 0, 4),
      ("voice", self.voice, self.voice != current.voice, 0, 2),
      (
        "birthday month",
        self.birthday_month,
        birthday_changed,
        1,
        12,
      ),
      ("birthday day", self.birthday_day, birthday_changed, 1, days),
    ];
    for (field, value, changed, min, max) in checks {
      if changed && !(min..=max).contains(&value) {
        return Err(Error::ValueOutOfBounds {
          field,
          value,
          min,
          max,
        });
      }
    }
    Ok(())
  }

  /// Parses an [`AvatarCustomization`] from a 392-byte `LogBlock` slice.
  ///
  /// # Errors
  ///
  /// Returns [`Error::OffsetOutOfBounds`] if slice is shorter than [`Self::LOG_BLOCK_LEN`].
  pub fn parse(slice: &[u8]) -> Result<Self, Error> {
    if slice.len() < Self::LOG_BLOCK_LEN {
      return Err(Error::OffsetOutOfBounds {
        offset: Self::LOG_BLOCK_LEN,
        len: slice.len(),
      });
    }

    let name = text::read_utf16le(&slice[0..26]);
    let main = &slice[26..127];

    let asset = StatFocus::from_raw(main[0]);
    let flaw = StatFocus::from_raw(main[1]);
    let gender = if main[2] == 1 {
      character::Gender::Female
    } else {
      character::Gender::Male
    };
    let build = main[3];
    let face = main[4];
    let hair = main[5];
    let hair_color = Rgb::from_raw([main[6], main[7], main[8]]);
    let voice = main[10];
    let birthday_month = main[11].clamp(1, 12);
    let birthday_day = main[12].clamp(1, 31);

    Ok(Self {
      name,
      gender,
      asset,
      flaw,
      build,
      face,
      hair,
      hair_color,
      voice,
      birthday_month,
      birthday_day,
    })
  }

  /// Writes the attributes that differ from the record back into it.
  ///
  /// # Side Effects
  ///
  /// Modifies the changed attributes in the given slice and nothing else.
  ///
  /// # Errors
  ///
  /// Returns [`Error::OffsetOutOfBounds`] if `slice.len() < Self::LOG_BLOCK_LEN`.
  pub(crate) fn write_back(&self, slice: &mut [u8]) -> Result<(), Error> {
    let current = Self::parse(slice)?;
    if self.name != current.name {
      text::write_utf16le(&mut slice[0..26], &self.name);
    }
    let main = &mut slice[26..127];
    let mut set = |offset: usize, new: u8, old: u8| {
      if new != old {
        main[offset] = new;
      }
    };
    set(0, self.asset.raw_id(), current.asset.raw_id());
    set(1, self.flaw.raw_id(), current.flaw.raw_id());
    set(
      2,
      u8::from(self.gender == character::Gender::Female),
      u8::from(current.gender == character::Gender::Female),
    );
    set(3, self.build, current.build);
    set(4, self.face, current.face);
    set(5, self.hair, current.hair);
    set(10, self.voice, current.voice);
    set(11, self.birthday_month, current.birthday_month);
    set(12, self.birthday_day, current.birthday_day);
    main[6..9].copy_from_slice(&self.hair_color.to_raw());
    Ok(())
  }
}

impl Save {
  /// Returns Robin's avatar customization attributes.
  ///
  /// # Errors
  ///
  /// Returns [`SaveError::AvatarNotFound`] if Robin has no avatar record.
  pub fn avatar_customization(&self) -> Result<AvatarCustomization, SaveError> {
    let record = self
      .roster
      .groups()
      .army()
      .filter(|u| u.character().is_robin())
      .find_map(roster::Unit::avatar_record)
      .ok_or(SaveError::AvatarNotFound)?;
    AvatarCustomization::parse(record).map_err(SaveError::from)
  }

  /// Sets Robin's avatar customization attributes with strict invariant checks.
  ///
  /// # Side Effects
  ///
  /// - Synchronizes the avatar display name in the preview header.
  /// - Modifies the avatar record stored with Robin's unit. A new asset or flaw
  ///   changes Robin's stats, because the points gained from leveling stay.
  /// - Copies the asset and flaw to the records of Robin's children.
  /// - If the avatar gender changes, synchronizes Robin's PID ($0 \leftrightarrow 1$)
  ///   and Morgan's PID ($39 \leftrightarrow 40$) and verifies class compatibility.
  ///
  /// # Errors
  ///
  /// - Returns [`SaveError::Unit`] if Robin's or Morgan's current class is
  ///   ineligible for the new gender.
  /// - Returns [`SaveError::Avatar`] if a changed attribute is out of range.
  /// - Returns [`SaveError::AvatarNotFound`] if Robin has no avatar record.
  pub(crate) fn set_avatar_customization(
    &mut self,
    custom: &AvatarCustomization,
  ) -> Result<(), SaveError> {
    let current_custom = self.avatar_customization()?;
    custom.validate_changes(&current_custom)?;

    if custom.gender != current_custom.gender {
      for unit in self.roster.groups_mut().army_mut() {
        if unit.character().is_robin() {
          unit.set_gender(custom.gender)?;
        } else if unit.character().is_morgan() {
          unit.set_gender(custom.gender.opposite())?;
        }
      }
    }

    let robin = self
      .roster
      .groups_mut()
      .army_mut()
      .find(|u| u.character().is_robin() && u.avatar_record().is_some())
      .ok_or(SaveError::AvatarNotFound)?;
    robin.set_avatar(custom)?;
    for unit in self.roster.groups_mut().all_mut() {
      unit.set_robin_parent_stats(custom.asset, custom.flaw);
    }
    if custom.name != current_custom.name {
      self.preview_mut().set_avatar_name(&custom.name);
    }
    Ok(())
  }
}
