//! A save while it is being changed.
//!
//! [`Save::edit`] lends out a [`Draft`]. Its methods, and those of what can be
//! reached from it, are the changes that can be made. They only look at the
//! value they set. The rules between values are checked once the draft is given
//! back, because some of them need the whole save.
//!
//! Changes that are always refused have no method here. They only exist as an
//! [`Edit`].

use std::ops;

use crate::save::AvatarCustomization;
use crate::save::Difficulty;
use crate::save::Edit;
use crate::save::Error;
use crate::save::Forging;
use crate::save::GameMode;
use crate::save::ParalogueState;
use crate::save::PlayTime;
use crate::save::Save;
use crate::save::SupportRank;
use crate::save::UnitEdit;
use crate::save::check::UnitId;
use crate::save::convoy;
use crate::save::roster;

/// A copy of a save that can be changed.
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

impl Draft<'_> {
  /// Sets the gold.
  ///
  /// # Errors
  ///
  /// Fails if it is more than the game allows.
  pub fn set_gold(&mut self, gold: u32) -> Result<(), Error> {
    self.save.set_gold(gold)
  }

  /// Sets the renown.
  ///
  /// # Errors
  ///
  /// Fails if it is more than the game allows.
  pub fn set_renown(&mut self, renown: u32) -> Result<(), Error> {
    self.save.set_renown(renown)
  }

  /// Sets the play time.
  ///
  /// # Errors
  ///
  /// Fails if it is more than the save can hold.
  pub fn set_play_time(&mut self, time: PlayTime) -> Result<(), Error> {
    self.save.set_play_time(time)
  }

  /// Sets the difficulty, to anything but Lunatic+.
  ///
  /// # Errors
  ///
  /// Fails if the save can't be given this difficulty.
  pub fn set_difficulty(
    &mut self,
    difficulty: Difficulty,
  ) -> Result<(), Error> {
    self.save.set_difficulty(difficulty)
  }

  /// Sets the game mode.
  ///
  /// It can't change during a battle, or while units have fallen.
  ///
  /// # Errors
  ///
  /// Fails if the save can't be given this mode.
  pub fn set_mode(&mut self, mode: GameMode) -> Result<(), Error> {
    self.save.set_mode(mode)
  }

  /// Unlocks a paralogue that the story has reached, or locks it again.
  ///
  /// Paralogues count from 1. They can't be completed this way, and those that
  /// open with `SpotPass` data can't be changed.
  ///
  /// # Errors
  ///
  /// Fails if there is no paralogue with this number.
  pub fn set_paralogue(
    &mut self,
    number: u8,
    state: ParalogueState,
  ) -> Result<(), Error> {
    self.save.set_paralogue_state(number, state)
  }

  /// Replaces Robin's customization, except for the gender.
  ///
  /// # Errors
  ///
  /// Fails if a value can't be stored, or if there is no Robin.
  pub fn set_avatar(
    &mut self,
    custom: &AvatarCustomization,
  ) -> Result<(), Error> {
    self.save.set_avatar_customization(custom)
  }

  /// Sets the support rank between two characters in the army.
  ///
  /// Chrom's marriage can't change after chapter 11.
  ///
  /// # Errors
  ///
  /// Fails if the two can't have this rank, or if one isn't in the army.
  pub fn set_support(
    &mut self,
    a: roster::Character,
    b: roster::Character,
    rank: SupportRank,
  ) -> Result<(), Error> {
    self.save.set_support(a, b, rank)
  }

  /// Marries a child's fixed parent to another character, as
  /// [`Self::set_support`] does.
  ///
  /// # Errors
  ///
  /// Fails if `child` isn't a child, or if the two can't marry.
  pub fn set_father(
    &mut self,
    child: roster::Character,
    father: roster::Character,
  ) -> Result<(), Error> {
    self.save.set_child_father(child, father)
  }

  /// Returns a unit to change.
  ///
  /// # Errors
  ///
  /// Fails if there is none with this ID, or if it has fallen or is on the
  /// battle map.
  pub fn unit(&mut self, id: UnitId) -> Result<UnitDraft<'_>, Error> {
    self.save.unit_mut(id)?;
    Ok(UnitDraft {
      save: self.save,
      id,
    })
  }

  /// Returns the convoy to change.
  pub const fn convoy(&mut self) -> ConvoyDraft<'_> {
    ConvoyDraft { save: self.save }
  }

  /// Returns the forged weapons to change.
  pub const fn forges(&mut self) -> ForgesDraft<'_> {
    ForgesDraft { save: self.save }
  }

  /// Makes a change that is given as a value, such as a suggested fix.
  ///
  /// # Errors
  ///
  /// Fails if there is no place for the change, or if a value is out of range.
  pub fn make(&mut self, edit: &Edit) -> Result<(), Error> {
    self.save.change(edit)
  }

  /// Makes several changes that are given as values, in order.
  ///
  /// # Errors
  ///
  /// Same as [`Self::make`].
  pub fn make_all(&mut self, edits: &[Edit]) -> Result<(), Error> {
    edits.iter().try_for_each(|edit| self.make(edit))
  }
}

/// A unit in a copy of a save, which can be changed.
///
/// Everything that can be read from a [`roster::Unit`] can be read from this
/// too. Slots count from 0 to 4.
#[derive(Debug)]
pub struct UnitDraft<'a> {
  /// The copy.
  save: &'a mut Save,
  /// Where the unit is in it. There is always one.
  id: UnitId,
}

impl ops::Deref for UnitDraft<'_> {
  type Target = roster::Unit;

  fn deref(&self) -> &roster::Unit {
    &self.save.groups().group(self.id.group)[self.id.index]
  }
}

impl UnitDraft<'_> {
  /// Sets the class. Points gained from leveling stay.
  ///
  /// # Errors
  ///
  /// Fails if the unit can't have this class.
  pub fn set_class(&mut self, class: roster::Class) -> Result<(), Error> {
    self.make(UnitEdit::Class(class))
  }

  /// Sets the level.
  ///
  /// # Errors
  ///
  /// Fails if no unit can reach it.
  pub fn set_level(&mut self, level: u8) -> Result<(), Error> {
    self.make(UnitEdit::Level(level))
  }

  /// Sets the experience towards the next level.
  ///
  /// # Errors
  ///
  /// Fails if it is enough for another level.
  pub fn set_exp(&mut self, exp: u8) -> Result<(), Error> {
    self.make(UnitEdit::Exp(exp))
  }

  /// Sets the total of a stat, with the class's and character's share.
  ///
  /// # Errors
  ///
  /// Fails if the total is out of range.
  pub fn set_stat(
    &mut self,
    kind: roster::StatKind,
    total: u8,
  ) -> Result<(), Error> {
    self.make(UnitEdit::Stat(kind, total))
  }

  /// Sets the points of a stat that were gained from leveling.
  ///
  /// # Errors
  ///
  /// Fails if the total would be out of range.
  pub fn set_growth(
    &mut self,
    kind: roster::StatKind,
    growth: u8,
  ) -> Result<(), Error> {
    self.make(UnitEdit::Growth(kind, growth))
  }

  /// Sets the current HP.
  ///
  /// # Errors
  ///
  /// Fails if it is out of range.
  pub fn set_current_hp(&mut self, hp: u8) -> Result<(), Error> {
    self.make(UnitEdit::CurrentHp(hp))
  }

  /// Sets the experience with a kind of weapon.
  ///
  /// # Errors
  ///
  /// Fails if there is no experience for this kind, or not as much.
  pub fn set_weapon_exp(
    &mut self,
    kind: convoy::ItemKind,
    exp: u8,
  ) -> Result<(), Error> {
    self.make(UnitEdit::WeaponExp(kind, exp))
  }

  /// Sets the extra movement from Boots.
  ///
  /// # Errors
  ///
  /// Fails if it is more than Boots can give.
  pub fn set_boots(&mut self, bonus: u8) -> Result<(), Error> {
    self.make(UnitEdit::Boots(bonus))
  }

  /// Sets the number of battles fought.
  pub fn set_battles(&mut self, battles: u16) {
    self.unit_mut().set_battles(battles);
  }

  /// Sets the number of battles won.
  pub fn set_victories(&mut self, victories: u16) {
    self.unit_mut().set_victories(victories);
  }

  /// Adds a skill to those the unit has learned.
  pub fn learn(&mut self, skill: roster::Skill) {
    self.unit_mut().learn_skill(skill);
  }

  /// Removes a skill from those the unit has learned, and unequips it.
  pub fn forget(&mut self, skill: roster::Skill) {
    self.unit_mut().unlearn_skill(skill);
  }

  /// Equips a skill, or empties the slot with [`roster::Skill::None`].
  ///
  /// # Errors
  ///
  /// Fails if there is no such slot.
  pub fn set_skill(
    &mut self,
    slot: usize,
    skill: roster::Skill,
  ) -> Result<(), Error> {
    self.make(UnitEdit::Skill { slot, skill })
  }

  /// Puts an item in a slot, or empties the slot and unequips what was in it.
  ///
  /// # Errors
  ///
  /// Fails if there is no such slot.
  pub fn set_item(
    &mut self,
    slot: usize,
    item: Option<convoy::Item>,
  ) -> Result<(), Error> {
    self.make(UnitEdit::Item { slot, item })
  }

  /// Puts a copy of a forged weapon in a slot.
  ///
  /// `position` is the forged weapon's, and `uses` is `None` for those of a new
  /// weapon.
  ///
  /// # Errors
  ///
  /// Fails if there is no such slot or weapon, or if it can't have as many
  /// uses.
  pub fn set_forged_item(
    &mut self,
    slot: usize,
    position: usize,
    uses: Option<u16>,
  ) -> Result<(), Error> {
    let id = self.id;
    self
      .save
      .give_forged_weapon_to_unit(id, slot, position, uses)
  }

  /// Forges the weapon in a slot, and returns the forged weapon's position.
  ///
  /// # Errors
  ///
  /// Fails if the slot holds nothing that can be forged this way.
  pub fn forge(
    &mut self,
    slot: usize,
    forging: &Forging,
  ) -> Result<usize, Error> {
    self.save.forge_unit_weapon(self.id, slot, forging)
  }

  /// Equips the item in a slot, or unequips everything.
  ///
  /// # Errors
  ///
  /// Fails if the slot is empty or doesn't exist.
  pub fn equip(&mut self, slot: Option<usize>) -> Result<(), Error> {
    self.make(UnitEdit::Equip(slot))
  }

  /// Makes a change that is given as a value.
  ///
  /// # Errors
  ///
  /// Fails if there is no place for the change, or if a value is out of range.
  pub fn make(&mut self, edit: UnitEdit) -> Result<(), Error> {
    self.save.change_unit(self.id, edit)
  }

  /// Returns the unit itself.
  fn unit_mut(&mut self) -> &mut roster::Unit {
    let groups = self.save.roster.groups_mut();
    &mut groups.group_mut(self.id.group)[self.id.index]
  }
}

/// The convoy in a copy of a save, which can be changed.
#[derive(Debug)]
pub struct ConvoyDraft<'a> {
  /// The copy.
  save: &'a mut Save,
}

impl ops::Deref for ConvoyDraft<'_> {
  type Target = convoy::Convoy;

  fn deref(&self) -> &convoy::Convoy {
    self.save.convoy()
  }
}

impl ConvoyDraft<'_> {
  /// Sets how many uses of an item the convoy holds. 0 removes the item.
  ///
  /// # Errors
  ///
  /// Fails if the item can't be stored, or not with as many uses.
  pub fn set_uses(
    &mut self,
    item: convoy::ItemType,
    uses: u16,
  ) -> Result<(), Error> {
    self.save.change(&Edit::Convoy { item, uses })
  }

  /// Adds a new forged weapon made from `base`, and returns its position.
  ///
  /// `uses` is `None` for those of a new `base`.
  ///
  /// # Errors
  ///
  /// Fails if `base` can't be forged this way, or if there is no room.
  pub fn add_forged(
    &mut self,
    base: convoy::ItemType,
    forging: &Forging,
    uses: Option<u16>,
  ) -> Result<usize, Error> {
    self.save.forge_and_store(base, forging, uses)
  }

  /// Forges a weapon in the convoy, and returns the forged weapon's position.
  ///
  /// # Errors
  ///
  /// Fails if the convoy doesn't hold it, or if it can't be forged this way.
  pub fn forge(
    &mut self,
    item: convoy::ItemType,
    forging: &Forging,
  ) -> Result<usize, Error> {
    self.save.forge_convoy_item(item, forging)
  }
}

/// The forged weapons in a copy of a save, which can be changed.
#[derive(Debug)]
pub struct ForgesDraft<'a> {
  /// The copy.
  save: &'a mut Save,
}

impl ops::Deref for ForgesDraft<'_> {
  type Target = convoy::ForgeTable;

  fn deref(&self) -> &convoy::ForgeTable {
    self.save.forges()
  }
}

impl ForgesDraft<'_> {
  /// Changes a forged weapon wherever it is.
  ///
  /// # Errors
  ///
  /// Fails if there is none at this position, or if it can't be forged this
  /// way.
  pub fn change(
    &mut self,
    position: usize,
    forging: &Forging,
  ) -> Result<(), Error> {
    Ok(self.save.forges.change_weapon(position, forging)?)
  }

  /// Removes a forged weapon that nobody has.
  ///
  /// # Errors
  ///
  /// Fails if there is none at this position, or if somebody has it.
  pub fn remove(&mut self, position: usize) -> Result<(), Error> {
    self.save.remove_forged_weapon(position)
  }

  /// Removes every forged weapon that nobody has.
  pub fn remove_unused(&mut self) {
    self.save.prune_unused_forges();
  }
}
