//! Integration tests for reading Fates chapter saves.

mod synthetic;

use fedit_compress;
use fedit_fates;
use fedit_fates::Group;
use fedit_fates::campaign;
use fedit_fates::chapter;
use fedit_fates::character;
use fedit_fates::class;
use fedit_fates::item;
use fedit_fates::stat;
use fedit_fates::unit;
use fedit_save;

/// A real Awakening save.
const AWAKENING: &[u8] = include_bytes!(
  "../../fedit-awakening/tests/fixtures/20200831-225628/Chapter0"
);

/// Reads a synthetic save.
fn read(
  save: &synthetic::Save,
) -> Result<fedit_fates::Save, fedit_fates::Error> {
  fedit_fates::Save::from_container(&save.container())
}

/// Reads a save that holds only this unit.
fn read_unit(unit: synthetic::Unit) -> unit::Unit {
  let save = synthetic::Save {
    groups: vec![(3, vec![unit])],
    ..Default::default()
  };
  let save = read(&save).expect("valid save");
  let (_, unit) = save.units().next().expect("one unit");
  unit.clone()
}

/// A save with something in every block.
fn full_save() -> synthetic::Save {
  let avatar = synthetic::Unit {
    position: (4, 9),
    supports: vec![1, 2, 3],
    items: vec![(300, 7, 0x43)],
    ending: synthetic::Ending::Avatar { name: "Tester" },
    ..Default::default()
  };
  let child = synthetic::Unit {
    character: 0x0123,
    supports: vec![9],
    ending: synthetic::Ending::Child {
      father: 0x0102,
      mother: 0x0304,
    },
    ..Default::default()
  };
  synthetic::Save {
    cleared: vec![(2, 5), (3, 12)],
    groups: vec![
      (0, vec![avatar]),
      (3, vec![child, synthetic::Unit::default()]),
      (6, vec![synthetic::Unit::default()]),
    ],
    weapon_names: vec![(5, "Poke"), (6, "")],
    convoy: vec![(300, 0, 2, 1), (17, 0, 3, 40)],
    ..Default::default()
  }
}

#[test]
fn reads_a_packed_file() {
  let built = full_save().container();
  let file = fedit_compress::repack(&built.preview, &built.payload)
    .expect("pack the save");
  let save = fedit_fates::Save::from_bytes(&file).expect("valid save");
  assert_eq!(save.units().count(), 4, "units in every group");
}

#[test]
fn reads_the_preview() {
  let save = read(&synthetic::Save {
    avatar_name: "カムイ",
    battle_prep: true,
    ..Default::default()
  })
  .expect("valid save");
  assert_eq!(save.preview().avatar_name(), "カムイ", "avatar name");
  assert_eq!(save.preview().chapter_label(), "Chapter 3", "label");
  assert_eq!(save.preview().chapter_title(), "A Made-Up Title", "title");
  assert!(save.preview().is_battle_prep(), "battle prep");
}

#[test]
fn reads_campaign_progress() {
  let save = read(&synthetic::Save {
    frames: 60 * 3_725 + 59,
    chapter: 24,
    cleared: vec![(2, 5), (3, 12)],
    difficulty: 1,
    route: 2,
    gold: 123_456,
    ..Default::default()
  })
  .expect("valid save");
  assert_eq!(save.play_time().as_secs(), 3_725, "play time");
  assert_eq!(save.chapter(), chapter::ChapterId(24), "chapter");
  assert_eq!(save.difficulty(), campaign::Difficulty::Hard, "difficulty");
  assert_eq!(save.route(), campaign::Route::Revelation, "route");
  assert_eq!(save.gold(), 123_456, "gold");
  let cleared: Vec<_> = save
    .cleared_chapters()
    .iter()
    .map(|cleared| (cleared.chapter().0, cleared.turns()))
    .collect();
  assert_eq!(cleared, [(2, 5), (3, 12)], "cleared chapters");
}

#[test]
fn mode_ignores_the_flags_that_change_during_play() {
  let cases = [
    (0x00, campaign::Mode::Classic),
    (0x13, campaign::Mode::Classic),
    (0x04, campaign::Mode::Casual),
    (0x06, campaign::Mode::Casual),
    (0x08, campaign::Mode::Phoenix),
  ];
  for (death_flags, mode) in cases {
    let save = synthetic::Save {
      death_flags,
      ..Default::default()
    };
    let save = read(&save).expect("valid save");
    assert_eq!(save.mode(), mode, "flags {death_flags:#04x}");
  }
}

#[test]
fn reads_groups_in_order() {
  let save = read(&full_save()).expect("valid save");
  let mut groups: Vec<(Group, usize)> = Vec::new();
  for (id, unit) in save.units() {
    assert_eq!(save.unit(id), Some(unit), "{id} finds the same unit");
    match groups.last_mut() {
      Some((group, count)) if *group == id.group => *count += 1,
      _ => groups.push((id.group, 1)),
    }
  }
  assert_eq!(
    groups,
    [
      (Group::Deployed, 1),
      (Group::Camp, 2),
      (Group::KilledByStory, 1),
    ],
    "groups"
  );
}

#[test]
fn reads_a_unit() {
  let unit = read_unit(synthetic::Unit {
    character: 0x0123,
    class: 45,
    level: 12,
    exp: 67,
    einherjar: true,
    gained: [9, 8, 7, 6, 5, 4, 3, -2],
    weapon_exp: [10, 20, 30, 40, 50, 60, 70, 80],
    supports: vec![0, 18, 4],
    battles: 300,
    victories: 299,
    ..Default::default()
  });
  assert_eq!(
    unit.character(),
    character::CharacterId(0x0123),
    "character"
  );
  assert_eq!(unit.class(), class::ClassId(45), "class");
  assert_eq!((unit.level(), unit.exp()), (12, 67), "level");
  assert!(unit.is_einherjar(), "einherjar");
  let gained = stat::Stats {
    hp: 9,
    strength: 8,
    magic: 7,
    skill: 6,
    speed: 5,
    luck: 4,
    defense: 3,
    resistance: -2,
  };
  assert_eq!(unit.gained_stats(), gained, "gained stats");
  assert_eq!(unit.statue_stats(), stat::Stats::default(), "statue stats");
  let weapon_exp = unit::WeaponExp {
    sword: 10,
    lance: 20,
    axe: 30,
    shuriken: 40,
    bow: 50,
    tome: 60,
    staff: 70,
    stone: 80,
  };
  assert_eq!(unit.weapon_exp(), weapon_exp, "weapon experience");
  assert_eq!(unit.support_points(), [0, 18, 4], "supports");
  assert_eq!((unit.battles(), unit.victories()), (300, 299), "record");
  assert_eq!(unit.position(), None, "not on the map");
  assert_eq!(unit.origin(), &unit::Origin::Standard, "origin");
}

#[test]
fn reads_skills() {
  let unit = read_unit(synthetic::Unit {
    equipped: [159, 0, 8, 0, 0],
    learned: vec![0, 1, 8, 159],
    ..Default::default()
  });
  let equipped = unit.equipped_skills().map(|skill| skill.map(|id| id.0));
  assert_eq!(equipped, [Some(159), None, Some(8), None, None], "equipped");
  let learned: Vec<_> = unit.learned_skills().map(|id| id.0).collect();
  assert_eq!(learned, [1, 8, 159], "learned, without the empty skill");
}

#[test]
fn reads_items_and_their_names() {
  let unit = synthetic::Unit {
    items: vec![(300, 7, 0x43), (17, 0, 3), (18, 1, 0)],
    ..Default::default()
  };
  let save = read(&synthetic::Save {
    groups: vec![(3, vec![unit])],
    weapon_names: vec![(0, "Other"), (5, "Poke")],
    convoy: vec![(301, 2, 200, 40)],
    ..Default::default()
  })
  .expect("valid save");

  let (_, unit) = save.units().next().expect("one unit");
  let [Some(named), Some(plain), Some(odd), None, None] = unit.inventory()
  else {
    panic!("three slots are filled: {:?}", unit.inventory());
  };
  assert_eq!(named.item(), item::ItemId(300), "item");
  assert_eq!(named.forge_or_uses(), 3, "forge level");
  assert!(named.is_equipped(), "equipped");
  let name = named.name_id().and_then(|id| save.weapon_name(id));
  assert_eq!(name.as_deref(), Some("Poke"), "name");
  assert!(!plain.is_equipped(), "not equipped");
  assert_eq!(plain.name_id(), None, "no name");
  assert_eq!(odd.name_id(), None, "one is not a name");

  let [stored] = save.convoy() else {
    panic!("one stack is stored: {:?}", save.convoy());
  };
  assert_eq!(stored.item(), item::ItemId(301), "stored item");
  assert_eq!(stored.forge_or_uses(), 200, "stored uses");
  assert_eq!(stored.quantity(), 40, "stored quantity");
  let name = stored.name_id().and_then(|id| save.weapon_name(id));
  assert_eq!(name.as_deref(), Some("Other"), "stored name");
}

#[test]
fn units_of_different_lengths_line_up() {
  let save = read(&full_save()).expect("valid save");
  let units: Vec<_> = save.units().map(|(_, unit)| unit).collect();
  assert_eq!(units[0].position(), Some((4, 9)), "deployed avatar");
  let unit::Origin::Avatar(avatar) = units[0].origin() else {
    panic!("first unit is the avatar: {:?}", units[0].origin());
  };
  assert_eq!(avatar.name(), "Tester", "avatar name");
  let unit::Origin::Child(child) = units[1].origin() else {
    panic!("second unit is a child: {:?}", units[1].origin());
  };
  assert_eq!(child.father(), character::CharacterId(0x0102), "father");
  assert_eq!(child.mother(), character::CharacterId(0x0304), "mother");
  assert_eq!(units[2].origin(), &unit::Origin::Standard, "after a child");
}

#[test]
fn keeps_blocks_it_does_not_understand() {
  let built = full_save().container();
  let save = fedit_fates::Save::from_container(&built).expect("valid save");
  assert_eq!(
    save.container().expect("save builds").payload,
    built.payload,
    "every byte is kept"
  );
  let mut others = save.other_blocks();
  let shop = others.find(|(tag, _)| *tag == fedit_save::Tag(*b"POHS"));
  let (_, shop) = shop.expect("an unread block can still be looked up");
  assert_eq!(shop, b"POHS\x06", "as it was");
}

#[test]
fn every_byte_is_kept_whatever_it_is() {
  let whole = full_save().container();
  let header = whole.preview.len();
  let mut opened = 0;
  for at in 0..header + whole.payload.len() {
    for flip in [0x01, 0x80, 0xFF] {
      let mut changed = whole.clone();
      let byte = match at.checked_sub(header) {
        Some(at) => &mut changed.payload[at],
        None => &mut changed.preview[at],
      };
      *byte ^= flip;
      // Some values are refused, but none can be changed without a word.
      let save = fedit_fates::Save::from_container(&changed);
      if let Ok(save) = save {
        let built = save.container().expect("save builds");
        assert!(built == changed, "byte {at} with {flip:#04X} flipped");
        opened += 1;
      }
    }
  }
  assert!(opened > 1000, "only {opened} of them opened");
}

#[test]
fn refuses_other_saves() {
  let awakening = fedit_fates::Save::from_bytes(AWAKENING);
  assert!(
    matches!(
      awakening,
      Err(fedit_fates::Error::WrongGame {
        found: fedit_save::Game::Awakening
      })
    ),
    "an Awakening save: {awakening:?}"
  );

  let echoes = [b"2RSU".to_vec(), b"TINU".to_vec(), b"ILER".to_vec()];
  let echoes = synthetic::container(vec![0; 0xC0], &echoes);
  let echoes = fedit_fates::Save::from_container(&echoes);
  assert!(
    matches!(
      echoes,
      Err(fedit_fates::Error::WrongGame {
        found: fedit_save::Game::Echoes
      })
    ),
    "an Echoes save: {echoes:?}"
  );

  let global = [b"1ULG".to_vec(), b"41GL".to_vec()];
  let mut global = synthetic::container(vec![], &global);
  global.kind = fedit_compress::ContainerKind::Global;
  let global = fedit_fates::Save::from_container(&global);
  assert!(
    matches!(global, Err(fedit_fates::Error::NotChapterSave)),
    "the Global file: {global:?}"
  );

  let mut blocks = synthetic::Save::default().blocks();
  blocks.insert(1, b"SREP".to_vec());
  let battle = synthetic::container(vec![0; 0xC0], &blocks);
  let battle = fedit_fates::Save::from_container(&battle);
  assert!(
    matches!(battle, Err(fedit_fates::Error::BattleSave)),
    "a battle save: {battle:?}"
  );

  let other = synthetic::container(vec![0; 0xC0], &[b"RESU".to_vec()]);
  let other = fedit_fates::Save::from_container(&other);
  assert!(
    matches!(other, Err(fedit_fates::Error::UnknownGame)),
    "a save from no known game: {other:?}"
  );
}

#[test]
fn refuses_a_missing_block() {
  for missing in [0, 4, 5, 6] {
    let save = synthetic::Save::default();
    let mut blocks = save.blocks();
    let removed = blocks.remove(missing);
    let built = synthetic::container(save.preview(), &blocks);
    let result = fedit_fates::Save::from_container(&built);
    assert!(
      matches!(
        result,
        Err(fedit_fates::Error::Index(fedit_save::Error::MissingBlock {
          tag
        })) if removed.starts_with(&tag.0)
      ),
      "without block {missing}: {result:?}"
    );
  }
}

#[test]
fn refuses_a_layout_it_does_not_know() {
  for changed in [0, 4, 5, 6] {
    let save = synthetic::Save::default();
    let mut blocks = save.blocks();
    blocks[changed][4] += 1;
    let built = synthetic::container(save.preview(), &blocks);
    let result = fedit_fates::Save::from_container(&built);
    assert!(
      matches!(
        result,
        Err(fedit_fates::Error::Index(
          fedit_save::Error::UnknownLayout { .. }
        ))
      ),
      "block {changed}: {result:?}"
    );
  }
}

#[test]
fn refuses_values_it_does_not_know() {
  let cases = [
    synthetic::Save {
      route: 3,
      ..Default::default()
    },
    synthetic::Save {
      difficulty: 3,
      ..Default::default()
    },
    synthetic::Save {
      groups: vec![(1, vec![])],
      ..Default::default()
    },
  ];
  for save in cases {
    let result = read(&save);
    assert!(
      matches!(result, Err(fedit_fates::Error::UnknownValue { .. })),
      "{result:?}"
    );
  }
}

#[test]
fn refuses_two_lists_for_one_group() {
  let one = || vec![synthetic::Unit::default()];
  let result = read(&synthetic::Save {
    groups: vec![(3, one()), (0, one()), (3, one())],
    ..Default::default()
  });
  assert!(
    matches!(
      result,
      Err(fedit_fates::Error::RepeatedGroup { group: Group::Camp })
    ),
    "a unit's place would mean two units: {result:?}"
  );
}

#[test]
fn refuses_blocks_with_bytes_left_over() {
  for longer in [0, 4, 5, 6] {
    let save = full_save();
    let mut blocks = save.blocks();
    blocks[longer].push(0);
    let built = synthetic::container(save.preview(), &blocks);
    let result = fedit_fates::Save::from_container(&built);
    assert!(
      matches!(
        result,
        Err(fedit_fates::Error::Block {
          source: fedit_save::Error::TrailingBytes { count: 1, .. },
          ..
        })
      ),
      "block {longer}: {result:?}"
    );
  }
}

#[test]
fn refuses_a_save_cut_short_anywhere() {
  let whole = full_save().container();
  let last_block = whole.payload.len() - b"43AC\x07\x08\x09\x0A".len();
  for len in 0..last_block {
    let mut cut = whole.clone();
    cut.payload.truncate(len);
    let result = fedit_fates::Save::from_container(&cut);
    assert!(result.is_err(), "cut to {len} bytes");
  }
}

#[test]
fn a_damaged_byte_never_causes_a_panic() {
  let whole = full_save().container();
  for at in 0..whole.payload.len() {
    for value in [0x00, 0x01, 0x7F, 0xFF] {
      let mut damaged = whole.clone();
      damaged.payload[at] = value;
      if let Ok(save) = fedit_fates::Save::from_container(&damaged) {
        for (_, unit) in save.units() {
          assert!(unit.learned_skills().count() < 160, "skills fit");
        }
      }
    }
  }
}
