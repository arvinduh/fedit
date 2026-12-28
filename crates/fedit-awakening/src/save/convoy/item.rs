//! What an item is, and an item that a unit or the convoy holds.

use thiserror;

pub(crate) mod catalog;
pub(crate) mod kind;

pub use catalog::Item;
pub use catalog::ItemInfo;
pub use kind::ItemKind;

/// Most uses that fit in the 12 bits a save has for them.
pub const MAX_USES: u16 = 4095;

/// Why an item can't be made.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Error {
  /// The save has no room for as many uses.
  #[error("{uses} uses is more than the {max} a save can store")]
  TooManyUses {
    /// The uses asked for.
    uses: u16,
    /// Most uses there can be.
    max: u16,
  },
}

/// An item that a unit or the convoy holds.
///
/// An unused one can be made from an [`Item`] with `into`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HeldItem {
  /// What it is.
  item: Item,
  /// Uses that are left, or how many there are of an item without uses.
  uses: u16,
}

impl HeldItem {
  /// Creates an unused item.
  #[must_use]
  pub fn new(item: Item) -> Self {
    let uses = u16::from(item.full_uses().unwrap_or(1));
    Self { item, uses }
  }

  /// Creates an item with this many uses left.
  ///
  /// # Errors
  ///
  /// Returns [`Error::TooManyUses`] if a save can't store as many.
  pub fn with_uses(item: Item, uses: u16) -> Result<Self, Error> {
    if uses > MAX_USES {
      return Err(Error::TooManyUses {
        uses,
        max: MAX_USES,
      });
    }
    Ok(Self { item, uses })
  }

  /// Creates an item as a save has it.
  pub(crate) const fn stored(item: Item, uses: u16) -> Self {
    Self { item, uses }
  }

  /// Returns the number the save uses for the item.
  #[must_use]
  pub const fn id(&self) -> u16 {
    self.item.id()
  }

  /// Returns what the item is.
  #[must_use]
  pub const fn item(&self) -> Item {
    self.item
  }

  /// Returns the uses that are left, or how many there are of an item without
  /// uses.
  #[must_use]
  pub const fn uses(&self) -> u16 {
    self.uses
  }

  /// Returns whether a weapon has no uses left.
  #[must_use]
  pub const fn is_broken(&self) -> bool {
    self.uses == 0 && !self.item.is_unbreakable()
  }
}

impl From<Item> for HeldItem {
  fn from(item: Item) -> Self {
    Self::new(item)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_item_roundtrip_and_properties() {
    let falchion = Item::Falchion;
    assert_eq!(falchion.name(), "Falchion");
    assert_eq!(falchion.kind(), ItemKind::Sword);
    assert!(falchion.is_unbreakable());
    assert!(falchion.is_equippable());
    assert!(!falchion.is_forgeable());
    assert_eq!(Item::from_raw(falchion.raw_id()), falchion);

    let vuln = Item::Vulnerary;
    assert_eq!(vuln.name(), "Vulnerary");
    assert_eq!(vuln.kind(), ItemKind::Consumable);
    assert!(!vuln.is_equippable());
    assert!(!vuln.is_forgeable());
    assert_eq!(vuln.full_uses(), Some(3));
  }

  #[test]
  fn test_unknown_item_fallback() {
    let unknown = Item::from_raw(9999);
    assert_eq!(unknown, Item::Unknown(9999));
    assert_eq!(unknown.raw_id(), 9999);
    assert_eq!(unknown.name(), "Unknown Item");
    assert_eq!(unknown.kind(), ItemKind::Unknown);
    assert!(!unknown.is_equippable());
  }

  #[test]
  fn test_uses_have_to_fit() {
    assert_eq!(HeldItem::new(Item::IronSword).uses(), 40, "a new sword");
    let most = HeldItem::with_uses(Item::IronSword, MAX_USES);
    assert_eq!(most.map(|held| held.uses()), Ok(4095), "the most that fit");
    let uses = MAX_USES + 1;
    let too_many = Err(Error::TooManyUses {
      uses,
      max: MAX_USES,
    });
    assert_eq!(
      HeldItem::with_uses(Item::IronSword, uses),
      too_many,
      "one more"
    );
  }
}
