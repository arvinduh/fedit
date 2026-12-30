//! Opens copies of real saves, changes them as a screen would, and looks at
//! what a screen would show.

use std::env;
use std::fs;
use std::path;
use std::process;

use fedit_app::Change;
use fedit_app::Error;
use fedit_app::Session;
use fedit_app::view;

/// Folder with three chapter saves, two battle saves and the shared file.
const SAVES: &str = "../fedit-awakening/tests/fixtures/20200831-225628";

/// Set for the test that saves, which must not use the person's own folder.
const INNER: &str = "FEDIT_APP_TEST_SAVES";

/// Opens a slot.
fn open(file: &str) -> Session {
  let folder = path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAVES);
  Session::open(folder.join(file)).expect("open the save")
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

/// Finds a unit by name.
fn number(session: &Session, name: &str) -> usize {
  let units = session.now().units;
  let found = units.iter().position(|unit| unit.name == name);
  found.expect("unit in the army")
}

/// Returns a unit as it is now.
fn unit(session: &Session, number: usize) -> view::Unit {
  session.now().units.swap_remove(number)
}

/// Finds a class by name.
fn class(session: &Session, name: &str) -> u16 {
  let classes = session.catalog().classes;
  let class = classes.iter().find(|class| class.name == name);
  class.expect("class").id
}

/// Finds an item by name.
fn item(session: &Session, name: &str) -> u16 {
  let items = session.catalog().items;
  let item = items.iter().find(|item| item.name == name);
  item.expect("item").id
}

/// Returns the gold.
fn gold(session: &Session) -> u32 {
  let purses = session.now().campaign.purses;
  let purse = purses.iter().find(|purse| purse.money == view::Money::Gold);
  purse.expect("gold").amount
}

#[test]
fn shows_what_the_save_holds() {
  let session = open("Chapter0");
  let now = session.now();
  assert_eq!(now.units.len(), 25);
  assert_eq!(session.slots().len(), 5, "the shared file is not a slot");
  assert_eq!(session.file(), "Chapter0");
  assert_eq!(now.campaign.chapter, "Chapter 19");
  assert!(now.shared.is_some() && now.avatar.is_some());
  assert!(now.problems.is_empty(), "{:?}", now.problems);
  let chrom = &now.units[number(&session, "Chrom")];
  assert_eq!(chrom.stats, [60, 38, 4, 32, 37, 35, 34, 14]);
  assert_eq!(chrom.equipped, Some(0));
  assert!(!session.has_changes());
}

#[test]
fn a_stat_stays_above_what_the_class_adds() {
  let mut session = open("Chapter0");
  let chrom = number(&session, "Chrom");
  let json = format!(r#"{{"do":"stat","units":[{chrom}],"stat":1,"to":0}}"#);
  make(&mut session, &json);
  let now = unit(&session, chrom);
  assert_eq!(now.stats[1], now.lows[1]);
  let json = format!(r#"{{"do":"maxStats","units":[{chrom}],"stat":null}}"#);
  make(&mut session, &json);
  let now = unit(&session, chrom);
  assert_eq!(now.stats, now.caps);
}

#[test]
fn undoing_and_redoing_go_through_every_change() {
  let mut session = open("Chapter0");
  make(&mut session, r#"{"do":"money","money":"gold","to":1}"#);
  make(&mut session, r#"{"do":"money","money":"gold","to":2}"#);
  make(&mut session, r#"{"do":"money","money":"gold","to":2}"#);
  assert!(session.has_changes());
  session.undo();
  assert_eq!(gold(&session), 1, "the same again is no step");
  session.undo();
  assert_eq!(session.steps(), (false, true));
  assert!(!session.has_changes());
  session.redo();
  session.redo();
  assert_eq!(gold(&session), 2);
  session.undo();
  make(&mut session, r#"{"do":"money","money":"gold","to":3}"#);
  assert_eq!(session.steps(), (true, false), "a change ends redoing");
}

#[test]
fn a_refused_change_changes_nothing() {
  let mut session = open("Chapter0");
  let before = format!("{:?}", session.now());
  let refused = change(
    &mut session,
    r#"{"do":"money","money":"gold","to":1000000}"#,
  );
  assert!(refused.is_err());
  let chrom = number(&session, "Chrom");
  let json = format!(r#"{{"do":"skills","unit":{chrom},"skills":[17,17]}}"#);
  let refused = change(&mut session, &json).expect_err("equipped twice");
  assert!(
    refused.to_string().starts_with("Chrom: "),
    "{refused} should not name the place in the file"
  );
  assert_eq!(format!("{:?}", session.now()), before);
  assert_eq!(session.steps(), (false, false));
}

#[test]
fn changing_class_and_back_loses_nothing() {
  let mut session = open("Chapter0");
  let chrom = number(&session, "Chrom");
  let before = unit(&session, chrom);
  // Chrom carries a bow too, which is all that an archer can use.
  for (name, equipped) in [("Archer", 3), ("Cavalier", 0)] {
    let to = class(&session, name);
    let json = format!(r#"{{"do":"class","unit":{chrom},"to":{to}}}"#);
    make(&mut session, &json);
    let now = unit(&session, chrom);
    assert_eq!(now.class, to);
    assert_eq!(now.equipped, Some(equipped));
  }
  let to = before.class;
  let json = format!(r#"{{"do":"class","unit":{chrom},"to":{to}}}"#);
  make(&mut session, &json);
  assert_eq!(
    format!("{:?}", unit(&session, chrom)),
    format!("{before:?}")
  );
  assert!(!session.has_changes());
}

#[test]
fn only_weapons_get_equipped() {
  let mut session = open("Chapter0");
  let olivia = number(&session, "Olivia");
  let to = class(&session, "Cleric");
  let json = format!(r#"{{"do":"class","unit":{olivia},"to":{to}}}"#);
  make(&mut session, &json);
  let now = unit(&session, olivia);
  assert_eq!(now.items.len(), 2, "a sword and a Concoction");
  assert_eq!(now.equipped, None);
}

#[test]
fn a_class_can_be_looked_at_first() {
  let session = open("Chapter0");
  let chrom = number(&session, "Chrom");
  let archer = session
    .preview(chrom, class(&session, "Archer"))
    .expect("preview");
  assert_eq!(archer.class, class(&session, "Archer"));
  assert_ne!(unit(&session, chrom).class, archer.class);
}

#[test]
fn items_stay_in_order_and_equipped() {
  let mut session = open("Chapter0");
  let chrom = number(&session, "Chrom");
  let names = |session: &Session| -> Vec<u16> {
    let items = unit(session, chrom).items;
    items.iter().map(|carried| carried.item).collect()
  };
  let before = names(&session);
  assert_eq!(before.len(), 4);
  let spear = item(&session, "Silver Lance");
  let json =
    format!(r#"{{"do":"give","unit":{chrom},"place":null,"item":{spear}}}"#);
  make(&mut session, &json);
  let full = change(&mut session, &json);
  assert!(full.is_err(), "a sixth item doesn't fit");
  let json = format!(r#"{{"do":"equip","unit":{chrom},"place":4}}"#);
  make(&mut session, &json);
  let json = format!(r#"{{"do":"drop","unit":{chrom},"place":1}}"#);
  make(&mut session, &json);
  let mut expected = before;
  expected.remove(1);
  expected.push(spear);
  assert_eq!(names(&session), expected);
  assert_eq!(unit(&session, chrom).equipped, Some(3));
}

#[test]
fn a_weapon_can_be_forged_and_made_plain_again() {
  let mut session = open("Chapter0");
  let chrom = number(&session, "Chrom");
  let sword = item(&session, "Silver Sword");
  let json =
    format!(r#"{{"do":"give","unit":{chrom},"place":1,"item":{sword}}}"#);
  make(&mut session, &json);
  let forge = |session: &mut Session, name: &str, might: i8| {
    let json = format!(
      r#"{{"do":"forge","unit":{chrom},"place":1,
        "forge":{{"name":"{name}","might":{might},"hit":0,"crit":3}}}}"#
    );
    make(session, &json);
  };
  forge(&mut session, "", 2);
  let made = unit(&session, chrom).items[1].clone();
  let made = made.forge.expect("forged");
  assert_eq!((made.name.as_str(), made.might), ("", 2));
  forge(&mut session, "Dawn", 5);
  let forged = session.now().forged;
  assert_eq!(forged.len(), 1, "the same weapon was changed");
  assert_eq!(forged[0].carriers, [chrom]);
  assert_eq!(forged[0].forge.name, "Dawn");
  make(
    &mut session,
    &format!(r#"{{"do":"equip","unit":{chrom},"place":1}}"#),
  );
  assert_eq!(unit(&session, chrom).equipped, Some(1));
  let json = format!(
    r#"{{"do":"forge","unit":{chrom},"place":1,
      "forge":{{"name":"","might":0,"hit":0,"crit":0}}}}"#
  );
  make(&mut session, &json);
  assert!(session.now().forged.is_empty(), "nobody has it any more");
  assert!(unit(&session, chrom).items[1].forge.is_none());
}

#[test]
fn a_convoy_weapon_can_be_forged_and_unforged() {
  let mut session = open("Chapter0");
  let sword = item(&session, "Iron Sword");
  let stored = |session: &Session| {
    let convoy = session.now().stores.swap_remove(0).items;
    let found = convoy.iter().find(|stored| stored.item == sword);
    found.map_or(0, |stored| stored.count)
  };
  make(
    &mut session,
    &format!(r#"{{"do":"store","store":0,"key":"{sword}","to":90}}"#),
  );
  let json = format!(
    r#"{{"do":"forgeStored","store":0,"key":"{sword}",
      "forge":{{"name":"","might":1,"hit":0,"crit":0}}}}"#
  );
  make(&mut session, &json);
  let made = session.now().forged[0].clone();
  assert_eq!((made.uses, stored(&session)), (40, 50));
  let position = made.position;
  let json = format!(r#"{{"do":"unforge","position":{position}}}"#);
  make(&mut session, &json);
  assert!(session.now().forged.is_empty());
  assert_eq!(stored(&session), 90);
}

#[test]
fn a_new_marriage_ends_the_old_one() {
  let mut session = open("Chapter0");
  let bonds = session.now().bonds;
  let free = |bond: &&view::Bond| bond.limit == 4 && bond.held.is_none();
  let first = bonds.iter().find(free).expect("a pair that can marry");
  let second = bonds
    .iter()
    .filter(free)
    .find(|bond| bond.b != first.b && [bond.a, bond.b].contains(&first.a))
    .expect("another partner");
  for bond in [first, second] {
    let (a, b) = (bond.a, bond.b);
    make(
      &mut session,
      &format!(r#"{{"do":"bond","a":{a},"b":{b},"to":4}}"#),
    );
  }
  let rank = |of: &view::Bond| {
    let bonds = session.now().bonds;
    let same = bonds.iter().find(|bond| (bond.a, bond.b) == (of.a, of.b));
    same.expect("the pair").rank
  };
  assert_eq!((rank(first), rank(second)), (3, 4));
  let problems = session.now().problems.len();
  assert_eq!(
    problems,
    session.saved().problems.len(),
    "paralogues follow"
  );
}

#[test]
fn units_on_the_battle_map_cannot_change() {
  let session = open("Map1");
  let now = session.now();
  assert!(now.units.iter().any(|unit| unit.locked));
  assert!(now.campaign.mode_held.is_some());
}

#[test]
fn saves_and_backs_up() {
  if env::var_os(INNER).is_some() {
    return;
  }
  // The backup goes to the person's data folder, which only another process
  // can be given another place for.
  let folder = env::temp_dir().join("fedit_app_saves");
  let _ = fs::remove_dir_all(&folder);
  let program = env::current_exe().expect("path of this test");
  let status = process::Command::new(program)
    .args(["--exact", "inner_saves", "--ignored"])
    .env(INNER, &folder)
    .env("XDG_DATA_HOME", &folder)
    .env("LOCALAPPDATA", &folder)
    .status()
    .expect("run the test");
  assert!(status.success());
  assert!(
    folder.join("fedit/backups").is_dir(),
    "the old file is kept"
  );
}

#[test]
#[ignore = "run by saves_and_backs_up"]
fn inner_saves() {
  let folder = path::PathBuf::from(env::var_os(INNER).expect("a folder"));
  let saves = folder.join("saves");
  fs::create_dir_all(&saves).expect("create folder");
  let from = path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAVES);
  for file in ["Chapter0", "Chapter1", "Global"] {
    fs::copy(from.join(file), saves.join(file)).expect("copy");
  }
  let mut session = Session::open(saves.join("Chapter0")).expect("open");
  make(&mut session, r#"{"do":"money","money":"gold","to":777}"#);
  make(
    &mut session,
    r#"{"do":"shared","to":
      {"cleared":true,"lunaticPlus":true,"japanese":false}}"#,
  );
  let refused = session.switch("Chapter1").expect_err("unsaved changes");
  assert!(matches!(refused, Error::Unsaved));
  session.save().expect("save");
  assert!(!session.has_changes());
  session.switch("Chapter1").expect("open the other slot");
  session.switch("Chapter0").expect("open the first again");
  let now = session.now();
  assert_eq!(gold(&session), 777);
  assert!(now.shared.expect("shared file").lunatic_plus);
}

#[test]
fn robin_goes_by_the_name_the_player_chose() {
  let mut session = open("Chapter0");
  let mut avatar = session.now().avatar.expect("Robin is in the army");
  assert_eq!(avatar.name, "Robin");
  avatar.name = "Mark".to_string();
  let to = serde_json::to_string(&avatar).expect("plain data");
  make(&mut session, &format!(r#"{{"do":"avatar","to":{to}}}"#));
  let robin = number(&session, "Mark");
  assert_eq!(session.now().units[robin].character, "robin_f");
}
