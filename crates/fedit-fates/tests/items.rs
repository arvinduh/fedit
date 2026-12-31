//! Tests for giving, taking, storing and removing items.

use fedit_fates::Character;
use fedit_fates::Class;
use fedit_fates::ConvoyEdit;
use fedit_fates::Edit;
use fedit_fates::Error;
use fedit_fates::Group;
use fedit_fates::HeldItem;
use fedit_fates::Item;
use fedit_fates::Rule;
use fedit_fates::Save;
use fedit_fates::UnitEdit;
use fedit_fates::UnitId;
use fedit_fates::item::ItemId;
use fedit_fates::item::Restriction;
use fedit_fates::weapon_name::WeaponName;

mod synthetic;

/// Item with no known name, which a few public saves have.
const UNKNOWN: u16 = 350;

/// Number of a name plus two, which is how items refer to it.
const POKE: u8 = 5 + 2;

/// Leo, who has an equipped named sword, a staff and a story weapon.
const LEO: UnitId = UnitId::camp(0);

/// Takumi, who carries nothing.
const TAKUMI: UnitId = UnitId::camp(1);

/// Corrin, who is on the map.
const CORRIN: UnitId = UnitId {
  group: Group::Deployed,
  index: 0,
};

/// Forrest, who isn't with the army.
const FORREST: UnitId = UnitId {
  group: Group::Absent,
  index: 0,
};

/// Builds a save with a few items.
///
/// The convoy starts with 98 potions, one sword with Leo's custom name, and an
/// item that fedit doesn't know.
fn sample() -> synthetic::Save {
  let unit = |character: Character| synthetic::Unit {
    character: character.id().0,
    class: Class::SamuraiMale.id().0,
    ..Default::default()
  };
  let leo = synthetic::Unit {
    items: vec![
      (Item::SteelSword.id().0, POKE, 0x43),
      (Item::Heal.id().0, 0, 12),
      (Item::Brynhildr.id().0, 0, 0),
    ],
    ..unit(Character::Leo)
  };
  let corrin = synthetic::Unit {
    ending: synthetic::Ending::Avatar { name: "Tester" },
    ..unit(Character::CorrinMale)
  };
  let forrest = synthetic::Unit {
    ending: synthetic::Ending::Child {
      father: Character::Leo.id().0,
      mother: Character::Sakura.id().0,
    },
    ..unit(Character::Forrest)
  };
  synthetic::Save {
    groups: vec![
      (0, vec![corrin]),
      (3, vec![leo, unit(Character::Takumi)]),
      (5, vec![forrest]),
    ],
    weapon_names: vec![(0, "Other"), (5, "Poke")],
    convoy: vec![
      (Item::Vulnerary.id().0, 0, 3, 98),
      (Item::IronSword.id().0, 2, 2, 1),
      (UNKNOWN, 0, 1, 4),
    ],
    ..Default::default()
  }
}

/// Opens a save.
fn open(save: &synthetic::Save) -> Save {
  let save = Save::from_container(&save.container());
  let save = save.expect("synthetic save opens");
  assert_eq!(save.problems(), [], "it follows every rule");
  save
}

/// Lists what a unit carries: the item, forge level or uses, and whether it is
/// equipped.
fn carried(save: &Save, id: UnitId) -> Vec<(String, u8, bool)> {
  let unit = save.unit(id).expect("it is there");
  let items = unit.inventory().into_iter().flatten();
  items
    .map(|held| {
      let item = held.item().to_string();
      (item, held.forge_or_uses(), held.is_equipped())
    })
    .collect()
}

/// Lists what the convoy stores: the item, forge level or uses, and how many.
fn stored(save: &Save) -> Vec<(String, u8, u8)> {
  let stacks = save.convoy().iter();
  stacks
    .map(|stack| {
      let item = stack.item().to_string();
      (item, stack.forge_or_uses(), stack.quantity())
    })
    .collect()
}

/// Lists the custom names in a save.
fn names(save: &Save) -> Vec<String> {
  save.weapon_names().iter().map(WeaponName::name).collect()
}

/// Returns the rules that a refused edit breaks, and checks that it changed
/// nothing.
fn broken_rules(save: &mut Save, edits: &[Edit]) -> Vec<Rule> {
  let before = save.clone();
  let result = save.edit(|draft| draft.make_all(edits));
  assert!(*save == before, "a refused edit changes nothing: {edits:?}");
  match result {
    Err(Error::Rejected(rejected)) => {
      rejected.blocking().map(|problem| problem.rule).collect()
    }
    other => panic!("{edits:?} should break a rule: {other:?}"),
  }
}

/// Returns an edit that gives a unit a new item.
fn give(id: UnitId, item: Item) -> Edit {
  Edit::Unit(id, UnitEdit::Give(item.into()))
}

#[test]
fn a_given_item_only_fills_the_first_empty_slot() {
  let mut save = open(&sample());
  let mut slots = Vec::new();
  save
    .edit(|draft| {
      let mut leo = draft.unit(LEO)?;
      slots.push(leo.give(Item::SilverSword)?);
      slots.push(leo.give(HeldItem::forged(Item::IronSword, 7)?)?);
      Ok(())
    })
    .expect("there is room for two");
  assert_eq!(slots, [3, 4], "the first empty slots");

  let mut expected = sample();
  expected.groups[1].1[0].items.extend([
    (Item::SilverSword.id().0, 0, 0),
    (Item::IronSword.id().0, 0, 7),
  ]);
  assert!(
    save.container().expect("save builds") == expected.container(),
    "nothing else changed"
  );

  let full =
    save.edit(|draft| draft.unit(LEO)?.give(Item::Vulnerary).map(drop));
  assert!(
    matches!(&full, Err(Error::InventoryFull { unit }) if unit == "Leo"),
    "{full:?}"
  );
}

#[test]
fn a_taken_item_leaves_no_gap() {
  let mut save = open(&sample());
  save
    .edit(|draft| {
      let staff = draft.unit(LEO)?.take(1)?;
      assert_eq!(staff.item(), Item::Heal.id(), "what was there");
      assert_eq!(staff.forge_or_uses(), 12, "with the uses it had left");
      Ok(())
    })
    .expect("anyone can lose a staff");
  let mut expected = sample();
  expected.groups[1].1[0].items.remove(1);
  assert!(
    save.container().expect("save builds") == expected.container(),
    "the items after it moved up, and nothing else changed"
  );

  for slot in [2, 5] {
    let empty = save.edit(|draft| draft.unit(LEO)?.take(slot).map(drop));
    assert!(
      matches!(&empty, Err(Error::EmptySlot { slot: named, .. }) if *named == slot),
      "{empty:?}"
    );
  }
}

#[test]
fn items_can_change_hands_within_one_edit() {
  let mut save = open(&sample());
  save
    .edit(|draft| {
      let sword = draft.unit(LEO)?.take(0)?;
      let tome = draft.unit(LEO)?.take(1)?;
      let mut takumi = draft.unit(TAKUMI)?;
      takumi.give(tome)?;
      takumi.give(sword)?;
      Ok(())
    })
    .expect("nothing left the save");
  let expected = [
    ("Brynhildr".to_string(), 0, false),
    ("Steel Sword".to_string(), 3, false),
  ];
  assert_eq!(carried(&save, TAKUMI), expected, "neither is equipped yet");
  assert_eq!(names(&save), ["Other", "Poke"], "the sword kept its name");

  save
    .edit(|draft| {
      let sword = draft.unit(TAKUMI)?.take(1)?;
      draft.convoy().add(sword).map(drop)
    })
    .expect("anything can be stored");
  let last = save.convoy().last().expect("the sword");
  let name = last.name_id().and_then(|id| save.weapon_name(id));
  assert_eq!(name.as_deref(), Some("Poke"), "still the same sword");
}

#[test]
fn a_name_goes_with_the_last_item_that_has_it() {
  let mut save = open(&sample());
  let mut taken = None;
  save
    .edit(|draft| {
      // Nobody has it in between, but the edit isn't over yet.
      let sword = draft.unit(LEO)?.take(0)?;
      taken = Some(sword);
      draft.unit(TAKUMI)?.give(sword)?;
      draft.unit(TAKUMI)?.give(sword)?;
      draft.unit(TAKUMI)?.take(0).map(drop)
    })
    .expect("a copy is left");
  assert_eq!(names(&save), ["Other", "Poke"], "it is still used");

  save
    .edit(|draft| {
      draft.unit(TAKUMI)?.take(0)?;
      draft.convoy().remove(1).map(drop)
    })
    .expect("anyone can lose a sword");
  assert_eq!(names(&save), Vec::<String>::new(), "neither name is used");
  assert_eq!(stored(&save).len(), 2, "one entry was removed");

  let sword = taken.expect("it was taken");
  let nameless = save.edit(|draft| draft.unit(LEO)?.give(sword).map(drop));
  assert!(
    matches!(nameless, Err(Error::NoSuchName { .. })),
    "its name is gone: {nameless:?}"
  );
  let nameless = save.edit(|draft| draft.convoy().add(sword).map(drop));
  assert!(
    matches!(nameless, Err(Error::NoSuchName { .. })),
    "its name is gone: {nameless:?}"
  );
}

#[test]
fn some_items_are_not_handed_out() {
  let mut save = open(&sample());
  let store = |item: Item| Edit::Convoy(ConvoyEdit::Add(item.into()));
  for (edit, rule) in [
    (give(TAKUMI, Item::Yato), Rule::StoryItem),
    (give(TAKUMI, Item::Brynhildr), Rule::StoryItem),
    (Edit::Unit(LEO, UnitEdit::Take { slot: 2 }), Rule::StoryItem),
    (give(TAKUMI, Item::DraconicRage), Rule::RestrictedItem),
    (store(Item::Ganglari), Rule::RestrictedItem),
    (
      Edit::Convoy(ConvoyEdit::Quantity {
        entry: 2,
        quantity: 5,
      }),
      Rule::KnownId,
    ),
  ] {
    assert_eq!(broken_rules(&mut save, &[edit]), [rule], "{rule:?}");
  }
  let refused = save.edit(|draft| draft.make(&store(Item::Ganglari)));
  let refused = refused.expect_err("nobody has seen one").to_string();
  assert!(
    refused.contains("Ganglari: it can't be given out"),
    "{refused}"
  );

  save
    .edit(|draft| draft.convoy().remove(2).map(drop))
    .expect("an unknown item can go");
  assert_eq!(save.count(Item::Brynhildr), 1, "it is still there");
  assert_eq!(save.count(Item::Vulnerary), 98, "every one in a stack");
}

#[test]
fn units_outside_the_army_get_nothing() {
  let mut save = open(&sample());
  let edit = [give(FORREST, Item::Vulnerary)];
  assert_eq!(
    broken_rules(&mut save, &edit),
    [Rule::ItemsWithArmy],
    "gone"
  );
  for group in Group::ALL {
    let is_with_army = matches!(group, Group::Deployed | Group::Camp);
    assert_eq!(group.is_with_army(), is_with_army, "{group}");
  }
  save
    .edit(|draft| draft.unit(CORRIN)?.give(Item::Vulnerary).map(drop))
    .expect("units on the map are with the army");
  let potion = ("Vulnerary".to_string(), 3, false);
  assert_eq!(carried(&save, CORRIN), [potion], "it was given one");
}

#[test]
fn identical_items_share_an_entry() {
  let mut save = open(&sample());
  let mut entries = Vec::new();
  save
    .edit(|draft| {
      let mut convoy = draft.convoy();
      entries.push(convoy.add(Item::Vulnerary)?);
      entries.push(convoy.add(Item::IronSword)?);
      entries.push(convoy.add(Item::IronSword)?);
      entries.push(convoy.add(HeldItem::forged(Item::IronSword, 2)?)?);
      Ok(())
    })
    .expect("there is room");
  // Entry 1 is a sword that is forged as far, but has a custom name.
  assert_eq!(entries, [0, 3, 3, 4], "the same item is only stored once");
  let expected = [
    ("Vulnerary".to_string(), 3, 99),
    ("Iron Sword".to_string(), 2, 1),
    ("#350".to_string(), 1, 4),
    ("Iron Sword".to_string(), 0, 2),
    ("Iron Sword".to_string(), 2, 1),
  ];
  assert_eq!(stored(&save), expected, "what is stored");
}

#[test]
fn entries_can_be_changed() {
  let mut save = open(&sample());
  save
    .edit(|draft| {
      let mut convoy = draft.convoy();
      convoy.set_quantity(0, 12)?;
      convoy.forge(1, 7)?;
      assert_eq!(convoy[1].forge_or_uses(), 7, "so far");
      let gone = convoy.remove(2)?;
      assert_eq!(gone.item(), ItemId(UNKNOWN), "what was there");
      assert_eq!(gone.quantity(), 4, "all of them");
      Ok(())
    })
    .expect("allowed");
  let mut expected = sample();
  expected.convoy = vec![
    (Item::Vulnerary.id().0, 0, 3, 12),
    (Item::IronSword.id().0, 2, 7, 1),
  ];
  assert!(
    save.container().expect("save builds") == expected.container(),
    "nothing else changed"
  );

  let mut values = open(&sample());
  let edits = [
    ConvoyEdit::Quantity {
      entry: 0,
      quantity: 12,
    },
    ConvoyEdit::Forge { entry: 1, level: 7 },
    ConvoyEdit::Remove { entry: 2 },
  ];
  values
    .edit(|draft| draft.make_all(&edits.map(Edit::Convoy)))
    .expect("allowed");
  assert!(values == save, "values do the same as methods");

  save
    .edit(|draft| draft.convoy().set_quantity(1, 0))
    .expect("allowed");
  assert_eq!(
    stored(&save),
    [("Vulnerary".to_string(), 3, 12)],
    "none left"
  );
  assert_eq!(names(&save), ["Poke"], "the sword's name went with it");
}

#[test]
fn entries_that_are_not_there_cannot_be_changed() {
  let mut save = open(&sample());
  for edit in [
    ConvoyEdit::Remove { entry: 3 },
    ConvoyEdit::Quantity {
      entry: 3,
      quantity: 1,
    },
    ConvoyEdit::Forge { entry: 3, level: 1 },
  ] {
    let missing = save.edit(|draft| draft.convoy().make(&edit));
    assert!(
      matches!(missing, Err(Error::NoSuchEntry { entry: 3 })),
      "{missing:?}"
    );
  }
  let potion = save.edit(|draft| draft.convoy().forge(0, 1));
  assert!(
    matches!(potion, Err(Error::CannotForgeItem { level: 1, .. })),
    "a potion isn't a weapon: {potion:?}"
  );
  let potion = HeldItem::forged(Item::Vulnerary, 1);
  assert!(
    matches!(potion, Err(Error::CannotForgeItem { level: 1, .. })),
    "a potion isn't a weapon: {potion:?}"
  );
}

#[test]
fn storage_limits_offer_a_fix_where_there_is_one() {
  let mut save = open(&sample());
  let mut fix = |edit: ConvoyEdit| {
    let edits = [Edit::Convoy(edit)];
    let rules = broken_rules(&mut save, &edits);
    let mut fixed = save.clone();
    fixed
      .edit_with_fixes(|draft| draft.make_all(&edits))
      .expect("it can be fixed");
    (rules, stored(&fixed))
  };
  let (rules, stacks) = fix(ConvoyEdit::Quantity {
    entry: 0,
    quantity: 200,
  });
  assert_eq!(rules, [Rule::StackLimit], "too many potions");
  assert_eq!(stacks[0].2, 99, "the most allowed");
  let (rules, stacks) = fix(ConvoyEdit::Forge { entry: 1, level: 9 });
  assert_eq!(rules, [Rule::ForgeLimit], "forged too far");
  assert_eq!(stacks[1].1, 7, "as far as it can be");
  let sword = HeldItem::forged(Item::IronSword, 60).expect("a weapon");
  let (rules, stacks) = fix(ConvoyEdit::Add(sword));
  assert_eq!(rules, [Rule::ForgeLimit], "forged too far");
  assert_eq!(stacks[3].1, 7, "as far as it can be");

  let mut edits = Vec::new();
  // Together with the 103 items of the sample, these are 400.
  for (entry, item) in (3..).zip([Item::Heal, Item::Mend, Item::Boots]) {
    edits.push(ConvoyEdit::Add(item.into()));
    edits.push(ConvoyEdit::Quantity {
      entry,
      quantity: 99,
    });
  }
  edits.push(ConvoyEdit::Add(Item::SilverSword.into()));
  edits.push(ConvoyEdit::Quantity {
    entry: 6,
    quantity: 99,
  });
  edits.push(ConvoyEdit::Add(Item::BraveSword.into()));
  let edits: Vec<_> = edits.into_iter().map(Edit::Convoy).collect();
  let mut full = save.clone();
  full
    .edit(|draft| draft.make_all(&edits))
    .expect("500 items fit");
  let one_more = [Edit::Convoy(ConvoyEdit::Add(Item::BraveSword.into()))];
  assert_eq!(
    broken_rules(&mut full, &one_more),
    [Rule::ConvoyLimit],
    "501 don't"
  );
}

#[test]
fn an_overfull_convoy_can_only_get_emptier() {
  let mut old = sample();
  old.convoy = vec![
    (Item::BraveSword.id().0, 0, 7, 255),
    (Item::OmegaYato.id().0, 0, 7, 250),
    (Item::Heal.id().0, 0, 20, 100),
  ];
  let mut save = Save::from_container(&old.container()).expect("save opens");
  let rules: Vec<_> = save.problems().iter().map(|p| p.rule).collect();
  let expected = [
    Rule::StackLimit,
    Rule::ForgeLimit,
    Rule::StackLimit,
    Rule::StackLimit,
    Rule::ConvoyLimit,
  ];
  assert_eq!(rules, expected, "what is wrong with it");
  assert!(
    save.problems().iter().all(|problem| problem.existing),
    "it all was before"
  );

  let applied = save
    .edit(|draft| draft.convoy().set_quantity(0, 200))
    .expect("an improvement is fine");
  let rules: Vec<_> = applied.warnings.iter().map(|p| p.rule).collect();
  assert_eq!(
    rules,
    [Rule::StackLimit, Rule::ConvoyLimit],
    "but not enough"
  );
  save
    .edit(|draft| draft.convoy().remove(0).map(drop))
    .expect("the entries after it move, and are still as bad as before");
  let one_more = [Edit::Convoy(ConvoyEdit::Quantity {
    entry: 1,
    quantity: 101,
  })];
  assert_eq!(
    broken_rules(&mut save, &one_more),
    [Rule::StackLimit],
    "worse"
  );
}

#[test]
fn what_was_forged_too_far_can_be_moved_but_not_copied() {
  let mut old = sample();
  old.convoy = vec![(Item::IronSword.id().0, 0, 20, 3)];
  let mut save = Save::from_container(&old.container()).expect("save opens");
  let sword = save.convoy()[0].held();
  let applied = save
    .edit_with_fixes(|draft| {
      draft.convoy().set_quantity(0, 2)?;
      draft.unit(TAKUMI)?.give(sword).map(drop)
    })
    .expect("one is only somewhere else");
  assert_eq!(applied.fixed, [], "it stays as it is");
  assert_eq!(applied.warnings, [], "nothing new is wrong");
  let problems = save.problems();
  assert_eq!(problems.len(), 2, "they still can't exist: {problems:?}");
  assert!(problems.iter().all(|p| p.existing), "but they did before");

  for edit in [
    Edit::Unit(TAKUMI, UnitEdit::Give(sword)),
    Edit::Convoy(ConvoyEdit::Quantity {
      entry: 0,
      quantity: 3,
    }),
  ] {
    let rules = broken_rules(&mut save, &[edit]);
    assert!(
      rules.contains(&Rule::ForgeLimit),
      "only three were: {rules:?}"
    );
  }
}

#[test]
fn a_unit_cannot_hold_what_its_slots_cannot_store() {
  let mut old = sample();
  old.convoy = vec![(Item::Vulnerary.id().0, 0, 99, 1)];
  let save = Save::from_container(&old.container());
  let mut save = save.expect("odd values open too");
  let potion = save.convoy()[0].held();
  let refused = save.edit(|draft| draft.unit(TAKUMI)?.give(potion).map(drop));
  assert!(
    matches!(refused, Err(Error::TooManyUses { uses: 99, max: 63 })),
    "{refused:?}"
  );
}

#[test]
fn every_item_can_be_handed_out_or_has_a_reason() {
  for &item in Item::ALL {
    let is_weapon = item.forge_limit().is_some();
    let restriction = item.restriction();
    let uses = item.full_uses();
    if restriction.is_some() || is_weapon {
      assert_eq!(uses, None, "{item} has no known uses");
    } else {
      assert!(uses.is_some(), "{item} has a number of uses when new");
    }
    let mut save = open(&sample());
    let given = save.edit(|draft| draft.unit(TAKUMI)?.give(item).map(drop));
    assert_eq!(given.is_ok(), restriction.is_none(), "{item}: {given:?}");
    if given.is_ok() {
      let expected = (item.to_string(), uses.unwrap_or(0), false);
      assert_eq!(carried(&save, TAKUMI), [expected], "as new");
    }
  }
  assert_eq!(Item::Yato.restriction(), Some(Restriction::Story), "Yato");
}
