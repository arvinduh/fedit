//! Every change that can be made to a save, and the only way to make one.
//!
//! [`ChapterSave::apply`] makes the change on a copy and checks the copy. Only
//! if nothing blocks it does the copy replace the save, so a refused edit
//! changes nothing and a [`ChapterSave`] never gets worse than it was opened.
//!
//! No edit here changes the size of a block. The `80KL` block stores its own
//! position in the file, so blocks in front of it can't grow or shrink yet.

use std::slice;

use fedit_save::edit;
use fedit_save::problem;

use crate::campaign;
use crate::check;
use crate::check::Rule;
use crate::error;
use crate::roster;
use crate::roster::UnitId;
use crate::save::ChapterSave;
use crate::skill;
use crate::unit;

/// One change to a save.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Edit {
  /// Sets the gold held, up to 999,999.
  Gold(u32),
  /// Sets the difficulty.
  Difficulty(campaign::Difficulty),
  /// Sets what happens to units that fall in battle. Phoenix mode needs Normal
  /// difficulty, and only Classic mode allows units that have already fallen.
  Mode(campaign::Mode),
  /// Changes one unit.
  Unit(UnitId, UnitEdit),
}

/// A change to one unit.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UnitEdit {
  /// Sets the level, up to what the class and Eternal Seals allow. Points
  /// gained from leveling stay.
  Level(u8),
  /// Sets the experience towards the next level, up to 99. It has to be 0 at
  /// the highest level.
  Exp(u8),
  /// Replaces the equipped skills with up to five that the unit has learned.
  Skills(Vec<skill::SkillId>),
  /// Sets the forge level of a carried weapon, up to 7.
  Forge {
    /// The inventory slot, from 0 to 4.
    slot: usize,
    /// The new level, where 0 is a weapon that isn't forged.
    level: u8,
  },
}

/// What an accepted edit led to.
pub type Applied = problem::Applied<Rule, Edit>;

impl edit::Editable for ChapterSave {
  type Edit = Edit;
  type Rule = Rule;
  type Error = error::Error;

  const READS_BACK: Rule = Rule::ReadsBack;

  fn change(
    &mut self,
    edit: &Edit,
    _: &edit::Permit,
  ) -> Result<(), error::Error> {
    match *edit {
      Edit::Gold(gold) => self.campaign.set_gold(gold),
      Edit::Difficulty(difficulty) => {
        self.preview.set_difficulty(difficulty);
        self.campaign.set_difficulty(difficulty);
      }
      Edit::Mode(mode) => {
        self.preview.set_mode(mode);
        self.campaign.set_mode(mode);
      }
      Edit::Unit(id, ref edit) => {
        let units = self.groups.iter_mut().flat_map(roster::Group::units_mut);
        let unit = units.into_iter().nth(id.0);
        change_unit(unit.ok_or(error::Error::NoSuchUnit { id })?, edit)?;
      }
    }
    self.campaign.store(&mut self.index)?;
    roster::store(&self.groups, &mut self.index)?;
    Ok(())
  }

  fn find_problems(&self) -> Vec<check::Problem> {
    self.problems()
  }

  fn read_back(&self) -> Result<(), String> {
    let mut stored =
      Self::read(self.container()).map_err(|err| err.to_string())?;
    stored.opened_with.clone_from(&self.opened_with);
    if stored == *self {
      Ok(())
    } else {
      Err("the edit would not be stored correctly".to_string())
    }
  }
}

/// Makes one change to a unit without checking the result.
fn change_unit(
  unit: &mut unit::Unit,
  edit: &UnitEdit,
) -> Result<(), error::Error> {
  match *edit {
    UnitEdit::Level(level) => unit.set_level(level),
    UnitEdit::Exp(exp) => unit.set_exp(exp),
    UnitEdit::Skills(ref skills) => {
      if skills.contains(&skill::SkillId::EMPTY) {
        return Err(error::Error::NotASkill);
      }
      if !unit.set_equipped_skills(skills) {
        return Err(error::Error::TooManySkills {
          count: skills.len(),
        });
      }
    }
    UnitEdit::Forge { slot, level } => {
      if !unit.set_forge_level(slot, level) {
        return Err(error::Error::CannotForge {
          unit: unit.name(),
          slot,
          level,
        });
      }
    }
  }
  Ok(())
}

impl ChapterSave {
  /// Makes one edit, or changes nothing if the edit isn't safe.
  ///
  /// ```no_run
  /// use fedit_fates::ChapterSave;
  /// use fedit_fates::Edit;
  /// use fedit_fates::UnitEdit;
  /// use fedit_fates::roster::UnitId;
  ///
  /// let mut save = ChapterSave::from_file(&std::fs::read("Chapter0")?)?;
  /// save.apply(&Edit::Gold(5000))?;
  /// save.apply(&Edit::Unit(UnitId(0), UnitEdit::Level(12)))?;
  /// std::fs::write("Chapter0-edited", save.to_file()?)?;
  /// # Ok::<(), Box<dyn std::error::Error>>(())
  /// ```
  ///
  /// Nothing else can change a save:
  ///
  /// ```compile_fail,E0616
  /// fn change(save: &mut fedit_fates::ChapterSave) {
  ///   let _ = &mut save.campaign;
  /// }
  /// ```
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::Rejected`] with every problem and its fixes if the
  /// edit breaks a rule, or another error if there is no place for it.
  pub fn apply(&mut self, edit: &Edit) -> Result<Applied, error::Error> {
    self.apply_all(slice::from_ref(edit))
  }

  /// Makes several edits as one step, or changes nothing if the result isn't
  /// safe.
  ///
  /// The edits are made in order, but the rules only look at the result. So this
  /// can turn on Phoenix mode in a Hard save if it also sets Normal difficulty.
  ///
  /// # Errors
  ///
  /// Same as [`Self::apply`].
  pub fn apply_all(&mut self, edits: &[Edit]) -> Result<Applied, error::Error> {
    edit::apply_all(self, edits)
  }

  /// Makes several edits as one step, together with the first fix offered for
  /// each problem they cause.
  ///
  /// # Errors
  ///
  /// Same as [`Self::apply`], if a problem is left after the fixes.
  pub fn apply_all_with_fixes(
    &mut self,
    edits: &[Edit],
  ) -> Result<Applied, error::Error> {
    edit::apply_all_with_fixes(self, edits)
  }

  /// Lists what is wrong with the save.
  ///
  /// These are only warnings, because an edit that would cause anything worse is
  /// refused. Problems that were already in the save when it was opened are
  /// included, and don't stop edits.
  #[must_use]
  pub fn problems(&self) -> Vec<check::Problem> {
    let mut problems = check::find(self);
    problem::mark_existing(&mut problems, &self.opened_with);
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
  pub fn to_file(&self) -> Result<Vec<u8>, error::Error> {
    edit::check(self)?;
    let container = self.container();
    Ok(fedit_compress::repack(
      &container.preview,
      &container.payload,
    )?)
  }
}
