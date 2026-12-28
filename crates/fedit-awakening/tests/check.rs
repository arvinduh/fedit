//! Tests that each rule stops the edit it is meant for, before anything
//! changes.

use std::slice;

use fedit_awakening::Character;
use fedit_awakening::Class;
use fedit_awakening::ConvoyEdit;
use fedit_awakening::Edit;
use fedit_awakening::Error;
use fedit_awakening::Forging;
use fedit_awakening::Group;
use fedit_awakening::HeldItem;
use fedit_awakening::Item;
use fedit_awakening::ItemKind;
use fedit_awakening::PlayTime;
use fedit_awakening::Problem;
use fedit_awakening::Rule;
use fedit_awakening::Save;
use fedit_awakening::Skill;
use fedit_awakening::StatKind;
use fedit_awakening::Unit;
use fedit_awakening::UnitEdit;
use fedit_awakening::UnitId;

const CHAPTER0: &[u8] = include_bytes!("fixtures/20200831-225628/Chapter0");
const CHAPTER1: &[u8] = include_bytes!("fixtures/20200831-225628/Chapter1");
const CHAPTER2: &[u8] = include_bytes!("fixtures/20200831-225628/Chapter2");
const MAP0: &[u8] = include_bytes!("fixtures/20200831-225628/Map0");
const MAP1: &[u8] = include_bytes!("fixtures/20200831-225628/Map1");

fn load(raw: &[u8]) -> Save {
  Save::from_bytes(raw).expect("parse save")
}

fn index_of(save: &Save, character: Character) -> usize {
  let id = save.find(character).expect("character in the army");
  assert_eq!(id.group, Group::Camp, "{character} is in the camp");
  id.index
}

fn unit(save: &Save, character: Character) -> &Unit {
  &save.group(Group::Camp)[index_of(save, character)]
}

/// Edits Stahl, who is in the same place in the save after every edit.
fn stahl(edit: UnitEdit) -> Edit {
  Edit::Unit(
    UnitId::camp(index_of(&load(CHAPTER0), Character::Stahl)),
    edit,
  )
}

/// Edits Robin, who has a sword equipped in this save.
fn robin(edit: UnitEdit) -> Edit {
  Edit::Unit(
    UnitId::camp(index_of(&load(CHAPTER1), Character::RobinF)),
    edit,
  )
}

/// Makes the edits, and asserts that a refusal left the save as it was.
fn problems_of(raw: &[u8], edits: &[Edit]) -> Result<Vec<Problem>, Error> {
  let mut save = load(raw);
  let result = save.edit(|draft| draft.make_all(edits));
  if result.is_err() {
    assert!(save == load(raw), "a refused edit changes nothing");
  }
  result.map(|applied| applied.warnings)
}

/// Asserts that the edits are refused because they break `rule` once, and that
/// each of the offered fixes resolves that.
fn assert_refused(raw: &[u8], rule: Rule, fixes: usize, edits: &[Edit]) {
  let broken = |edits: &[Edit]| -> Vec<Problem> {
    match problems_of(raw, edits) {
      Ok(_) => Vec::new(),
      Err(Error::Rejected(rejected)) => rejected
        .blocking()
        .filter(|p| p.rule == rule)
        .cloned()
        .collect(),
      Err(other) => panic!("refused for another reason: {other}"),
    }
  };
  let problems = broken(edits);
  assert_eq!(problems.len(), 1, "{problems:#?}");
  let problem = &problems[0];
  assert_eq!(problem.fixes.len(), fixes, "{problem}");
  for fix in &problem.fixes {
    let repaired = [edits, slice::from_ref(&fix.edit)].concat();
    assert_eq!(broken(&repaired), [], "after '{}'", fix.description);
  }

  let applied = load(raw).edit_with_fixes(|draft| draft.make_all(edits));
  assert_eq!(applied.is_ok(), fixes > 0, "{problem}: {applied:?}");
  if let Ok(applied) = applied {
    assert!(applied.fixed.contains(problem), "{problem}");
  }
}

/// Asserts that the edits are made, with one warning about `rule`.
fn assert_warned(raw: &[u8], rule: Rule, edits: &[Edit]) {
  let warnings = problems_of(raw, edits).expect("only a warning");
  let rules: Vec<Rule> = warnings.iter().map(|p| p.rule).collect();
  assert_eq!(rules, [rule], "{warnings:#?}");
}

#[test]
fn test_sample_saves_pass() {
  for raw in [CHAPTER0, CHAPTER1, CHAPTER2, MAP0, MAP1] {
    let save = load(raw);
    assert!(save.to_bytes().is_ok());
    assert!(save.problems().iter().all(|p| p.existing));
  }
}

#[test]
fn test_equipped_item_must_suit_the_class() {
  let rule = Rule::EquippedItem;
  let save = load(CHAPTER1);
  let slot = unit(&save, Character::RobinF)
    .equipped_slot()
    .expect("Robin holds a sword");
  let class = robin(UnitEdit::Class(Class::Cleric));
  assert_refused(CHAPTER1, rule, 1, &[class]);
  let item = robin(UnitEdit::Item {
    slot,
    item: Some(HeldItem::new(Item::Vulnerary)),
  });
  assert_refused(CHAPTER1, rule, 1, &[item]);
}

#[test]
fn test_equipped_forged_weapon_counts_as_its_base() {
  let mut save = load(CHAPTER1);
  let index = index_of(&save, Character::RobinF);
  let slot = save.group(Group::Camp)[index]
    .equipped_slot()
    .expect("holds a sword");
  let forging = Forging {
    name: "Sharp".to_string(),
    might: 1,
    ..Forging::default()
  };
  let forge = UnitEdit::Forge { slot, forging };
  let forge = Edit::Unit(UnitId::camp(index), forge);
  save.edit(|draft| draft.make(&forge)).expect("forge weapon");
  assert_eq!(save.group(Group::Camp)[index].equipped_slot(), Some(slot));

  let class = robin(UnitEdit::Class(Class::Cleric));
  let Err(Error::Rejected(rejected)) = save.edit(|draft| draft.make(&class))
  else {
    panic!("a Cleric can't use swords");
  };
  assert!(rejected.blocking().any(|p| p.rule == Rule::EquippedItem));
}

#[test]
fn test_equipped_skills_must_be_learned_once() {
  let save = load(CHAPTER0);
  let known = unit(&save, Character::Stahl).equipped_skills()[0];
  let known = known.expect("Stahl has a skill");
  assert!(!unit(&save, Character::Stahl).has_learned(Skill::Aether));

  let equip = |skill| stahl(UnitEdit::Skills(vec![known, skill]));
  assert_refused(CHAPTER0, Rule::SkillLearned, 2, &[equip(Skill::Aether)]);
  assert_refused(CHAPTER0, Rule::SkillOnce, 1, &[equip(known)]);
}

#[test]
fn test_level_must_fit_the_class() {
  let rule = Rule::LevelLimit;
  assert_refused(CHAPTER0, rule, 1, &[stahl(UnitEdit::Level(21))]);

  let mut save = load(CHAPTER0);
  let olivia = UnitId::camp(index_of(&save, Character::Olivia));
  save
    .edit(|draft| {
      draft.unit(olivia)?.set_level(30);
      Ok(())
    })
    .expect("Dancers reach level 30");
  let class = Edit::Unit(olivia, UnitEdit::Class(Class::Mage));
  assert!(
    save.edit(|draft| draft.make(&class)).is_err(),
    "Mages don't"
  );
}

#[test]
fn test_current_hp_must_fit_the_maximum() {
  let rule = Rule::CurrentHp;
  assert_refused(CHAPTER0, rule, 1, &[stahl(UnitEdit::CurrentHp(0))]);
  assert_refused(CHAPTER0, rule, 1, &[stahl(UnitEdit::CurrentHp(99))]);
  assert_warned(CHAPTER0, rule, &[stahl(UnitEdit::CurrentHp(1))]);
  let maximum = stahl(UnitEdit::Stat(StatKind::Hp, 40));
  assert_warned(CHAPTER0, rule, &[maximum]);
}

#[test]
fn test_unusual_values_warn() {
  let strength = stahl(UnitEdit::Stat(StatKind::Strength, 99));
  assert_warned(CHAPTER0, Rule::StatCap, &[strength]);
  let mut save = load(CHAPTER0);
  let applied = save
    .edit_with_fixes(|draft| {
      draft.make_all(&[stahl(UnitEdit::Class(Class::Lord))])
    })
    .expect("only a warning");
  assert!(applied.warnings.iter().any(|p| p.rule == Rule::ClassUsual));
}

#[test]
fn test_values_past_a_limit_have_a_fix() {
  let sword = |exp| UnitEdit::WeaponExp(ItemKind::Sword, exp);
  for (rule, edit) in [
    (Rule::GoldLimit, Edit::Gold(1_000_000)),
    (Rule::RenownLimit, Edit::Renown(1_000_000)),
    (
      Rule::PlayTimeLimit,
      Edit::PlayTime(PlayTime::from_secs(1000 * 3600)),
    ),
    (Rule::LevelLimit, stahl(UnitEdit::Level(0))),
    (Rule::LevelLimit, stahl(UnitEdit::Level(31))),
    (Rule::ExpLimit, stahl(UnitEdit::Exp(100))),
    (Rule::BootsLimit, stahl(UnitEdit::Boots(92))),
    (Rule::WeaponRank, stahl(sword(91))),
    (Rule::CurrentHp, stahl(UnitEdit::CurrentHp(100))),
  ] {
    assert_refused(CHAPTER0, rule, 1, &[edit]);
  }
}

#[test]
fn test_edits_without_a_place_are_refused() {
  for edit in [
    stahl(UnitEdit::Stat(StatKind::Speed, 100)),
    stahl(UnitEdit::Growth(StatKind::Speed, 255)),
    stahl(UnitEdit::WeaponExp(ItemKind::Seal, 1)),
    stahl(UnitEdit::Equip(Some(5))),
    stahl(UnitEdit::Take { slot: 5 }),
    stahl(UnitEdit::Skills(vec![Skill::Aether; 6])),
    Edit::Unit(UnitId::camp(99), UnitEdit::Level(1)),
    Edit::Convoy(ConvoyEdit::Remove(Item::Ragnell)),
  ] {
    let refused = problems_of(CHAPTER0, slice::from_ref(&edit));
    assert!(
      refused.is_err_and(|err| !matches!(err, Error::Rejected(_))),
      "{edit:?}"
    );
  }
}

#[test]
fn test_items_can_be_given_and_taken() {
  let mut save = load(CHAPTER0);
  let id = UnitId::camp(index_of(&save, Character::Stahl));
  save
    .edit(|draft| {
      let mut unit = draft.unit(id)?;
      while unit.inventory().iter().any(Option::is_none) {
        unit.give(Item::Vulnerary)?;
      }
      let full = unit.give(Item::Vulnerary);
      assert!(full.is_err(), "there are five slots: {full:?}");
      let taken = unit.take(4)?;
      assert_eq!(taken, HeldItem::new(Item::Vulnerary), "what was given");
      assert!(unit.take(4).is_err(), "nothing is left there");
      draft.convoy().add(taken)
    })
    .expect("give and take");
  let stored = save.convoy().find(Item::Vulnerary).expect("is stored");
  let before = load(CHAPTER0);
  let before = before.convoy().find(Item::Vulnerary);
  let before = before.map_or(0, HeldItem::uses);
  assert_eq!(stored.uses(), before + 3, "a new one has 3 uses");
}

#[test]
fn test_max_hp_stops_at_the_class_cap() {
  let save = load(CHAPTER0);
  let cap = unit(&save, Character::Stahl).hp.cap();
  let grown = stahl(UnitEdit::Stat(StatKind::Hp, 99));
  let full = |hp| [grown.clone(), stahl(UnitEdit::CurrentHp(hp))];
  assert_warned(CHAPTER0, Rule::StatCap, &full(cap));
  assert_refused(CHAPTER0, Rule::CurrentHp, 1, &full(cap + 1));
}

#[test]
fn test_tonics_add_hp_in_battle() {
  let max = load(MAP1).group(Group::Camp)[0].max_hp();
  let heal = |hp| [Edit::Unit(UnitId::camp(0), UnitEdit::CurrentHp(hp))];
  assert!(problems_of(MAP1, &heal(max + 5)).is_ok());
  assert_refused(MAP1, Rule::CurrentHp, 1, &heal(max + 6));
}

#[test]
fn test_unknown_ids_are_never_added() {
  let rule = Rule::KnownId;
  let class = stahl(UnitEdit::Class(Class::from_id(99)));
  let skill = stahl(UnitEdit::Skills(vec![Skill::from_id(5000)]));
  let item = stahl(UnitEdit::Item {
    slot: 4,
    item: Some(HeldItem::new(Item::from_id(9000))),
  });
  for edit in [class, skill, item] {
    assert_refused(CHAPTER0, rule, 0, &[edit]);
  }
}

#[test]
fn test_forged_items_need_their_weapon() {
  let rule = Rule::ForgeExists;
  let item = stahl(UnitEdit::Item {
    slot: 4,
    item: Some(HeldItem::new(Item::from_id(202))),
  });
  assert_refused(CHAPTER0, rule, 0, &[item]);
  let stored = Edit::Convoy(ConvoyEdit::Uses {
    item: Item::from_id(210),
    uses: 5,
  });
  assert_refused(CHAPTER0, rule, 0, &[stored]);
}

#[test]
fn test_values_that_would_be_lost_are_refused() {
  // Item 0 means an empty slot, so the item would disappear.
  let item = stahl(UnitEdit::Item {
    slot: 4,
    item: Some(HeldItem::new(Item::from_id(0))),
  });
  assert!(problems_of(CHAPTER0, &[item]).is_err());

  // The name field ends at the first null character.
  let forge = Edit::Convoy(ConvoyEdit::Forge {
    item: Item::from_id(2),
    forging: Forging {
      name: "Cut\0short".to_string(),
      might: 1,
      ..Forging::default()
    },
  });
  assert_refused(CHAPTER0, Rule::ReadsBack, 0, &[forge]);
}

#[test]
fn test_only_the_result_of_several_edits_counts() {
  let class = robin(UnitEdit::Class(Class::Cleric));
  let unequip = robin(UnitEdit::Equip(None));
  let heal = robin(UnitEdit::CurrentHp(1));
  assert!(problems_of(CHAPTER1, slice::from_ref(&class)).is_err());
  // Neither order matters nor that the first edit alone is refused.
  let together = [class, unequip, heal];
  assert!(problems_of(CHAPTER1, &together).is_ok());

  // One bad edit refuses all of them.
  let edits = [Edit::Gold(5), stahl(UnitEdit::Level(31))];
  assert!(problems_of(CHAPTER0, &edits).is_err());
}

#[test]
fn test_only_new_problems_are_reported() {
  let mut save = load(CHAPTER0);
  let strong = stahl(UnitEdit::Stat(StatKind::Strength, 99));
  let applied = save
    .edit(|draft| draft.make(&strong))
    .expect("set strength");
  assert_eq!(applied.warnings.len(), 1);
  let mut save = load(&save.to_bytes().expect("pack save"));

  let above_cap = |p: &Problem| p.rule == Rule::StatCap && p.existing;
  assert!(save.problems().iter().any(above_cap));
  let applied = save
    .edit(|draft| draft.make(&Edit::Gold(5)))
    .expect("set gold");
  assert_eq!(applied, fedit_awakening::Applied::default());
  assert!(save.problems().iter().any(above_cap));
  assert!(
    save.to_bytes().is_ok(),
    "existing problems don't stop a write"
  );
}

#[test]
fn test_boots_bonus_is_written() {
  let mut save = load(CHAPTER0);
  save
    .edit(|draft| draft.make(&stahl(UnitEdit::Boots(2))))
    .expect("set boots");
  let reloaded = load(&save.to_bytes().expect("pack save"));
  assert_eq!(unit(&reloaded, Character::Stahl).boots(), 2);
}
