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

/// Where units are.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Group {
  /// Placed on the map for the coming battle.
  Deployed,
  /// In the army, but not on the map.
  Camp,
  /// Fallen in battle.
  Fallen,
  /// Away from the army for now.
  Absent,
  /// Killed by the story.
  KilledByStory,
}

impl fmt::Display for Group {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.pad(match self {
      Self::Deployed => "Deployed",
      Self::Camp => "Camp",
      Self::Fallen => "Fallen",
      Self::Absent => "Absent",
      Self::KilledByStory => "Killed by the story",
    })
  }
}

impl Group {
  /// Every group, in the order of the save's numbers for them.
  pub const ALL: [Self; 5] = [
    Self::Deployed,
    Self::Camp,
    Self::Fallen,
    Self::Absent,
    Self::KilledByStory,
  ];

  /// Returns whether units there are with the army, and can carry items.
  ///
  /// No known save has an item on any other unit.
  #[must_use]
  pub const fn is_with_army(self) -> bool {
    matches!(self, Self::Deployed | Self::Camp)
  }

  /// Returns the number the save uses.
  const fn number(self) -> u8 {
    match self {
      Self::Deployed => 0,
      Self::Camp => 3,
      Self::Fallen => 4,
      Self::Absent => 5,
      Self::KilledByStory => 6,
    }
  }

  /// Reads a group's kind.
  const fn parse(value: u8) -> Result<Self, error::Error> {
    match value {
      0 => Ok(Self::Deployed),
      3 => Ok(Self::Camp),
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

/// Where a unit is in a save.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct UnitId {
  /// The unit's group.
  pub group: Group,
  /// The unit's place in the group, from 0.
  pub index: usize,
}

impl UnitId {
  /// Returns the place of a unit that is in the camp.
  #[must_use]
  pub const fn camp(index: usize) -> Self {
    let group = Group::Camp;
    Self { group, index }
  }
}

impl fmt::Display for UnitId {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}, unit {}", self.group, self.index)
  }
}

/// The units of one group, in file order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct UnitGroup {
  /// Which group it is.
  pub(crate) group: Group,
  /// The units.
  pub(crate) units: Vec<unit::Unit>,
}

/// Reads the unit block.
pub(crate) fn parse(
  index: &fedit_save::BlockIndex,
) -> Result<Vec<UnitGroup>, error::Error> {
  let damaged = |source| error::Error::Block { tag: TAG, source };
  let mut cursor = index.open(TAG, LAYOUT)?;
  let mut groups: Vec<UnitGroup> = Vec::new();
  loop {
    let value = cursor.u8().map_err(damaged)?;
    if value == END {
      break;
    }
    let group = Group::parse(value)?;
    if groups.iter().any(|other| other.group == group) {
      return Err(error::Error::RepeatedGroup { group });
    }
    let count = cursor.u8().map_err(damaged)?;
    let units = (0..count)
      .map(|_| unit::Unit::parse(&mut cursor, group == Group::Deployed))
      .collect::<Result<_, _>>()?;
    groups.push(UnitGroup { group, units });
  }
  cursor.finish().map_err(damaged)?;
  Ok(groups)
}

/// Writes the unit block.
pub(crate) fn write(groups: &[UnitGroup]) -> Vec<u8> {
  let mut bytes = TAG.with_layout(LAYOUT);
  for UnitGroup { group, units } in groups {
    // Units can't be added, so the count still fits in the byte it came from.
    let [count, ..] = units.len().to_le_bytes();
    bytes.extend([group.number(), count]);
    for unit in units {
      unit.write(&mut bytes);
    }
  }
  bytes.push(END);
  bytes
}
