//! High-level forge orchestration, inventory integration, and lifecycle cleanup.
//!
//! Owns forged weapon creation, placement in unit inventory and convoy storage,
//! in-place forging mutations, reference tracking across roster and bookmark groups,
//! and pruning of unreferenced IFER entries.

use crate::save::Error;
use crate::save::Forging;
use crate::save::Save;
use crate::save::convoy;
use crate::save::roster;
use crate::save::roster::UnitId;

impl Save {
  /// Returns a forged weapon as an item, with the uses of a new one if `uses` is
  /// `None`.
  ///
  /// # Errors
  ///
  /// Fails if there is no forged weapon at `position`, or if it can't have as
  /// many uses.
  fn forged_item(
    &self,
    position: usize,
    uses: Option<u16>,
  ) -> Result<convoy::HeldItem, Error> {
    let forge = self.forges.get(position);
    let forge =
      forge.ok_or(convoy::forge::Error::ForgeNotFound { position })?;
    let base = convoy::Item::from_id(forge.weapon_id());
    let uses = uses.unwrap_or_else(|| convoy::HeldItem::new(base).uses());
    let id = self.convoy.forged_item_id(position)?;
    let item = convoy::HeldItem::with_uses(convoy::Item::from_id(id), uses);
    Ok(item.map_err(convoy::Error::from)?)
  }

  /// Adds a new forged weapon to the convoy, and returns its position.
  ///
  /// # Errors
  ///
  /// Fails if `base` can't be forged this way, or if there is no room.
  pub(crate) fn store_new_forge(
    &mut self,
    base: convoy::Item,
    forging: &Forging,
    uses: Option<u16>,
  ) -> Result<usize, Error> {
    let position = self.forges.create_weapon(base, forging)?;
    let item = self.forged_item(position, uses)?;
    self.convoy.set_uses(item.item(), item.uses())?;
    Ok(position)
  }

  /// Puts a copy of a forged weapon in a unit's inventory slot.
  ///
  /// # Errors
  ///
  /// Fails if there is no such unit, slot or weapon, or if it can't have as many
  /// uses.
  pub(crate) fn set_forged_item(
    &mut self,
    unit: UnitId,
    slot: usize,
    position: usize,
    uses: Option<u16>,
  ) -> Result<(), Error> {
    let item = self.forged_item(position, uses)?;
    Ok(self.unit_mut(unit)?.set_item(slot, item)?)
  }

  /// Forges the weapon in a unit's inventory slot, and returns the forged
  /// weapon's position.
  ///
  /// # Errors
  ///
  /// Fails if there is no such unit, or if the slot holds nothing that can be
  /// forged this way.
  pub(crate) fn forge_carried(
    &mut self,
    unit: UnitId,
    slot: usize,
    forging: &Forging,
  ) -> Result<usize, Error> {
    let item = self.unit_mut(unit)?.item(slot).copied();
    let item = item.ok_or(roster::UnitError::EmptySlot { slot })?;
    let position = self.forges.create_weapon(item.item(), forging)?;
    self.set_forged_item(unit, slot, position, Some(item.uses()))?;
    Ok(position)
  }

  /// Forges a weapon in the convoy, and returns the forged weapon's position.
  ///
  /// # Errors
  ///
  /// Fails if the convoy doesn't hold it, or if it can't be forged this way.
  pub(crate) fn forge_stored(
    &mut self,
    base: convoy::Item,
    forging: &Forging,
  ) -> Result<usize, Error> {
    let stored = self.convoy.find(base).copied();
    let stored = stored.ok_or(convoy::Error::NotStored { item: base })?;
    let position = self.store_new_forge(base, forging, Some(stored.uses()))?;
    self.convoy.set_uses(base, 0)?;
    Ok(position)
  }

  /// Removes an unused forged weapon from the IFER table by position.
  ///
  /// # Errors
  ///
  /// - Returns [`Error::ForgeInUse`] if the forged weapon is currently held in any
  ///   unit's inventory (across roster or active map groups) or in convoy storage.
  /// - Returns [`Error::ForgeNotFound`] if no forge exists at `position`.
  pub(crate) fn remove_forged_weapon(
    &mut self,
    position: usize,
  ) -> Result<(), Error> {
    if self.forges.get(position).is_none() {
      return Err(convoy::forge::Error::ForgeNotFound { position }.into());
    }
    if self.is_forge_in_use(position) {
      return Err(Error::ForgeInUse { position });
    }
    self.forges.remove_forge(position);
    Ok(())
  }

  /// Prunes all unreferenced forged weapons from the IFER refinement table.
  ///
  /// Scans all combatant inventories (campaign roster and active bookmark groups)
  /// and convoy storage. Removes any forge entry that has zero active references,
  /// freeing up its position ID for subsequent forges without disrupting the
  /// position IDs of remaining weapons.
  ///
  /// Returns the count of pruned forged weapons.
  pub(crate) fn prune_unused_forges(&mut self) -> usize {
    let unreferenced: Vec<usize> = self
      .forges
      .iter()
      .map(convoy::ForgedWeapon::position)
      .filter(|&pos| !self.is_forge_in_use(pos))
      .collect();

    let count = unreferenced.len();
    for pos in unreferenced {
      self.forges.remove_forge(pos);
    }
    count
  }

  /// Checks if a forged weapon position is actively referenced anywhere in the save.
  #[must_use]
  pub fn is_forge_in_use(&self, position: usize) -> bool {
    let Ok(forged_id) = self.convoy.forged_item_id(position) else {
      return false;
    };

    if self.convoy.find_by_id(forged_id).is_some() {
      return true;
    }
    self.all_units().any(|unit| {
      let mut items = unit.inventory().iter().flatten();
      items.any(|item| item.id() == forged_id)
    })
  }
}
