//! Tests for equipping weapons, for custom names, and for uses.

use fedit_fates::Character;
use fedit_fates::Class;
use fedit_fates::ConvoyEdit;
use fedit_fates::Edit;
use fedit_fates::Error;
use fedit_fates::Item;
use fedit_fates::Rule;
use fedit_fates::Save;
use fedit_fates::UnitEdit;
use fedit_fates::UnitId;
use fedit_fates::weapon_name::WeaponName;

mod synthetic;

/// Bit of an equipped item, next to its forge level.
const EQUIPPED: u8 = 0x40;

/// Soleil, who has a potion, a sword, an axe and a named sword.
const SOLEIL: UnitId = UnitId::camp(0);

/// Builds a save in which three items share a name, and one has its own.
///
/// The shared name is number 0, and the other one is number 2.
fn sample() -> synthetic::Save {
  let soleil = synthetic::Unit {
    character: Character::Soleil.id().0,
    class: Class::MercenaryFemale.id().0,
    items: vec![
      (Item::Vulnerary.id().0, 0, 2),
      (Item::IronSword.id().0, 0, EQUIPPED),
      (Item::IronAxe.id().0, 0, 0),
      (Item::SteelSword.id().0, 2, 3),
      (Item::SteelSword.id().0, 2, 5),
    ],
    ending: synthetic::Ending::Child {
      father: Character::Laslow.id().0,
      mother: Character::Selena.id().0,
    },
    ..Default::default()
  };
  synthetic::Save {
    groups: vec![(3, vec![soleil])],
    weapon_names: vec![(0, "Shared"), (2, "Alone")],
    convoy: vec![
      (Item::SilverSword.id().0, 2, 1, 1),
      (Item::SilverLance.id().0, 4, 7, 2),
      (Item::Vulnerary.id().0, 0, 3, 5),
      (Item::BronzeSword.id().0, 0, 0, 1),
    ],
    ..Default::default()
  }
}

/// Opens the sample.
fn open() -> Save {
  let save = Save::from_container(&sample().container());
  let save = save.expect("synthetic save opens");
  assert_eq!(save.problems(), [], "it follows every rule");
  save
}

/// Lists what she carries: the item, forge level or uses, and whether it is
/// equipped.
fn carried(save: &Save) -> Vec<(String, u8, bool)> {
  let unit = save.unit(SOLEIL).expect("she is there");
  let items = unit.inventory().into_iter().flatten();
  items
    .map(|held| {
      let item = held.item().to_string();
      (item, held.forge_or_uses(), held.is_equipped())
    })
    .collect()
}

/// Lists the custom names in a save, with their numbers.
fn names(save: &Save) -> Vec<(u8, String)> {
  let names = save.weapon_names().iter();
  names.map(|name| (name.id().0, name.name())).collect()
}

/// Returns the custom name of the item in one of her slots.
fn name_of(save: &Save, slot: usize) -> Option<String> {
  let unit = save.unit(SOLEIL).expect("she is there");
  let held = unit.item(slot).expect("something is there");
  held.name_id().and_then(|id| save.weapon_name(id))
}

/// Returns the custom name of the items in a convoy entry.
fn stored_name(save: &Save, entry: usize) -> Option<String> {
  let id = save.convoy()[entry].name_id()?;
  save.weapon_name(id)
}

/// Returns an edit to her.
fn edit(edit: UnitEdit) -> Edit {
  Edit::Unit(SOLEIL, edit)
}

/// Returns an edit that names the item in a slot.
fn rename(slot: usize, name: Option<&str>) -> Edit {
  let name = name.map(ToString::to_string);
  edit(UnitEdit::WeaponName { slot, name })
}

/// Returns the rules that a refused edit breaks, and checks that it changed
/// nothing.
fn broken_rules(save: &mut Save, change: &Edit) -> Vec<Rule> {
  let before = save.clone();
  let result = save.edit(|draft| draft.make(change));
  assert!(
    *save == before,
    "a refused edit changes nothing: {change:?}"
  );
  match result {
    Err(Error::Rejected(rejected)) => {
      rejected.blocking().map(|problem| problem.rule).collect()
    }
    other => panic!("{change:?} should break a rule: {other:?}"),
  }
}

#[test]
fn an_equipped_weapon_moves_to_the_first_slot() {
  let mut save = open();
  let applied = save
    .edit(|draft| draft.unit(SOLEIL)?.equip(Some(3)))
    .expect("she can use swords");
  let steel =
    |level, is_equipped| (Item::SteelSword.to_string(), level, is_equipped);
  let expected = [
    steel(3, true),
    (Item::Vulnerary.to_string(), 2, false),
    (Item::IronSword.to_string(), 0, false),
    (Item::IronAxe.to_string(), 0, false),
    steel(5, false),
  ];
  assert_eq!(carried(&save), expected, "the others keep their order");
  assert_eq!(applied.warnings.len(), 1, "about her rank: {applied:?}");
  assert_eq!(applied.warnings[0].rule, Rule::EquippedItem, "{applied:?}");

  let again = save.edit(|draft| draft.unit(SOLEIL)?.equip(Some(0)));
  again.expect("it is equipped already");
  assert_eq!(carried(&save), expected, "nothing changes");

  let applied = save
    .edit(|draft| draft.unit(SOLEIL)?.equip(None))
    .expect("she doesn't need a weapon");
  assert_eq!(applied.warnings, [], "nothing to say");
  assert_eq!(carried(&save)[0], steel(3, false), "it stays where it is");
}

#[test]
fn only_weapons_that_a_class_can_use_are_equipped() {
  for slot in [0, 2] {
    let mut save = open();
    let change = edit(UnitEdit::Equip(Some(slot)));
    let broken = broken_rules(&mut save, &change);
    assert_eq!(broken, [Rule::EquippedItem], "slot {slot}");
    save
      .edit_with_fixes(|draft| draft.make(&change))
      .expect("it can be unequipped");
    let is_equipped = carried(&save).iter().any(|item| item.2);
    assert!(!is_equipped, "slot {slot} is fixed");
  }
  let mut save = open();
  for slot in [5, 99] {
    let missing = save.edit(|draft| draft.unit(SOLEIL)?.equip(Some(slot)));
    assert!(
      matches!(missing, Err(Error::EmptySlot { .. })),
      "there is no slot {slot}: {missing:?}"
    );
  }
}

#[test]
fn staves_are_never_equipped() {
  let healer = synthetic::Unit {
    character: Character::CorrinFemale.id().0,
    class: Class::ShrineMaiden.id().0,
    items: vec![(Item::Heal.id().0, 0, 20)],
    ending: synthetic::Ending::Avatar { name: "Tester" },
    ..Default::default()
  };
  let save = synthetic::Save {
    groups: vec![(3, vec![healer])],
    ..Default::default()
  };
  let save = Save::from_container(&save.container());
  let mut save = save.expect("synthetic save opens");
  let change = edit(UnitEdit::Equip(Some(0)));
  let broken = broken_rules(&mut save, &change);
  assert_eq!(broken, [Rule::EquippedItem], "even by those who use them");
}

#[test]
fn two_equipped_items_are_a_problem() {
  let mut old = sample();
  for slot in [1, 3] {
    old.groups[0].1[0].items[slot].2 |= EQUIPPED;
  }
  let save = Save::from_container(&old.container());
  let mut save = save.expect("odd values open too");
  let problems = save.problems();
  assert_eq!(problems.len(), 1, "{problems:?}");
  assert_eq!(problems[0].rule, Rule::EquippedItem, "{problems:?}");
  save
    .edit(|draft| draft.unit(SOLEIL)?.equip(Some(1)))
    .expect("only one is left");
  assert_eq!(
    save.problems().len(),
    0,
    "the iron sword was equipped before"
  );
}

#[test]
fn a_name_that_others_share_is_not_changed_for_them() {
  let mut save = open();
  let applied = save
    .edit(|draft| draft.unit(SOLEIL)?.set_weapon_name(3, "Fang"))
    .expect("allowed");
  assert_eq!(applied.warnings, [], "nothing to say");
  let expected = [(0, "Shared"), (1, "Fang"), (2, "Alone")];
  let expected = expected.map(|(id, name)| (id, name.to_string()));
  assert_eq!(names(&save), expected, "the lowest free number, in order");
  assert_eq!(name_of(&save, 3).as_deref(), Some("Fang"), "its own");
  assert_eq!(name_of(&save, 4).as_deref(), Some("Shared"), "the old one");
  assert_eq!(stored_name(&save, 0).as_deref(), Some("Shared"), "also");

  let file = save.to_bytes().expect("save packs");
  let again = Save::from_bytes(&file).expect("save opens again");
  assert_eq!(names(&again), expected, "names are kept");
  assert_eq!(
    name_of(&again, 3).as_deref(),
    Some("Fang"),
    "and who has them"
  );
}

#[test]
fn a_name_that_nothing_else_has_is_changed_in_place() {
  let mut save = open();
  save
    .edit(|draft| draft.convoy().set_weapon_name(1, "Thorn"))
    .expect("allowed");
  let expected = [(0, "Shared"), (2, "Thorn")];
  let expected = expected.map(|(id, name)| (id, name.to_string()));
  assert_eq!(names(&save), expected, "the same number");
  assert_eq!(
    stored_name(&save, 1).as_deref(),
    Some("Thorn"),
    "both lances"
  );
}

#[test]
fn a_name_goes_when_it_is_taken_off_the_last_item() {
  let mut save = open();
  save
    .edit(|draft| {
      draft.convoy().set_weapon_name(1, None)?;
      draft.unit(SOLEIL)?.set_weapon_name(4, None)?;
      // Taking off what isn't there changes nothing.
      draft.unit(SOLEIL)?.set_weapon_name(1, None)
    })
    .expect("allowed");
  assert_eq!(
    names(&save),
    [(0, "Shared".to_string())],
    "one is still used"
  );
  assert_eq!(name_of(&save, 4), None, "no name");
  assert_eq!(name_of(&save, 3).as_deref(), Some("Shared"), "kept");
}

#[test]
fn names_have_to_be_ones_the_game_can_store() {
  for (name, fixed) in [
    ("Sixteen letters.", Some("Sixteen letters")),
    ("Two\nlines", Some("Twolines")),
    (" Fang ", Some("Fang")),
    ("Dragon \u{1F409}", Some("Dragon")),
    ("", None),
    ("   ", None),
  ] {
    let mut save = open();
    let change = rename(3, Some(name));
    let broken = broken_rules(&mut save, &change);
    assert_eq!(broken, [Rule::WeaponName], "{name:?}");
    save
      .edit_with_fixes(|draft| draft.make(&change))
      .expect("can be fixed");
    assert_eq!(name_of(&save, 3).as_deref(), fixed, "{name:?}");
    assert_eq!(save.problems(), [], "nothing is left of {name:?}");
  }
  let mut save = open();
  for name in ["Fifteen letters", "Épée", "ファルシオン"] {
    let change = rename(3, Some(name));
    save.edit(|draft| draft.make(&change)).expect("allowed");
    assert_eq!(name_of(&save, 3).as_deref(), Some(name), "as it was given");
  }

  let null = save.edit(|draft| draft.make(&rename(3, Some("A\0B"))));
  assert!(
    matches!(null, Err(Error::CannotName { .. })),
    "it would end there: {null:?}"
  );
}

#[test]
fn only_forged_weapons_have_names() {
  let mut save = open();
  let broken = broken_rules(&mut save, &rename(1, Some("Fang")));
  assert_eq!(
    broken,
    [Rule::WeaponName],
    "an iron sword that isn't forged"
  );
  save
    .edit(|draft| {
      let mut soleil = draft.unit(SOLEIL)?;
      soleil.forge(1, 1)?;
      soleil.set_weapon_name(1, "Fang")
    })
    .expect("allowed if it is");

  let undo = edit(UnitEdit::Forge { slot: 1, level: 0 });
  let broken = broken_rules(&mut save, &undo);
  assert_eq!(broken, [Rule::WeaponName], "it can't be undone");
  save
    .edit_with_fixes(|draft| draft.make(&undo))
    .expect("unless the name goes");
  assert_eq!(name_of(&save, 1), None, "no name");
  assert_eq!(names(&save).len(), 2, "it is gone from the list too");

  let potion = save.edit(|draft| draft.make(&rename(0, Some("Juice"))));
  assert!(
    matches!(potion, Err(Error::CannotName { .. })),
    "a potion isn't a weapon: {potion:?}"
  );
  let missing = save.edit(|draft| draft.make(&rename(5, Some("Fang"))));
  assert!(
    matches!(missing, Err(Error::EmptySlot { .. })),
    "there are five slots: {missing:?}"
  );
  let missing = save.edit(|draft| draft.convoy().set_weapon_name(99, "Fang"));
  assert!(
    matches!(missing, Err(Error::NoSuchEntry { entry: 99 })),
    "there is no such entry: {missing:?}"
  );
}

#[test]
fn many_names_give_a_warning() {
  let mut save = open();
  let applied = save
    .edit(|draft| {
      for count in 0..5 {
        let entry = draft.convoy().add(Item::SteelLance)?;
        draft.convoy().forge(entry, count + 1)?;
        let name = format!("Lance {count}");
        draft.convoy().set_weapon_name(entry, name.as_str())?;
      }
      Ok(())
    })
    .expect("allowed");
  assert_eq!(names(&save).len(), 7, "two of them were there before");
  let rules: Vec<Rule> = applied.warnings.iter().map(|p| p.rule).collect();
  assert_eq!(rules, [Rule::WeaponNameCount], "{applied:?}");

  let full = save.edit(|draft| {
    for count in 0..=u8::MAX {
      let entry = draft.convoy().add(Item::KillerLance)?;
      draft.convoy().forge(entry, 1)?;
      let name = format!("Killer {count}");
      draft.convoy().set_weapon_name(entry, name.as_str())?;
    }
    Ok(())
  });
  assert!(
    matches!(full, Err(Error::TooManyNames)),
    "the numbers run out: {full:?}"
  );
  let kept = save.weapon_names().iter().map(WeaponName::name);
  assert_eq!(kept.count(), 7, "a refused edit changes nothing");
}

#[test]
fn uses_go_from_one_to_as_many_as_a_new_one_has() {
  let mut save = open();
  save
    .edit(|draft| {
      draft.unit(SOLEIL)?.set_uses(0, 1)?;
      draft.convoy().set_uses(2, 2)
    })
    .expect("allowed");
  assert_eq!(carried(&save)[0].1, 1, "her potion");
  assert_eq!(save.convoy()[2].forge_or_uses(), 2, "the stored ones");

  for (uses, limit) in [(0, 1), (4, 3), (200, 3)] {
    let mut save = open();
    let entry = 2;
    let change = Edit::Convoy(ConvoyEdit::Uses { entry, uses });
    let broken = broken_rules(&mut save, &change);
    assert_eq!(broken, [Rule::UsesLimit], "{uses} uses");
    save
      .edit_with_fixes(|draft| draft.make(&change))
      .expect("can be fixed");
    let found = save.convoy()[entry].forge_or_uses();
    assert_eq!(found, limit, "{uses} is fixed");
  }

  let change = edit(UnitEdit::Uses { slot: 0, uses: 4 });
  let broken = broken_rules(&mut save, &change);
  assert_eq!(
    broken,
    [Rule::UsesLimit],
    "a unit's item has the same limit"
  );
  let sword = save.edit(|draft| draft.unit(SOLEIL)?.set_uses(1, 3));
  assert!(
    matches!(sword, Err(Error::NoUses { .. })),
    "weapons don't wear out: {sword:?}"
  );
}
