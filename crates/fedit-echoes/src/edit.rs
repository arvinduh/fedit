//! The only way to change a save, and the changes as values.
//!
//! [`Save::edit`] lends out a copy of the save to change, and checks the
//! copy. Only if nothing blocks it does the copy replace the save, so a refused
//! edit changes nothing and a [`Save`] never gets worse than it was
//! opened.
//!
//! An [`Edit`] is one of those changes as a value. Suggested fixes are given as
//! values, so that a program can show them before making them.

use fedit_save;
use fedit_save::SupportRank;
use fedit_save::edit;
use fedit_save::problem;

use crate::army;
use crate::campaign;
use crate::character::Character;
use crate::check;
use crate::check::Rule;
use crate::class;
use crate::draft;
use crate::error;
use crate::held;
use crate::roster::UnitId;
use crate::save::Save;
use crate::stat;

/// One change to a save, as a value.
///
/// [`draft::Draft::make`] makes it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Edit {
  /// Sets the play time, up to 999:59:59.
  PlayTime(fedit_save::PlayTime),
  /// Sets the difficulty.
  Difficulty(campaign::Difficulty),
  /// Sets what happens to units that fall. Only while every unit is at camp.
  Mode(campaign::Mode),
  /// Sets the money that both armies share, up to 999 gold and 9,999 silver
  /// marks. Refused before the armies have joined.
  JointMarks(campaign::Marks),
  /// Sets the support rank between two characters, up to A.
  Support {
    /// One character.
    a: Character,
    /// The other one.
    b: Character,
    /// The new rank.
    rank: SupportRank,
  },
  /// Changes one unit.
  Unit(UnitId, UnitEdit),
  /// Changes one army's convoy.
  Convoy(army::Army, ConvoyEdit),
}

/// A change to one unit, as a value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnitEdit {
  /// Changes the class. The level and the points gained from leveling stay.
  Class(class::Class),
  /// Promotes the unit to a class that its own one leads to, where it starts
  /// over at level 1.
  Promote(class::Class),
  /// Sets the level, up to 20. Points gained from leveling stay.
  Level(u8),
  /// Sets the experience towards the next level, up to 99.
  Exp(u8),
  /// Sets the points gained in a stat, up to 52. The current HP changes with
  /// those in HP.
  Growth(stat::StatKind, u8),
  /// Sets the number of battles fought.
  Battles(u16),
  /// Sets the number of battles won.
  Victories(u16),
  /// Hands it an item, if it holds none. A weapon has to be one it can use.
  Give(held::HeldItem),
  /// Takes the item in a slot.
  Take {
    /// The slot, from 0. The game only uses the first.
    slot: usize,
  },
  /// Sets the forge level of the weapon in a slot.
  Forge {
    /// The slot, from 0. The game only uses the first.
    slot: usize,
    /// The new level, up to 1, 3 or 5 for most weapons.
    level: u8,
  },
}

/// A change to a convoy, as a value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConvoyEdit {
  /// Puts an item in the first empty slot.
  Add(held::HeldItem),
  /// Removes the item in a slot. The other slots stay as they are.
  Remove {
    /// The slot, from 0.
    slot: usize,
  },
  /// Sets the forge level of the weapon in a slot.
  Forge {
    /// The slot, from 0.
    slot: usize,
    /// The new level, up to 1, 3 or 5 for most weapons.
    level: u8,
  },
}

/// What an accepted edit led to.
pub type Applied = problem::Applied<Rule, Edit>;

impl edit::Editable for Save {
  type Draft<'a> = draft::Draft<'a>;
  type Edit = Edit;
  type Rule = Rule;
  type Error = error::Error;

  const READS_BACK: Rule = Rule::ReadsBack;

  fn draft<'a>(&'a mut self, _: &'a edit::Permit) -> draft::Draft<'a> {
    draft::Draft::new(self)
  }

  fn make(
    draft: &mut draft::Draft<'_>,
    edit: &Edit,
  ) -> Result<(), error::Error> {
    draft.make(edit)
  }

  fn find_problems(&self) -> Vec<check::Problem> {
    self.problems()
  }

  fn read_back(&self) -> Result<(), String> {
    let stored = self.container().and_then(|stored| Self::read(&stored));
    let mut stored = stored.map_err(|err| err.to_string())?;
    stored.opened.clone_from(&self.opened);
    if stored == *self {
      Ok(())
    } else {
      Err("the edit would not be stored correctly".to_string())
    }
  }
}

impl Save {
  /// Changes the save through a [`draft::Draft`], or not at all if the result
  /// isn't safe.
  ///
  /// The changes are made in order, but the rules only look at the result.
  ///
  /// ```no_run
  /// use fedit_echoes::Save;
  /// use fedit_echoes::Character;
  /// use fedit_echoes::campaign::Difficulty;
  ///
  /// let mut save = Save::from_bytes(&std::fs::read("Chapter0")?)?;
  /// let alm = save.find(Character::Alm)?;
  /// save.edit(|draft| {
  ///   draft.set_difficulty(Difficulty::Normal);
  ///   let mut alm = draft.unit(alm)?;
  ///   alm.set_level(12);
  ///   alm.set_exp(0);
  ///   Ok(())
  /// })?;
  /// std::fs::write("Chapter0-edited", save.to_bytes()?)?;
  /// # Ok::<(), Box<dyn std::error::Error>>(())
  /// ```
  ///
  /// Nothing else can change a save, and a draft can't be kept for later:
  ///
  /// ```compile_fail,E0616
  /// fn change(save: &mut fedit_echoes::Save) {
  ///   let _ = &mut save.campaign;
  /// }
  /// ```
  ///
  /// ```compile_fail,E0521
  /// fn change(save: &mut fedit_echoes::Save) {
  ///   let mut kept = None;
  ///   let _ = save.edit(|draft| {
  ///     kept = Some(draft);
  ///     Ok(())
  ///   });
  /// }
  /// ```
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::Rejected`] with every problem and its fixes if the
  /// result breaks a rule, or the error that `change` returned.
  pub fn edit(
    &mut self,
    change: impl FnOnce(&mut draft::Draft<'_>) -> Result<(), error::Error>,
  ) -> Result<Applied, error::Error> {
    edit::edit(self, change)
  }

  /// Changes the save like [`Self::edit`], and also makes the first fix offered
  /// for each problem that causes.
  ///
  /// # Errors
  ///
  /// Same as [`Self::edit`], if a problem is left after the fixes.
  pub fn edit_with_fixes(
    &mut self,
    change: impl FnOnce(&mut draft::Draft<'_>) -> Result<(), error::Error>,
  ) -> Result<Applied, error::Error> {
    edit::edit_with_fixes(self, change)
  }

  /// Lists what is wrong with the save.
  ///
  /// These are only warnings, because an edit that would cause anything worse is
  /// refused. Problems that were already in the save when it was opened are
  /// included, and don't stop edits.
  #[must_use]
  pub fn problems(&self) -> Vec<check::Problem> {
    let mut problems = check::find(self);
    problem::mark_existing(&mut problems, &check::find(self.opened()));
    problems
  }

  /// Packs the save into the contents of a save file.
  ///
  /// Every edit was already checked when it was made. The check runs once more
  /// here, so that a mistake in fedit stops the write instead of reaching the
  /// file.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::Rejected`] if the check fails, or
  /// [`error::Error::Container`] if the save can't be packed.
  pub fn to_bytes(&self) -> Result<Vec<u8>, error::Error> {
    edit::check(self)?;
    let container = self.container()?;
    Ok(fedit_compress::repack(
      &container.preview,
      &container.payload,
    )?)
  }
}
