//! A save while it is being changed.
//!
//! [`Save::edit`] lends out a [`Draft`]. Its methods, and those of what
//! can be reached from it, are the changes that can be made. None of them check
//! the rules: that happens once the draft is given back, because some rules
//! need the whole save.

use std::ops;

use fedit_save;

use crate::army;
use crate::campaign;
use crate::character::Character;
use crate::class;
use crate::edit::ConvoyEdit;
use crate::edit::Edit;
use crate::edit::UnitEdit;
use crate::error;
use crate::held;
use crate::roster::UnitId;
use crate::save::Save;
use crate::stat;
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
  /// Sets the play time, up to 999:59:59.
  pub fn set_play_time(&mut self, time: fedit_save::PlayTime) {
    self.save.preview.set_play_time(time);
    self.save.campaign.set_play_time(time);
  }

  /// Sets the difficulty.
  pub fn set_difficulty(&mut self, difficulty: campaign::Difficulty) {
    self.save.preview.set_difficulty(difficulty);
    self.save.campaign.set_difficulty(difficulty);
  }

  /// Sets what happens to units that fall.
  ///
  /// It can only change while every unit is at camp, so not during a battle.
  pub fn set_mode(&mut self, mode: campaign::Mode) {
    self.save.preview.set_mode(mode);
    self.save.campaign.set_mode(mode);
  }

  /// Sets the money that both armies share, up to 999 gold and 9,999 silver
  /// marks.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::NoJointPurse`] before the armies have joined.
  pub fn set_joint_marks(
    &mut self,
    marks: campaign::Marks,
  ) -> Result<(), error::Error> {
    if !self.save.has_joint_purse() {
      return Err(error::Error::NoJointPurse);
    }
    self.save.campaign.set_joint_marks(marks);
    Ok(())
  }

  /// Sets the support rank between two characters, up to A.
  ///
  /// Points towards the next rank are kept if the pair already has the rank.
  /// The story has to have reached the act that the rank needs, and both have to
  /// have joined for a higher one.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::CannotSupport`] if the two have no conversations,
  /// [`error::Error::CannotMarry`] for rank S, and
  /// [`error::Error::NoSupportRecord`] if they only have them in downloadable
  /// content that the save knows nothing about.
  pub fn set_support(
    &mut self,
    a: Character,
    b: Character,
    rank: fedit_save::SupportRank,
  ) -> Result<(), error::Error> {
    self.save.set_support(a, b, rank)
  }

  /// Returns a unit to change.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::NoSuchUnit`] if there is none with this ID.
  pub fn unit(&mut self, id: UnitId) -> Result<UnitDraft<'_>, error::Error> {
    let mut groups = self.save.groups.iter_mut();
    let group = groups.find(|of| of.group == id.group);
    let unit = group.and_then(|of| of.units.get_mut(id.index));
    let unit = unit.ok_or(error::Error::NoSuchUnit { id })?;
    Ok(UnitDraft { unit })
  }

  /// Returns an army's convoy to change.
  pub const fn convoy(&mut self, army: army::Army) -> ConvoyDraft<'_> {
    let save = &mut *self.save;
    ConvoyDraft { save, army }
  }

  /// Makes a change that is given as a value, such as a suggested fix.
  ///
  /// # Errors
  ///
  /// Fails if there is no place for the change.
  pub fn make(&mut self, edit: &Edit) -> Result<(), error::Error> {
    match *edit {
      Edit::PlayTime(time) => self.set_play_time(time),
      Edit::Difficulty(difficulty) => self.set_difficulty(difficulty),
      Edit::Mode(mode) => self.set_mode(mode),
      Edit::JointMarks(marks) => self.set_joint_marks(marks)?,
      Edit::Support { a, b, rank } => self.set_support(a, b, rank)?,
      Edit::Unit(id, ref edit) => self.unit(id)?.make(edit)?,
      Edit::Convoy(army, ref edit) => self.convoy(army).make(edit)?,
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
#[derive(Debug)]
pub struct UnitDraft<'a> {
  /// The unit.
  unit: &'a mut unit::Unit,
}

impl ops::Deref for UnitDraft<'_> {
  type Target = unit::Unit;

  fn deref(&self) -> &unit::Unit {
    self.unit
  }
}

impl UnitDraft<'_> {
  /// Changes the class. The level, the points gained and the HP stay.
  ///
  /// The class has to suit the character's gender and be part of the base game,
  /// and the unit can't keep an item that the class can't use.
  ///
  /// The game also raises stats that are below the class's own when a unit
  /// promotes. Those aren't in the save, so this can't, and gives a warning.
  pub fn set_class(&mut self, class: class::Class) {
    self.unit.set_class(class);
  }

  /// Promotes the unit like at one of Mila's statues: it starts over at level 1
  /// without experience. The rest is the same as for [`Self::set_class`].
  ///
  /// The game asks for a certain level, but this doesn't.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::CannotPromote`] if the new class isn't one of the
  /// [`promotions`](class::Class::promotions) of the current one.
  pub fn promote(&mut self, class: class::Class) -> Result<(), error::Error> {
    if self.unit.promote(class) {
      return Ok(());
    }
    let (unit, from) = (self.name(), self.class());
    Err(error::Error::CannotPromote { unit, from, class })
  }

  /// Sets the level, up to 20.
  ///
  /// Points gained from leveling stay.
  pub const fn set_level(&mut self, level: u8) {
    self.unit.set_level(level);
  }

  /// Sets the experience towards the next level, up to 99.
  pub const fn set_exp(&mut self, exp: u8) {
    self.unit.set_exp(exp);
  }

  /// Sets the points gained in a stat, up to 52.
  ///
  /// The game adds the character's and class's own stats to them, and stops at
  /// the class's cap. Those aren't in the save, so raising the points gives a
  /// warning that the total can't be checked. The current HP changes with the
  /// points in HP.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::TooManyPoints`] above 127, the most that a save can
  /// store.
  pub fn set_growth(
    &mut self,
    stat: stat::StatKind,
    points: u8,
  ) -> Result<(), error::Error> {
    let stored = i8::try_from(points);
    let stored =
      stored.map_err(|_| error::Error::TooManyPoints { stat, points })?;
    self.unit.set_growth(stat, stored);
    Ok(())
  }

  /// Sets the number of battles fought.
  pub fn set_battles(&mut self, battles: u16) {
    self.unit.set_battles(battles);
  }

  /// Sets the number of battles won.
  pub fn set_victories(&mut self, victories: u16) {
    self.unit.set_victories(victories);
  }

  /// Hands the unit an item, and returns the slot it goes in.
  ///
  /// The unit has to hold nothing, so take what it has first. It equips what it
  /// holds, so a weapon has to be one that its class can use. It starts to learn
  /// the item's combat arts.
  ///
  /// An [`item::Item`](crate::item::Item) is given as a new one that isn't
  /// forged. Items that belong to the story, or that aren't part of the base
  /// game, are refused unless they come from someone in the same edit.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::InventoryFull`] if it already holds something.
  pub fn give(
    &mut self,
    item: impl Into<held::HeldItem>,
  ) -> Result<usize, error::Error> {
    if !self.unit.give(item.into()) {
      return Err(error::Error::InventoryFull { unit: self.name() });
    }
    Ok(0)
  }

  /// Takes the item in a slot, and returns it.
  ///
  /// It can be given to someone else, or go to a convoy, in the same edit. Items
  /// that belong to the story have to stay in the save. The unit keeps the
  /// combat arts it learned from it, and its progress with the others.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::NothingHeld`] if the slot is empty or doesn't exist.
  pub fn take(&mut self, slot: usize) -> Result<held::HeldItem, error::Error> {
    let item = self.unit.take(slot);
    item.ok_or_else(|| self.nothing_in(slot))
  }

  /// Sets the forge level of the weapon in a slot. Level 0 is a weapon that isn't
  /// forged.
  ///
  /// The highest one is [`HeldItem::forge_limit`](held::HeldItem::forge_limit).
  ///
  /// # Errors
  ///
  /// Fails if the slot is empty or doesn't exist, or if it holds no weapon.
  pub fn forge(&mut self, slot: usize, level: u8) -> Result<(), error::Error> {
    let item = self.item(slot).ok_or_else(|| self.nothing_in(slot))?;
    self.unit.set_item(slot, item.with_forge_level(level)?);
    Ok(())
  }

  /// Returns the error that there is nothing in a slot.
  fn nothing_in(&self, slot: usize) -> error::Error {
    let unit = self.name();
    error::Error::NothingHeld { unit, slot }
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
      UnitEdit::Growth(stat, points) => self.set_growth(stat, points)?,
      UnitEdit::Battles(battles) => self.set_battles(battles),
      UnitEdit::Victories(victories) => self.set_victories(victories),
      UnitEdit::Give(item) => self.give(item).map(drop)?,
      UnitEdit::Take { slot } => self.take(slot).map(drop)?,
      UnitEdit::Forge { slot, level } => self.forge(slot, level)?,
    }
    Ok(())
  }
}

/// An army's convoy in a copy of a save, which can be changed.
///
/// It can be read like a slice of slots, where `None` is an empty one. Slots
/// count from 0.
#[derive(Debug)]
pub struct ConvoyDraft<'a> {
  /// The copy.
  save: &'a mut Save,
  /// Whose convoy it is.
  army: army::Army,
}

impl ops::Deref for ConvoyDraft<'_> {
  type Target = [Option<held::HeldItem>];

  fn deref(&self) -> &[Option<held::HeldItem>] {
    self.save.convoys.slots(self.army)
  }
}

impl ConvoyDraft<'_> {
  /// Puts an item in the first empty slot, and returns that slot.
  ///
  /// An [`item::Item`](crate::item::Item) is added as a new one that isn't
  /// forged. Items that belong to the story, or that aren't part of the base
  /// game, are refused.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::ConvoyFull`] if every slot holds something.
  pub fn add(
    &mut self,
    item: impl Into<held::HeldItem>,
  ) -> Result<usize, error::Error> {
    let army = self.army;
    let slots = self.save.convoys.slots_mut(army);
    let empty = slots.iter().position(Option::is_none);
    let slot = empty.ok_or(error::Error::ConvoyFull { army })?;
    slots[slot] = Some(item.into());
    Ok(slot)
  }

  /// Removes the item in a slot, and returns it. The other slots stay as they
  /// are.
  ///
  /// It can go to a unit or the other convoy in the same edit. Items that belong
  /// to the story have to stay in the save.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::EmptySlot`] if the slot is empty or doesn't exist.
  pub fn remove(
    &mut self,
    slot: usize,
  ) -> Result<held::HeldItem, error::Error> {
    let army = self.army;
    let slots = self.save.convoys.slots_mut(army);
    let item = slots.get_mut(slot).and_then(Option::take);
    item.ok_or(error::Error::EmptySlot { army, slot })
  }

  /// Sets the forge level of the weapon in a slot, like [`UnitDraft::forge`].
  ///
  /// # Errors
  ///
  /// Fails if the slot is empty or doesn't exist, or if it holds no weapon.
  pub fn forge(&mut self, slot: usize, level: u8) -> Result<(), error::Error> {
    let army = self.army;
    let slots = self.save.convoys.slots_mut(army);
    let item = slots.get_mut(slot).and_then(Option::as_mut);
    let item = item.ok_or(error::Error::EmptySlot { army, slot })?;
    *item = item.with_forge_level(level)?;
    Ok(())
  }

  /// Makes a change that is given as a value.
  ///
  /// # Errors
  ///
  /// Fails if there is no place for the change.
  pub fn make(&mut self, edit: &ConvoyEdit) -> Result<(), error::Error> {
    match *edit {
      ConvoyEdit::Add(item) => self.add(item).map(drop),
      ConvoyEdit::Remove { slot } => self.remove(slot).map(drop),
      ConvoyEdit::Forge { slot, level } => self.forge(slot, level),
    }
  }
}
