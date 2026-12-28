//! Items in storage: the `NART` block.

use fedit_save;

use crate::error;
use crate::held;
use crate::item;
use crate::weapon_name;

/// Tag of the convoy block.
pub(crate) const TAG: fedit_save::Tag = fedit_save::Tag(*b"NART");

/// Layout this module reads.
const LAYOUT: u8 = 0;

/// Most items a stack can hold.
///
/// See <https://fireemblemwiki.org/wiki/Convoy>.
pub const MAX_QUANTITY: u8 = 99;

/// Most items the convoy can hold.
///
/// Guides don't say whether each item counts or each stack. This crate counts
/// items, which is never too many.
pub const MAX_ITEMS: u32 = 500;

/// A stack of identical items in the convoy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ConvoyItem {
  /// One of the items.
  held: held::HeldItem,
  /// How many there are.
  quantity: u8,
  /// The last byte, which is 0 in every known save.
  rest: u8,
}

impl ConvoyItem {
  /// Returns one of the items, such as to give it to a unit.
  #[must_use]
  pub const fn held(&self) -> held::HeldItem {
    self.held
  }

  /// Returns which item it is.
  #[must_use]
  pub const fn item(&self) -> item::ItemId {
    self.held.item()
  }

  /// Returns the name the player gave it, if any.
  #[must_use]
  pub const fn name_id(&self) -> Option<weapon_name::WeaponNameId> {
    self.held.name_id()
  }

  /// Returns the forge level of a weapon, or the uses left in anything else.
  #[must_use]
  pub const fn forge_or_uses(&self) -> u8 {
    self.held.forge_or_uses()
  }

  /// Returns how many are in the stack.
  #[must_use]
  pub const fn quantity(&self) -> u8 {
    self.quantity
  }

  /// Sets how many are in the stack.
  pub(crate) const fn set_quantity(&mut self, quantity: u8) {
    self.quantity = quantity;
  }

  /// Sets the forge level of every weapon in the stack.
  pub(crate) fn set_forge_level(
    &mut self,
    level: u8,
  ) -> Result<(), error::Error> {
    self.held = self.held.with_forge_level(level)?;
    Ok(())
  }
}

/// Adds an item to the stack of others like it, or to a new one at the end.
///
/// Returns its place, or `None` if the block can't store it.
pub(crate) fn add(
  items: &mut Vec<ConvoyItem>,
  item: held::HeldItem,
) -> Option<usize> {
  let held = item.unequipped();
  if let Some(entry) = items.iter().position(|stack| stack.held == held) {
    let stack = &mut items[entry];
    stack.quantity = stack.quantity.checked_add(1)?;
    return Some(entry);
  }
  // The number of entries takes two bytes.
  u16::try_from(items.len() + 1).ok()?;
  items.push(ConvoyItem {
    held,
    quantity: 1,
    rest: 0,
  });
  Some(items.len() - 1)
}

/// Reads the convoy block.
pub(crate) fn parse(
  index: &fedit_save::BlockIndex,
) -> Result<Vec<ConvoyItem>, error::Error> {
  let damaged = |source| error::Error::Block { tag: TAG, source };
  let mut cursor = index.open(TAG, LAYOUT)?;
  let count = cursor.u16().map_err(damaged)?;
  let mut items = Vec::new();
  for _ in 0..count {
    let held = cursor.array().map_err(damaged)?;
    let [quantity, rest] = cursor.array().map_err(damaged)?;
    items.push(ConvoyItem {
      held: held::HeldItem::from_convoy(held),
      quantity,
      rest,
    });
  }
  cursor.finish().map_err(damaged)?;
  Ok(items)
}

/// Writes the convoy block.
pub(crate) fn write(items: &[ConvoyItem]) -> Vec<u8> {
  let mut bytes = TAG.with_layout(LAYOUT);
  // Adding an entry already made sure that the count fits.
  let [low, high, ..] = items.len().to_le_bytes();
  bytes.extend([low, high]);
  for stack in items {
    bytes.extend(stack.held.convoy_bytes());
    bytes.extend([stack.quantity, stack.rest]);
  }
  bytes
}
