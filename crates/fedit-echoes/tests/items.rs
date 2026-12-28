//! Tests for adding items to the convoys and removing them.

use fedit_echoes::Army;
use fedit_echoes::ConvoyEdit;
use fedit_echoes::Edit;
use fedit_echoes::Error;
use fedit_echoes::HeldItem;
use fedit_echoes::Item;
use fedit_echoes::Rule;
use fedit_echoes::Save;
use fedit_echoes::item::Restriction;

mod synthetic;

/// ID of an item with no known name.
const UNKNOWN: u64 = 0x0102_0304_0506_0708;

/// Returns a new item to write into a save.
fn item(item: Item) -> synthetic::Item {
  synthetic::Item {
    id: item.id().0,
    number: item.number(),
    ..Default::default()
  }
}

/// Builds a save with a few items.
///
/// Alm's convoy has an empty slot between a forged sword with a custom name and
/// a key. Celica's has an item that fedit doesn't know, then two empty slots.
fn sample() -> synthetic::Save {
  let named = synthetic::Item {
    name: 4,
    forge_level: 2,
    ..item(Item::BraveSword)
  };
  let unknown = synthetic::Item {
    id: UNKNOWN,
    number: 53,
    ..Default::default()
  };
  let unit = synthetic::Unit {
    item: Some(item(Item::Falchion)),
    ..Default::default()
  };
  synthetic::Save {
    groups: vec![(3, vec![unit])],
    convoys: [
      vec![Some(named), None, Some(item(Item::CellKey))],
      vec![Some(unknown), None, None],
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

/// Returns an edit to an army's convoy.
const fn convoy(army: Army, edit: ConvoyEdit) -> Edit {
  Edit::Convoy(army, edit)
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

#[test]
fn an_added_item_only_fills_the_first_empty_slot() {
  let mut save = open(&sample());
  let mut slots = Vec::new();
  save
    .edit(|draft| {
      slots.push(draft.convoy(Army::Alm).add(Item::IronShield)?);
      let mut celicas = draft.convoy(Army::Celica);
      slots.push(celicas.add(Item::Soup)?);
      slots.push(celicas.add(Item::Soup)?);
      assert_eq!(celicas[2], Some(Item::Soup.into()), "so far");
      Ok(())
    })
    .expect("there is room");
  assert_eq!(slots, [1, 1, 2], "the first empty slots");
  assert_eq!(save.count(Item::Soup), 2, "items don't stack");

  let mut expected = sample();
  expected.convoys[0][1] = Some(item(Item::IronShield));
  expected.convoys[1][1] = Some(item(Item::Soup));
  expected.convoys[1][2] = Some(item(Item::Soup));
  assert!(
    save.container().expect("save builds") == expected.container(),
    "nothing else changed"
  );

  for army in Army::ALL {
    let full = save.edit(|draft| draft.convoy(army).add(Item::Soup).map(drop));
    assert!(
      matches!(full, Err(Error::ConvoyFull { army: named }) if named == army),
      "{full:?}"
    );
  }
}

#[test]
fn a_removed_item_leaves_the_others_where_they_are() {
  let mut save = open(&sample());
  save
    .edit(|draft| {
      let sword = draft.convoy(Army::Alm).remove(0)?;
      assert_eq!(sword.item(), Item::BraveSword.id(), "what was there");
      assert_eq!(sword.forge_level(), 2, "with its forge level");
      let name = sword.name_number().map(u8::from);
      assert_eq!(name, Some(4), "and its name");
      draft.convoy(Army::Celica).remove(0).map(drop)
    })
    .expect("anyone can lose those");
  let mut expected = sample();
  expected.convoys[0][0] = None;
  expected.convoys[1][0] = None;
  assert!(
    save.container().expect("save builds") == expected.container(),
    "nothing else changed"
  );

  for slot in [0, 1, 3] {
    let empty =
      save.edit(|draft| draft.convoy(Army::Alm).remove(slot).map(drop));
    assert!(
      matches!(
        empty,
        Err(Error::EmptySlot { army: Army::Alm, slot: named }) if named == slot
      ),
      "{empty:?}"
    );
  }
}

#[test]
fn items_can_change_hands_within_one_edit() {
  let mut save = open(&sample());
  let items = save.convoy(Army::Alm).to_vec();
  save
    .edit(|draft| {
      for slot in [0, 2] {
        let item = draft.convoy(Army::Alm).remove(slot)?;
        draft.convoy(Army::Celica).add(item)?;
      }
      Ok(())
    })
    .expect("nothing left the save");
  let theirs = save.convoy(Army::Celica);
  assert_eq!(theirs[1..], [items[0], items[2]], "still the same items");
  assert_eq!(save.convoy(Army::Alm), [None; 3], "Alm has none of them");

  let mut values = open(&sample());
  let [Some(sword), _, Some(key)] = items[..] else {
    panic!("two items are stored: {items:?}");
  };
  let edits = [
    convoy(Army::Alm, ConvoyEdit::Remove { slot: 0 }),
    convoy(Army::Celica, ConvoyEdit::Add(sword)),
    convoy(Army::Alm, ConvoyEdit::Remove { slot: 2 }),
    convoy(Army::Celica, ConvoyEdit::Add(key)),
  ];
  values
    .edit(|draft| draft.make_all(&edits))
    .expect("allowed");
  assert!(values == save, "values do the same as methods");
}

#[test]
fn some_items_are_not_given_out_or_taken_away() {
  let mut save = open(&sample());
  let [Some(sword), ..] = save.convoy(Army::Alm) else {
    panic!("the sword is stored");
  };
  let [Some(unknown), ..] = save.convoy(Army::Celica) else {
    panic!("the unknown item is stored");
  };
  for (edit, rule) in [
    (ConvoyEdit::Add(Item::Falchion.into()), Rule::StoryItem),
    (ConvoyEdit::Add(Item::Ragnell.into()), Rule::RestrictedItem),
    (ConvoyEdit::Add(*unknown), Rule::KnownId),
    (ConvoyEdit::Add(*sword), Rule::NamedItem),
    (ConvoyEdit::Remove { slot: 2 }, Rule::StoryItem),
  ] {
    let edits = [convoy(Army::Alm, edit)];
    assert_eq!(broken_rules(&mut save, &edits), [rule], "{edit:?}");
  }
  let refused =
    save.edit(|draft| draft.convoy(Army::Alm).add(Item::Yato).map(drop));
  let refused = refused.expect_err("it is from another game").to_string();
  assert!(refused.contains("Yato: it can't be given out"), "{refused}");
}

#[test]
fn every_item_can_be_given_out_or_has_a_reason() {
  for &item in Item::ALL {
    let restriction = item.restriction();
    let mut save = open(&sample());
    let edits = [convoy(Army::Alm, ConvoyEdit::Add(item.into()))];
    let added = save.edit(|draft| draft.make_all(&edits));
    assert_eq!(added.is_ok(), restriction.is_none(), "{item}: {added:?}");
    let held = HeldItem::new(item);
    assert_eq!(held.item(), item.id(), "{item}");
    assert_eq!(held.number(), item.number(), "{item}");
    assert_eq!(held.forge_level(), 0, "{item} is new");
    assert_eq!(held.name_number(), None, "{item} is new");
    if added.is_ok() {
      assert_eq!(save.convoy(Army::Alm)[1], Some(held), "{item}");
    }
  }
  let restriction = Item::VeninEdge.restriction();
  assert_eq!(
    restriction, None,
    "it shares its number with crossover swords"
  );
  let restriction = Item::StarJacinth.restriction();
  assert_eq!(restriction, Some(Restriction::Extra), "Star Jacinth");
}
