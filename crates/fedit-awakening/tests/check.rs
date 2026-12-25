//! Tests that each rule catches the invalid state it is meant for.

use fedit_awakening as awakening;

use awakening::Save;
use awakening::check::Rule;
use awakening::convoy::Item;
use awakening::convoy::ItemType;
use awakening::problem::Severity;
use awakening::roster::Character;
use awakening::roster::Class;
use awakening::roster::Skill;
use awakening::roster::Unit;

const CHAPTER0: &[u8] = include_bytes!("fixtures/20200831-225628/Chapter0");
const CHAPTER1: &[u8] = include_bytes!("fixtures/20200831-225628/Chapter1");
const CHAPTER2: &[u8] = include_bytes!("fixtures/20200831-225628/Chapter2");
const MAP0: &[u8] = include_bytes!("fixtures/20200831-225628/Map0");
const MAP1: &[u8] = include_bytes!("fixtures/20200831-225628/Map1");

fn load(raw: &[u8]) -> Save {
  Save::from_bytes(raw).expect("parse save")
}

fn unit(save: &mut Save, character: Character) -> &mut Unit {
  save
    .roster
    .iter_mut()
    .find(|u| u.character() == character)
    .expect("character in roster")
}

/// Asserts that `edit` breaks `rule` once, and that each of its fixes resolves
/// it.
fn assert_caught(
  raw: &[u8],
  rule: Rule,
  severity: Severity,
  fixes: usize,
  edit: impl FnOnce(&mut Save),
) {
  let mut save = load(raw);
  edit(&mut save);
  let new = |save: &Save| {
    let mut problems = save.problems();
    problems.retain(|p| !p.existing && p.rule == rule);
    problems
  };
  let problems = new(&save);
  assert_eq!(problems.len(), 1, "{problems:#?}");
  let problem = &problems[0];
  assert_eq!(problem.severity, severity, "{problem}");
  assert_eq!(problem.fixes.len(), fixes, "{problem}");
  if severity == Severity::Block {
    assert!(save.clone().check().is_err(), "{problem}");
  }

  for fix in &problem.fixes {
    let mut repaired = save.clone();
    repaired.apply_fix(fix);
    assert_eq!(new(&repaired), [], "after '{}'", fix.description);
  }
}

#[test]
fn test_sample_saves_pass() {
  for raw in [CHAPTER0, CHAPTER1, CHAPTER2, MAP0, MAP1] {
    let checked = load(raw).check().expect("sample save passes");
    assert!(checked.warnings().iter().all(|p| p.existing));
  }
}

#[test]
fn test_equipped_item_must_suit_the_class() {
  let rule = Rule::EquippedItem;
  assert_caught(CHAPTER1, rule, Severity::Block, 1, |s| {
    let robin = unit(s, Character::RobinF);
    assert!(robin.equipped_slot().is_some(), "Robin holds a sword");
    robin.set_class(Class::Cleric).expect("set class");
  });
  assert_caught(CHAPTER1, rule, Severity::Block, 1, |s| {
    let robin = unit(s, Character::RobinF);
    let slot = robin.equipped_slot().expect("Robin holds a sword");
    let item = Item::new(ItemType::Vulnerary);
    robin.set_item(slot, item).expect("set item");
  });
}

#[test]
fn test_equipped_forged_weapon_counts_as_its_base() {
  let mut save = load(CHAPTER1);
  let robin = save
    .roster
    .iter()
    .position(|u| u.character() == Character::RobinF)
    .expect("Robin in roster");
  let slot = save.roster[robin].equipped_slot().expect("holds a sword");
  save
    .forge_unit_weapon(robin, slot, "Sharp", 1, 0, 0)
    .expect("forge weapon");
  assert_eq!(save.roster[robin].equipped_slot(), Some(slot));
  assert!(
    save.clone().check().is_ok(),
    "a forged sword stays equipped"
  );

  save.roster[robin]
    .set_class(Class::Cleric)
    .expect("set class");
  let rejected = save.check().expect_err("a Cleric can't use swords");
  assert!(rejected.blocking().any(|p| p.rule == Rule::EquippedItem));
}

#[test]
fn test_equipped_skills_must_be_learned_once() {
  assert_caught(CHAPTER0, Rule::SkillLearned, Severity::Block, 2, |s| {
    let stahl = unit(s, Character::Stahl);
    assert!(!stahl.has_learned(Skill::Aether));
    stahl.set_skill(4, Skill::Aether).expect("set skill");
  });
  assert_caught(CHAPTER0, Rule::SkillOnce, Severity::Block, 1, |s| {
    let stahl = unit(s, Character::Stahl);
    let skill = stahl.skills()[0];
    assert!(!skill.is_none(), "Stahl has a skill");
    stahl.set_skill(4, skill).expect("set skill");
  });
}

#[test]
fn test_level_must_fit_the_class() {
  let rule = Rule::LevelLimit;
  assert_caught(CHAPTER0, rule, Severity::Block, 1, |s| {
    unit(s, Character::Stahl).set_level(21).expect("set level");
  });
  let mut save = load(CHAPTER0);
  let olivia = unit(&mut save, Character::Olivia);
  olivia.set_level(30).expect("set level");
  assert!(save.clone().check().is_ok(), "Dancers reach level 30");
  let olivia = unit(&mut save, Character::Olivia);
  olivia.set_class(Class::Mage).expect("set class");
  assert!(save.check().is_err(), "Mages don't");
}

#[test]
fn test_current_hp_must_fit_the_maximum() {
  let rule = Rule::CurrentHp;
  let set_hp = |hp| {
    move |s: &mut Save| {
      unit(s, Character::Stahl)
        .set_current_hp(hp)
        .expect("set current HP");
    }
  };
  assert_caught(CHAPTER0, rule, Severity::Block, 1, set_hp(0));
  assert_caught(CHAPTER0, rule, Severity::Block, 1, set_hp(99));
  assert_caught(CHAPTER0, rule, Severity::Warn, 1, set_hp(1));
  assert_caught(CHAPTER0, rule, Severity::Warn, 1, |s| {
    unit(s, Character::Stahl).hp.set_total(40).expect("set HP");
  });
}

#[test]
fn test_out_of_range_values_are_caught() {
  assert_caught(CHAPTER0, Rule::StatCap, Severity::Warn, 0, |s| {
    let stahl = unit(s, Character::Stahl);
    stahl.strength.set_total(99).expect("set strength");
  });
  assert_caught(CHAPTER0, Rule::WeaponRank, Severity::Block, 0, |s| {
    let stahl = unit(s, Character::Stahl);
    stahl.set_weapon_rank(0, 91).expect("set rank");
  });
  assert_caught(CHAPTER0, Rule::ClassUsual, Severity::Warn, 0, |s| {
    unit(s, Character::Stahl)
      .set_class(Class::Lord)
      .expect("set class");
  });
}

#[test]
fn test_unknown_ids_are_never_added() {
  let rule = Rule::KnownId;
  assert_caught(CHAPTER0, rule, Severity::Block, 0, |s| {
    unit(s, Character::Stahl)
      .set_class(Class::from_id(99))
      .expect("set class");
  });
  assert_caught(CHAPTER0, rule, Severity::Block, 0, |s| {
    let stahl = unit(s, Character::Stahl);
    stahl.set_skill(4, Skill::from_id(5000)).expect("set skill");
  });
  assert_caught(CHAPTER0, rule, Severity::Block, 0, |s| {
    let item = Item::new(ItemType::from_id(9000));
    let stahl = unit(s, Character::Stahl);
    stahl.set_item(4, item).expect("set item");
  });
}

#[test]
fn test_forged_items_need_their_weapon() {
  let rule = Rule::ForgeExists;
  assert_caught(CHAPTER0, rule, Severity::Block, 0, |s| {
    let item = Item::new(ItemType::from_id(202));
    let stahl = unit(s, Character::Stahl);
    stahl.set_item(4, item).expect("set item");
  });
  assert_caught(CHAPTER0, rule, Severity::Block, 0, |s| {
    s.convoy.set_durability(210, 5).expect("add item");
  });
}

#[test]
fn test_values_that_would_be_lost_are_caught() {
  // Item 0 means an empty slot, so the item would disappear.
  let mut save = load(CHAPTER0);
  let item = Item::new(ItemType::from_id(0));
  let stahl = unit(&mut save, Character::Stahl);
  stahl.set_item(4, item).expect("set item");
  assert!(save.check().is_err(), "item 0 can't be stored");

  // The name field ends at the first null character.
  let mut save = load(CHAPTER0);
  save
    .forge_convoy_item(2, "Cut\0short", 1, 0, 0)
    .expect("forge weapon");
  let rejected = save.check().expect_err("the name can't be stored");
  assert!(rejected.blocking().all(|p| p.rule == Rule::ReadsBack));
}

#[test]
fn test_boots_bonus_is_written() {
  let mut save = load(CHAPTER0);
  let stahl = unit(&mut save, Character::Stahl);
  stahl.set_boots_movement(2).expect("set boots");
  let checked = save.check().expect("save passes");
  let mut reloaded = load(checked.as_bytes());
  assert_eq!(unit(&mut reloaded, Character::Stahl).boots_movement(), 2);
}

#[test]
fn test_existing_problems_only_warn() {
  let mut save = load(CHAPTER1);
  save.set_gold(5).expect("set gold");
  let checked = save.check().expect("save passes");
  let robin = |p: &&awakening::check::Problem| p.rule == Rule::StatCap;
  let warning = checked.warnings().iter().find(robin);
  assert!(warning.is_some_and(|p| p.existing), "Robin is above a cap");
}

#[test]
fn test_check_changes_nothing() {
  let mut save = load(CHAPTER1);
  let robin = unit(&mut save, Character::RobinF);
  robin.set_class(Class::Cleric).expect("set class");
  robin.set_level(30).expect("set level");
  let rejected = save.check().expect_err("save is refused");
  let rules: Vec<Rule> = rejected.blocking().map(|p| p.rule).collect();
  assert!(rules.contains(&Rule::EquippedItem));
  assert!(rules.contains(&Rule::LevelLimit));
  let mut save = rejected.into_save();
  let robin = unit(&mut save, Character::RobinF);
  assert_eq!(robin.class(), Class::Cleric);
  assert_eq!(robin.level(), 30);
  assert!(robin.equipped_slot().is_some());
}
