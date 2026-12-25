//! Units, sorted into groups by where they are: the `TINU` block.

use std::fmt;

use fedit_save;

use crate::error;
use crate::unit;

/// Tag of the unit block.
pub(crate) const TAG: fedit_save::Tag = fedit_save::Tag(*b"TINU");

/// Layout this module reads.
const LAYOUT: u8 = 1;

/// Marks the end of the groups.
const END: u8 = 0xFF;

/// Where the units in a group are.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum GroupKind {
  /// Placed on the map for the coming battle.
  Deployed,
  /// In the army.
  Living,
  /// Fallen in battle.
  Fallen,
  /// Away from the army for now.
  Absent,
  /// Killed by the story.
  KilledByStory,
}

impl fmt::Display for GroupKind {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.pad(match self {
      Self::Deployed => "Deployed",
      Self::Living => "In the army",
      Self::Fallen => "Fallen",
      Self::Absent => "Absent",
      Self::KilledByStory => "Killed by the story",
    })
  }
}

impl GroupKind {
  /// Reads a group's kind.
  const fn parse(value: u8) -> Result<Self, error::Error> {
    match value {
      0 => Ok(Self::Deployed),
      3 => Ok(Self::Living),
      4 => Ok(Self::Fallen),
      5 => Ok(Self::Absent),
      6 => Ok(Self::KilledByStory),
      _ => Err(error::Error::UnknownValue {
        field: "unit group",
        value,
      }),
    }
  }
}

/// Units in the same place.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Group {
  /// Where the units are.
  kind: GroupKind,
  /// The units, in file order.
  units: Vec<unit::Unit>,
}

impl Group {
  /// Returns where the units are.
  #[must_use]
  pub const fn kind(&self) -> GroupKind {
    self.kind
  }

  /// Returns the units, in file order.
  #[must_use]
  pub fn units(&self) -> &[unit::Unit] {
    &self.units
  }
}

/// Reads the unit block.
pub(crate) fn parse(
  index: &fedit_save::BlockIndex,
) -> Result<Vec<Group>, error::Error> {
  let damaged = |source| error::Error::Block { tag: TAG, source };
  let mut cursor = crate::save::open_block(index, TAG, LAYOUT)?;
  let mut groups = Vec::new();
  loop {
    let value = cursor.u8().map_err(damaged)?;
    if value == END {
      break;
    }
    let kind = GroupKind::parse(value)?;
    let count = cursor.u8().map_err(damaged)?;
    let units = (0..count)
      .map(|_| unit::Unit::parse(&mut cursor, kind == GroupKind::Deployed))
      .collect::<Result<_, _>>()?;
    groups.push(Group { kind, units });
  }
  cursor.finish().map_err(damaged)?;
  Ok(groups)
}
