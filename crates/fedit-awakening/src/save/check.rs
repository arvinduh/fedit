//! The rules every edit must pass before it is accepted.
//!
//! [`Save::apply`] runs them on a copy of the save with the edit made. They look
//! at the whole copy, so a new kind of edit can't skip one. They never change
//! anything: fixes are offered with each problem.

use std::fmt;

use crate::problem;
use crate::save::Edit;
use crate::save::Save;
use crate::save::roster;

mod rules;
mod supports;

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
  /// Both characters of a pair have the same support.
  SupportMatches,
  /// Family members have no support of the usual kind.
  SupportFamily,
  /// A character is married to one other at most.
  OneSpouse,
  /// The parents recorded with a child are married to each other.
  ParentsMarried,
  /// An open paralogue is one that the story has reached.
  ParalogueReached,
  /// A paralogue that the story has reached is open.
  ParalogueOpen,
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

impl UnitId {
  /// Identifies a unit in the camp.
  #[must_use]
  pub const fn camp(index: usize) -> Self {
    Self {
      group: roster::Group::Camp,
      index,
    }
  }
}

/// A problem in an Awakening save.
pub type Problem = problem::Problem<Rule, Edit>;

/// A fix for a problem in an Awakening save.
pub type Fix = problem::Fix<Edit>;

/// An edit that was refused, with the problems it would have caused.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Rejected {
  /// All problems, including those that wouldn't stop it on their own.
  problems: Vec<Problem>,
}

impl Rejected {
  /// Returns every problem, including warnings.
  #[must_use]
  pub fn problems(&self) -> &[Problem] {
    &self.problems
  }

  /// Returns the problems that stop the edit.
  pub fn blocking(&self) -> impl Iterator<Item = &Problem> {
    self.problems.iter().filter(|p| p.is_blocking())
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

impl std::error::Error for Rejected {}

impl Save {
  /// Lists what is wrong with the save.
  ///
  /// These are only warnings, because an edit that would cause anything worse is
  /// refused. Problems that were already in the save when it was opened are
  /// included, and don't stop edits.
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

  /// Returns the save as it was when it was opened.
  fn as_loaded(&self) -> Result<Self, String> {
    Self::from_parts(self.loaded_preview, self.loaded_payload.clone())
      .map_err(|err| format!("the opened save can't be read again: {err}"))
  }

  /// Checks the whole save, and returns the payload that stores it.
  ///
  /// The payload is read again, so an edit that can't be stored is refused even
  /// if it breaks no rule.
  pub(crate) fn checked_payload(&self) -> Result<Vec<u8>, Rejected> {
    let mut problems = self.problems();
    if !problems.iter().any(Problem::is_blocking) {
      match self.stored_payload() {
        Ok(payload) => return Ok(payload),
        Err(detail) => {
          problems.push(rules::blocked(Rule::ReadsBack, "save", detail));
        }
      }
    }
    Err(Rejected { problems })
  }

  /// Serializes the payload, and checks that it holds every value in the save.
  fn stored_payload(&self) -> Result<Vec<u8>, String> {
    let payload = self.payload_bytes();
    let stored = Self::from_parts(self.preview, payload.clone())
      .map_err(|err| format!("it can't be opened again: {err}"))?;
    match self.first_difference(&stored) {
      Some(part) => Err(format!("{part} would not be stored correctly")),
      None => Ok(payload),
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
    (tail(self) != tail(other)).then(|| "the rest of the save".to_string())
  }
}
