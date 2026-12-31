//! One item as the save stores it, in a unit's hands or in a convoy.

use std::num;

use fedit_save;

use crate::error;
use crate::item;

/// Layout this module reads.
const LAYOUT: u8 = 2;

/// Number of bytes in a record, after the layout and the flag that says there
/// is an item.
const LEN: usize = 12;

/// First number of the items that carry [`HIGH_NUMBER`].
const FIRST_HIGH: u16 = 400;

/// What the byte with the forge level also holds for items with high numbers.
const HIGH_NUMBER: u8 = 0x08;

/// Highest forge level that can be stored.
const MAX_LEVEL: u8 = 0x0F;

/// An item someone has.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HeldItem {
  /// Its record.
  bytes: [u8; LEN],
}

impl HeldItem {
  /// Creates a new item, not forged and without a custom name.
  #[must_use]
  pub const fn new(item: item::Item) -> Self {
    let number = item.number();
    let forge = if number >= FIRST_HIGH { HIGH_NUMBER } else { 0 };
    let mut bytes = [0; LEN];
    let (start, id) = bytes.split_at_mut(4);
    let [low, high] = number.to_le_bytes();
    start.copy_from_slice(&[low, high, 0, forge]);
    id.copy_from_slice(&item.id().0.to_le_bytes());
    Self { bytes }
  }

  /// Creates a new weapon that has been forged.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::CannotForgeItem`] if the item isn't a weapon, or if
  /// the level can't be stored.
  pub const fn forged(
    item: item::Item,
    level: u8,
  ) -> Result<Self, error::Error> {
    Self::new(item).with_forge_level(level)
  }

  /// Returns the same weapon with another forge level.
  ///
  /// Level 0 also works on anything else, because nothing else can be forged.
  pub(crate) const fn with_forge_level(
    mut self,
    level: u8,
  ) -> Result<Self, error::Error> {
    let can_be_forged = self.forge_limit().is_some() || level == 0;
    if !can_be_forged || level > MAX_LEVEL {
      let item = self.item();
      return Err(error::Error::CannotForgeItem { item, level });
    }
    self.bytes[3] = level << 4 | self.bytes[3] & 0x0F;
    Ok(self)
  }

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
  pub const fn item(&self) -> item::ItemId {
    let [_, _, _, _, id @ ..] = self.bytes;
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

  /// Returns the number of the name the player gave it, if any.
  ///
  /// The names themselves are in a block that isn't read yet.
  #[must_use]
  pub const fn name_number(&self) -> Option<num::NonZeroU8> {
    num::NonZeroU8::new(self.bytes[2])
  }

  /// Returns how many times it has been forged.
  #[must_use]
  pub const fn forge_level(&self) -> u8 {
    self.bytes[3] >> 4
  }

  /// Returns the highest forge level it can have, or `None` if it isn't known
  /// to be a weapon.
  #[must_use]
  pub const fn forge_limit(&self) -> Option<u8> {
    match self.item().known() {
      Some(item) => item.forge_limit(),
      None => None,
    }
  }
}

impl From<item::Item> for HeldItem {
  fn from(item: item::Item) -> Self {
    Self::new(item)
  }
}
