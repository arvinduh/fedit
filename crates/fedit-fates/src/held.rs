//! One item that somebody has.
//!
//! Units and the convoy store the same bytes for one: which item it is, the
//! name the player gave it, then its forge level or uses.

use crate::error;
use crate::item;
use crate::weapon_name;

/// Number of bytes an item takes.
pub(crate) const LEN: usize = 5;

/// Flag of an item that is equipped, next to its forge level or uses.
const EQUIPPED: u8 = 0x40;

/// Highest forge level, or most uses, that fits next to the flag.
const MAX_STATE: u8 = EQUIPPED - 1;

/// An item that a unit or the convoy holds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HeldItem {
  /// The first byte, which is 0 in every known save.
  start: u8,
  /// Which item it is. The number is 0 if there is none.
  item: item::ItemId,
  /// What refers to the name the player gave it.
  name: u8,
  /// Forge level of a weapon, or the uses left in anything else.
  forge_or_uses: u8,
  /// Whether the unit that holds it has it equipped.
  is_equipped: bool,
}

impl HeldItem {
  /// Creates a new item, as it comes out of a shop.
  ///
  /// Weapons aren't forged, and anything else has all its uses.
  #[must_use]
  pub const fn new(item: item::Item) -> Self {
    let uses = match item.full_uses() {
      Some(uses) => uses,
      None => 0,
    };
    Self::with_state(item, uses)
  }

  /// Creates a new weapon that has been forged, up to +7.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::CannotForgeItem`] if the item isn't a weapon, or if
  /// the level can't be stored.
  pub const fn forged(
    item: item::Item,
    level: u8,
  ) -> Result<Self, error::Error> {
    Self::with_state(item, 0).with_forge_level(level)
  }

  /// Creates an item without a name.
  const fn with_state(item: item::Item, forge_or_uses: u8) -> Self {
    Self {
      start: 0,
      item: item.id(),
      name: 0,
      forge_or_uses,
      is_equipped: false,
    }
  }

  /// Reads an item in the convoy.
  pub(crate) const fn from_convoy(bytes: [u8; LEN]) -> Self {
    let [start, low, high, name, forge_or_uses] = bytes;
    Self {
      start,
      item: item::ItemId(u16::from_le_bytes([low, high])),
      name,
      forge_or_uses,
      is_equipped: false,
    }
  }

  /// Reads an item that a unit carries.
  pub(crate) const fn from_unit(bytes: [u8; LEN]) -> Self {
    let mut held = Self::from_convoy(bytes);
    held.is_equipped = held.forge_or_uses & EQUIPPED != 0;
    held.forge_or_uses &= !EQUIPPED;
    held
  }

  /// Returns the bytes that store it in the convoy.
  pub(crate) const fn convoy_bytes(self) -> [u8; LEN] {
    let [low, high] = self.item.0.to_le_bytes();
    [self.start, low, high, self.name, self.forge_or_uses]
  }

  /// Returns the bytes that store it with a unit.
  ///
  /// Fails if it has more uses than fit there. The convoy has room for more.
  pub(crate) const fn unit_bytes(self) -> Result<[u8; LEN], error::Error> {
    let uses = self.forge_or_uses;
    if uses > MAX_STATE {
      let max = MAX_STATE;
      return Err(error::Error::TooManyUses { uses, max });
    }
    let mut bytes = self.convoy_bytes();
    if self.is_equipped {
      bytes[LEN - 1] |= EQUIPPED;
    }
    Ok(bytes)
  }

  /// Returns the same item, not equipped.
  pub(crate) const fn unequipped(mut self) -> Self {
    self.is_equipped = false;
    self
  }

  /// Returns the same item, equipped.
  pub(crate) const fn equipped(mut self) -> Self {
    self.is_equipped = true;
    self
  }

  /// Returns the same item with another name, or without one.
  pub(crate) const fn with_name(
    mut self,
    name: Option<weapon_name::WeaponNameId>,
  ) -> Self {
    self.name = match name {
      Some(name) => name.reference(),
      None => 0,
    };
    self
  }

  /// Returns the same item with another number of uses left.
  ///
  /// Fails if it isn't known to count its uses.
  pub(crate) const fn with_uses(
    mut self,
    uses: u8,
  ) -> Result<Self, error::Error> {
    if self.full_uses().is_none() {
      let item = self.item;
      return Err(error::Error::NoUses { item });
    }
    self.forge_or_uses = uses;
    Ok(self)
  }

  /// Returns the same weapon with another forge level.
  pub(crate) const fn with_forge_level(
    mut self,
    level: u8,
  ) -> Result<Self, error::Error> {
    if self.forge_limit().is_none() || level > MAX_STATE {
      let item = self.item;
      return Err(error::Error::CannotForgeItem { item, level });
    }
    self.forge_or_uses = level;
    Ok(self)
  }

  /// Returns which item it is.
  #[must_use]
  pub const fn item(&self) -> item::ItemId {
    self.item
  }

  /// Returns the name the player gave it, if any.
  #[must_use]
  pub const fn name_id(&self) -> Option<weapon_name::WeaponNameId> {
    weapon_name::WeaponNameId::from_reference(self.name)
  }

  /// Returns the forge level of a weapon, or the uses left in anything else.
  #[must_use]
  pub const fn forge_or_uses(&self) -> u8 {
    self.forge_or_uses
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

  /// Returns how many uses it has when it is new, or `None` if it isn't known
  /// to count them.
  #[must_use]
  pub const fn full_uses(&self) -> Option<u8> {
    let uses = match self.item().known() {
      Some(item) => item.full_uses(),
      None => None,
    };
    match uses {
      Some(0) => None,
      uses => uses,
    }
  }

  /// Returns whether the unit that holds it has it equipped.
  #[must_use]
  pub const fn is_equipped(&self) -> bool {
    self.is_equipped
  }
}

impl From<item::Item> for HeldItem {
  fn from(item: item::Item) -> Self {
    Self::new(item)
  }
}
