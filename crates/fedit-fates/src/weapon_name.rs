//! Names the player gave forged weapons: the `IFER` block.

use fedit_save;
use fedit_save::text;

use crate::error;

/// Tag of the weapon name block.
pub(crate) const TAG: fedit_save::Tag = fedit_save::Tag(*b"IFER");

/// Layout this module reads.
const LAYOUT: u8 = 0;

/// Longest name in any known save, in characters.
///
/// The game's own limit isn't known.
pub const MAX_NAME_LEN: usize = 15;

/// Most names in any known save.
///
/// The game's own limit isn't known.
pub const MOST_NAMES: usize = 6;

/// What items add to the number of a name to refer to it.
const REFERENCE: u8 = 2;

/// The number of a name the player gave a forged weapon.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct WeaponNameId(pub u8);

impl WeaponNameId {
  /// Reads the reference an item holds.
  ///
  /// Items store the name's number plus two, and zero for no name. What one
  /// means isn't known, so it counts as no name too.
  pub(crate) const fn from_reference(reference: u8) -> Option<Self> {
    match reference.checked_sub(REFERENCE) {
      Some(id) => Some(Self(id)),
      None => None,
    }
  }

  /// Returns the reference that an item holds.
  pub(crate) const fn reference(self) -> u8 {
    // Only `next_free` creates new numbers, and it stops before the last two.
    self.0.saturating_add(REFERENCE)
  }

  /// Returns the lowest number that isn't in use, if there is one left.
  ///
  /// The names in public saves are numbered from 0 without gaps.
  pub(crate) fn next_free(used: &[Self]) -> Option<Self> {
    let numbers = 0..=u8::MAX - REFERENCE;
    numbers.map(Self).find(|id| !used.contains(id))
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
  /// Creates a name.
  pub(crate) const fn new(id: WeaponNameId, name: text::Text) -> Self {
    Self { id, name }
  }

  /// Changes the name itself.
  pub(crate) fn rename(&mut self, name: text::Text) {
    self.name = name;
  }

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
  // Each has a number of its own, of which there are fewer than 256.
  let [count, ..] = names.len().to_le_bytes();
  bytes.push(count);
  for name in names {
    bytes.push(name.id.0);
    name.name.write(&mut bytes);
  }
  bytes
}
