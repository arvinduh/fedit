//! The rules every edit must pass before it is accepted.
//!
//! [`Save::edit`](crate::Save::edit) runs them on a copy of the
//! save with the edit made. They look at the whole copy, so a new kind of edit
//! can't skip one. They never change anything: fixes are offered with each
//! problem.
//!
//! The limits come from public saves of all three stories and from public
//! guides. Nothing has been compared with the game itself.

use std::collections;

use fedit_save::problem;

use crate::campaign;
use crate::campaign::Difficulty;
use crate::campaign::Mode;
use crate::character::Character;
use crate::class::Class;
use crate::convoy;
use crate::convoy::ConvoyItem;
use crate::edit::ConvoyEdit;
use crate::edit::Edit;
use crate::edit::UnitEdit;
use crate::held::HeldItem;
use crate::item::Item;
use crate::item::Restriction;
use crate::roster::Group;
use crate::roster::UnitId;
use crate::save::Save;
use crate::skill::SkillId;
use crate::unit::Origin;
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
  /// The class suits the unit's gender and is one that players can have.
  ClassAllowed,
  /// The class is one the character normally has.
  ClassUsual,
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
  /// The unit can use the weapon it has equipped.
  EquippedItem,
  /// Only units with the army carry items.
  ItemsWithArmy,
  /// Items that belong to the story are neither given out nor taken away.
  StoryItem,
  /// Edits don't give out items that players can't have.
  RestrictedItem,
  /// Edits don't give out items that fedit doesn't know.
  KnownId,
  /// A stack in the convoy has no more items than the game allows.
  StackLimit,
  /// The convoy has no more items than the game allows.
  ConvoyLimit,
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
pub(crate) fn find(save: &Save) -> Vec<Problem> {
  let mut problems = Vec::new();
  problems.extend(campaign(save));
  for (id, unit) in save.units() {
    // Units can share a name, so the place has to be part of it.
    let name = format!("{} ({id})", unit.name());
    problems.extend(class(save, unit, id, &name));
    problems.extend(level(unit, id, &name));
    problems.extend(exp(unit, id, &name));
    problems.extend(skills(unit, id, &name));
    problems.extend(equipped_item(unit, id, &name));
    problems.extend(forge_levels(unit, id, &name));
    problems.extend(items_away(unit, id, &name));
  }
  problems.extend(stacks(save));
  problems.extend(convoy_total(save));
  problems.extend(item_counts(save));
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
fn campaign(save: &Save) -> Vec<Problem> {
  let mut problems = Vec::new();
  for (value, edit) in save.preview().differences(save) {
    let detail = format!("the {value} differs from the campaign's");
    let problem = Problem::block(Rule::HeaderMatches, "header", detail);
    problems.push(match edit {
      Some(edit) => problem.with_fix("use the campaign's", edit),
      None => problem,
    });
  }
  let (gold, max) = (save.gold(), campaign::MAX_GOLD);
  if gold > max {
    let detail = format!("{gold} is more than the limit of {max}");
    let problem = Problem::block(Rule::GoldLimit, "gold", detail);
    problems
      .push(problem.with_fix(format!("set it to {max}"), Edit::Gold(max)));
  }
  let (mode, difficulty) = (save.mode(), save.difficulty());
  if mode == Mode::Phoenix && difficulty != Difficulty::Normal {
    // There is no fix, because either one would undo what was asked for.
    let detail =
      format!("Phoenix is only for Normal difficulty, not {difficulty}");
    problems.push(Problem::block(Rule::PhoenixOnNormal, "mode", detail));
  }
  let count = save.group(Group::Fallen).len();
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

/// Checks that a unit can have its class.
fn class(save: &Save, unit: &Unit, id: UnitId, name: &str) -> Option<Problem> {
  let class = unit.class().known()?;
  if class.is_enemy_only() {
    let detail = format!("{class} is not a class for playable units");
    return Some(Problem::block(Rule::ClassAllowed, name, detail));
  }
  // The class can be what tells the gender, so the one from before counts.
  let gender = save.opened().unit(id)?.gender()?;
  if class.gender() != Some(gender) {
    let detail = format!("the {class} class doesn't match their gender");
    let Some(right) = class.for_gender(gender) else {
      return Some(Problem::block(Rule::ClassAllowed, name, detail));
    };
    return Some(unit_problem(
      Rule::ClassAllowed,
      (id, name),
      detail,
      format!("use the {gender} {right}"),
      UnitEdit::Class(right),
    ));
  }
  (!is_usual(class, unit)).then(|| {
    let detail = format!("doesn't normally have the {class} class");
    Problem::warn(Rule::ClassUsual, name, detail)
  })
}

/// Returns whether a unit can have a class through normal play.
///
/// Only covers the classes that nobody can get from a friend or partner.
/// Children can inherit most of them. A character without a known name always
/// passes.
///
/// See <https://serenesforest.net/fire-emblem-fates/hoshidan-classes/class-changing/>.
fn is_usual(class: Class, unit: &Unit) -> bool {
  let Some(character) = unit.character().known() else {
    return true;
  };
  let is_child = matches!(unit.origin(), Origin::Child(_));
  match class {
    Class::Songstress => character == Character::Azura,
    Class::NohrPrince
    | Class::NohrPrincess
    | Class::NohrNobleMale
    | Class::NohrNobleFemale
    | Class::HoshidoNobleMale
    | Class::HoshidoNobleFemale => {
      let corrin = [Character::CorrinMale, Character::CorrinFemale];
      is_child || corrin.contains(&character)
    }
    Class::KitsuneMale
    | Class::KitsuneFemale
    | Class::NineTailsMale
    | Class::NineTailsFemale => is_child || character == Character::Kaden,
    Class::WolfskinMale
    | Class::WolfskinFemale
    | Class::WolfssegnerMale
    | Class::WolfssegnerFemale => is_child || character == Character::Keaton,
    Class::VillagerMale | Class::VillagerFemale => {
      is_child || character == Character::Mozu
    }
    _ => true,
  }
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

/// Checks that a unit's class can use what it has equipped.
fn equipped_item(unit: &Unit, id: UnitId, name: &str) -> Option<Problem> {
  let class = unit.class().known()?;
  let equipped = unit.inventory().into_iter().flatten();
  let mut equipped = equipped.filter(HeldItem::is_equipped);
  let unusable = equipped.find(|held| {
    let kind = held.item().known().and_then(Item::weapon_kind);
    !kind.is_some_and(|kind| class.can_use(kind))
  })?;
  Some(unit_problem(
    Rule::EquippedItem,
    (id, name),
    format!("{class} can't use {}, which is equipped", unusable.item()),
    "unequip it",
    UnitEdit::Unequip,
  ))
}

/// Checks how far a unit's weapons are forged.
fn forge_levels(unit: &Unit, id: UnitId, name: &str) -> Vec<Problem> {
  let slots = unit.inventory().into_iter().enumerate();
  let problems = slots.filter_map(|(slot, carried)| {
    let (detail, level) = forge_level(carried?)?;
    Some(unit_problem(
      Rule::ForgeLimit,
      (id, name),
      detail,
      format!("make it +{level}"),
      UnitEdit::Forge { slot, level },
    ))
  });
  problems.collect()
}

/// Checks how far one weapon is forged.
///
/// Returns what is wrong, and the closest level it can have.
fn forge_level(held: HeldItem) -> Option<(String, u8)> {
  let limit = held.forge_limit()?;
  let (weapon, level) = (held.item(), held.forge_or_uses());
  if level <= limit {
    return None;
  }
  let detail = if limit == 0 {
    format!("{weapon} +{level} can't exist, because it can't be forged")
  } else {
    format!("{weapon} +{level} is forged past the limit of +{limit}")
  };
  Some((detail, limit))
}

/// Checks that a unit outside the army carries nothing.
fn items_away(unit: &Unit, id: UnitId, name: &str) -> Vec<Problem> {
  if id.group.is_with_army() {
    return Vec::new();
  }
  // There is no fix, because it would undo what was asked for.
  let items = unit.inventory().into_iter().flatten();
  let problems = items.map(|held| {
    let item = held.item();
    let detail =
      format!("it can't carry {item}, because it isn't with the army");
    Problem::block(Rule::ItemsWithArmy, name, detail)
  });
  problems.collect()
}

/// Checks each stack in the convoy.
fn stacks(save: &Save) -> Vec<Problem> {
  let mut problems = Vec::new();
  for (entry, stack) in save.convoy().iter().enumerate() {
    let (item, held) = (stack.item(), stack.held());
    // Entries move when others are removed, so their place can't be part of it.
    let name = match (held.forge_limit(), held.forge_or_uses()) {
      (None, _) | (_, 0) => format!("{item} (Convoy)"),
      (_, level) => format!("{item} +{level} (Convoy)"),
    };
    if let Some((detail, level)) = forge_level(held) {
      let edit = Edit::Convoy(ConvoyEdit::Forge { entry, level });
      let problem = Problem::block(Rule::ForgeLimit, &name, detail);
      problems.push(problem.with_fix(format!("make it +{level}"), edit));
    }
    let (quantity, max) = (stack.quantity(), convoy::MAX_QUANTITY);
    if quantity > max {
      let detail = format!("{quantity} is more than a stack's limit of {max}");
      let before = save.opened().convoy().iter();
      let before = before.filter(|old| old.held() == held);
      let before = before.map(ConvoyItem::quantity).max();
      let is_worse = before.is_none_or(|before| quantity > before);
      let problem = over_limit(is_worse)(Rule::StackLimit, name, detail);
      let edit = ConvoyEdit::Quantity {
        entry,
        quantity: max,
      };
      problems
        .push(problem.with_fix(format!("keep {max}"), Edit::Convoy(edit)));
    }
  }
  problems
}

/// Checks how many items the convoy has altogether.
fn convoy_total(save: &Save) -> Option<Problem> {
  let total = |save: &Save| -> u32 {
    let stacks = save.convoy().iter();
    stacks.map(|stack| u32::from(stack.quantity())).sum()
  };
  let (count, max) = (total(save), convoy::MAX_ITEMS);
  if count <= max {
    return None;
  }
  // There is no fix, because any of the items could be the ones to remove.
  let detail = format!("{count} items are more than the limit of {max}");
  let is_worse = count > total(save.opened());
  Some(over_limit(is_worse)(
    Rule::ConvoyLimit,
    "convoy".into(),
    detail,
  ))
}

/// Returns how to describe a number of items over a limit.
///
/// If there were already as many when the save was opened, removing some is an
/// improvement, so that isn't refused.
const fn over_limit(is_worse: bool) -> fn(Rule, String, String) -> Problem {
  if is_worse {
    Problem::block
  } else {
    Problem::warn
  }
}

/// Checks that edits only add or remove items they can.
fn item_counts(save: &Save) -> Vec<Problem> {
  let count = |save: &Save| {
    let mut counts = collections::BTreeMap::new();
    for (held, count) in save.items() {
      *counts.entry(held.item()).or_insert(0) += count;
    }
    counts
  };
  let (before, after) = (count(save.opened()), count(save));
  let items: collections::BTreeSet<_> =
    before.keys().chain(after.keys()).collect();
  let problems = items.into_iter().filter_map(|item| {
    let [before, after] =
      [&before, &after].map(|of| of.get(item).copied().unwrap_or(0));
    let (rule, why) = match item.known().map(Item::restriction) {
      Some(None) => return None,
      Some(Some(why)) => {
        let rule = match why {
          Restriction::Story => Rule::StoryItem,
          Restriction::Enemy | Restriction::Unseen => Rule::RestrictedItem,
        };
        (rule, why.to_string())
      }
      None => (Rule::KnownId, "fedit doesn't know it".to_string()),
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
