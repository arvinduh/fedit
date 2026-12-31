//! The rules every edit must pass before it is accepted.
//!
//! [`Save::edit`](crate::Save::edit) runs them on a copy of the
//! save with the edit made. They look at the whole copy, so a new kind of edit
//! can't skip one. They never change anything: fixes are offered with each
//! problem.
//!
//! The limits come from public saves of acts 2 to 6 and from public guides.
//! Nothing has been compared with the game itself.

mod items;
mod social;

use fedit_save::PlayTime;
use fedit_save::problem;

use crate::campaign::Marks;
use crate::campaign::Mode;
use crate::edit::Edit;
use crate::edit::UnitEdit;
use crate::roster;
use crate::roster::UnitId;
use crate::save::Save;
use crate::stat;
use crate::stat::StatKind;
use crate::unit;

/// Highest experience a unit can have before it gains a level.
const MAX_EXP: u8 = 99;

/// A rule that every save must follow.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rule {
  /// The save reads back exactly as it was written.
  ReadsBack,
  /// The file select header says the same as the campaign.
  HeaderMatches,
  /// The play time is one the game can show.
  PlayTimeLimit,
  /// The mode only changes while every unit is at camp.
  ModeAtCamp,
  /// Units that fell in Classic mode may stay gone after leaving it.
  FallenInClassic,
  /// The shared purse holds no more than the game allows.
  MarksLimit,
  /// Edits only give a unit a class that suits its gender, and that players can
  /// have in the base game.
  ClassAllowed,
  /// The class is one the character normally has.
  ClassUsual,
  /// Stats are at least the class's own, which fedit doesn't know.
  ClassStats,
  /// The level is one the unit can reach.
  LevelLimit,
  /// The experience is below that of the next level.
  ExpLimit,
  /// The points gained in a stat are no more than anyone could use.
  StatLimit,
  /// Stats are within the class's caps, which fedit can't check.
  StatCap,
  /// A unit hasn't won more battles than it fought.
  Victories,
  /// The support points go with the support rank.
  SupportPoints,
  /// The story has reached the act that a support rank needs.
  SupportReached,
  /// A support only gets a higher rank once both characters have joined.
  SupportJoined,
  /// The forge level is one the smithy can reach.
  ForgeLimit,
  /// Edits only hand a unit a weapon that it can use, because it equips it.
  EquippedItem,
  /// A unit starts to learn the combat arts of the item it holds.
  ItemArts,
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
  for (value, edit) in save.preview().differences(save) {
    let detail = format!("the {value} differs from the campaign's");
    let problem = Problem::block(Rule::HeaderMatches, "header", detail);
    problems.push(problem.with_fix("use the campaign's", edit));
  }
  let (time, max) = (save.play_time(), PlayTime::MAX);
  if time > max {
    let detail = format!("{time} is more than the limit of {max}");
    let problem = Problem::block(Rule::PlayTimeLimit, "play time", detail);
    problems
      .push(problem.with_fix(format!("set it to {max}"), Edit::PlayTime(max)));
  }
  problems.extend(mode(save));
  problems.extend(marks(save.joint_marks()));
  for (id, unit) in save.units() {
    // Units can share a name, so the place has to be part of it.
    let name = format!("{} ({id})", unit.name());
    problems.extend(class(save, unit, id, &name));
    problems.extend(level(unit, id, &name));
    problems.extend(exp(unit, id, &name));
    problems.extend(growth(unit, id, &name));
    problems.extend(stat_caps(save, unit, id, &name));
    problems.extend(victories(unit, &name));
    problems.extend(items::held(save, unit, id, &name));
  }
  problems.extend(social::find(save));
  problems.extend(items::stored(save));
  problems.extend(items::counts(save));
  problems
}

/// Checks that the mode can change, if it did.
///
/// No public Classic save has a unit that fell, so where those are kept isn't
/// known. Any unit that isn't at camp might be one of them.
fn mode(save: &Save) -> Vec<Problem> {
  let mut problems = Vec::new();
  if save.mode() == save.opened().mode() {
    return problems;
  }
  let has_units = |group: &&roster::UnitGroup| !group.units.is_empty();
  let mut groups = save.groups.iter().filter(has_units).map(|of| of.group);
  if let Some(group) = groups.find(|&group| group != roster::Group::Camp) {
    let detail = format!("can't change while units are in {group}");
    problems.push(Problem::block(Rule::ModeAtCamp, "mode", detail));
  }
  if save.opened().mode() == Mode::Classic {
    let fallen = save.units().filter(|(_, unit)| unit.falls() > 0);
    let fallen: Vec<String> = fallen.map(|(_, unit)| unit.name()).collect();
    if !fallen.is_empty() {
      let names = fallen.join(", ");
      let detail = format!("{names} fell in Classic, and may not return");
      problems.push(Problem::warn(Rule::FallenInClassic, "mode", detail));
    }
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

/// Checks that a unit can have the class that an edit gave it.
///
/// Whatever class it was opened with is fine, because saves with downloaded
/// content have more of them.
fn class(
  save: &Save,
  unit: &unit::Unit,
  id: UnitId,
  name: &str,
) -> Vec<Problem> {
  let Some(before) = save.opened().unit(id) else {
    return Vec::new();
  };
  let Some(class) = unit.class().known() else {
    return Vec::new();
  };
  if before.class() == unit.class() {
    return Vec::new();
  }
  if let Some(why) = class.restriction() {
    let detail = format!("{class} is not a class for playable units: {why}");
    return vec![Problem::block(Rule::ClassAllowed, name, detail)];
  }
  // The class can be what tells the gender, so the one from before counts.
  let Some(gender) = before.gender() else {
    let detail = format!("fedit can't tell whether the {class} class suits it");
    return vec![Problem::block(Rule::ClassAllowed, name, detail)];
  };
  if class.gender() != Some(gender) {
    let detail = format!("the {class} class doesn't match their gender");
    let problem = Problem::block(Rule::ClassAllowed, name, detail);
    return vec![match class.for_gender(gender) {
      Some(right) => problem.with_fix(
        format!("use the {gender} {right}"),
        Edit::Unit(id, UnitEdit::Class(right)),
      ),
      None => problem,
    }];
  }
  let mut problems = Vec::new();
  // For some, the usual class is just the one they had.
  if !before.is_usual_class(class) {
    let detail = format!("doesn't normally have the {class} class");
    problems.push(Problem::warn(Rule::ClassUsual, name, detail));
  }
  let detail = format!(
    "stats below the {class} class's own stay as they are, because fedit \
     doesn't know those"
  );
  problems.push(Problem::warn(Rule::ClassStats, name, detail));
  problems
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

/// Checks how many points a unit gained in each stat.
fn growth(unit: &unit::Unit, id: UnitId, name: &str) -> Vec<Problem> {
  let (gained, max) = (unit.gained_stats(), stat::MAX_GROWTH);
  let too_high = StatKind::ALL.into_iter().filter_map(|stat| {
    let points = gained.get(stat);
    (i16::from(points) > i16::from(max)).then(|| {
      let detail =
        format!("{points} points in {stat} are more than the limit of {max}");
      let edit = Edit::Unit(id, UnitEdit::Growth(stat, max));
      let problem = Problem::block(Rule::StatLimit, name, detail);
      problem.with_fix(format!("make it {max}"), edit)
    })
  });
  too_high.collect()
}

/// Warns if an edit raised stats, whose caps can't be checked.
fn stat_caps(
  save: &Save,
  unit: &unit::Unit,
  id: UnitId,
  name: &str,
) -> Option<Problem> {
  let before = save.opened().unit(id)?.gained_stats();
  let now = unit.gained_stats();
  let raised = StatKind::ALL.into_iter();
  let raised = raised.filter(|&stat| now.get(stat) > before.get(stat));
  let raised: Vec<String> = raised.map(|stat| stat.to_string()).collect();
  (!raised.is_empty()).then(|| {
    let raised = raised.join(", ");
    let detail =
      format!("{raised} may now be above the cap, which fedit can't check");
    Problem::warn(Rule::StatCap, name, detail)
  })
}

/// Warns if a unit won more battles than it fought.
fn victories(unit: &unit::Unit, name: &str) -> Option<Problem> {
  let (battles, victories) = (unit.battles(), unit.victories());
  (victories > battles).then(|| {
    let detail = format!("won {victories} battles, but only fought {battles}");
    Problem::warn(Rule::Victories, name, detail)
  })
}
