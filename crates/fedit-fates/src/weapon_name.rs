//! Names the player gave forged weapons: the `IFER` block.

use fedit_save;
use fedit_save::text;

use crate::error;

/// Tag of the weapon name block.
pub(crate) const TAG: fedit_save::Tag = fedit_save::Tag(*b"IFER");

/// Layout this module reads.
const LAYOUT: u8 = 0;

/// The number of a name the player gave a forged weapon.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct WeaponNameId(pub u8);

impl WeaponNameId {
  /// Reads the reference an item holds.
  ///
  /// Items store the name's number plus two, and zero for no name. What one
  /// means isn't known, so it counts as no name too.
  pub(crate) const fn from_reference(reference: u8) -> Option<Self> {
    match reference.checked_sub(2) {
      Some(id) => Some(Self(id)),
      None => None,
    }
  }
}

/// A name the player gave a forged weapon.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WeaponName {
  /// Number items refer to it by.
  id: WeaponNameId,
  /// The name itself.
  name: text::Text,
}

impl WeaponName {
  /// Returns the number items refer to it by.
  #[must_use]
  pub const fn id(&self) -> WeaponNameId {
    self.id
  }

  /// Returns the name itself.
  #[must_use]
  pub fn name(&self) -> String {
    self.name.to_string()
  }
}

/// Reads the weapon name block.
pub(crate) fn parse(
  index: &fedit_save::BlockIndex,
) -> Result<Vec<WeaponName>, error::Error> {
  let damaged = |source| error::Error::Block { tag: TAG, source };
  let mut cursor = index.open(TAG, LAYOUT)?;
  let count = cursor.u8().map_err(damaged)?;
  let mut names = Vec::new();
  for _ in 0..count {
    names.push(WeaponName {
      id: WeaponNameId(cursor.u8().map_err(damaged)?),
      name: text::Text::parse(&mut cursor).map_err(damaged)?,
    });
  }
  cursor.finish().map_err(damaged)?;
  Ok(names)
}

/// Writes the weapon name block.
pub(crate) fn write(names: &[WeaponName]) -> Vec<u8> {
  let mut bytes = TAG.with_layout(LAYOUT);
  // Names can't be added, so the count still fits in the byte it came from.
  let [count, ..] = names.len().to_le_bytes();
  bytes.push(count);
  for name in names {
    bytes.push(name.id.0);
    name.name.write(&mut bytes);
  }
  bytes
}
