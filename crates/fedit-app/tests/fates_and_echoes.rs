//! Opens made-up Fates and Echoes saves, changes them as a screen would, and
//! looks at what a screen would show.
//!
//! No real save of either game is stored in this repository.

use std::env;
use std::fs;
use std::path;

use fedit_app::Change;
use fedit_app::Error;
use fedit_app::Session;
use fedit_app::view;
use fedit_compress;
use fedit_echoes;
use fedit_fates;

#[path = "../../fedit-echoes/tests/synthetic/mod.rs"]
mod echoes;
#[path = "../../fedit-fates/tests/synthetic/mod.rs"]
mod fates;

/// Kind of the group of units that fell in battle, in a Fates save.
const FALLEN: u8 = 4;

/// Writes slots to a folder of their own.
fn folder(
  test: &str,
  slots: &[(&str, fedit_compress::Container)],
) -> path::PathBuf {
  let folder = env::temp_dir().join(format!("fedit_app_games_{test}"));
  let _ = fs::remove_dir_all(&folder);
  fs::create_dir_all(&folder).expect("create folder");
  for (file, save) in slots {
    let bytes = fedit_compress::repack(&save.preview, &save.payload);
    fs::write(folder.join(file), bytes.expect("repack")).expect("write");
  }
  folder
}

/// Opens a save that is the only one in its folder.
fn open(test: &str, save: fedit_compress::Container) -> Session {
  Session::open(folder(test, &[("Chapter0", save)])).expect("open the save")
}

/// Reads a change the way it comes from the screen.
fn change(session: &mut Session, json: &str) -> Result<(), Error> {
  let change: Change = serde_json::from_str(json).expect("a change");
  session.change(&change)
}

/// Makes a change that must work.
fn make(session: &mut Session, json: &str) {
  if let Err(error) = change(session, json) {
    panic!("{json}: {error}");
  }
}

/// Returns a unit as it is now.
fn unit(session: &Session, number: usize) -> view::Unit {
  session.now().units.swap_remove(number)
}

/// Finds an item by name.
fn item(session: &Session, name: &str) -> u16 {
  let items = session.catalog().items;
  let item = items.iter().find(|item| item.name == name);
  item.expect("item").id
}

/// Describes what a store has: item, forge level and count.
fn stored(session: &Session, store: usize) -> Vec<(u16, u8, u16)> {
  let store = session.now().stores.swap_remove(store);
  let level = |stored: &view::Stored| {
    stored.forge.as_ref().map_or(0, |forge| forge.level)
  };
  let items = store.items.iter();
  items
    .map(|stored| (stored.item, level(stored), stored.count))
    .collect()
}

/// Returns the key of the first thing in a store.
fn first_key(session: &Session, store: usize) -> String {
  let store = session.now().stores.swap_remove(store);
  store.items[0].key.clone()
}

/// Builds a Fates save with Corrin, Takumi with a bow, his son, and a fallen
/// Leo.
fn fates_save() -> fates::Save {
  let bow = fedit_fates::Item::BronzeBow.id().0;
  let yumi = fedit_fates::Item::BrassYumi.id().0;
  let corrin = fates::Unit {
    character: fedit_fates::Character::CorrinFemale.id().0,
    class: fedit_fates::Class::NohrPrincess.id().0,
    level: 5,
    weapon_exp: [21, 1, 1, 1, 1, 1, 1, 1],
    hp: 18,
    ending: fates::Ending::Avatar { name: "Tester" },
    ..Default::default()
  };
  let takumi = fates::Unit {
    character: fedit_fates::Character::Takumi.id().0,
    class: fedit_fates::Class::ArcherMale.id().0,
    level: 12,
    exp: 40,
    gained: [3, 4, 0, 5, 6, 1, 2, 1],
    hp: 25,
    learned: vec![1, 2],
    equipped: [1, 0, 0, 0, 0],
    items: vec![(yumi, 0, 0x40), (bow, 0, 3)],
    battles: 9,
    victories: 4,
    ..Default::default()
  };
  let kiragi = fates::Unit {
    character: fedit_fates::Character::Kiragi.id().0,
    ending: fates::Ending::Child {
      father: takumi.character,
    },
    ..Default::default()
  };
  let leo = fates::Unit {
    character: fedit_fates::Character::Leo.id().0,
    ..Default::default()
  };
  fates::Save {
    frames: 60 * 3_720,
    cleared: vec![(1, 7)],
    gold: 500,
    groups: vec![(3, vec![corrin, takumi, kiragi]), (FALLEN, vec![leo])],
    convoy: vec![(bow, 0, 0, 3)],
    ..Default::default()
  }
}

/// Builds an Echoes save with one unit in each army, and a convoy for both.
fn echoes_save() -> echoes::Save {
  let unit = |character: fedit_echoes::Character, army| echoes::Unit {
    character: character.id().0,
    army,
    level: 3,
    ..Default::default()
  };
  let sword = echoes::Item {
    id: fedit_echoes::Item::IronSword.id().0,
    number: 1,
    ..Default::default()
  };
  let forged = echoes::Item {
    number: 2,
    forge_level: 2,
    ..sword
  };
  echoes::Save {
    act: 5,
    groups: vec![(
      3,
      vec![
        unit(fedit_echoes::Character::Celica, 2),
        unit(fedit_echoes::Character::Alm, 1),
      ],
    )],
    convoys: [
      vec![Some(sword), Some(forged), Some(sword), None, None],
      vec![None, None],
    ],
    ..Default::default()
  }
}

#[test]
fn a_fates_save_shows_what_it_holds() {
  let session = open("fates_shows", fates_save().container());
  let catalog = session.catalog();
  assert_eq!((catalog.game, catalog.totals), ("fates", false));
  let now = session.now();
  assert_eq!(now.campaign.chapter, "Chapter 3");
  assert_eq!(now.campaign.seconds, 3_720);
  assert_eq!(now.campaign.purses[0].amount, 500);
  assert_eq!(now.campaign.cleared[0].value, "7 turns");
  assert_eq!(now.units.len(), 3, "Leo isn't with the army");
  assert_eq!((now.away.len(), now.away[0].why), (1, "Fallen"));
  assert!(now.campaign.mode_held.is_some());
  assert_eq!(now.units[0].name, "Tester");
  let takumi = &now.units[1];
  assert_eq!(takumi.character, "takumi");
  assert_eq!(takumi.stats, [3, 4, 0, 5, 6, 1, 2, 1]);
  assert_eq!(takumi.equipped, Some(0));
  assert_eq!(takumi.items[1].forge.as_ref().map(|to| to.level), Some(3));
  assert_eq!((takumi.battles, takumi.victories), (9, 4));
  let father = &now.units[2].parents[0];
  assert_eq!((father.name.as_str(), father.unit), ("Takumi", Some(1)));
}

#[test]
fn a_fates_unit_can_change_class_and_back() {
  let mut session = open("fates_class", fates_save().container());
  let before = format!("{:?}", unit(&session, 1));
  let swordmaster = fedit_fates::Class::SwordmasterMale.id().0;
  let to = format!(r#"{{"do":"class","unit":1,"to":{swordmaster}}}"#);
  make(&mut session, &to);
  let now = unit(&session, 1);
  assert_eq!((now.class, now.level), (swordmaster.into(), 12));
  assert_eq!(now.equipped, None, "a swordmaster can't use a bow");
  let archer = fedit_fates::Class::ArcherMale.id().0;
  let back = format!(r#"{{"do":"class","unit":1,"to":{archer}}}"#);
  make(&mut session, &back);
  let now = unit(&session, 1);
  assert_eq!((now.class, now.level, now.exp), (archer.into(), 12, 40));
  session.undo();
  session.undo();
  assert_eq!(format!("{:?}", unit(&session, 1)), before);
}

#[test]
fn a_fates_unit_can_get_and_lose_items() {
  let mut session = open("fates_items", fates_save().container());
  let vulnerary = item(&session, "Vulnerary");
  let ids = |session: &Session| -> Vec<u16> {
    let items = unit(session, 1).items;
    items.iter().map(|held| held.item).collect()
  };
  let bow = ids(&session)[1];
  let give = |place: &str| {
    format!(
      r#"{{"do":"give","unit":1,"place":{place},"item":{vulnerary}}}"#
    )
  };
  make(&mut session, &give("0"));
  assert_eq!(ids(&session), [vulnerary, bow], "the other one stays second");
  make(&mut session, &give("null"));
  make(&mut session, r#"{"do":"drop","unit":1,"place":0}"#);
  assert_eq!(ids(&session), [bow, vulnerary]);
  make(
    &mut session,
    r#"{"do":"forge","unit":1,"place":0,"forge":{"level":7}}"#,
  );
  let held = unit(&session, 1).items.swap_remove(0);
  assert_eq!(held.forge.map(|forge| forge.level), Some(7));
}

#[test]
fn one_weapon_of_a_fates_stack_can_be_forged() {
  let mut session = open("fates_convoy", fates_save().container());
  let bow = item(&session, "Bronze Bow");
  let key = first_key(&session, 0);
  assert_eq!(stored(&session, 0), [(bow, 0, 3)]);
  let forge = |key: &str, level: u8| {
    format!(
      r#"{{"do":"forgeStored","store":0,"key":"{key}",
        "forge":{{"level":{level}}}}}"#
    )
  };
  make(&mut session, &forge(&key, 2));
  make(&mut session, &forge(&key, 2));
  assert_eq!(stored(&session, 0), [(bow, 0, 1), (bow, 2, 2)]);
  let count = |to: u16| {
    format!(r#"{{"do":"store","store":0,"key":"{key}","to":{to}}}"#)
  };
  make(&mut session, &count(0));
  assert_eq!(stored(&session, 0), [(bow, 2, 2)]);
  make(&mut session, &count(4));
  let mut now = stored(&session, 0);
  now.sort_unstable();
  assert_eq!(now, [(bow, 0, 4), (bow, 2, 2)], "used up ones can come back");
}

#[test]
fn an_echoes_save_shows_both_armies() {
  let session = open("echoes_shows", echoes_save().container());
  let catalog = session.catalog();
  assert_eq!(catalog.game, "echoes");
  let now = session.now();
  let units = now.units.iter();
  let units: Vec<(&str, Option<usize>)> =
    units.map(|unit| (unit.name.as_str(), unit.army)).collect();
  assert_eq!(units, [("Alm", Some(0)), ("Celica", Some(1))]);
  assert_eq!(now.campaign.mode, None, "a save doesn't say");
  let sword = item(&session, "Iron Sword");
  assert_eq!(stored(&session, 0), [(sword, 0, 2), (sword, 2, 1)]);
  assert!(stored(&session, 1).is_empty());
}

#[test]
fn each_echoes_convoy_changes_by_itself() {
  let mut session = open("echoes_convoy", echoes_save().container());
  let sword = item(&session, "Iron Sword");
  let key = first_key(&session, 0);
  let count = |to: u16| {
    format!(r#"{{"do":"store","store":0,"key":"{key}","to":{to}}}"#)
  };
  make(&mut session, &count(0));
  assert_eq!(stored(&session, 0), [(sword, 2, 1)]);
  make(&mut session, &count(4));
  let mut now = stored(&session, 0);
  now.sort_unstable();
  assert_eq!(now, [(sword, 0, 4), (sword, 2, 1)]);
  assert!(change(&mut session, &count(5)).is_err(), "five slots");
  make(
    &mut session,
    &format!(r#"{{"do":"stock","store":1,"item":{sword}}}"#),
  );
  assert_eq!(stored(&session, 1), [(sword, 0, 1)]);
}

#[test]
fn levels_of_several_units_change_together() {
  for (test, save) in [
    ("fates_levels", fates_save().container()),
    ("echoes_levels", echoes_save().container()),
  ] {
    let mut session = open(test, save);
    make(&mut session, r#"{"do":"level","units":[0,1],"to":14}"#);
    make(&mut session, r#"{"do":"exp","units":[0,1],"to":70}"#);
    for unit in &session.now().units[..2] {
      assert_eq!((unit.level, unit.exp), (14, 70), "{test}");
    }
    session.undo();
    session.undo();
    assert!(!session.has_changes());
  }
}

#[test]
fn what_a_game_does_not_have_is_refused() {
  for (test, save) in [
    ("fates_refuses", fates_save().container()),
    ("echoes_refuses", echoes_save().container()),
  ] {
    let mut session = open(test, save);
    let boots = change(&mut session, r#"{"do":"boots","unit":0,"to":1}"#);
    assert!(matches!(boots, Err(Error::NotYet)), "{test}");
    assert!(!session.has_changes());
  }
}

#[test]
fn a_folder_opens_at_a_slot_that_fedit_can_read() {
  let slots = [
    ("Chapter0", fates_save().container()),
    ("Chapter1", echoes_save().container()),
  ];
  let folder = folder("mixed", &slots);
  fs::write(folder.join("Chapter2"), b"not a save").expect("write");
  let mut session = Session::open(&folder).expect("open the folder");
  assert_eq!(session.slots().len(), 3);
  assert_ne!(session.file(), "Chapter2");
  session.switch("Chapter1").expect("open the other game");
  assert_eq!(session.catalog().game, "echoes");
  assert!(session.switch("Chapter2").is_err());
  assert_eq!(session.file(), "Chapter1", "still open");
}
