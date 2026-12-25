//! The rules every edit must pass before it is accepted.
//!
//! [`ChapterSave::apply`](crate::ChapterSave::apply) runs them on a copy of the
//! save with the edit made. They look at the whole copy, so a new kind of edit
//! can't skip one. They never change anything: fixes are offered with each
//! problem.
//!
//! The limits come from public saves of acts 2 to 6 and from public guides.
//! Nothing has been compared with the game itself.

use fedit_save::problem;

use crate::campaign::Marks;
use crate::edit::Edit;
use crate::edit::UnitEdit;
use crate::roster::UnitId;
use crate::save::ChapterSave;
use crate::unit;

/// Highest experience a unit can have before it gains a level.
const MAX_EXP: u8 = 99;

/// A rule that every save must follow.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rule {
  /// The save reads back exactly as it was written.
  ReadsBack,
  /// The file select header has the campaign's difficulty.
  HeaderMatches,
  /// The shared purse holds no more than the game allows.
  MarksLimit,
  /// The level is one the unit can reach.
  LevelLimit,
  /// The experience is below that of the next level.
  ExpLimit,
}

/// A problem in an Echoes save.
pub type Problem = problem::Problem<Rule, Edit>;

/// A fix for a problem in an Echoes save.
pub type Fix = problem::Fix<Edit>;

/// An edit that was refused, with the problems it would have caused.
pub type Rejected = problem::Rejected<Rule, Edit>;

/// Finds everything wrong with a save.
///
/// Telling new problems from those it was opened with is up to the caller.
pub(crate) fn find(save: &ChapterSave) -> Vec<Problem> {
  let mut problems = Vec::new();
  let campaign = save.campaign();
  if !save.preview().matches(campaign) {
    let detail = "the difficulty differs from the campaign's";
    let problem = Problem::block(Rule::HeaderMatches, "header", detail);
    let edit = Edit::Difficulty(campaign.difficulty());
    problems.push(problem.with_fix("use the campaign's", edit));
  }
  problems.extend(marks(campaign.joint_marks()));
  for (index, unit) in save.units().enumerate() {
    let id = UnitId(index);
    // Units can share a name, so the place has to be part of it.
    let name = format!("{} (unit {index})", unit.character());
    problems.extend(level(unit, id, &name));
    problems.extend(exp(unit, id, &name));
  }
  problems
}

/// Checks how much money is in the shared purse.
fn marks(marks: Marks) -> Option<Problem> {
  let max = Marks::MAX;
  let kept = Marks {
    gold: marks.gold.min(max.gold),
    silver: marks.silver.min(max.silver),
  };
  if kept == marks {
    return None;
  }
  let detail = format!("{marks} is more than the limit of {max}");
  let problem = Problem::block(Rule::MarksLimit, "shared purse", detail);
  Some(problem.with_fix(format!("make it {kept}"), Edit::JointMarks(kept)))
}

/// Checks a unit's level.
fn level(unit: &unit::Unit, id: UnitId, name: &str) -> Option<Problem> {
  let level = unit.level();
  let target = level.clamp(1, unit::MAX_LEVEL);
  if level == target {
    return None;
  }
  let detail =
    format!("level {level} is not between 1 and {}", unit::MAX_LEVEL);
  let edit = Edit::Unit(id, UnitEdit::Level(target));
  let problem = Problem::block(Rule::LevelLimit, name, detail);
  Some(problem.with_fix(format!("set the level to {target}"), edit))
}

/// Checks a unit's experience.
fn exp(unit: &unit::Unit, id: UnitId, name: &str) -> Option<Problem> {
  let exp = unit.exp();
  if exp <= MAX_EXP {
    return None;
  }
  let detail = format!("{exp} EXP is more than the limit of {MAX_EXP}");
  let edit = Edit::Unit(id, UnitEdit::Exp(MAX_EXP));
  let problem = Problem::block(Rule::ExpLimit, name, detail);
  Some(problem.with_fix(format!("set the EXP to {MAX_EXP}"), edit))
}
