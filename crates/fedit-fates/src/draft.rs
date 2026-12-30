//! A save while it is being changed.
//!
//! [`Save::edit`] lends out a [`Draft`]. Its methods, and those of what
//! can be reached from it, are the changes that can be made. None of them check
//! the rules: that happens once the draft is given back, because some rules
//! need the whole save.

use std::ops;

use crate::campaign;
use crate::class;
use crate::convoy;
use crate::edit::ConvoyEdit;
use crate::edit::Edit;
use crate::edit::UnitEdit;
use crate::error;
use crate::held;
use crate::roster::UnitId;
use crate::save::Save;
use crate::skill;
use crate::unit;

/// A copy of a save that can be changed.
///
/// Everything that can be read from a [`Save`] can be read from this too. Only
/// `unit` and `convoy` are different: they return what can be changed.
#[derive(Debug)]
pub struct Draft<'a> {
  /// The copy.
  save: &'a mut Save,
}

impl<'a> Draft<'a> {
  /// Lends out a copy of a save.
  pub(crate) const fn new(save: &'a mut Save) -> Self {
    Self { save }
  }
}

impl ops::Deref for Draft<'_> {
  type Target = Save;

  fn deref(&self) -> &Save {
    self.save
  }
}

impl Draft<'_> {
  /// Sets the gold held, up to 999,999.
  pub fn set_gold(&mut self, gold: u32) {
    self.save.campaign.set_gold(gold);
  }

  /// Sets the difficulty.
  pub fn set_difficulty(&mut self, difficulty: campaign::Difficulty) {
    self.save.preview.set_difficulty(difficulty);
    self.save.campaign.set_difficulty(difficulty);
  }

  /// Sets what happens to units that fall in battle.
  ///
  /// Phoenix mode needs Normal difficulty, and only Classic mode allows units
  /// that have already fallen.
  pub fn set_mode(&mut self, mode: campaign::Mode) {
    self.save.preview.set_mode(mode);
    self.save.campaign.set_mode(mode);
  }

  /// Returns a unit to change.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::NoSuchUnit`] if there is none with this ID.
  pub fn unit(&mut self, id: UnitId) -> Result<UnitDraft<'_>, error::Error> {
    let mut groups = self.save.groups.iter();
    let group = groups.position(|of| of.group == id.group);
    match group {
      Some(group) if self.save.unit(id).is_some() => {
        let save = &mut *self.save;
        let index = id.index;
        Ok(UnitDraft { save, group, index })
      }
      _ => Err(error::Error::NoSuchUnit { id }),
    }
  }

  /// Returns the convoy to change.
  pub const fn convoy(&mut self) -> ConvoyDraft<'_> {
    ConvoyDraft { save: self.save }
  }

  /// Cleans up what the changes left behind.
  pub(crate) fn finish(&mut self) {
    self.save.drop_loose_names();
  }

  /// Makes a change that is given as a value, such as a suggested fix.
  ///
  /// # Errors
  ///
  /// Fails if there is no place for the change.
  pub fn make(&mut self, edit: &Edit) -> Result<(), error::Error> {
    match *edit {
      Edit::Gold(gold) => self.set_gold(gold),
      Edit::Difficulty(difficulty) => self.set_difficulty(difficulty),
      Edit::Mode(mode) => self.set_mode(mode),
      Edit::Unit(id, ref edit) => self.unit(id)?.make(edit)?,
      Edit::Convoy(ref edit) => self.convoy().make(edit)?,
    }
    Ok(())
  }

  /// Makes several changes that are given as values, in order.
  ///
  /// # Errors
  ///
  /// Same as [`Self::make`].
  pub fn make_all(&mut self, edits: &[Edit]) -> Result<(), error::Error> {
    edits.iter().try_for_each(|edit| self.make(edit))
  }
}

/// A unit in a copy of a save, which can be changed.
///
/// Everything that can be read from a [`unit::Unit`] can be read from this too.
/// Slots count from 0 to 4.
#[derive(Debug)]
pub struct UnitDraft<'a> {
  /// The copy. Items have names that are stored outside the unit.
  save: &'a mut Save,
  /// Place of the unit's group. There is always one.
  group: usize,
  /// Place of the unit in its group. There is always one.
  index: usize,
}

impl ops::Deref for UnitDraft<'_> {
  type Target = unit::Unit;

  fn deref(&self) -> &unit::Unit {
    &self.save.groups[self.group].units[self.index]
  }
}

impl UnitDraft<'_> {
  /// Returns the unit itself.
  fn unit_mut(&mut self) -> &mut unit::Unit {
    &mut self.save.groups[self.group].units[self.index]
  }

  /// Changes the class, like a Heart Seal: the level and the points gained from
  /// leveling stay. The current HP changes by as much as the class's share.
  ///
  /// The class has to suit the character's gender, and the unit can't keep a
  /// weapon equipped that the class can't use. Going back to a base class makes
  /// the unit one that never promoted.
  pub fn set_class(&mut self, class: class::Class) {
    self.unit_mut().set_class(class);
  }

  /// Promotes the unit to an advanced class, like a Master Seal: it starts over
  /// at level 1 without experience. The rest is the same as for
  /// [`Self::set_class`].
  ///
  /// The game asks for level 10, but this doesn't.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::CannotPromote`] if the unit isn't in a base class,
  /// or if the new class isn't an advanced one.
  pub fn promote(&mut self, class: class::Class) -> Result<(), error::Error> {
    if self.unit_mut().promote(class) {
      return Ok(());
    }
    let (unit, from) = (self.name(), self.class());
    Err(error::Error::CannotPromote { unit, from, class })
  }

  /// Sets the level, up to what the class and Eternal Seals allow.
  ///
  /// Points gained from leveling stay.
  pub fn set_level(&mut self, level: u8) {
    self.unit_mut().set_level(level);
  }

  /// Sets the experience towards the next level, up to 99.
  ///
  /// It has to be 0 at the highest level.
  pub fn set_exp(&mut self, exp: u8) {
    self.unit_mut().set_exp(exp);
  }

  /// Replaces the equipped skills with up to five that the unit has learned.
  ///
  /// # Errors
  ///
  /// Fails if there are more skills than slots, or if one of them is skill 0,
  /// which stands for an empty slot.
  pub fn equip_skills(
    &mut self,
    skills: impl IntoIterator<Item = impl Into<skill::SkillId>>,
  ) -> Result<(), error::Error> {
    let skills: Vec<_> = skills.into_iter().map(Into::into).collect();
    if skills.contains(&skill::SkillId::EMPTY) {
      return Err(error::Error::NotASkill);
    }
    if !self.unit_mut().set_equipped_skills(&skills) {
      let count = skills.len();
      return Err(error::Error::TooManySkills { count });
    }
    Ok(())
  }

  /// Puts an item in the first empty slot, and returns that slot.
  ///
  /// The unit doesn't equip it. An [`item::Item`](crate::item::Item) is given as
  /// a new one: a weapon that isn't forged, or anything else with all its uses.
  /// Items that only the story, enemies or nobody gives out are refused.
  ///
  /// # Errors
  ///
  /// Fails if every slot holds something, or if the item can't be stored there.
  /// That is one with over 63 uses, or a custom name that isn't in this save.
  pub fn give(
    &mut self,
    item: impl Into<held::HeldItem>,
  ) -> Result<usize, error::Error> {
    let item = item.into().unequipped();
    self.save.check_name(item)?;
    let slot = self.inventory().iter().position(Option::is_none);
    let slot =
      slot.ok_or_else(|| error::Error::InventoryFull { unit: self.name() })?;
    self.unit_mut().set_item(slot, item)?;
    Ok(slot)
  }

  /// Removes the item in a slot, and returns it. The items after it move up.
  ///
  /// It can be given to someone else in the same edit. If nobody has the last
  /// item with its custom name once the edit ends, the name goes too. Items that
  /// belong to the story have to stay in the save.
  ///
  /// # Errors
  ///
  /// Fails if the slot is empty or doesn't exist.
  pub fn take(&mut self, slot: usize) -> Result<held::HeldItem, error::Error> {
    let item = self.unit_mut().remove_item(slot);
    let item = item.ok_or_else(|| {
      let unit = self.name();
      error::Error::EmptySlot { unit, slot }
    })?;
    self.save.loose_names.extend(item.name_id());
    Ok(item.unequipped())
  }

  /// Unequips the weapon that the unit has equipped, if any. It stays in its
  /// slot.
  pub fn unequip(&mut self) {
    self.unit_mut().unequip();
  }

  /// Sets the forge level of the weapon in a slot, up to 7.
  ///
  /// Level 0 is a weapon that isn't forged.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::CannotForge`] if the slot holds no weapon.
  pub fn forge(&mut self, slot: usize, level: u8) -> Result<(), error::Error> {
    let forged = self.item(slot).map(|item| item.with_forge_level(level));
    let Some(Ok(forged)) = forged else {
      let unit = self.name();
      return Err(error::Error::CannotForge { unit, slot, level });
    };
    self.unit_mut().set_item(slot, forged)
  }

  /// Makes a change that is given as a value.
  ///
  /// # Errors
  ///
  /// Fails if there is no place for the change.
  pub fn make(&mut self, edit: &UnitEdit) -> Result<(), error::Error> {
    match *edit {
      UnitEdit::Class(class) => self.set_class(class),
      UnitEdit::Promote(class) => self.promote(class)?,
      UnitEdit::Level(level) => self.set_level(level),
      UnitEdit::Exp(exp) => self.set_exp(exp),
      UnitEdit::Skills(ref skills) => {
        self.equip_skills(skills.iter().copied())?;
      }
      UnitEdit::Give(item) => drop(self.give(item)?),
      UnitEdit::Take { slot } => drop(self.take(slot)?),
      UnitEdit::Unequip => self.unequip(),
      UnitEdit::Forge { slot, level } => self.forge(slot, level)?,
    }
    Ok(())
  }
}

/// The convoy in a copy of a save, which can be changed.
///
/// It can be read like a slice of [`convoy::ConvoyItem`]s. Entries count from 0.
#[derive(Debug)]
pub struct ConvoyDraft<'a> {
  /// The copy. Items have names that are stored outside the convoy.
  save: &'a mut Save,
}

impl ops::Deref for ConvoyDraft<'_> {
  type Target = [convoy::ConvoyItem];

  fn deref(&self) -> &[convoy::ConvoyItem] {
    &self.save.convoy
  }
}

impl ConvoyDraft<'_> {
  /// Returns an entry to change.
  fn entry_mut(
    &mut self,
    entry: usize,
  ) -> Result<&mut convoy::ConvoyItem, error::Error> {
    let stack = self.save.convoy.get_mut(entry);
    stack.ok_or(error::Error::NoSuchEntry { entry })
  }

  /// Adds one item, and returns the entry it is in.
  ///
  /// Identical items share an entry. A new entry comes last. What can be added
  /// is the same as for [`UnitDraft::give`].
  ///
  /// # Errors
  ///
  /// Fails if the save has no room for it, or if the item has a custom name that
  /// isn't in this save.
  pub fn add(
    &mut self,
    item: impl Into<held::HeldItem>,
  ) -> Result<usize, error::Error> {
    let held = item.into();
    self.save.check_name(held)?;
    let entry = convoy::add(&mut self.save.convoy, held);
    let item = held.item();
    entry.ok_or(error::Error::ConvoyFull { item })
  }

  /// Removes an entry with all its items, and returns it. The entries after it
  /// move up.
  ///
  /// Names and items of the story work as for [`UnitDraft::take`].
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::NoSuchEntry`] if there is none.
  pub fn remove(
    &mut self,
    entry: usize,
  ) -> Result<convoy::ConvoyItem, error::Error> {
    self.entry_mut(entry)?;
    let stack = self.save.convoy.remove(entry);
    self.save.loose_names.extend(stack.name_id());
    Ok(stack)
  }

  /// Sets how many items an entry has, up to 99, where 0 removes it.
  ///
  /// The whole convoy can hold up to 500.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::NoSuchEntry`] if there is none.
  pub fn set_quantity(
    &mut self,
    entry: usize,
    quantity: u8,
  ) -> Result<(), error::Error> {
    if quantity == 0 {
      return self.remove(entry).map(drop);
    }
    self.entry_mut(entry)?.set_quantity(quantity);
    Ok(())
  }

  /// Sets the forge level of every weapon in an entry, up to 7.
  ///
  /// The entry stays where it is, even if another one is now identical. The game
  /// has such entries too.
  ///
  /// # Errors
  ///
  /// Fails if there is no such entry, or if it holds no weapons.
  pub fn forge(&mut self, entry: usize, level: u8) -> Result<(), error::Error> {
    self.entry_mut(entry)?.set_forge_level(level)
  }

  /// Makes a change that is given as a value.
  ///
  /// # Errors
  ///
  /// Fails if there is no place for the change.
  pub fn make(&mut self, edit: &ConvoyEdit) -> Result<(), error::Error> {
    match *edit {
      ConvoyEdit::Add(item) => self.add(item).map(drop),
      ConvoyEdit::Remove { entry } => self.remove(entry).map(drop),
      ConvoyEdit::Quantity { entry, quantity } => {
        self.set_quantity(entry, quantity)
      }
      ConvoyEdit::Forge { entry, level } => self.forge(entry, level),
    }
  }
}
