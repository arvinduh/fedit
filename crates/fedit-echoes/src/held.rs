//! One item as the save stores it, in a unit's hands or in a convoy.

use fedit_save;

use crate::error;
use crate::item;

/// Layout this module reads.
const LAYOUT: u8 = 2;

/// An item someone has.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HeldItem {
  /// Record bytes after the layout and the flag that says there is an item.
  bytes: [u8; 12],
}

impl HeldItem {
  /// Reads a slot, which can be empty.
  pub(crate) fn parse(
    cursor: &mut fedit_save::Cursor<'_>,
    tag: fedit_save::Tag,
  ) -> Result<Option<Self>, error::Error> {
    let damaged = |source| error::Error::Block { tag, source };
    let [layout, is_filled] = cursor.array().map_err(damaged)?;
    error::expect("item layout", layout, LAYOUT)?;
    match is_filled {
      0 => Ok(None),
      1 => {
        let bytes = cursor.array().map_err(damaged)?;
        Ok(Some(Self { bytes }))
      }
      value => Err(error::Error::UnknownValue {
        field: "item slot",
        value,
      }),
    }
  }

  /// Writes a slot, which can be empty.
  pub(crate) fn write(slot: Option<Self>, bytes: &mut Vec<u8>) {
    bytes.extend([LAYOUT, u8::from(slot.is_some())]);
    bytes.extend(slot.iter().flat_map(|held| held.bytes));
  }

  /// Returns which item it is.
  #[must_use]
  pub fn item(&self) -> item::ItemId {
    let id = std::array::from_fn(|byte| self.bytes[4 + byte]);
    item::ItemId(u64::from_le_bytes(id))
  }

  /// Returns the item's place in the game's own item list.
  ///
  /// Use [`Self::item`] to tell items apart. Some downloadable items share a
  /// number.
  #[must_use]
  pub const fn number(&self) -> u16 {
    u16::from_le_bytes([self.bytes[0], self.bytes[1]])
  }

  /// Returns how many times it has been forged.
  #[must_use]
  pub const fn forge_level(&self) -> u8 {
    self.bytes[3] >> 4
  }
}
