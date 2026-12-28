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
  /// Sets the difficulty.
  pub fn set_difficulty(&mut self, difficulty: campaign::Difficulty) {
    self.save.preview.set_difficulty(difficulty);
    self.save.campaign.set_difficulty(difficulty);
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
      Edit::Difficulty(difficulty) => self.set_difficulty(difficulty),
      Edit::JointMarks(marks) => self.set_joint_marks(marks)?,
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

  /// Makes a change that is given as a value.
  ///
  /// # Errors
  ///
  /// Fails if there is no place for the change. None of the changes there are so
  /// far can.
  pub const fn make(&mut self, edit: &UnitEdit) -> Result<(), error::Error> {
    match *edit {
      UnitEdit::Level(level) => self.set_level(level),
      UnitEdit::Exp(exp) => self.set_exp(exp),
    }
    Ok(())
  }
}
