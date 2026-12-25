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
  /// Returns the number the save uses.
  const fn number(self) -> u8 {
    match self {
      Self::Deployed => 0,
      Self::Living => 3,
      Self::Fallen => 4,
      Self::Absent => 5,
      Self::KilledByStory => 6,
    }
  }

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

/// A unit's place among all units of a save, from 0.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct UnitId(pub usize);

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

  /// Returns the units for changing them.
  pub(crate) fn units_mut(&mut self) -> &mut [unit::Unit] {
    &mut self.units
  }
}

/// Reads the unit block.
pub(crate) fn parse(
  index: &fedit_save::BlockIndex,
) -> Result<Vec<Group>, error::Error> {
  let damaged = |source| error::Error::Block { tag: TAG, source };
  let mut cursor = index.open(TAG, LAYOUT)?;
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

/// Writes the units back to the unit block, which keeps its size.
pub(crate) fn store(
  groups: &[Group],
  index: &mut fedit_save::BlockIndex,
) -> Result<(), fedit_save::Error> {
  let mut bytes = Vec::new();
  for group in groups {
    // Units can't be added, so the count still fits in the byte it came from.
    let [count, ..] = group.units.len().to_le_bytes();
    bytes.extend([group.kind.number(), count]);
    for unit in &group.units {
      unit.write(&mut bytes);
    }
  }
  bytes.push(END);
  // The block's tag and layout stay as they are.
  index.write(TAG, TAG.0.len() + 1, &bytes)
}
