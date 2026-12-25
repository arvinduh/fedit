//! The rules every edit must pass before it is accepted.
//!
//! [`Save::apply`] runs them on a copy of the save with the edit made. They look
//! at the whole copy, so a new kind of edit can't skip one. They never change
//! anything: fixes are offered with each problem.

use fedit_save::problem;

use crate::save::Edit;
use crate::save::Save;
use crate::save::blocks;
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
pub type Rejected = problem::Rejected<Rule, Edit>;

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
    Err(Rejected::new(problems))
  }

  /// Serializes the payload, and checks that it holds every value in the save.
  fn stored_payload(&self) -> Result<Vec<u8>, String> {
    let payload = self
      .payload_bytes()
      .map_err(|err| format!("it can't be stored: {err}"))?;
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
    let tags = |save: &Self| {
      let tags = save.blocks.blocks().map(|block| block.tag());
      tags.collect::<Vec<_>>()
    };
    if tags(self) != tags(other) {
      return Some("the list of blocks".to_string());
    }
    let changed = self.blocks.blocks().find(|block| {
      let tag = block.tag();
      !blocks::REBUILT.contains(&tag) && other.blocks.get(tag) != Some(*block)
    });
    if let Some(block) = changed {
      return Some(format!("block {}", block.tag()));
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
    None
  }
}
