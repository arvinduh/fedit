//! Items in storage: the `NART` block.

use fedit_save;

use crate::error;
use crate::item;
use crate::weapon_name;

/// Tag of the convoy block.
pub(crate) const TAG: fedit_save::Tag = fedit_save::Tag(*b"NART");

/// Layout this module reads.
const LAYOUT: u8 = 0;

/// A stack of identical items in the convoy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ConvoyItem {
  /// Entry bytes.
  bytes: [u8; 7],
}

impl ConvoyItem {
  /// Returns which item it is.
  #[must_use]
  pub const fn item(&self) -> item::ItemId {
    item::ItemId(u16::from_le_bytes([self.bytes[1], self.bytes[2]]))
  }

  /// Returns the name the player gave it, if any.
  #[must_use]
  pub const fn name_id(&self) -> Option<weapon_name::WeaponNameId> {
    weapon_name::WeaponNameId::from_reference(self.bytes[3])
  }

  /// Returns the forge level of a weapon, or the uses left in anything else.
  #[must_use]
  pub const fn forge_or_uses(&self) -> u8 {
    self.bytes[4]
  }

  /// Returns how many are in the stack.
  #[must_use]
  pub const fn quantity(&self) -> u8 {
    self.bytes[5]
  }
}

/// Reads the convoy block.
pub(crate) fn parse(
  index: &fedit_save::BlockIndex,
) -> Result<Vec<ConvoyItem>, error::Error> {
  let damaged = |source| error::Error::Block { tag: TAG, source };
  let mut cursor = index.open(TAG, LAYOUT)?;
  let count = cursor.u16().map_err(damaged)?;
  let items = (0..count)
    .map(|_| cursor.array().map(|bytes| ConvoyItem { bytes }))
    .collect::<Result<_, _>>()
    .map_err(damaged)?;
  cursor.finish().map_err(damaged)?;
  Ok(items)
}

/// Writes the convoy block.
pub(crate) fn write(items: &[ConvoyItem]) -> Vec<u8> {
  let mut bytes = TAG.with_layout(LAYOUT);
  // Entries can't be added, so the count still fits in the two bytes it came
  // from.
  let [low, high, ..] = items.len().to_le_bytes();
  bytes.extend([low, high]);
  bytes.extend(items.iter().flat_map(|item| item.bytes));
  bytes
}
