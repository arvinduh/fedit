//! The rules behind [`Save::apply`](crate::save::Save::apply).
//!
//! Each function looks at a whole save on its own terms. Telling new problems
//! from those the save was opened with is up to the caller.

use fedit_save::problem;

use crate::save::Edit;
use crate::save::Save;
use crate::save::UnitEdit;
use crate::save::check::Fix;
use crate::save::check::Problem;
use crate::save::check::Rule;
use crate::save::check::UnitId;
use crate::save::check::supports;
use crate::save::convoy;
use crate::save::roster;
use crate::save::roster::Character;
use crate::save::roster::Class;
use crate::save::roster::Group;
use crate::save::roster::Skill;
use crate::save::roster::Unit;

/// Weapon experience at rank A, the highest rank.
const MAX_WEAPON_EXP: u8 = 90;

/// HP that a tonic adds for one chapter.
const TONIC_HP: u8 = 5;

/// Finds everything wrong with a save.
pub(super) fn find(save: &Save) -> Vec<Problem> {
  let mut problems = Vec::new();
  problems.extend(army(save));
  problems.extend(forge_table(save));
  problems.extend(convoy_items(save));
  problems.extend(supports::find(save));
  for group in Group::ALL {
    for (index, unit) in save.groups().group(group).iter().enumerate() {
      let id = UnitId { group, index };
      let name = unit_name(save, id);
      problems.extend(items(save, unit, id, &name));
      problems.extend(unknown_ids(unit, &name));
      problems.extend(weapon_ranks(unit, &name));
      // Enemies and allies follow rules of their own, such as extra HP on
      // higher difficulties.
      if group.is_army() {
        problems.extend(class(unit, &name));
        problems.extend(level(unit, id, &name));
        problems.extend(stats(unit, &name));
        problems.extend(current_hp(save, unit, id, &name));
        problems.extend(skills(unit, id, &name));
      }
    }
  }
  problems
}

/// Builds a problem that stops an edit.
pub(super) fn blocked(
  rule: Rule,
  subject: impl Into<String>,
  detail: impl Into<String>,
) -> Problem {
  Problem {
    severity: problem::Severity::Block,
    rule,
    subject: subject.into(),
    detail: detail.into(),
    fixes: Vec::new(),
    existing: false,
  }
}

/// Builds a problem that the person should only be told about.
pub(super) fn warning(
  rule: Rule,
  subject: impl Into<String>,
  detail: impl Into<String>,
) -> Problem {
  Problem {
    severity: problem::Severity::Warn,
    ..blocked(rule, subject, detail)
  }
}

/// Adds a change to a unit as a fix for a problem.
fn with_fix(
  mut problem: Problem,
  description: impl Into<String>,
  unit: UnitId,
  edit: UnitEdit,
) -> Problem {
  problem.fixes.push(Fix {
    description: description.into(),
    edit: Edit::Unit(unit, edit),
  });
  problem
}

/// Names a unit by character and place, since enemies share one name.
pub(super) fn unit_name(save: &Save, id: UnitId) -> String {
  let name = save
    .groups()
    .group(id.group)
    .get(id.index)
    .map_or("Unknown".into(), Unit::display_name);
  format!("{name} ({} unit {})", id.group, id.index)
}

/// Checks who is in the army.
fn army(save: &Save) -> Vec<Problem> {
  let army: Vec<Character> =
    save.groups().army().map(Unit::character).collect();
  let mut problems = Vec::new();
  if !army.contains(&Character::Chrom) {
    problems.push(blocked(Rule::StoryUnits, "army", "Chrom is missing"));
  }
  let robins = army.iter().filter(|c| c.is_robin()).count();
  if robins != 1 {
    let detail = format!("there must be one Robin, not {robins}");
    problems.push(blocked(Rule::StoryUnits, "army", detail));
  }
  let max = roster::MAX_ROSTER_CAPACITY;
  for group in Group::ALL {
    let count = save.groups().group(group).len();
    if count > max {
      let detail = format!("{count} units is more than the limit of {max}");
      problems.push(blocked(Rule::ArmySize, format!("{group} units"), detail));
    }
  }

  let robin = army.iter().find(|c| c.is_robin());
  let morgan = army.iter().find(|c| c.is_morgan());
  if let (Some(robin), Some(morgan)) = (robin, morgan)
    && robin.gender() == morgan.gender()
  {
    let detail = "must not have the same gender as Robin";
    problems.push(blocked(Rule::MorganGender, "Morgan", detail));
  }

  let mut seen = Vec::new();
  for character in save.all_units().map(Unit::character) {
    if !character.is_unique() {
      continue;
    }
    if seen.contains(&character) {
      let detail = "appears more than once";
      problems.push(blocked(Rule::UniqueCharacter, character.name(), detail));
    }
    seen.push(character);
  }
  problems
}

/// Checks each entry of the forge table.
fn forge_table(save: &Save) -> Vec<Problem> {
  let mut problems = Vec::new();
  let mut report = |subject: String, detail: String| {
    problems.push(blocked(Rule::ForgeTable, subject, detail));
  };
  let max = convoy::MAX_FORGED_COUNT;
  if save.forges.len() > max {
    let detail =
      format!("{} is more than the limit of {max}", save.forges.len());
    report("forged weapons".to_string(), detail);
  }
  for (index, forge) in save.forges.iter().enumerate() {
    let name = format!("forged weapon {} ({})", forge.position(), forge.name());
    if forge.position() >= max {
      report(name.clone(), format!("its position must be below {max}"));
    }
    let same_position =
      |other: &convoy::ForgedWeapon| other.position() == forge.position();
    if save.forges.iter().take(index).any(same_position) {
      report(name.clone(), "its position is already taken".to_string());
    }
    let base = convoy::ItemType::from_id(forge.weapon_id());
    if !base.is_forgeable() {
      report(name.clone(), format!("{base} can't be forged"));
    }
    for (stat, base, change, limit) in [
      ("might", base.might(), forge.might(), 99),
      ("hit rate", base.hit(), forge.hit(), 150),
      ("critical rate", base.crit(), forge.crit(), 100),
    ] {
      let total = i16::from(base) + i16::from(change);
      if !(0..=limit).contains(&total) {
        let detail = format!("its {stat} of {total} is outside 0 to {limit}");
        report(name.clone(), detail);
      }
    }
  }
  problems
}

/// What an item id in a save stands for.
enum ItemRef {
  /// An item of a known type, or a forged weapon made from one.
  Known(convoy::ItemType),
  /// A forged weapon that isn't in the forge table.
  MissingForge(usize),
  /// An id fedit doesn't know.
  Unknown,
}

/// Looks up an item, following forged weapons to what they were made from.
fn resolve(save: &Save, item: convoy::Item) -> ItemRef {
  let id = usize::from(item.id());
  if (save.convoy.regular_count()..save.convoy.total_count()).contains(&id) {
    let position = id - save.convoy.regular_count();
    return save
      .forges
      .get(position)
      .map_or(ItemRef::MissingForge(position), |forge| {
        ItemRef::Known(convoy::ItemType::from_id(forge.weapon_id()))
      });
  }
  match item.item_type() {
    convoy::ItemType::Unknown(_) => ItemRef::Unknown,
    known => ItemRef::Known(known),
  }
}

/// Checks that an item id stands for something.
fn item_id(save: &Save, item: convoy::Item, subject: &str) -> Option<Problem> {
  match resolve(save, item) {
    ItemRef::Known(_) => None,
    ItemRef::MissingForge(position) => {
      let detail =
        format!("holds forged weapon {position}, which doesn't exist");
      Some(blocked(Rule::ForgeExists, subject, detail))
    }
    ItemRef::Unknown => {
      let detail =
        format!("holds item {}, which fedit doesn't know", item.id());
      Some(blocked(Rule::KnownId, subject, detail))
    }
  }
}

/// Checks the items in the convoy.
fn convoy_items(save: &Save) -> Vec<Problem> {
  save
    .convoy
    .iter()
    .filter_map(|item| item_id(save, *item, "convoy"))
    .collect()
}

/// Checks the items a unit carries, and the one it has equipped.
fn items(save: &Save, unit: &Unit, id: UnitId, name: &str) -> Vec<Problem> {
  let mut problems: Vec<Problem> = unit
    .inventory()
    .iter()
    .flatten()
    .filter_map(|item| item_id(save, *item, name))
    .collect();
  if let Some(item) = unit.equipped_slot().and_then(|slot| unit.item(slot))
    && let ItemRef::Known(base) = resolve(save, *item)
    && !unit.class().can_use(base.kind())
    && !matches!(unit.class(), Class::Unknown(_))
  {
    let detail = format!("a {} can't use the equipped {base}", unit.class());
    problems.push(with_fix(
      blocked(Rule::EquippedItem, name, detail),
      "unequip it",
      id,
      UnitEdit::Equip(None),
    ));
  }
  problems
}

/// Checks a unit's class and skills for ids fedit doesn't know.
fn unknown_ids(unit: &Unit, name: &str) -> Vec<Problem> {
  let mut problems = Vec::new();
  if let Class::Unknown(id) = unit.class() {
    let detail = format!("has class {id}, which fedit doesn't know");
    problems.push(blocked(Rule::KnownId, name, detail));
  }
  for skill in unit.skills().iter().chain(unit.repertoire()) {
    if let Skill::Unknown(id) = skill {
      let detail = format!("has skill {id}, which fedit doesn't know");
      problems.push(blocked(Rule::KnownId, name, detail));
    }
  }
  problems
}

/// Checks a unit's weapon experience.
fn weapon_ranks(unit: &Unit, name: &str) -> Vec<Problem> {
  unit
    .weapon_ranks()
    .iter()
    .filter(|&&exp| exp > MAX_WEAPON_EXP)
    .map(|exp| {
      let detail = format!(
        "{exp} weapon experience is above the limit of {MAX_WEAPON_EXP}"
      );
      blocked(Rule::WeaponRank, name, detail)
    })
    .collect()
}

/// Checks that a unit can have its class.
fn class(unit: &Unit, name: &str) -> Option<Problem> {
  let class = unit.class();
  if !class.is_eligible(unit.gender()) {
    let detail = format!("the {class} class doesn't match their gender");
    return Some(blocked(Rule::ClassAllowed, name, detail));
  }
  if class.is_enemy_only() {
    let detail = format!("{class} is not a class for playable units");
    return Some(blocked(Rule::ClassAllowed, name, detail));
  }
  (!is_usual(class, unit.character())).then(|| {
    let detail = format!("doesn't normally have the {class} class");
    warning(Rule::ClassUsual, name, detail)
  })
}

/// Returns whether a character can have a class through normal play.
///
/// Only covers classes tied to certain characters. Morgan can inherit most of
/// them, and a unit that isn't unique can stand for anyone, so those always pass.
fn is_usual(class: Class, character: Character) -> bool {
  if character.is_morgan() || !character.is_unique() {
    return true;
  }
  match class {
    Class::Lord | Class::GreatLord => {
      matches!(character, Character::Chrom | Character::Lucina)
    }
    Class::Taguel => {
      matches!(character, Character::Panne | Character::Yarne)
    }
    Class::Manakete => matches!(
      character,
      Character::Nowi | Character::Nah | Character::Tiki
    ),
    Class::Dancer => character == Character::Olivia,
    Class::Conqueror => character == Character::Walhart,
    _ => true,
  }
}

/// Checks a unit's level against its class.
fn level(unit: &Unit, id: UnitId, name: &str) -> Option<Problem> {
  let max = unit.class().max_level()?;
  (unit.level() > max).then(|| {
    let detail = format!(
      "level {} is above the {} limit of {max}",
      unit.level(),
      unit.class()
    );
    with_fix(
      blocked(Rule::LevelLimit, name, detail),
      format!("lower it to {max}"),
      id,
      UnitEdit::Level(max),
    )
  })
}

/// Checks a unit's stats against the caps of its class.
fn stats(unit: &Unit, name: &str) -> Vec<Problem> {
  let bonus = if unit.skills().contains(&Skill::LimitBreaker) {
    10
  } else {
    0
  };
  let character = unit.character();
  let note = if character.primary_parent().is_some() {
    ", not counting what their parents add"
  } else if matches!(character, Character::Unknown(_)) {
    ", not counting their personal bonus"
  } else {
    ""
  };
  unit
    .stats()
    .filter_map(|stat| {
      let total = i16::from(stat.base()) + i16::from(stat.growth());
      let cap = match stat.kind() {
        roster::StatKind::Hp => i16::from(stat.cap()),
        _ => i16::from(stat.cap()) + bonus,
      };
      (total > cap).then(|| {
        let detail =
          format!("{:?} {total} is above the cap of {cap}{note}", stat.kind());
        warning(Rule::StatCap, name, detail)
      })
    })
    .collect()
}

/// Checks a unit's current HP.
///
/// What a character fedit doesn't know adds to its HP isn't known either, so
/// only 0 HP is a problem for one.
fn current_hp(
  save: &Save,
  unit: &Unit,
  id: UnitId,
  name: &str,
) -> Option<Problem> {
  let (current, max) = (unit.current_hp(), unit.max_hp());
  if current > 0 && matches!(unit.character(), Character::Unknown(_)) {
    return None;
  }
  // A tonic adds HP until the chapter ends.
  let tonic = if save.is_bookmark() { TONIC_HP } else { 0 };
  let problem = if current == 0 || current > max + tonic {
    let detail = format!("current HP {current} is outside 1 to {max}");
    blocked(Rule::CurrentHp, name, detail)
  } else if current < max && !save.is_bookmark() {
    let detail = format!("starts the next chapter at {current} of {max} HP");
    warning(Rule::CurrentHp, name, detail)
  } else {
    return None;
  };
  let edit = UnitEdit::CurrentHp(max);
  Some(with_fix(problem, format!("set it to {max}"), id, edit))
}

/// Checks a unit's equipped skills.
fn skills(unit: &Unit, id: UnitId, name: &str) -> Vec<Problem> {
  let mut problems = Vec::new();
  let equipped = unit.skills();
  for (slot, skill) in equipped.into_iter().enumerate() {
    if skill.is_none() || matches!(skill, Skill::Unknown(_)) {
      continue;
    }
    let clear = UnitEdit::Skill {
      slot,
      skill: Skill::None,
    };
    if equipped[..slot].contains(&skill) {
      let detail = format!("{} is equipped twice", skill.name());
      let problem = blocked(Rule::SkillOnce, name, detail);
      problems.push(with_fix(problem, "remove the copy", id, clear));
    } else if !unit.has_learned(skill) {
      let detail = format!("{} is equipped but not learned", skill.name());
      let problem = blocked(Rule::SkillLearned, name, detail);
      let learn = UnitEdit::Learn(skill);
      let problem = with_fix(problem, "learn it", id, learn);
      problems.push(with_fix(problem, "unequip it", id, clear));
    }
  }
  problems
}

#[cfg(test)]
mod tests {
  use super::*;

  /// Opens a campaign save with 25 units.
  fn load() -> Save {
    Save::from_bytes(include_bytes!(
      "../../../tests/fixtures/20200831-225628/Chapter0"
    ))
    .expect("parse save")
  }

  /// Returns the rules that a save breaks after `edit`.
  ///
  /// Adding and removing units is disabled, so [`Save::problems`] would report
  /// that as well.
  fn broken_by(edit: impl FnOnce(&mut Vec<Unit>)) -> Vec<Rule> {
    let mut save = load();
    edit(&mut save.roster.groups_mut().main);
    find(&save).into_iter().map(|p| p.rule).collect()
  }

  /// Creates a unit with full HP.
  fn unit(character: Character, class: Class) -> Unit {
    Unit::new(character, class, 0)
  }

  #[test]
  fn test_sample_save_breaks_no_rules() {
    assert_eq!(broken_by(|_| ()), []);
  }

  #[test]
  fn test_story_units_are_required() {
    let without = |test: fn(Character) -> bool| {
      broken_by(|units| units.retain(|u| !test(u.character())))
    };
    assert_eq!(without(|c| c == Character::Chrom), [Rule::StoryUnits]);
    assert_eq!(without(Character::is_robin), [Rule::StoryUnits]);
    let two_robins = broken_by(|units| {
      units.push(unit(Character::RobinM, Class::Tactician));
    });
    assert_eq!(two_robins, [Rule::StoryUnits]);
  }

  #[test]
  fn test_character_appears_once() {
    let broken = broken_by(|units| {
      units.push(unit(Character::Stahl, Class::Cavalier));
    });
    assert_eq!(broken, [Rule::UniqueCharacter]);
  }

  #[test]
  fn test_morgan_is_the_opposite_gender() {
    let with =
      |morgan| broken_by(|units| units.push(unit(morgan, Class::Tactician)));
    assert_eq!(with(Character::MorganM), []);
    assert_eq!(with(Character::MorganF), [Rule::MorganGender]);
  }

  #[test]
  fn test_army_size_is_limited() {
    let with = |count| {
      broken_by(|units| {
        units.resize(count, unit(Character::Logbook, Class::Fighter));
      })
    };
    assert_eq!(with(255), []);
    assert_eq!(with(256), [Rule::ArmySize]);
  }

  #[test]
  fn test_class_must_suit_the_unit() {
    let with =
      |character, class| broken_by(|units| units.push(unit(character, class)));
    assert_eq!(with(Character::Donnel, Class::Villager), []);
    assert_eq!(
      with(Character::Donnel, Class::Bride),
      [Rule::ClassAllowed],
      "wrong gender"
    );
    let enemy_class = with(Character::Donnel, Class::Merchant);
    assert!(enemy_class.contains(&Rule::ClassAllowed), "enemy class");
    assert_eq!(with(Character::Donnel, Class::Lord), [Rule::ClassUsual]);
  }
}
