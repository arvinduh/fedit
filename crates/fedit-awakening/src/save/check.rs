//! The rules every edit must pass before it is accepted.
//!
//! [`Save::edit`] runs them on a copy of the save with the edit made. They look
//! at the whole copy, so a new kind of edit can't skip one. They never change
//! anything: fixes are offered with each problem.

use fedit_save::problem;

use crate::save::Edit;
use crate::save::Save;
use crate::save::roster;
use crate::save::roster::UnitId;

mod rules;
mod supports;

/// A rule that every save must follow.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rule {
  /// The save holds an edit that fedit can't store correctly yet.
  DisabledEdit,
  /// The save reads back exactly as it was written.
  ReadsBack,
  /// The file select header says the same as the campaign.
  HeaderMatches,
  /// The gold is an amount the game lets the player hold.
  GoldLimit,
  /// The renown is an amount the game counts to.
  RenownLimit,
  /// The play time is one the game can show.
  PlayTimeLimit,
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
  /// The experience is below that of the next level.
  ExpLimit,
  /// The bonus from Boots doesn't take movement past its limit.
  BootsLimit,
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
  /// Empty skill slots come after the filled ones.
  SkillGap,
  /// Forged items refer to a weapon in the forge table.
  ForgeExists,
  /// The forge table's entries are valid.
  ForgeTable,
}

/// A problem in an Awakening save.
pub type Problem = problem::Problem<Rule, Edit>;

/// A fix for a problem in an Awakening save.
pub type Fix = problem::Fix<Edit>;

/// An edit that was refused, with the problems it would have caused.
pub type Rejected = problem::Rejected<Rule, Edit>;

/// Lists what is wrong with a save, and which of it was there when it was
/// opened.
pub(super) fn problems(save: &Save) -> Vec<Problem> {
  let mut problems = rules::find(save);
  // A save that was just read has nothing to be compared with.
  let Some(opened) = &save.opened else {
    return problems;
  };
  let existing = rules::find(opened);
  // Data fedit doesn't know is kept as it is, so it's only a problem when an
  // edit adds it.
  problems.retain(|problem| {
    let is_old = existing.iter().any(|old| old.is_same_fault(problem));
    problem.rule != Rule::KnownId || !is_old
  });
  problem::mark_existing(&mut problems, &existing);
  let disabled = save.disabled_edits(opened).into_iter().map(|edit| {
    let detail = format!("{edit} is disabled until fedit can store it");
    Problem::block(Rule::DisabledEdit, "save", detail)
  });
  disabled.chain(problems).collect()
}

/// Writes a save, reads it again, and checks that it holds the same values.
pub(super) fn read_back(save: &Save) -> Result<(), String> {
  let container = save.container();
  let container =
    container.map_err(|err| format!("it can't be stored: {err}"))?;
  let stored = Save::read(&container);
  let stored =
    stored.map_err(|err| format!("it can't be read again: {err}"))?;
  match first_difference(save, &stored) {
    Some(part) => Err(format!("{part} would not be stored correctly")),
    None => Ok(()),
  }
}

/// Names the first part whose values differ between two saves.
fn first_difference(save: &Save, other: &Save) -> Option<String> {
  let parts = [
    ("the header", save.preview == other.preview),
    ("the campaign", save.campaign == other.campaign),
    ("the progress of a map", save.maps == other.maps),
    // The table also keeps the entry count it was opened with, which is
    // replaced when it's written.
    (
      "a forged weapon",
      save.forges.iter().eq(other.forges.iter()),
    ),
    ("the convoy", save.convoy == other.convoy),
    (
      "another block",
      save.frame.blocks().eq(other.frame.blocks()),
    ),
  ];
  if let Some((part, _)) = parts.iter().find(|(_, is_same)| !is_same) {
    return Some((*part).to_string());
  }
  roster::Group::ALL.into_iter().find_map(|group| {
    let (ours, theirs) = (save.group(group), other.group(group));
    if ours.len() != theirs.len() {
      return Some(format!("the group {group}"));
    }
    let mut pairs = ours.iter().zip(theirs);
    let index = pairs.position(|(a, b)| !a.same_values(b))?;
    let id = UnitId { group, index };
    Some(format!("{} ({id})", ours[index].name()))
  })
}
