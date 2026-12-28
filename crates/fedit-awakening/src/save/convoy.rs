//! Items in storage: the `NART` block.
//!
//! The block has a place for each kind of item and for each forged weapon, with
//! the uses that are stored of it.

use std::ops;
use std::slice;

use fedit_save;
use thiserror;

pub(crate) mod forge;
pub(crate) mod item;

pub use forge::Error as ForgeError;
pub use forge::ForgeTable;
pub use forge::ForgedWeapon;
pub use item::Error as ItemError;
pub use item::HeldItem;
pub use item::Item;
pub use item::ItemInfo;
pub use item::ItemKind;

/// Maximum number of forged weapons tracked in the refinement array.
pub const MAX_FORGED_COUNT: usize = 150;

/// Tag of the convoy block.
pub(crate) const TAG: fedit_save::Tag = fedit_save::Tag(*b"NART");

/// Errors that can occur when changing the convoy.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Error {
  /// The convoy has no place for the item.
  #[error("the convoy has no place for item {id}, only for those below {end}")]
  NoPlace {
    /// Number of the item.
    id: usize,
    /// First number that has no place.
    end: usize,
  },
  /// The convoy doesn't hold the item.
  #[error("the convoy holds no {item}")]
  NotStored {
    /// The item.
    item: Item,
  },
  /// The item can't be made.
  #[error(transparent)]
  Item(#[from] item::Error),
}

/// Items in storage.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Convoy {
  /// The tag and layout.
  start: [u8; 5],
  /// Number of places, which is one more than the highest item number.
  total_count: u16,
  /// Bytes of the place for item 0, which stands for an empty slot.
  nothing: [u8; 2],
  /// Items that are stored, by number.
  items: Vec<HeldItem>,
}

impl Convoy {
  /// Reads the convoy block.
  pub(crate) fn parse(
    index: &fedit_save::BlockIndex,
  ) -> Result<Self, fedit_save::Error> {
    let mut cursor = fedit_save::Cursor::new(index.require(TAG)?.bytes());
    let start = cursor.array()?;
    let total_count = cursor.u16()?;
    let nothing = cursor.array()?;
    let mut items = Vec::new();
    for id in 1..total_count {
      let uses = cursor.u16()?;
      if uses > 0 {
        items.push(HeldItem::stored(Item::from_id(id), uses));
      }
    }
    cursor.finish()?;
    Ok(Self {
      start,
      total_count,
      nothing,
      items,
    })
  }

  /// Writes the convoy block.
  pub(crate) fn write(&self) -> Vec<u8> {
    let mut bytes = self.start.to_vec();
    bytes.extend(self.total_count.to_le_bytes());
    bytes.extend(self.nothing);
    let mut items = self.items.iter().peekable();
    for id in 1..self.total_count {
      let uses = items.next_if(|item| item.id() == id);
      bytes.extend(uses.map_or(0, HeldItem::uses).to_le_bytes());
    }
    bytes
  }

  /// Returns how many items there is a place for, forged weapons included.
  #[must_use]
  pub fn total_count(&self) -> usize {
    usize::from(self.total_count)
  }

  /// Returns the number of the first forged weapon. Those below are the game's
  /// own items.
  #[must_use]
  pub fn regular_count(&self) -> usize {
    self.total_count().saturating_sub(MAX_FORGED_COUNT)
  }

  /// Returns the item number that stands for a forged weapon.
  ///
  /// # Errors
  ///
  /// Returns [`Error::NoPlace`] if there can't be one at this position.
  pub fn forged_item_id(&self, position: usize) -> Result<u16, Error> {
    let (id, end) = (self.regular_count() + position, self.total_count());
    if id >= end {
      return Err(Error::NoPlace { id, end });
    }
    u16::try_from(id).map_err(|_| Error::NoPlace { id, end })
  }

  /// Returns whether the forged weapon at `position` is stored.
  #[must_use]
  pub fn contains_forged_weapon(&self, position: usize) -> bool {
    let Ok(id) = self.forged_item_id(position) else {
      return false;
    };
    self.find_by_id(id).is_some()
  }

  /// Returns how many different items are stored.
  #[must_use]
  pub fn len(&self) -> usize {
    self.items.len()
  }

  /// Returns whether nothing is stored.
  #[must_use]
  pub fn is_empty(&self) -> bool {
    self.items.is_empty()
  }

  /// Returns the items that are stored, by number.
  #[must_use]
  pub fn items(&self) -> &[HeldItem] {
    &self.items
  }

  /// Finds what is stored of the item with this number.
  #[must_use]
  pub fn find_by_id(&self, id: u16) -> Option<&HeldItem> {
    self.items.iter().find(|it| it.id() == id)
  }

  /// Finds what is stored of an item.
  #[must_use]
  pub fn find(&self, item: Item) -> Option<&HeldItem> {
    self.find_by_id(item.id())
  }

  /// Sets how many uses of an item are stored, where 0 removes it.
  ///
  /// # Errors
  ///
  /// - Returns [`Error::NoPlace`] if the convoy has no place for the item.
  /// - Returns [`Error::Item`] if a unit couldn't carry as many.
  pub(crate) fn set_uses(
    &mut self,
    item: Item,
    uses: u16,
  ) -> Result<(), Error> {
    let (id, end) = (usize::from(item.id()), self.total_count());
    if id == 0 || id >= end {
      return Err(Error::NoPlace { id, end });
    }
    let held = HeldItem::with_uses(item, uses)?;
    match self.items.binary_search_by_key(&item.id(), HeldItem::id) {
      Ok(place) if uses == 0 => drop(self.items.remove(place)),
      Ok(place) => self.items[place] = held,
      Err(_) if uses == 0 => {}
      Err(place) => self.items.insert(place, held),
    }
    Ok(())
  }

  /// Iterates over the items that are stored, by number.
  pub fn iter(&self) -> slice::Iter<'_, HeldItem> {
    self.items.iter()
  }
}

impl ops::Deref for Convoy {
  type Target = [HeldItem];

  fn deref(&self) -> &Self::Target {
    &self.items
  }
}

impl ops::Index<usize> for Convoy {
  type Output = HeldItem;

  fn index(&self, index: usize) -> &Self::Output {
    &self.items[index]
  }
}

impl<'a> IntoIterator for &'a Convoy {
  type Item = &'a HeldItem;
  type IntoIter = slice::Iter<'a, HeldItem>;

  fn into_iter(self) -> Self::IntoIter {
    self.iter()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  /// Returns a convoy with places for 50 items and 150 forged weapons.
  fn convoy() -> Convoy {
    Convoy {
      start: *b"NART\0",
      total_count: 200,
      nothing: [0; 2],
      items: vec![HeldItem::stored(Item::BronzeSword, 50)],
    }
  }

  #[test]
  fn uses_are_set_by_item() {
    let mut convoy = convoy();
    assert_eq!(convoy.set_uses(Item::from_id(2), 45), Ok(()), "a new item");
    assert_eq!(
      convoy.set_uses(Item::BronzeSword, 40),
      Ok(()),
      "a stored one"
    );
    let stored = |convoy: &Convoy| -> Vec<(u16, u16)> {
      convoy.iter().map(|item| (item.id(), item.uses())).collect()
    };
    assert_eq!(stored(&convoy), [(1, 40), (2, 45)], "sorted by number");
    assert_eq!(convoy.set_uses(Item::BronzeSword, 0), Ok(()), "no uses");
    assert_eq!(stored(&convoy), [(2, 45)], "the sword is gone");
  }

  #[test]
  fn items_without_a_place_are_refused() {
    let mut convoy = convoy();
    for id in [0, 200] {
      let refused = Err(Error::NoPlace {
        id: usize::from(id),
        end: 200,
      });
      assert_eq!(convoy.set_uses(Item::from_id(id), 1), refused, "item {id}");
    }
    assert_eq!(convoy.forged_item_id(149), Ok(199), "the last one");
    assert!(convoy.forged_item_id(150).is_err(), "one too many");
  }

  #[test]
  fn every_place_is_written() {
    let bytes = convoy().write();
    assert_eq!(bytes.len(), 7 + 200 * 2, "one place for each item");
    assert_eq!(bytes[..11], *b"NART\0\xC8\0\0\0\x32\0", "the first item");
  }
}
