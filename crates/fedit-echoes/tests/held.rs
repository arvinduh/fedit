//! Tests for the items that units hold, and for forging.

use fedit_echoes::Army;
use fedit_echoes::Art;
use fedit_echoes::Character;
use fedit_echoes::Class;
use fedit_echoes::ConvoyEdit;
use fedit_echoes::Edit;
use fedit_echoes::Error;
use fedit_echoes::Group;
use fedit_echoes::HeldItem;
use fedit_echoes::Item;
use fedit_echoes::Rule;
use fedit_echoes::Save;
use fedit_echoes::UnitEdit;
use fedit_echoes::UnitId;
use fedit_echoes::WeaponKind;
use fedit_echoes::unit::LearningArt;

mod synthetic;

/// Alm, who holds his sword.
const ALM: UnitId = UnitId {
  group: Group::Camp,
  index: 0,
};

/// Gray, a mercenary with empty hands.
const GRAY: UnitId = UnitId {
  group: Group::Camp,
  index: 1,
};

/// Kliff, a mage with empty hands.
const KLIFF: UnitId = UnitId {
  group: Group::Camp,
  index: 2,
};

/// Returns an item to write into a save.
fn item(item: Item, forge_level: u8) -> synthetic::Item {
  synthetic::Item {
    id: item.id().0,
    number: item.number(),
    forge_level,
    ..Default::default()
  }
}

/// Lists arts with their progress, as a unit stores them.
fn learning(arts: &[(Art, u8)]) -> Vec<(u64, u8)> {
  let stored = arts.iter().map(|(art, progress)| (art.id().0, *progress));
  stored.collect()
}

/// Builds a save with three units, and with a few things in Alm's convoy.
fn sample() -> synthetic::Save {
  let unit = |character: Character, class: Class| synthetic::Unit {
    character: character.id().0,
    class: class.id().0,
    ..Default::default()
  };
  let alm = synthetic::Unit {
    learned: vec![Art::Subdue.id().0],
    learning: learning(&[
      (Art::Swap, 3),
      (Art::DoubleLion, 0),
      (Art::Scendscale, 6),
    ]),
    item: Some(item(Item::RoyalSword, 3)),
    ..unit(Character::Alm, Class::FighterMale)
  };
  let gray = synthetic::Unit {
    learned: vec![Art::Sunder.id().0],
    learning: learning(&[(Art::Tigerstance, 5), (Art::Shove, 2)]),
    ..unit(Character::Gray, Class::MercenaryMale)
  };
  let kliff = unit(Character::Kliff, Class::MageMale);
  synthetic::Save {
    groups: vec![(3, vec![alm, gray, kliff])],
    convoys: [
      vec![
        Some(item(Item::SteelLance, 1)),
        Some(item(Item::IronShield, 0)),
        Some(item(Item::PythonsBow, 2)),
        None,
      ],
      vec![None],
    ],
    ..Default::default()
  }
}

/// Opens a save.
fn open(save: &synthetic::Save) -> Save {
  let save = Save::from_container(&save.container());
  save.expect("synthetic save opens")
}

/// Checks that a save has the same bytes as one that was built.
fn assert_same(save: &Save, expected: &synthetic::Save) {
  let container = save.container().expect("save builds");
  assert!(container == expected.container(), "nothing else changed");
}

/// Returns the first problem that keeps an edit from being made.
fn broken_rule(save: &mut Save, edits: &[Edit]) -> (Rule, String) {
  let before = save.clone();
  let result = save.edit(|draft| draft.make_all(edits));
  assert!(*save == before, "a refused edit changes nothing: {edits:?}");
  let Err(Error::Rejected(rejected)) = result else {
    panic!("{edits:?} should break a rule: {result:?}");
  };
  let problem = rejected.blocking().next().expect("one blocks it");
  (problem.rule, problem.to_string())
}

/// Returns the edit that gives a unit a new item.
fn give(unit: UnitId, item: Item) -> Edit {
  Edit::Unit(unit, UnitEdit::Give(item.into()))
}

#[test]
fn a_unit_learns_the_arts_of_what_it_is_given() {
  let mut save = open(&sample());
  let applied = save
    .edit(|draft| {
      let slot = draft.unit(GRAY)?.give(Item::Zweihander)?;
      assert_eq!(slot, 0, "the only one the game uses");
      Ok(())
    })
    .expect("a mercenary uses swords");
  assert_eq!(applied.warnings, [], "nothing is odd about it");

  let mut expected = sample();
  let gray = &mut expected.groups[0].1[1];
  gray.item = Some(item(Item::Zweihander, 0));
  // It knows Sunder. Its progress with Tigerstance stays, but moves to the end.
  gray.learning =
    learning(&[(Art::Shove, 2), (Art::Penetrate, 0), (Art::Tigerstance, 5)]);
  assert_same(&save, &expected);

  let full = save.edit(|draft| draft.unit(GRAY)?.give(Item::Soup).map(drop));
  let full = full.expect_err("it holds something");
  assert!(matches!(full, Error::InventoryFull { .. }), "{full:?}");
  assert!(full.to_string().starts_with("Gray already"), "{full}");
}

#[test]
fn arts_without_progress_leave_with_the_item() {
  let mut save = open(&sample());
  save
    .edit(|draft| {
      let sword = draft.unit(ALM)?.take(0)?;
      assert_eq!(sword.item(), Item::RoyalSword.id(), "what it held");
      assert_eq!(sword.forge_level(), 3, "as it was forged");
      draft.convoy(Army::Celica).add(sword).map(drop)
    })
    .expect("it can be stored");
  let mut expected = sample();
  let alm = &mut expected.groups[0].1[0];
  alm.item = None;
  alm.learning = learning(&[(Art::Swap, 3), (Art::Scendscale, 6)]);
  expected.convoys[1][0] = Some(item(Item::RoyalSword, 3));
  assert_same(&save, &expected);

  save
    .edit(|draft| {
      let sword = draft.convoy(Army::Celica).remove(0)?;
      draft.unit(ALM)?.give(sword).map(drop)
    })
    .expect("it is Alm's");
  assert_same(&save, &sample());

  for (unit, slot) in [(GRAY, 0), (ALM, 1), (ALM, 2)] {
    let nothing = save.edit(|draft| draft.unit(unit)?.take(slot).map(drop));
    let nothing = nothing.expect_err("there is nothing");
    assert!(matches!(nothing, Error::NothingHeld { .. }), "{nothing:?}");
  }
}

/// While a unit holds an item, the game can also list the arts it already knows
/// from it, with this progress.
#[test]
fn arts_that_were_learned_are_not_learned_again() {
  let mut sample = sample();
  let alm = &mut sample.groups[0].1[0];
  alm.learning.insert(0, (Art::Subdue.id().0, 255));
  let mut save = open(&sample);
  save
    .edit(|draft| {
      let sword = draft.unit(ALM)?.take(0)?;
      draft.unit(ALM)?.give(sword).map(drop)
    })
    .expect("it gets it back");
  let unit = save.unit(ALM).expect("Alm is there");
  let arts = unit.learning_arts().iter().map(LearningArt::art);
  let arts: Vec<_> = arts.collect();
  let expected = [Art::Swap, Art::DoubleLion, Art::Scendscale];
  assert_eq!(arts, expected.map(Art::id), "without Subdue");
}

#[test]
fn values_do_the_same_as_methods() {
  let mut save = open(&sample());
  let sword = save.unit(ALM).and_then(|unit| unit.item(0));
  let sword = sword.expect("Alm holds one");
  save
    .edit(|draft| {
      draft.unit(ALM)?.take(0)?;
      draft.unit(ALM)?.give(Item::IronShield)?;
      draft.unit(KLIFF)?.give(Item::MageRing)?;
      draft.convoy(Army::Celica).add(sword)?;
      draft.convoy(Army::Alm).forge(0, 5)
    })
    .expect("allowed");
  let mut values = open(&sample());
  let edits = [
    Edit::Unit(ALM, UnitEdit::Take { slot: 0 }),
    give(ALM, Item::IronShield),
    give(KLIFF, Item::MageRing),
    Edit::Convoy(Army::Celica, ConvoyEdit::Add(sword)),
    Edit::Convoy(Army::Alm, ConvoyEdit::Forge { slot: 0, level: 5 }),
  ];
  values
    .edit(|draft| draft.make_all(&edits))
    .expect("allowed");
  assert!(values == save, "the same save");
}

#[test]
fn units_only_get_weapons_they_can_use() {
  let mut save = open(&sample());
  for (edit, detail) in [
    (give(KLIFF, Item::IronSword), "Mage isn't a class for"),
    (give(GRAY, Item::IronBow), "Mercenary isn't a class for"),
    (give(GRAY, Item::DevilAxe), "Mercenary isn't a class for"),
    (give(GRAY, Item::RoyalSword), "only Alm can"),
    (give(GRAY, Item::BelovedZofia), "only Celica can"),
  ] {
    let (rule, problem) = broken_rule(&mut save, &[edit]);
    assert_eq!(rule, Rule::EquippedItem, "{problem}");
    assert!(problem.contains(detail), "{problem}");
  }
  let (rule, _) = broken_rule(&mut save, &[give(GRAY, Item::Ragnell)]);
  assert_eq!(rule, Rule::RestrictedItem, "it is from another game");
  let take = Edit::Unit(ALM, UnitEdit::Take { slot: 0 });
  save.edit(|draft| draft.make(&take)).expect("it can go");

  // What a unit already held is its own business.
  let mut odd = sample();
  odd.groups[0].1[2].item = Some(item(Item::IronBow, 0));
  assert_eq!(open(&odd).problems(), [], "a mage with a bow");
}

#[test]
fn an_unknown_item_stays_with_its_owner() {
  let mut sample = sample();
  sample.groups[0].1[0].item = Some(synthetic::Item {
    id: 0x0102_0304_0506_0708,
    number: 53,
    ..Default::default()
  });
  let mut save = open(&sample);
  let moved = save.edit(|draft| {
    let what = draft.unit(ALM)?.take(0)?;
    draft.unit(GRAY)?.give(what).map(drop)
  });
  let refused = moved.expect_err("nobody knows if Gray can use it");
  let refused = refused.to_string();
  assert!(
    refused.contains("fedit doesn't know what it is"),
    "{refused}"
  );
  save
    .edit(|draft| {
      let what = draft.unit(ALM)?.take(0)?;
      draft.convoy(Army::Alm).add(what).map(drop)
    })
    .expect("it can be stored");
}

#[test]
fn an_art_that_cannot_be_added_gives_a_warning() {
  let mut save = open(&sample());
  let applied = save
    .edit(|draft| draft.unit(KLIFF)?.give(Item::FugueShield).map(drop))
    .expect("allowed");
  let [problem] = &applied.warnings[..] else {
    panic!("one warning: {applied:?}");
  };
  assert_eq!(problem.rule, Rule::ItemArts, "{problem}");
  assert!(problem.to_string().contains("Coral Cover"), "{problem}");
  let stored = save.container().expect("save builds");
  let save = Save::from_container(&stored).expect("it opens again");
  assert_eq!(save.problems(), [], "the save itself is fine");
}

#[test]
fn weapons_are_forged_up_to_their_limit() {
  let mut save = open(&sample());
  save
    .edit(|draft| {
      draft.unit(ALM)?.forge(0, 1)?;
      draft.convoy(Army::Alm).forge(0, 5)?;
      draft.convoy(Army::Alm).forge(2, 5)
    })
    .expect("within the limits");
  let mut expected = sample();
  expected.groups[0].1[0].item = Some(item(Item::RoyalSword, 1));
  expected.convoys[0][0] = Some(item(Item::SteelLance, 5));
  expected.convoys[0][2] = Some(item(Item::PythonsBow, 5));
  assert_same(&save, &expected);

  let applied = save
    .edit_with_fixes(|draft| {
      draft.unit(ALM)?.forge(0, 4)?;
      draft.convoy(Army::Alm).forge(0, 15)
    })
    .expect("allowed with fixes");
  let rules = applied.fixed.iter().map(|problem| problem.rule);
  let rules: Vec<_> = rules.collect();
  assert_eq!(rules, [Rule::ForgeLimit; 2], "both were too much");
  expected.groups[0].1[0].item = Some(item(Item::RoyalSword, 3));
  assert_same(&save, &expected);

  for (slot, level) in [(0, 16), (1, 1)] {
    let refused = save.edit(|draft| draft.convoy(Army::Alm).forge(slot, level));
    let refused = refused.expect_err("it has no place");
    assert!(
      matches!(refused, Error::CannotForgeItem { .. }),
      "{refused:?}"
    );
  }
  let empty = save.edit(|draft| draft.convoy(Army::Alm).forge(3, 1));
  assert!(matches!(empty, Err(Error::EmptySlot { .. })), "{empty:?}");
  let empty = save.edit(|draft| draft.unit(GRAY)?.forge(0, 1));
  assert!(matches!(empty, Err(Error::NothingHeld { .. })), "{empty:?}");
}

#[test]
fn a_forged_shield_can_be_repaired() {
  let mut sample = sample();
  sample.convoys[0][1] = Some(item(Item::IronShield, 15));
  let mut save = open(&sample);
  let problems = save.problems();
  let [problem] = &problems[..] else {
    panic!("one problem: {problems:?}");
  };
  assert_eq!(problem.rule, Rule::ForgeLimit, "{problem}");
  let fix = problem.fixes[0].edit;
  save.edit(|draft| draft.make(&fix)).expect("it helps");
  assert_eq!(save.problems(), [], "nothing is left");
}

#[test]
fn what_was_forged_too_far_can_be_moved_but_not_copied() {
  let mut sample = sample();
  sample.groups[0].1[0].item = Some(item(Item::RoyalSword, 15));
  let mut save = open(&sample);
  let mut sword = None;
  let applied = save
    .edit_with_fixes(|draft| {
      let taken = draft.unit(ALM)?.take(0)?;
      sword = Some(taken);
      draft.convoy(Army::Alm).add(taken).map(drop)
    })
    .expect("it is only somewhere else");
  assert_eq!(applied.fixed, [], "it stays as it is");
  assert_eq!(applied.warnings, [], "nothing new is wrong");
  let problems = save.problems();
  assert_eq!(problems.len(), 1, "it still can't exist: {problems:?}");
  assert!(problems[0].existing, "but it did before");

  let sword = sword.expect("Alm had it");
  let another = [Edit::Unit(ALM, UnitEdit::Give(sword))];
  let (rule, _) = broken_rule(&mut save, &another);
  assert_eq!(rule, Rule::ForgeLimit, "there was only one");
}

#[test]
fn the_tables_agree_with_each_other() {
  for &item in Item::ALL {
    let kind = item.weapon_kind();
    let limit = item.forge_limit();
    assert_eq!(kind.is_some(), limit.is_some(), "{item}: only weapons");
    for (place, art) in item.arts().iter().enumerate() {
      let others = &item.arts()[..place];
      assert!(!others.contains(art), "{item} has {art} twice");
    }
    if item.restriction().is_none() && item.arts().is_empty() {
      assert!(
        limit != Some(5),
        "{item} is an ordinary weapon without arts"
      );
    }
    if let Some(limit) = limit {
      let forged = HeldItem::forged(item, limit).expect("it is a weapon");
      assert_eq!(forged.forge_level(), limit, "{item}");
      assert_eq!(forged.item(), item.id(), "{item}");
    }
    let too_high = HeldItem::forged(item, 16);
    assert!(too_high.is_err(), "{item}: {too_high:?}");
  }
  for kind in WeaponKind::ALL {
    let mut classes = Class::ALL.iter();
    let is_used = classes.any(|class| class.can_use(kind));
    assert_eq!(is_used, kind != WeaponKind::Axe, "{kind}");
  }
}
