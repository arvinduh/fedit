//! A save while it is being changed.
//!
//! [`Save::edit`] lends out a [`Draft`]. Its methods, and those of what
//! can be reached from it, are the changes that can be made. None of them check
//! the rules: that happens once the draft is given back, because some rules
//! need the whole save.

use std::ops;

use crate::campaign;
use crate::edit::Edit;
use crate::edit::UnitEdit;
use crate::error;
use crate::roster::UnitId;
use crate::save::Save;
use crate::skill;
use crate::unit;

/// A copy of a save that can be changed.
///
/// Everything that can be read from a [`Save`] can be read from this too.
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
    let mut groups = self.save.groups.iter_mut();
    let group = groups.find(|of| of.group == id.group);
    let unit = group.and_then(|of| of.units.get_mut(id.index));
    let unit = unit.ok_or(error::Error::NoSuchUnit { id })?;
    Ok(UnitDraft { unit })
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
  /// Sets the level, up to what the class and Eternal Seals allow.
  ///
  /// Points gained from leveling stay.
  pub const fn set_level(&mut self, level: u8) {
    self.unit.set_level(level);
  }

  /// Sets the experience towards the next level, up to 99.
  ///
  /// It has to be 0 at the highest level.
  pub const fn set_exp(&mut self, exp: u8) {
    self.unit.set_exp(exp);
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
    if !self.unit.set_equipped_skills(&skills) {
      let count = skills.len();
      return Err(error::Error::TooManySkills { count });
    }
    Ok(())
  }

  /// Sets the forge level of the weapon in an inventory slot, up to 7.
  ///
  /// Slots count from 0, and level 0 is a weapon that isn't forged.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::CannotForge`] if the slot holds no weapon.
  pub fn forge(&mut self, slot: usize, level: u8) -> Result<(), error::Error> {
    if !self.unit.set_forge_level(slot, level) {
      let unit = self.unit.name();
      return Err(error::Error::CannotForge { unit, slot, level });
    }
    Ok(())
  }

  /// Makes a change that is given as a value.
  ///
  /// # Errors
  ///
  /// Fails if there is no place for the change.
  pub fn make(&mut self, edit: &UnitEdit) -> Result<(), error::Error> {
    match *edit {
      UnitEdit::Level(level) => self.set_level(level),
      UnitEdit::Exp(exp) => self.set_exp(exp),
      UnitEdit::Skills(ref skills) => {
        self.equip_skills(skills.iter().copied())?;
      }
      UnitEdit::Forge { slot, level } => self.forge(slot, level)?,
    }
    Ok(())
  }
}
