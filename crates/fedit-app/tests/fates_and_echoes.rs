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
use fedit_app::view::Avatar;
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
      mother: 0,
    },
    ..Default::default()
  };
  let leo = fates::Unit {
    character: fedit_fates::Character::Leo.id().0,
    class: fedit_fates::Class::DarkKnightMale.id().0,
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

/// Builds a unit that supports as many characters as `len`, with points in some
/// of the places.
fn friendly(
  character: fedit_fates::Character,
  class: fedit_fates::Class,
  len: usize,
  points: &[(usize, u8)],
) -> fates::Unit {
  let mut supports = vec![0; len];
  for &(place, points) in points {
    supports[place] = points;
  }
  fates::Unit {
    character: character.id().0,
    class: class.id().0,
    supports,
    ..Default::default()
  }
}

/// Builds a Fates save with these units, who have the numbers of [`TAKUMI`] and
/// the others:
///
/// - Takumi and Oboro are married, and Kiragi is their child.
/// - Hinata has rank A and rank A+ with Subaki, who has no rank A+.
/// - Azura isn't married.
///
/// The first paralogue is open, Kiragi's is won, and those of Azura's and
/// Subaki's children are locked.
fn fates_family() -> fates::Save {
  use fedit_fates::Character as C;
  use fedit_fates::Class;
  let mut hinata = friendly(C::Hinata, Class::SamuraiMale, 19, &[(4, 14)]);
  hinata.a_plus = C::Subaki.id().0;
  let mut kiragi = friendly(C::Kiragi, Class::ArcherMale, 15, &[]);
  kiragi.ending = fates::Ending::Child {
    father: C::Takumi.id().0,
    mother: C::Oboro.id().0,
  };
  let camp = vec![
    friendly(C::Takumi, Class::ArcherMale, 19, &[(13, 18)]),
    friendly(C::Oboro, Class::SpearFighterFemale, 19, &[(3, 18)]),
    hinata,
    friendly(C::Subaki, Class::SkyKnightMale, 19, &[(4, 14)]),
    kiragi,
    friendly(C::Azura, Class::Songstress, 24, &[]),
  ];
  fates::Save {
    route: 2,
    cleared: vec![(55, 9), (84, 11)],
    places: vec![(55, 2), (77, 1), (79, 0), (84, 2), (89, 0)],
    groups: vec![(3, camp)],
    ..Default::default()
  }
}

const TAKUMI: usize = 0;
const OBORO: usize = 1;
const HINATA: usize = 2;
const SUBAKI: usize = 3;
const KIRAGI: usize = 4;
const AZURA: usize = 5;

/// Finds the support between two units, if they can have one.
fn bond(session: &Session, a: usize, b: usize) -> Option<view::Bond> {
  let bonds = session.now().bonds.into_iter();
  let mut bonds = bonds.filter(|bond| (bond.a, bond.b) == (a.min(b), a.max(b)));
  bonds.next()
}

/// Asks for a support rank between two units.
fn support(a: usize, b: usize, to: usize) -> String {
  format!(r#"{{"do":"bond","a":{a},"b":{b},"to":{to}}}"#)
}

/// Lists the paralogues that can be played.
fn open_paralogues(session: &Session) -> Vec<u8> {
  let paralogues = session.now().campaign.paralogues.into_iter();
  let open = paralogues.filter(|paralogue| paralogue.open);
  open.map(|paralogue| paralogue.number).collect()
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
fn fates_bonds_say_what_the_two_can_reach() {
  let session = open("fates_bonds", fates_family().container());
  let parents = unit(&session, KIRAGI).parents;
  let parents = parents.iter().map(|of| (of.name.as_str(), of.mother));
  assert_eq!(
    parents.collect::<Vec<_>>(),
    [("Takumi", false), ("Oboro", true)]
  );
  let between = |a, b| bond(&session, a, b).expect("they can have one");
  let married = between(TAKUMI, OBORO);
  assert_eq!((married.rank, married.top), (4, 4));
  assert_eq!(married.child.as_deref(), Some("Kiragi"));
  assert!(married.held.is_some(), "Kiragi has joined");
  let other = between(TAKUMI, AZURA);
  assert_eq!((other.rank, other.top, other.limit), (0, 4, 3));
  assert_eq!(other.limited, married.held, "for the same reason");
  let free = between(SUBAKI, AZURA);
  assert_eq!((free.top, free.limit, free.plus), (4, 4, None));
  let friends = between(HINATA, SUBAKI);
  assert_eq!((friends.rank, friends.top), (3, 3));
  assert_eq!(friends.plus, Some([true, false]));
  assert!(bond(&session, TAKUMI, KIRAGI).is_none(), "father and son");
  assert!(bond(&session, TAKUMI, SUBAKI).is_none(), "no supports");
}

#[test]
fn a_fates_marriage_opens_and_closes_paralogues() {
  let mut session = open("fates_marriage", fates_family().container());
  assert_eq!(open_paralogues(&session), [1]);
  let refused = change(&mut session, &support(TAKUMI, OBORO, 3));
  assert!(refused.is_err(), "Kiragi has joined");
  make(&mut session, &support(SUBAKI, AZURA, 4));
  assert_eq!(open_paralogues(&session), [1, 3, 13], "of both children");
  make(&mut session, &support(HINATA, AZURA, 4));
  assert_eq!(bond(&session, SUBAKI, AZURA).expect("the pair").rank, 3);
  assert_eq!(open_paralogues(&session), [1, 3], "Subaki isn't married");
  assert!(session.now().problems.is_empty());
  make(&mut session, &support(HINATA, AZURA, 0));
  assert_eq!(open_paralogues(&session), [1]);
}

#[test]
fn a_fates_unit_has_rank_a_plus_with_one_friend() {
  let mut session = open("fates_friends", fates_family().container());
  let plus = |session: &Session, a, b| {
    let bond = bond(session, a, b).expect("they can have one");
    (bond.rank, bond.plus.expect("they can have rank A+"))
  };
  let ask = |unit: usize, to: &str| {
    format!(r#"{{"do":"friend","unit":{unit},"to":{to}}}"#)
  };
  make(&mut session, &ask(SUBAKI, "2"));
  assert_eq!(plus(&session, HINATA, SUBAKI), (3, [true, true]));
  make(&mut session, &ask(HINATA, "0"));
  assert_eq!(
    plus(&session, TAKUMI, HINATA),
    (3, [false, true]),
    "rank A too"
  );
  assert_eq!(
    plus(&session, HINATA, SUBAKI),
    (3, [false, true]),
    "only one"
  );
  make(&mut session, &support(HINATA, SUBAKI, 2));
  assert_eq!(plus(&session, HINATA, SUBAKI), (2, [false, false]));
  make(&mut session, &ask(HINATA, "null"));
  assert_eq!(plus(&session, TAKUMI, HINATA), (3, [false, false]));
  assert!(
    change(&mut session, &ask(HINATA, "5")).is_err(),
    "Azura isn't a friend of the same gender"
  );
}

#[test]
fn fates_paralogues_open_when_the_story_allows_it() {
  let mut session = open("fates_paralogues", fates_family().container());
  let paralogues = session.now().campaign.paralogues;
  let kiragis = &paralogues[2];
  assert_eq!((kiragis.number, kiragis.title), (8, "A Great Hunt"));
  assert_eq!((kiragis.child, kiragis.done), (Some("Kiragi"), true));
  assert!(paralogues[1].held.is_some(), "Azura isn't married");
  let ask = |number: u8, open: bool| {
    format!(r#"{{"do":"paralogue","number":{number},"open":{open}}}"#)
  };
  make(&mut session, &ask(1, false));
  assert_eq!(open_paralogues(&session), [0; 0]);
  make(&mut session, &ask(1, true));
  assert!(!session.has_changes());
  for number in [3, 8, 22] {
    assert!(
      change(&mut session, &ask(number, true)).is_err(),
      "{number}"
    );
  }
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
  assert_eq!(now.equipped, Some(0), "the bow is back in hand");
  assert_eq!(format!("{now:?}"), before);
  assert!(!session.has_changes());
}

#[test]
fn a_fates_unit_can_be_trained() {
  let mut session = open("fates_training", fates_save().container());
  for json in [
    r#"{"do":"stat","units":[0,1],"stat":1,"to":12}"#,
    r#"{"do":"stat","units":[1],"stat":7,"to":200}"#,
    r#"{"do":"rank","unit":1,"kind":4,"to":5}"#,
    r#"{"do":"battles","unit":1,"to":20}"#,
    r#"{"do":"victories","unit":1,"to":11}"#,
    r#"{"do":"skills","unit":1,"skills":[2,30]}"#,
    r#"{"do":"learn","unit":1,"skills":[40,41]}"#,
    r#"{"do":"forget","unit":1,"skill":2}"#,
    r#"{"do":"time","to":7200}"#,
  ] {
    make(&mut session, json);
  }
  session.save().expect("save");
  let now = Session::open(session.folder()).expect("open again").now();
  let takumi = &now.units[1];
  assert_eq!((now.units[0].stats[1], takumi.stats[1]), (12, 12));
  assert_eq!(takumi.stats[7], 80, "the most there can be");
  assert_eq!(takumi.ranks[4], 5);
  assert_eq!((takumi.battles, takumi.victories), (20, 11));
  assert_eq!(takumi.skills, [30], "a forgotten skill is taken off");
  assert_eq!(takumi.learned, [1, 30, 40, 41]);
  assert_eq!(now.campaign.seconds, 7_200);
  let problems: Vec<&str> =
    now.problems.iter().map(|of| of.detail.as_str()).collect();
  assert_eq!(problems, Vec::<&str>::new());
}

#[test]
fn a_skill_only_enemies_have_cannot_be_taught() {
  let mut session = open("fates_skills", fates_save().container());
  let skills = session.catalog().skills;
  let refused = skills.iter().find(|skill| !skill.free).expect("one");
  let learn = format!(r#"{{"do":"learn","unit":1,"skills":[{}]}}"#, refused.id);
  assert!(change(&mut session, &learn).is_err(), "{}", refused.name);
  assert!(!session.has_changes());
}

#[test]
fn a_fates_weapon_can_be_equipped_and_named() {
  let mut session = open("fates_weapons", fates_save().container());
  let bow = item(&session, "Bronze Bow");
  make(&mut session, r#"{"do":"equip","unit":1,"place":1}"#);
  let now = unit(&session, 1);
  assert_eq!((now.items[0].item, now.equipped), (bow, Some(0)));
  let forge = |level: u8, name: &str| {
    format!(
      r#"{{"do":"forge","unit":1,"place":0,
        "forge":{{"level":{level},"name":"{name}"}}}}"#
    )
  };
  let made = |session: &Session| {
    let forge = unit(session, 1).items.swap_remove(0).forge;
    forge.map(|forge| (forge.level, forge.name))
  };
  make(&mut session, &forge(3, "Wind"));
  assert_eq!(made(&session), Some((3, "Wind".to_string())));
  make(&mut session, &forge(0, "Wind"));
  assert_eq!(made(&session), None, "a plain weapon has no name");
  let long = forge(1, "A name that is too long");
  assert!(change(&mut session, &long).is_err());
  make(&mut session, r#"{"do":"equip","unit":1,"place":null}"#);
  assert_eq!(unit(&session, 1).equipped, None);
}

#[test]
fn fates_items_can_be_refilled() {
  let mut session = open("fates_uses", fates_save().container());
  let vulnerary = item(&session, "Vulnerary");
  let give =
    format!(r#"{{"do":"give","unit":1,"place":0,"item":{vulnerary}}}"#);
  make(&mut session, &give);
  let uses = |session: &Session| unit(session, 1).items[0].uses;
  let full = uses(&session);
  make(&mut session, r#"{"do":"uses","unit":1,"place":0,"to":1}"#);
  assert_eq!(uses(&session), 1);
  make(&mut session, r#"{"do":"uses","unit":1,"place":0,"to":99}"#);
  assert_eq!(uses(&session), full, "never more than a new one");
  make(&mut session, r#"{"do":"uses","unit":1,"place":0,"to":0}"#);
  make(&mut session, r#"{"do":"refill","units":[0,1,2]}"#);
  assert_eq!(uses(&session), full);
}

#[test]
fn used_fates_items_join_the_new_ones_when_refilled() {
  let vulnerary = fedit_fates::Item::Vulnerary.id().0;
  let mut save = fates_save();
  save.convoy = vec![(vulnerary, 0, 1, 2), (vulnerary, 0, 3, 5)];
  let mut session = open("fates_refill", save.container());
  let key = first_key(&session, 0);
  let refill =
    format!(r#"{{"do":"storeUses","store":0,"key":"{key}","to":3}}"#);
  make(&mut session, &refill);
  assert_eq!(stored(&session, 0), [(vulnerary, 0, 7)]);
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
    format!(r#"{{"do":"give","unit":1,"place":{place},"item":{vulnerary}}}"#)
  };
  make(&mut session, &give("0"));
  assert_eq!(
    ids(&session),
    [vulnerary, bow],
    "the other one stays second"
  );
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
  let count =
    |to: u16| format!(r#"{{"do":"store","store":0,"key":"{key}","to":{to}}}"#);
  make(&mut session, &count(0));
  assert_eq!(stored(&session, 0), [(bow, 2, 2)]);
  make(&mut session, &count(4));
  let mut now = stored(&session, 0);
  now.sort_unstable();
  assert_eq!(
    now,
    [(bow, 0, 4), (bow, 2, 2)],
    "used up ones can come back"
  );
}

#[test]
fn one_weapon_of_a_fates_stack_can_be_named() {
  let mut session = open("fates_named", fates_save().container());
  let bow = item(&session, "Bronze Bow");
  let key = first_key(&session, 0);
  let name = |key: &str, level: u8, name: &str| {
    format!(
      r#"{{"do":"forgeStored","store":0,"key":"{key}",
        "forge":{{"level":{level},"name":"{name}"}}}}"#
    )
  };
  make(&mut session, &name(&key, 2, "Wind"));
  let mut now = stored(&session, 0);
  now.sort_unstable();
  assert_eq!(now, [(bow, 0, 2), (bow, 2, 1)]);
  let named = |session: &Session| {
    let store = session.now().stores.swap_remove(0);
    let mut items = store.items.into_iter();
    items.find_map(|of| Some((of.key, of.forge?.name)))
  };
  let (wind, called) = named(&session).expect("a named bow");
  assert_eq!(called, "Wind");
  make(&mut session, &name(&wind, 4, "Gale"));
  assert_eq!(named(&session).map(|of| of.1), Some("Gale".to_string()));
  let (gale, _) = named(&session).expect("a named bow");
  make(&mut session, &name(&gale, 0, ""));
  assert_eq!(named(&session), None);
  let count: u16 = stored(&session, 0).iter().map(|of| of.2).sum();
  assert_eq!(count, 3, "none is lost");
}

#[test]
fn an_echoes_unit_can_be_trained() {
  let mut session = open("echoes_training", echoes_save().container());
  for json in [
    r#"{"do":"stat","units":[0],"stat":0,"to":9}"#,
    r#"{"do":"stat","units":[0,1],"stat":1,"to":99}"#,
    r#"{"do":"battles","unit":0,"to":20}"#,
    r#"{"do":"victories","unit":0,"to":11}"#,
    r#"{"do":"time","to":7200}"#,
  ] {
    make(&mut session, json);
  }
  session.save().expect("save");
  let now = Session::open(session.folder()).expect("open again").now();
  let alm = &now.units[0];
  assert_eq!(alm.stats[..2], [9, 52]);
  assert_eq!((alm.battles, alm.victories), (20, 11));
  assert_eq!((now.campaign.seconds, now.problems.len()), (7_200, 0));
}

/// How many characters a female Corrin can support.
const PARTNERS: usize = 67;

/// Opens a Fates save in which Corrin has supports, as in every real one.
fn open_corrin(name: &str) -> Session {
  let mut save = fates_save();
  save.groups[0].1[0].supports = vec![0; PARTNERS];
  open(name, save.container())
}

/// Writes a change of what the player chose for their avatar.
fn choose(avatar: &Avatar) -> String {
  let to = serde_json::to_string(avatar).expect("plain data");
  format!(r#"{{"do":"avatar","to":{to}}}"#)
}

#[test]
fn corrin_changes_like_robin() {
  let mut session = open_corrin("fates_avatar");
  let was = session.now().avatar.expect("Corrin is in the army");
  assert_eq!((was.unit, was.name.as_str()), (0, "Tester"));
  assert_eq!(
    (was.asset, was.flaw),
    (Some(1), Some(6)),
    "Strength, Defense"
  );
  assert_eq!((was.month, was.day, was.decoration), (6, 25, Some(0)));
  let looks = session.catalog().looks.expect("Fates has an avatar");
  let last = Avatar {
    name: "Kamui".to_string(),
    build: looks.builds - 1,
    face: looks.faces - 1,
    hair: looks.hairs - 1,
    voice: looks.voices - 1,
    decoration: Some(looks.decorations - 1),
    color: "#c02040".to_string(),
    ..was
  };
  make(&mut session, &choose(&last));
  let now = session.now();
  assert_eq!(now.avatar.as_ref(), Some(&last), "the last of everything");
  assert_eq!(
    (now.units[0].name.as_str(), now.problems.len()),
    ("Kamui", 0)
  );
  assert_eq!(now.units[0].hair.as_deref(), Some("#c02040"));
  let beyond = |change: &dyn Fn(&mut Avatar)| {
    let mut avatar = was.clone();
    change(&mut avatar);
    choose(&avatar)
  };
  for beyond in [
    beyond(&|avatar| avatar.build = looks.builds),
    beyond(&|avatar| avatar.face = looks.faces),
    beyond(&|avatar| avatar.hair = looks.hairs),
    beyond(&|avatar| avatar.voice = looks.voices),
    beyond(&|avatar| avatar.decoration = Some(looks.decorations)),
  ] {
    let change = change(&mut session, &beyond);
    assert!(change.is_err(), "there is no such choice: {beyond}");
  }
}

#[test]
fn a_boon_that_was_the_bane_swaps_them() {
  let mut session = open_corrin("fates_traits");
  let was = session.now().avatar.expect("Corrin is in the army");
  let traits = |session: &Session| {
    let avatar = session.now().avatar.expect("Corrin is in the army");
    (avatar.asset, avatar.flaw)
  };
  let boon = Avatar {
    asset: was.flaw,
    ..was.clone()
  };
  make(&mut session, &choose(&boon));
  assert_eq!(traits(&session), (was.flaw, was.asset));
  session.undo();
  let bane = Avatar {
    flaw: was.asset,
    ..was
  };
  make(&mut session, &choose(&bane));
  assert_eq!(traits(&session), (was.flaw, was.asset));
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
  assert_eq!(catalog.modes[..2], ["Classic", "Casual"]);
  assert_eq!((now.campaign.mode, now.campaign.mode_held), (Some(0), None));
  assert_eq!(now.units[0].falls, Some(0));
  let sword = item(&session, "Iron Sword");
  assert_eq!(stored(&session, 0), [(sword, 0, 2), (sword, 2, 1)]);
  assert_eq!(stored(&session, 1), []);
}

/// Builds an Echoes save in which Celica holds nothing and Alm the Falchion.
///
/// Both have a class that uses swords, and Alm's convoy is that of
/// [`echoes_save`].
fn armed_echoes_save() -> echoes::Save {
  let mut save = echoes_save();
  let [celica, alm] = &mut save.groups[0].1[..] else {
    panic!("both are in the camp");
  };
  celica.class = fedit_echoes::Class::PriestessCelica.id().0;
  alm.class = fedit_echoes::Class::FighterMale.id().0;
  alm.learning = vec![(fedit_echoes::Art::Scendscale.id().0, 0)];
  alm.item = Some(echoes::Item {
    id: fedit_echoes::Item::Falchion.id().0,
    number: fedit_echoes::Item::Falchion.number(),
    ..Default::default()
  });
  save
}

/// Lists what a unit holds, with the level of each.
fn holds(session: &Session, unit: usize) -> Vec<(u16, u8)> {
  let items = session.now().units.swap_remove(unit).items;
  let level = |item: &view::Item| item.forge.as_ref().map_or(0, |of| of.level);
  items.iter().map(|item| (item.item, level(item))).collect()
}

#[test]
fn an_echoes_unit_gets_new_items_and_their_arts() {
  let mut session = open("echoes_give", armed_echoes_save().container());
  let steel = item(&session, "Steel Sword");
  let give = |place: &str, item: u16| {
    format!(r#"{{"do":"give","unit":1,"place":{place},"item":{item}}}"#)
  };
  make(&mut session, &give("null", steel));
  assert_eq!(holds(&session, 1), [(steel, 0)]);
  assert_eq!(unit(&session, 1).lessons.len(), 2, "both arts of the sword");
  make(
    &mut session,
    r#"{"do":"forge","unit":1,"place":0,"forge":{"level":5}}"#,
  );
  assert_eq!(holds(&session, 1), [(steel, 5)]);
  let silver = item(&session, "Silver Sword");
  make(&mut session, &give("0", silver));
  assert_eq!(
    holds(&session, 1),
    [(silver, 0)],
    "instead of the other one"
  );
  let lance = item(&session, "Iron Lance");
  assert!(
    change(&mut session, &give("0", lance)).is_err(),
    "no lances"
  );
  let royal = item(&session, "Royal Sword");
  assert!(
    change(&mut session, &give("0", royal)).is_err(),
    "only for Alm"
  );
  assert_eq!(holds(&session, 1), [(silver, 0)], "as before");
  make(&mut session, r#"{"do":"drop","unit":1,"place":0}"#);
  assert_eq!(holds(&session, 1), []);
  assert_eq!(stored(&session, 1), [], "it's gone");
}

#[test]
fn echoes_units_are_offered_what_they_can_hold() {
  let session = open("echoes_portable", echoes_save().container());
  let catalog = session.catalog();
  let left = catalog.items.iter().filter(|item| !item.portable);
  let left: Vec<&str> = left.map(|item| item.name).collect();
  let quest = [
    "Handmade Doll",
    "Bear Carving",
    "Black Pearl",
    "Gargoyle Ear",
  ];
  assert_eq!(left[..4], quest);
  assert_eq!(left[4..], ["Cell Key", "Boots"]);
}

#[test]
fn an_echoes_unit_trades_with_its_convoy() {
  let mut session = open("echoes_fetch", armed_echoes_save().container());
  let sword = item(&session, "Iron Sword");
  let falchion = item(&session, "Falchion");
  let forged = session.now().stores.swap_remove(0).items.swap_remove(1).key;
  let fetch =
    |unit: u8| format!(r#"{{"do":"fetch","unit":{unit},"key":"{forged}"}}"#);
  assert!(change(&mut session, &fetch(1)).is_err(), "not in Celica's");
  make(&mut session, &fetch(0));
  assert_eq!(holds(&session, 0), [(sword, 2)]);
  assert_eq!(stored(&session, 0), [(sword, 0, 2), (falchion, 0, 1)]);
  make(&mut session, r#"{"do":"stow","unit":0,"place":0}"#);
  assert_eq!(holds(&session, 0), []);
  assert_eq!(stored(&session, 0).len(), 3, "the sword is back too");
}

/// Returns the number of an Echoes class in the catalog.
fn echoes_class(class: fedit_echoes::Class) -> u16 {
  let place = fedit_echoes::Class::ALL.iter().position(|of| *of == class);
  place
    .and_then(|place| place.try_into().ok())
    .expect("a class")
}

#[test]
fn an_echoes_unit_leaves_a_weapon_it_cannot_use_in_the_convoy() {
  use fedit_echoes::Class;
  let mut session = open("echoes_class", armed_echoes_save().container());
  let before = format!("{:?}", unit(&session, 0));
  let falchion = item(&session, "Falchion");
  let to = |class: Class| {
    format!(r#"{{"do":"class","unit":0,"to":{}}}"#, echoes_class(class))
  };
  make(&mut session, &to(Class::HeroMale));
  let hero = unit(&session, 0);
  assert_eq!(hero.class, echoes_class(Class::HeroMale));
  assert_eq!(hero.level, 3, "the level stays");
  assert_eq!(holds(&session, 0), [(falchion, 0)], "heroes use swords");
  for class in [Class::ArcherMale, Class::MageMale] {
    make(&mut session, &to(class));
    assert_eq!(holds(&session, 0), [], "a {class} can't use it");
    assert_eq!(stored(&session, 0).last(), Some(&(falchion, 0, 1)));
  }
  make(&mut session, &to(Class::FighterMale));
  assert_eq!(format!("{:?}", unit(&session, 0)), before);
  assert!(!session.has_changes(), "the sword is back too");
}

#[test]
fn an_echoes_unit_takes_back_only_what_its_class_put_away() {
  use fedit_echoes::Class;
  let mut session = open("echoes_stowed", armed_echoes_save().container());
  let sword = item(&session, "Iron Sword");
  let falchion = item(&session, "Falchion");
  let to = |class: Class| {
    format!(r#"{{"do":"class","unit":0,"to":{}}}"#, echoes_class(class))
  };
  make(&mut session, r#"{"do":"stow","unit":0,"place":0}"#);
  make(&mut session, &to(Class::HeroMale));
  assert_eq!(holds(&session, 0), [], "the player put it away");
  let give = format!(r#"{{"do":"give","unit":0,"place":null,"item":{sword}}}"#);
  make(&mut session, &give);
  make(&mut session, &to(Class::ArcherMale));
  make(&mut session, &to(Class::FighterMale));
  assert_eq!(holds(&session, 0), [(sword, 0)], "the one it held last");
  let convoy = [(sword, 0, 2), (sword, 2, 1), (falchion, 0, 1)];
  assert_eq!(stored(&session, 0), convoy);
}

#[test]
fn a_hero_with_an_amiibo_gets_the_sword_back() {
  use fedit_echoes::Class;
  let mut save = armed_echoes_save();
  let alm = &mut save.groups[0].1[1];
  alm.character = fedit_echoes::Character::Marth.id().0;
  alm.class = Class::IllusoryMarth.id().0;
  let sword = fedit_echoes::Item::SteelSword;
  alm.item = Some(echoes::Item {
    id: sword.id().0,
    number: sword.number(),
    ..Default::default()
  });
  alm.learning = Vec::new();
  let mut session = open("echoes_hero", save.container());
  let sword = item(&session, "Steel Sword");
  for (class, held) in [
    (Class::MercenaryMale, vec![(sword, 0)]),
    (Class::ArcherMale, vec![]),
    (Class::IllusoryMarth, vec![(sword, 0)]),
    (Class::ArcherMale, vec![]),
  ] {
    let number = echoes_class(class);
    let to = format!(r#"{{"do":"class","unit":0,"to":{number}}}"#);
    make(&mut session, &to);
    assert_eq!(holds(&session, 0), held, "as {class}");
  }
}

#[test]
fn echoes_units_only_get_classes_of_the_base_game() {
  use fedit_echoes::Class;
  let mut session = open("echoes_classes", armed_echoes_save().container());
  let celica = unit(&session, 1);
  assert!(celica.female && celica.knows_classes);
  let own = [Class::PriestessCelica, Class::PrincessFemale, Class::Rigain];
  assert_eq!(celica.classes, own.map(echoes_class));
  let is_offered = |class: Class| {
    let number = usize::from(echoes_class(class));
    let of = &session.catalog().classes[number];
    of.male || of.female
  };
  assert!(is_offered(Class::PrincessFemale) && !is_offered(Class::Rigain));
  for class in [Class::Rigain, Class::HeroMale, Class::Balrog] {
    let number = echoes_class(class);
    let to = format!(r#"{{"do":"class","unit":1,"to":{number}}}"#);
    assert!(change(&mut session, &to).is_err(), "{class}");
  }
  assert_eq!(unit(&session, 1).class, echoes_class(own[0]), "as before");
  let falcon = echoes_class(Class::FalconKnightFemale);
  let to = format!(r#"{{"do":"class","unit":1,"to":{falcon}}}"#);
  make(&mut session, &to);
  let problems = session.now().problems;
  assert_eq!(problems.len(), 1, "it isn't one of hers: {problems:?}");
}

#[test]
fn the_falchion_stays_in_the_save() {
  let mut session = open("echoes_falchion", armed_echoes_save().container());
  let sword = item(&session, "Iron Sword");
  let falchion = item(&session, "Falchion");
  let convoy = [(sword, 0, 2), (sword, 2, 1), (falchion, 0, 1)];
  for change in [
    r#"{"do":"drop","unit":0,"place":0}"#.to_string(),
    format!(r#"{{"do":"give","unit":0,"place":0,"item":{sword}}}"#),
  ] {
    make(&mut session, &change);
    assert_eq!(stored(&session, 0), convoy, "after {change}");
    session.undo();
  }
}

#[test]
fn echoes_weapons_in_a_convoy_are_forged_one_by_one() {
  let mut session = open("echoes_forge", echoes_save().container());
  let sword = item(&session, "Iron Sword");
  let key = first_key(&session, 0);
  let forge = |key: &str, level: u8| {
    format!(
      r#"{{"do":"forgeStored","store":0,"key":"{key}","forge":{{"level":{level}}}}}"#
    )
  };
  make(&mut session, &forge(&key, 2));
  let mut now = stored(&session, 0);
  now.sort_unstable();
  assert_eq!(now, [(sword, 0, 1), (sword, 2, 2)], "with the one like it");
  assert!(change(&mut session, &forge(&key, 6)).is_err(), "up to 5");
}

#[test]
fn the_echoes_mode_changes_at_camp() {
  let mut session = open("echoes_mode", echoes_save().container());
  make(&mut session, r#"{"do":"mode","to":1}"#);
  assert_eq!(session.now().campaign.mode, Some(1), "Casual");
  session.undo();
  let mut battle = echoes_save();
  let deployed = 0;
  battle.groups[0].0 = deployed;
  let mut session = open("echoes_mode_battle", battle.container());
  assert!(session.now().campaign.mode_held.is_some());
  assert!(change(&mut session, r#"{"do":"mode","to":1}"#).is_err());
}

#[test]
fn each_echoes_convoy_changes_by_itself() {
  let mut session = open("echoes_convoy", echoes_save().container());
  let sword = item(&session, "Iron Sword");
  let key = first_key(&session, 0);
  let count =
    |to: u16| format!(r#"{{"do":"store","store":0,"key":"{key}","to":{to}}}"#);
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
fn boots_only_help_in_a_game_that_counts_them() {
  let boots = r#"{"do":"boots","unit":0,"to":2}"#;
  let mut session = open("fates_boots", fates_save().container());
  assert_eq!(session.catalog().boots, 2);
  make(&mut session, boots);
  let movement = unit(&session, 0).movement.expect("Boots count");
  assert_eq!((movement.boots, movement.tiles), (2, None));
  let mut session = open("echoes_boots", echoes_save().container());
  let result = change(&mut session, boots);
  assert!(matches!(result, Err(Error::NotYet)), "{result:?}");
  assert!(!session.has_changes());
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

#[test]
fn echoes_supports_go_as_far_as_the_story() {
  let units = [
    fedit_echoes::Character::Celica,
    fedit_echoes::Character::Mae,
    fedit_echoes::Character::Boey,
    fedit_echoes::Character::Saber,
  ];
  let army = units.map(|character| echoes::Unit {
    character: character.id().0,
    army: 2,
    ..Default::default()
  });
  let save = echoes::Save {
    act: 3,
    groups: vec![(3, army.to_vec())],
    // Celica and Mae have rank C, and Mae and Boey rank B.
    supports: vec![
      (0x77C9_522B_3AED_F86D, [1, 29, 28, 45]),
      (0x53F9_AC18_F8BC_E896, [2, 50, 50, 90]),
    ],
    ..Default::default()
  };
  let mut session = open("echoes_supports", save.container());
  let bonds = session.now().bonds;
  let ranks = |bond: &view::Bond| (bond.a, bond.b, bond.rank, bond.limit);
  let ranks: Vec<_> = bonds.iter().map(ranks).collect();
  assert_eq!(ranks, [(0, 1, 1, 3), (1, 2, 2, 2)], "nobody supports Saber");
  assert_eq!(bonds[0].limited, None);
  assert!(bonds[1].limited.is_some(), "rank A needs act 4");
  make(&mut session, &support(0, 1, 3));
  assert_eq!(session.now().bonds[0].rank, 3);
  for (a, b, to) in [(1, 2, 3), (0, 1, 4), (0, 2, 1)] {
    assert!(change(&mut session, &support(a, b, to)).is_err(), "{a} {b}");
  }
  make(&mut session, &support(0, 1, 0));
  assert_eq!(session.now().bonds[0].rank, 0);
}
