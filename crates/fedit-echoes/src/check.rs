//! The rules every edit must pass before it is accepted.
//!
//! [`Save::edit`](crate::Save::edit) runs them on a copy of the
//! save with the edit made. They look at the whole copy, so a new kind of edit
//! can't skip one. They never change anything: fixes are offered with each
//! problem.
//!
//! The limits come from public saves of acts 2 to 6 and from public guides.
//! Nothing has been compared with the game itself.

use std::collections;

use fedit_save::problem;

use crate::campaign::Marks;
use crate::edit::Edit;
use crate::edit::UnitEdit;
use crate::item::Item;
use crate::item::Restriction;
use crate::roster::UnitId;
use crate::save::Save;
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
  /// Items that belong to the story are neither given out nor taken away.
  StoryItem,
  /// Edits don't give out items that aren't part of the base game.
  RestrictedItem,
  /// Edits don't give out items that fedit doesn't know.
  KnownId,
  /// Edits don't make more items with a custom name.
  NamedItem,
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
pub(crate) fn find(save: &Save) -> Vec<Problem> {
  let mut problems = Vec::new();
  if !save.preview().matches(save.difficulty()) {
    let detail = "the difficulty differs from the campaign's";
    let problem = Problem::block(Rule::HeaderMatches, "header", detail);
    let edit = Edit::Difficulty(save.difficulty());
    problems.push(problem.with_fix("use the campaign's", edit));
  }
  problems.extend(marks(save.joint_marks()));
  for (id, unit) in save.units() {
    // Units can share a name, so the place has to be part of it.
    let name = format!("{} ({id})", unit.name());
    problems.extend(level(unit, id, &name));
    problems.extend(exp(unit, id, &name));
  }
  problems.extend(item_counts(save));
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

/// Checks that edits only add or remove items they can.
fn item_counts(save: &Save) -> Vec<Problem> {
  let count = |save: &Save| {
    let mut counts = collections::BTreeMap::new();
    for held in save.items() {
      let name = held.name_number();
      *counts.entry((held.item(), name)).or_insert(0_u32) += 1;
    }
    counts
  };
  let (before, after) = (count(save.opened()), count(save));
  let items: collections::BTreeSet<_> =
    before.keys().chain(after.keys()).collect();
  let problems = items.into_iter().filter_map(|kind| {
    let [before, after] =
      [&before, &after].map(|of| of.get(kind).copied().unwrap_or(0));
    let (item, name) = kind;
    let (rule, why) = match item.known().map(Item::restriction) {
      Some(Some(why)) => {
        let rule = match why {
          Restriction::Story => Rule::StoryItem,
          Restriction::Extra => Rule::RestrictedItem,
        };
        (rule, why.to_string())
      }
      None => (Rule::KnownId, "fedit doesn't know it".to_string()),
      // The names are in a block of their own, and each is for one item. So an
      // item from another save could get any of them.
      Some(None) if name.is_some() => {
        let why = "its custom name belongs to one that already exists";
        (Rule::NamedItem, why.to_string())
      }
      Some(None) => return None,
    };
    let what = if after > before {
      "given out"
    } else if after < before && rule == Rule::StoryItem {
      "taken away"
    } else {
      return None;
    };
    let detail = format!("it can't be {what}, because {why}");
    Some(Problem::block(rule, item.to_string(), detail))
  });
  problems.collect()
}
