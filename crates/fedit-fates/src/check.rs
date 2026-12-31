//! The rules every edit must pass before it is accepted.
//!
//! [`Save::edit`](crate::Save::edit) runs them on a copy of the
//! save with the edit made. They look at the whole copy, so a new kind of edit
//! can't skip one. They never change anything: fixes are offered with each
//! problem.
//!
//! The limits come from public saves of all three stories and from public
//! guides. Nothing has been compared with the game itself.

mod avatar;
mod social;

use std::collections;

use fedit_save::PlayTime;
use fedit_save::problem;

use crate::campaign;
use crate::campaign::Difficulty;
use crate::campaign::Mode;
use crate::convoy;
use crate::convoy::ConvoyItem;
use crate::edit::ConvoyEdit;
use crate::edit::Edit;
use crate::edit::UnitEdit;
use crate::held::HeldItem;
use crate::item::Item;
use crate::item::Restriction;
use crate::item::WeaponKind;
use crate::roster::Group;
use crate::roster::UnitId;
use crate::save::Save;
use crate::skill::Skill;
use crate::skill::SkillId;
use crate::stat;
use crate::stat::StatKind;
use crate::unit;
use crate::unit::Unit;
use crate::weapon_name;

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
  /// The play time is one the game can show.
  PlayTimeLimit,
  /// The gold is an amount the game lets the player hold.
  GoldLimit,
  /// Phoenix mode is only for Normal difficulty.
  PhoenixOnNormal,
  /// Only Classic mode keeps fallen units.
  FallenInClassic,
  /// The game offers what is chosen for the avatar's looks and voice.
  AvatarChoice,
  /// The avatar's birthday is a day of the year.
  Birthday,
  /// The avatar has a boon and a bane, for two different stats.
  BoonAndBane,
  /// The class suits the unit's gender and is one that players can have.
  ClassAllowed,
  /// The class is one the character normally has.
  ClassUsual,
  /// The level is one the unit can reach.
  LevelLimit,
  /// The experience is below that of the next level, and 0 at the level limit.
  ExpLimit,
  /// The points gained in a stat are no more than any class could use.
  StatLimit,
  /// Stats are within the class's caps, which fedit can't check.
  StatCap,
  /// Weapon experience is between that of rank E and that of rank S.
  WeaponRank,
  /// A unit got no more movement from Boots than it can.
  BootsLimit,
  /// A unit hasn't won more battles than it fought.
  Victories,
  /// Edits only teach skills that playable units can learn.
  SkillAllowed,
  /// Both units of a pair hold the same support points.
  SupportMatches,
  /// Parents, children and siblings have no support of the usual kind.
  SupportFamily,
  /// A character is married to one other at most.
  OneSpouse,
  /// A unit has rank A+ only with a friend of rank A.
  APlusPartner,
  /// The parents of a child in the save are married.
  ParentsMarried,
  /// An unlocked paralogue is one the story has reached.
  ParalogueReached,
  /// A paralogue that the story has reached is unlocked.
  ParalogueOpen,
  /// No edit completes a paralogue, or undoes that.
  ParalogueCompleted,
  /// Equipped skills have been learned.
  SkillLearned,
  /// No skill is equipped twice.
  SkillOnce,
  /// Empty skill slots come after the filled ones.
  SkillGap,
  /// The forge level is one the smithy can reach.
  ForgeLimit,
  /// An item has no more uses left than a new one, and at least one.
  UsesLimit,
  /// A custom name is one the game could have stored, and is on a forged weapon.
  WeaponName,
  /// The save has no more custom names than the game is known to store.
  WeaponNameCount,
  /// The unit can use the weapon it has equipped, and only has one equipped.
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
    // Units can share a name, so the place has to be part of it. The name is the
    // one it was opened with, or a renamed avatar's old problems would be new.
    let named = save.opened().unit(id).unwrap_or(unit);
    let name = format!("{} ({id})", named.name());
    problems.extend(class(save, unit, id, &name));
    problems.extend(level(unit, id, &name));
    problems.extend(exp(unit, id, &name));
    problems.extend(growth(unit, id, &name));
    problems.extend(stat_caps(save, unit, id, &name));
    problems.extend(weapon_exp(unit, id, &name));
    problems.extend(boots(unit, id, &name));
    problems.extend(victories(unit, &name));
    problems.extend(taught(save, unit, id, &name));
    problems.extend(skills(unit, id, &name));
    problems.extend(equipped_item(save, unit, id, &name));
    problems.extend(item_states(save, unit, id, &name));
    problems.extend(items_away(unit, id, &name));
  }
  problems.extend(avatar::find(save));
  problems.extend(social::find(save));
  problems.extend(stacks(save));
  problems.extend(convoy_total(save));
  problems.extend(name_count(save));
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
  let (time, max) = (save.play_time(), PlayTime::MAX);
  if time > max {
    let detail = format!("{time} is more than the limit of {max}");
    let problem = Problem::block(Rule::PlayTimeLimit, "play time", detail);
    problems
      .push(problem.with_fix(format!("set it to {max}"), Edit::PlayTime(max)));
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
  (!unit.is_usual_class(class)).then(|| {
    let detail = format!("doesn't normally have the {class} class");
    Problem::warn(Rule::ClassUsual, name, detail)
  })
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

/// Checks how many points a unit gained in each stat.
fn growth(unit: &Unit, id: UnitId, name: &str) -> Vec<Problem> {
  let (gained, max) = (unit.gained_stats(), stat::MAX_GROWTH);
  let too_high = StatKind::ALL.into_iter().filter_map(|stat| {
    let points = gained.get(stat);
    (i16::from(points) > i16::from(max)).then(|| {
      unit_problem(
        Rule::StatLimit,
        (id, name),
        format!("{points} points in {stat} are more than the limit of {max}"),
        format!("make it {max}"),
        UnitEdit::Growth(stat, max),
      )
    })
  });
  too_high.collect()
}

/// Warns if an edit raised stats, whose caps can't be checked.
fn stat_caps(
  save: &Save,
  unit: &Unit,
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

/// Checks a unit's experience with each kind of weapon.
fn weapon_exp(unit: &Unit, id: UnitId, name: &str) -> Vec<Problem> {
  let all = unit.weapon_exp();
  // The last kind shares its experience with the one before it.
  let kinds = WeaponKind::ALL.into_iter();
  let kinds = kinds.filter(|kind| *kind != WeaponKind::Beaststone);
  let (min, max) = (unit::MIN_WEAPON_EXP, unit::MAX_WEAPON_EXP);
  let wrong = kinds.filter_map(|kind| {
    let exp = all.get(kind);
    let target = exp.clamp(min, max);
    (exp != target).then(|| {
      unit_problem(
        Rule::WeaponRank,
        (id, name),
        format!("{exp} {kind} experience is not between {min} and {max}"),
        format!("set it to {target}"),
        UnitEdit::WeaponExp(kind, target),
      )
    })
  });
  wrong.collect()
}

/// Checks how much movement a unit got from Boots.
fn boots(unit: &Unit, id: UnitId, name: &str) -> Option<Problem> {
  let (bonus, max) = (unit.boots(), unit::MAX_BOOTS);
  (bonus > max).then(|| {
    unit_problem(
      Rule::BootsLimit,
      (id, name),
      format!("{bonus} extra movement is more than the limit of {max}"),
      format!("set it to {max}"),
      UnitEdit::Boots(max),
    )
  })
}

/// Warns if a unit won more battles than it fought.
fn victories(unit: &Unit, name: &str) -> Option<Problem> {
  let (battles, victories) = (unit.battles(), unit.victories());
  (victories > battles).then(|| {
    let detail = format!("won {victories} battles, but only fought {battles}");
    Problem::warn(Rule::Victories, name, detail)
  })
}

/// Checks that edits only teach skills that playable units can learn.
fn taught(save: &Save, unit: &Unit, id: UnitId, name: &str) -> Vec<Problem> {
  let before = save.opened().unit(id);
  let before: Vec<SkillId> =
    before.into_iter().flat_map(Unit::learned_skills).collect();
  let new = unit
    .learned_skills()
    .filter(|skill| !before.contains(skill));
  let refused = new.filter_map(|skill| {
    let detail = match skill.known().map(Skill::can_be_taught) {
      Some(true) => return None,
      Some(false) => format!("{skill} is not a skill for playable units"),
      None => format!("fedit doesn't know skill {skill}"),
    };
    Some(unit_problem(
      Rule::SkillAllowed,
      (id, name),
      detail,
      "don't teach it",
      UnitEdit::Forget(skill),
    ))
  });
  refused.collect()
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

/// Returns the items that a unit has equipped.
fn equipped(unit: &Unit) -> impl Iterator<Item = HeldItem> {
  let items = unit.inventory().into_iter().flatten();
  items.filter(HeldItem::is_equipped)
}

/// Checks what a unit has equipped.
fn equipped_item(
  save: &Save,
  unit: &Unit,
  id: UnitId,
  name: &str,
) -> Option<Problem> {
  let class = unit.class().known()?;
  let refused = |detail| {
    let edit = UnitEdit::Equip(None);
    unit_problem(Rule::EquippedItem, (id, name), detail, "unequip it", edit)
  };
  for held in equipped(unit) {
    let (item, kind) = (held.item(), held.item().known());
    match kind.and_then(Item::weapon_kind) {
      Some(WeaponKind::Staff) => {
        return Some(refused(format!(
          "{item} is a staff, which isn't equipped"
        )));
      }
      Some(kind) if class.can_use(kind) => {}
      _ => {
        let detail = format!("{class} can't use {item}, which is equipped");
        return Some(refused(detail));
      }
    }
  }
  let mut held = equipped(unit);
  let first = held.next()?.item();
  if held.next().is_some() {
    let detail = "more than one item is equipped".to_string();
    return Some(refused(detail));
  }
  let before = save.opened().unit(id)?;
  let is_new = !equipped(before).any(|held| held.item() == first);
  is_new.then(|| {
    let detail = format!(
      "{first} is equipped now, and fedit can't check whether their weapon \
       rank is high enough"
    );
    Problem::warn(Rule::EquippedItem, name, detail)
  })
}

/// Checks the forge level, uses and custom name of each item a unit carries.
fn item_states(
  save: &Save,
  unit: &Unit,
  id: UnitId,
  name: &str,
) -> Vec<Problem> {
  let mut problems = Vec::new();
  let slots = unit.inventory().into_iter().enumerate();
  let carried = slots.filter_map(|(slot, held)| Some((slot, held?)));
  for (slot, held) in carried {
    let refused = |rule, detail, fix, edit| {
      unit_problem(rule, (id, name), detail, fix, edit).with_items(1)
    };
    problems.extend(forge_level(held).map(|(detail, level)| {
      let edit = UnitEdit::Forge { slot, level };
      refused(Rule::ForgeLimit, detail, format!("make it +{level}"), edit)
    }));
    problems.extend(uses(held).map(|(detail, uses)| {
      let edit = UnitEdit::Uses { slot, uses };
      refused(Rule::UsesLimit, detail, format!("make it {uses}"), edit)
    }));
    problems.extend(weapon_name(save, held).map(|(detail, fix, name)| {
      let edit = UnitEdit::WeaponName { slot, name };
      refused(Rule::WeaponName, detail, fix, edit)
    }));
  }
  problems
}

/// Checks how many uses one item has left.
///
/// Returns what is wrong, and the closest number it can have.
fn uses(held: HeldItem) -> Option<(String, u8)> {
  let (max, uses) = (held.full_uses()?, held.forge_or_uses());
  let target = uses.clamp(1, max);
  let item = held.item();
  (uses != target).then(|| {
    let detail = format!("{uses} uses of {item} are not between 1 and {max}");
    (detail, target)
  })
}

/// Checks the custom name of one item.
///
/// Returns what is wrong, a fix, and the name that the fix gives it.
fn weapon_name(
  save: &Save,
  held: HeldItem,
) -> Option<(String, String, Option<String>)> {
  let name = save.weapon_name(held.name_id()?)?;
  let item = held.item();
  if held.forge_limit().is_some() && held.forge_or_uses() == 0 {
    let detail = format!("{item} has a custom name, but isn't forged");
    return Some((detail, "take the name off".to_string(), None));
  }
  // The game stores two bytes for each character.
  let is_storable =
    |character: &char| !character.is_control() && character.len_utf16() == 1;
  let kept = name.chars().filter(is_storable);
  let kept: String = kept.take(weapon_name::MAX_NAME_LEN).collect();
  let kept = kept.trim().to_string();
  if kept == name && !name.is_empty() {
    return None;
  }
  let max = weapon_name::MAX_NAME_LEN;
  let detail = format!(
    "the custom name of {item} isn't 1 to {max} characters that the game can \
     store"
  );
  if kept.is_empty() {
    return Some((detail, "take the name off".to_string(), None));
  }
  Some((detail, format!("call it \"{kept}\""), Some(kept)))
}

/// Warns if there are more custom names than in any known save.
fn name_count(save: &Save) -> Option<Problem> {
  let (count, most) = (save.weapon_names().len(), weapon_name::MOST_NAMES);
  (count > most).then(|| {
    let detail = format!(
      "{count} are more than the {most} in any known save, so the game may \
       not have room for them"
    );
    Problem::warn(Rule::WeaponNameCount, "custom names", detail)
  })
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
    let refused = |rule, detail: String, fix: String, edit| {
      let problem = Problem::block(rule, &name, detail);
      let problem = problem.with_items(stack.quantity().into());
      problem.with_fix(fix, Edit::Convoy(edit))
    };
    problems.extend(forge_level(held).map(|(detail, level)| {
      let edit = ConvoyEdit::Forge { entry, level };
      refused(Rule::ForgeLimit, detail, format!("make it +{level}"), edit)
    }));
    problems.extend(uses(held).map(|(detail, uses)| {
      let edit = ConvoyEdit::Uses { entry, uses };
      refused(Rule::UsesLimit, detail, format!("make it {uses}"), edit)
    }));
    problems.extend(weapon_name(save, held).map(|(detail, fix, name)| {
      let edit = ConvoyEdit::WeaponName { entry, name };
      refused(Rule::WeaponName, detail, fix, edit)
    }));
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
