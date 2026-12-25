//! The check every save must pass before it can be written.
//!
//! [`Save::check`] is the only way from an edited [`Save`] to bytes. It looks
//! at the whole save, so it doesn't matter which setter made a change, and it
//! never changes anything itself: fixes are offered with each problem.

use std::fmt;

use crate::problem;
use crate::save::Save;
use crate::save::roster;

mod rules;

/// A rule that every save must follow.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rule {
  /// The save holds an edit that fedit can't store correctly yet.
  DisabledEdit,
  /// The save reads back exactly as it was written.
  ReadsBack,
  /// Edits only use classes, skills and items that fedit knows.
  KnownId,
  /// Chrom and exactly one Robin are in the army.
  StoryUnits,
  /// Each playable character appears once.
  UniqueCharacter,
  /// The army fits in the save.
  ArmySize,
  /// Morgan's gender is the opposite of Robin's.
  MorganGender,
  /// The class suits the unit's gender and is one that players can have.
  ClassAllowed,
  /// The class is one the character normally has.
  ClassUsual,
  /// The level is one the class can reach.
  LevelLimit,
  /// Stats are within the class's caps.
  StatCap,
  /// Current HP is between 1 and the maximum.
  CurrentHp,
  /// Weapon experience is at most that of rank A.
  WeaponRank,
  /// The unit can use the item it has equipped.
  EquippedItem,
  /// Equipped skills have been learned.
  SkillLearned,
  /// No skill is equipped twice.
  SkillOnce,
  /// Forged items refer to a weapon in the forge table.
  ForgeExists,
  /// The forge table's entries are valid.
  ForgeTable,
}

/// Where a unit is in a save.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnitId {
  /// The unit's group.
  pub group: roster::Group,
  /// The unit's position in the group, from 0.
  pub index: usize,
}

/// A change that [`Save::apply_fix`] can make.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
  /// Unequip the unit's item.
  Unequip(UnitId),
  /// Add a skill to those the unit has learned.
  LearnSkill(UnitId, roster::Skill),
  /// Empty one of the unit's five skill slots.
  ClearSkillSlot(UnitId, usize),
  /// Set the unit's level.
  SetLevel(UnitId, u8),
  /// Set the unit's current HP.
  SetCurrentHp(UnitId, u8),
}

/// A problem in an Awakening save.
pub type Problem = problem::Problem<Rule, Action>;

/// A fix for a problem in an Awakening save.
pub type Fix = problem::Fix<Action>;

/// A save that passed the check, with the bytes that were checked.
///
/// Only [`Save::check`] makes one, and it can't be edited.
#[derive(Clone, Debug)]
pub struct CheckedSave {
  /// The save that was checked.
  save: Box<Save>,
  /// The save's file contents.
  bytes: Vec<u8>,
  /// Problems that don't stop the save from being written.
  warnings: Vec<Problem>,
}

impl CheckedSave {
  /// Returns the file contents to write.
  #[must_use]
  pub fn as_bytes(&self) -> &[u8] {
    &self.bytes
  }

  /// Returns the problems that don't stop the save from being written.
  #[must_use]
  pub fn warnings(&self) -> &[Problem] {
    &self.warnings
  }

  /// Returns the save that was checked.
  #[must_use]
  pub fn save(&self) -> &Save {
    &self.save
  }

  /// Returns the save for more editing, after which it needs a new check.
  #[must_use]
  pub fn into_save(self) -> Save {
    *self.save
  }
}

/// A save that can't be written, with every problem found in it.
#[derive(Clone)]
pub struct Rejected {
  /// The save that was checked, unchanged.
  save: Box<Save>,
  /// All problems, including those that wouldn't stop it on their own.
  problems: Vec<Problem>,
}

impl Rejected {
  /// Returns every problem, including warnings.
  #[must_use]
  pub fn problems(&self) -> &[Problem] {
    &self.problems
  }

  /// Returns the problems that stop the save from being written.
  pub fn blocking(&self) -> impl Iterator<Item = &Problem> {
    self.problems.iter().filter(|p| p.is_blocking())
  }

  /// Returns the unchanged save.
  #[must_use]
  pub fn into_save(self) -> Save {
    *self.save
  }
}

impl fmt::Display for Rejected {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str("the save would not be valid")?;
    for problem in self.blocking() {
      write!(f, "\n  {problem}")?;
      if let Some(fix) = problem.fixes.first() {
        write!(f, " (fix: {})", fix.description)?;
      }
    }
    Ok(())
  }
}

impl fmt::Debug for Rejected {
  /// Leaves out the save, which is thousands of numbers long.
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("Rejected")
      .field("problems", &self.problems)
      .finish_non_exhaustive()
  }
}

impl std::error::Error for Rejected {}

impl Save {
  /// Checks the whole save, and returns it ready to write if nothing blocks it.
  ///
  /// Problems that were already in the save when it was opened become warnings,
  /// so an unusual save can still be edited.
  ///
  /// # Errors
  ///
  /// Returns [`Rejected`], which holds the save and its problems, if any
  /// problem is [`problem::Severity::Block`].
  pub fn check(self) -> Result<CheckedSave, Rejected> {
    let save = Box::new(self);
    let mut problems = save.problems();
    if !problems.iter().any(Problem::is_blocking) {
      match save.checked_bytes() {
        Ok(bytes) => {
          return Ok(CheckedSave {
            save,
            bytes,
            warnings: problems,
          });
        }
        Err(detail) => {
          problems.push(rules::blocked(Rule::ReadsBack, "save", detail));
        }
      }
    }
    Err(Rejected { save, problems })
  }

  /// Lists what is wrong with the save, without trying to write it.
  #[must_use]
  pub fn problems(&self) -> Vec<Problem> {
    let loaded = match self.as_loaded() {
      Ok(loaded) => loaded,
      Err(detail) => {
        return vec![rules::blocked(Rule::ReadsBack, "save", detail)];
      }
    };
    let existing = rules::find(&loaded);
    let mut problems: Vec<Problem> = self
      .disabled_edits(&loaded)
      .into_iter()
      .map(|edit| {
        let detail = format!("{edit} is disabled until fedit can store it");
        rules::blocked(Rule::DisabledEdit, "save", detail)
      })
      .collect();
    for mut problem in rules::find(self) {
      if existing.iter().any(|old| old.is_same_fault(&problem)) {
        if problem.rule == Rule::KnownId {
          // Data fedit doesn't know is kept as it is, so it's only a problem
          // when an edit adds it.
          continue;
        }
        problem.existing = true;
        problem.severity = problem::Severity::Warn;
      }
      problems.push(problem);
    }
    problems
  }

  /// Applies one offered fix.
  ///
  /// Does nothing if the unit it was offered for no longer exists.
  pub fn apply_fix(&mut self, fix: &Fix) {
    let (Action::Unequip(id)
    | Action::LearnSkill(id, _)
    | Action::ClearSkillSlot(id, _)
    | Action::SetLevel(id, _)
    | Action::SetCurrentHp(id, _)) = fix.action;
    let units = self.roster.groups_mut().group_mut(id.group);
    let Some(unit) = units.get_mut(id.index) else {
      return;
    };
    // The check that follows reports the problem again if a setter refuses.
    let _ = match fix.action {
      Action::Unequip(_) => {
        unit.unequip();
        Ok(())
      }
      Action::LearnSkill(_, skill) => {
        unit.learn_skill(skill);
        Ok(())
      }
      Action::ClearSkillSlot(_, slot) => {
        unit.set_skill(slot, roster::Skill::None)
      }
      Action::SetLevel(_, level) => unit.set_level(level),
      Action::SetCurrentHp(_, hp) => unit.set_current_hp(hp),
    };
  }

  /// Returns the save as it was when it was opened.
  fn as_loaded(&self) -> Result<Self, String> {
    Self::from_parts(self.loaded_preview, self.loaded_payload.clone())
      .map_err(|err| format!("the opened save can't be read again: {err}"))
  }

  /// Serializes the save, and checks that the bytes hold every value in it.
  fn checked_bytes(&self) -> Result<Vec<u8>, String> {
    let bytes = self
      .to_bytes()
      .map_err(|err| format!("it can't be packed: {err}"))?;
    let written = Self::from_bytes(&bytes)
      .map_err(|err| format!("it can't be opened again: {err}"))?;
    match self.first_difference(&written) {
      Some(part) => Err(format!("{part} would not be stored correctly")),
      None => Ok(bytes),
    }
  }

  /// Names the first part whose values differ between two saves.
  fn first_difference(&self, other: &Self) -> Option<String> {
    if self.preview != other.preview {
      return Some("the header".to_string());
    }
    // These blocks come before the units, so they never move.
    let campaign = self.index.user_offset..self.index.unit_offset;
    if self.payload[campaign.clone()] != other.payload[campaign] {
      return Some("the campaign data".to_string());
    }
    for group in roster::Group::ALL {
      let ours = self.groups().group(group);
      let theirs = other.groups().group(group);
      if ours.len() != theirs.len() {
        return Some(format!("the {group} units"));
      }
      if let Some(index) =
        ours.iter().zip(theirs).position(|(a, b)| !a.same_values(b))
      {
        return Some(rules::unit_name(self, UnitId { group, index }));
      }
    }
    // The table also keeps the entry count it was opened with, which is
    // replaced when it's written.
    if self.forges.iter().ne(other.forges.iter()) {
      return Some("the forge table".to_string());
    }
    if self.convoy != other.convoy {
      return Some("the convoy".to_string());
    }
    let tail = |s: &Self| s.payload[s.index.convoy_end_offset..].to_vec();
    (self.supports != other.supports || tail(self) != tail(other))
      .then(|| "the rest of the save".to_string())
  }
}
