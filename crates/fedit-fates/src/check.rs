//! The rules every edit must pass before it is accepted.
//!
//! [`ChapterSave::apply`](crate::ChapterSave::apply) runs them on a copy of the
//! save with the edit made. They look at the whole copy, so a new kind of edit
//! can't skip one. They never change anything: fixes are offered with each
//! problem.
//!
//! The limits come from public saves of all three stories and from public
//! guides. Nothing has been compared with the game itself.

use fedit_save::problem;

use crate::campaign;
use crate::campaign::Difficulty;
use crate::campaign::Mode;
use crate::edit::Edit;
use crate::edit::UnitEdit;
use crate::item;
use crate::roster::GroupKind;
use crate::roster::UnitId;
use crate::save::ChapterSave;
use crate::skill::SkillId;
use crate::unit::Unit;

/// Highest experience a unit can have before it gains a level.
const MAX_EXP: u8 = 99;

/// Level that units of any class can reach.
const SAFE_LEVEL: u8 = 20;

/// A rule that every save must follow.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rule {
  /// The save reads back exactly as it was written.
  ReadsBack,
  /// The file select header says the same as the campaign.
  HeaderMatches,
  /// The gold is an amount the game lets the player hold.
  GoldLimit,
  /// Phoenix mode is only for Normal difficulty.
  PhoenixOnNormal,
  /// Only Classic mode keeps fallen units.
  FallenInClassic,
  /// The level is one the unit can reach.
  LevelLimit,
  /// The experience is below that of the next level, and 0 at the level limit.
  ExpLimit,
  /// Equipped skills have been learned.
  SkillLearned,
  /// No skill is equipped twice.
  SkillOnce,
  /// Empty skill slots come after the filled ones.
  SkillGap,
  /// The forge level is one the smithy can reach.
  ForgeLimit,
}

/// A problem in a Fates save.
pub type Problem = problem::Problem<Rule, Edit>;

/// A fix for a problem in a Fates save.
pub type Fix = problem::Fix<Edit>;

/// An edit that was refused, with the problems it would have caused.
pub type Rejected = problem::Rejected<Rule, Edit>;

/// Finds everything wrong with a save.
///
/// Telling new problems from those it was opened with is up to the caller.
pub(crate) fn find(save: &ChapterSave) -> Vec<Problem> {
  let mut problems = Vec::new();
  problems.extend(campaign(save));
  for (index, unit) in save.units().enumerate() {
    let id = UnitId(index);
    // Units can share a name, so the place has to be part of it.
    let name = format!("{} (unit {index})", unit.name());
    problems.extend(level(unit, id, &name));
    problems.extend(exp(unit, id, &name));
    problems.extend(skills(unit, id, &name));
    problems.extend(forge_levels(unit, id, &name));
  }
  problems
}

/// Builds a problem of one unit, with an edit to that unit as its fix.
fn unit_problem(
  rule: Rule,
  (id, name): (UnitId, &str),
  detail: impl Into<String>,
  fix: impl Into<String>,
  edit: UnitEdit,
) -> Problem {
  Problem::block(rule, name, detail).with_fix(fix, Edit::Unit(id, edit))
}

/// Checks what belongs to the whole playthrough.
fn campaign(save: &ChapterSave) -> Vec<Problem> {
  let campaign = save.campaign();
  let mut problems = Vec::new();
  if let Some(value) = save.preview().difference(campaign) {
    let detail = format!("the {value} differs from the campaign's");
    problems.push(Problem::block(Rule::HeaderMatches, "header", detail));
  }
  let (gold, max) = (campaign.gold(), campaign::MAX_GOLD);
  if gold > max {
    let detail = format!("{gold} is more than the limit of {max}");
    let problem = Problem::block(Rule::GoldLimit, "gold", detail);
    problems
      .push(problem.with_fix(format!("set it to {max}"), Edit::Gold(max)));
  }
  let (mode, difficulty) = (campaign.mode(), campaign.difficulty());
  if mode == Mode::Phoenix && difficulty != Difficulty::Normal {
    // There is no fix, because either one would undo what was asked for.
    let detail =
      format!("Phoenix is only for Normal difficulty, not {difficulty}");
    problems.push(Problem::block(Rule::PhoenixOnNormal, "mode", detail));
  }
  let fallen = save.groups().iter();
  let fallen = fallen.filter(|group| group.kind() == GroupKind::Fallen);
  let count: usize = fallen.map(|group| group.units().len()).sum();
  if count > 0 && mode != Mode::Classic {
    let units = if count == 1 {
      "a unit has"
    } else {
      "units have"
    };
    let detail = format!("{units} fallen for good, which only Classic allows");
    problems.push(Problem::block(Rule::FallenInClassic, "mode", detail));
  }
  problems
}

/// Checks that a unit's class and Eternal Seals allow its level.
fn level(unit: &Unit, id: UnitId, name: &str) -> Option<Problem> {
  let (level, class) = (unit.level(), unit.class());
  let limit = unit.level_limit().unwrap_or(SAFE_LEVEL);
  let target = level.clamp(1, limit);
  if level == target {
    return None;
  }
  let detail = if level == 0 {
    "level 0 is below the lowest level".to_string()
  } else if class.known().is_some() {
    format!("level {level} is above the limit of {limit} for {class}")
  } else {
    format!("level {level} can't be checked, because class {class} is unknown")
  };
  Some(unit_problem(
    Rule::LevelLimit,
    (id, name),
    detail,
    format!("set the level to {target}"),
    UnitEdit::Level(target),
  ))
}

/// Checks that a unit has no more experience than it can.
fn exp(unit: &Unit, id: UnitId, name: &str) -> Option<Problem> {
  let (level, exp) = (unit.level(), unit.exp());
  let is_at_limit = unit.level_limit() == Some(level);
  let max = if is_at_limit { 0 } else { MAX_EXP };
  if exp <= max {
    return None;
  }
  let detail = if is_at_limit {
    format!("{exp} EXP is left at level {level}, the highest it can reach")
  } else {
    format!("{exp} EXP is more than the limit of {max}")
  };
  Some(unit_problem(
    Rule::ExpLimit,
    (id, name),
    detail,
    format!("set the EXP to {max}"),
    UnitEdit::Exp(max),
  ))
}

/// Checks a unit's equipped skills.
fn skills(unit: &Unit, id: UnitId, name: &str) -> Vec<Problem> {
  let slots = unit.equipped_skills();
  let equipped: Vec<SkillId> = slots.into_iter().flatten().collect();
  let is_wrong = |place: usize| {
    let skill = equipped[place];
    if !unit.learned_skills().any(|own| own == skill) {
      let detail = format!("{skill} is equipped but not learned");
      Some((Rule::SkillLearned, detail))
    } else if equipped[..place].contains(&skill) {
      Some((Rule::SkillOnce, format!("{skill} is equipped twice")))
    } else {
      None
    }
  };
  let places = 0..equipped.len();
  let mut wrong: Vec<_> = places.clone().filter_map(is_wrong).collect();
  let is_filled = |slot: &Option<SkillId>| slot.is_some();
  if slots
    .iter()
    .skip_while(|slot| is_filled(slot))
    .any(is_filled)
  {
    let detail = "an empty skill slot comes before a filled one".to_string();
    wrong.push((Rule::SkillGap, detail));
  }
  // One list solves everything, so the fixes can't get in each other's way.
  let kept = places.filter(|&place| is_wrong(place).is_none());
  let kept: Vec<SkillId> = kept.map(|place| equipped[place]).collect();
  let problems = wrong.into_iter().map(|(rule, detail)| {
    unit_problem(
      rule,
      (id, name),
      detail,
      "keep only learned skills, once each and without gaps",
      UnitEdit::Skills(kept.clone()),
    )
  });
  problems.collect()
}

/// Checks how far a unit's weapons are forged.
fn forge_levels(unit: &Unit, id: UnitId, name: &str) -> Vec<Problem> {
  let slots = unit.inventory().into_iter().enumerate();
  let too_high = slots.filter_map(|(slot, carried)| {
    let carried = carried?;
    let limit = carried.forge_limit()?;
    (carried.forge_or_uses() > limit).then_some((slot, carried, limit))
  });
  let problems = too_high.map(|(slot, carried, limit)| {
    let (weapon, level) = (carried.item(), carried.forge_or_uses());
    let detail = if limit == 0 {
      format!("{weapon} +{level} can't exist, because it can't be forged")
    } else {
      let max = item::MAX_FORGE_LEVEL;
      format!("{weapon} +{level} is forged past the limit of +{max}")
    };
    unit_problem(
      Rule::ForgeLimit,
      (id, name),
      detail,
      format!("make it +{limit}"),
      UnitEdit::Forge { slot, level: limit },
    )
  });
  problems.collect()
}
