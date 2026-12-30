//! Integration tests for reading Echoes chapter saves.

mod synthetic;

use fedit_compress;
use fedit_echoes;
use fedit_echoes::Group;
use fedit_echoes::campaign;
use fedit_echoes::item;
use fedit_echoes::stat;
use fedit_echoes::unit;
use fedit_save;

/// A real Awakening save.
const AWAKENING: &[u8] = include_bytes!(
  "../../fedit-awakening/tests/fixtures/20200831-225628/Chapter0"
);

/// Positions of the blocks this crate reads: campaign, units, convoys and
/// supports. The last one has no layout number.
const READ_BLOCKS: [usize; 4] = [0, 2, 3, 5];

/// An item with a known name.
const RAPIER: synthetic::Item = synthetic::Item {
  id: fedit_echoes::Item::Rapier.id().0,
  number: 19,
  name: 0,
  forge_level: 3,
};

/// Reads a synthetic save.
fn read(
  save: &synthetic::Save,
) -> Result<fedit_echoes::Save, fedit_echoes::Error> {
  fedit_echoes::Save::from_container(&save.container())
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

/// A save with something in every list.
fn full_save() -> synthetic::Save {
  let deployed = synthetic::Unit {
    character: fedit_echoes::Character::Alm.id().0,
    position: (4, 9),
    learned: vec![1, 2, 3],
    item: Some(RAPIER),
    ..Default::default()
  };
  let learning = synthetic::Unit {
    character: fedit_echoes::Character::Celica.id().0,
    army: 2,
    learning: vec![(4, 5), (6, 7)],
    ..Default::default()
  };
  synthetic::Save {
    variables: 3,
    map_labels: [b"\x8A\x43", b"", b"start2", b"E006", b"", b"\x90\xED"],
    listed_items: vec![182, 172],
    player_name: "Tester",
    greeting: "Hello",
    groups: vec![
      (0, vec![deployed]),
      (3, vec![learning, synthetic::Unit::default()]),
    ],
    convoys: [vec![Some(RAPIER), None], vec![None, None, Some(RAPIER)]],
    supports: vec![(1, [0, 3, 2, 20]), (2, [3, 98, 98, 99])],
    ..Default::default()
  }
}

#[test]
fn reads_a_packed_file() {
  let built = full_save().container();
  let file = fedit_compress::repack(&built.preview, &built.payload)
    .expect("pack the save");
  let save = fedit_echoes::Save::from_bytes(&file).expect("valid save");
  assert_eq!(save.units().count(), 3, "units in every group");
  assert_eq!(save.preview().bytes()[..], built.preview, "preview");
}

#[test]
fn reads_campaign_progress() {
  let save = read(&synthetic::Save {
    frames: 60 * 3_725 + 59,
    difficulty: 1,
    army: 2,
    act: 4,
    turns: 300,
    act_turns: 270,
    month: 3,
    year: 402,
    marks: [(1, 2_000), (3, 4_000), (5, 6_000)],
    player_name: "セリカ",
    greeting: "Hello ♪",
    ..full_save()
  })
  .expect("valid save");
  assert_eq!(save.play_time().as_secs(), 3_725, "play time");
  assert_eq!(save.difficulty(), campaign::Difficulty::Hard, "difficulty");
  assert_eq!(save.current_army(), fedit_echoes::Army::Celica, "army");
  assert_eq!(save.act(), 4, "act");
  assert_eq!((save.turns(), save.act_turns()), (300, 270), "turns");
  assert_eq!((save.year(), save.month()), (402, 3), "date");
  let marks = |gold, silver| campaign::Marks { gold, silver };
  assert_eq!(save.joint_marks(), marks(1, 2_000), "joint marks");
  assert_eq!(
    save.army_marks(),
    [marks(3, 4_000), marks(5, 6_000)],
    "each army's marks"
  );
  assert_eq!(save.player_name(), "セリカ", "player name");
  assert_eq!(save.greeting(), "Hello ♪", "greeting");
}

#[test]
fn reads_groups_in_order() {
  let save = read(&synthetic::Save {
    groups: vec![
      (0, vec![synthetic::Unit::default()]),
      (3, vec![synthetic::Unit::default(); 2]),
      (4, vec![synthetic::Unit::default()]),
    ],
    ..Default::default()
  })
  .expect("valid save");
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
    [(Group::Deployed, 1), (Group::Camp, 2), (Group::Other(4), 1),],
    "groups"
  );
}

#[test]
fn reads_a_unit() {
  let unit = read_unit(synthetic::Unit {
    character: fedit_echoes::Character::Mae.id().0,
    class: fedit_echoes::Class::MageFemale.id().0,
    army: 2,
    level: 12,
    exp: 67,
    gained: [9, 8, 7, 6, 5, 4, 3, -2],
    current_hp: 31,
    learned: vec![fedit_echoes::Art::Hexblade.id().0, 9],
    learning: vec![(fedit_echoes::Art::Flamberge.id().0, 14)],
    item: Some(RAPIER),
    battles: 300,
    victories: 299,
    falls: 298,
    ..Default::default()
  });
  let character = unit.character().known();
  assert_eq!(character, Some(fedit_echoes::Character::Mae), "character");
  let class = unit.class().known();
  assert_eq!(class, Some(fedit_echoes::Class::MageFemale), "class");
  assert_eq!(unit.army(), Some(fedit_echoes::Army::Celica), "army");
  assert_eq!((unit.level(), unit.exp()), (12, 67), "level");
  let gained = stat::Stats {
    hp: 9,
    attack: 8,
    skill: 7,
    speed: 6,
    luck: 5,
    defense: 4,
    resistance: 3,
    movement: -2,
  };
  assert_eq!(unit.gained_stats(), gained, "gained stats");
  assert_eq!(unit.current_hp(), 31, "HP left");
  assert_eq!(unit.position(), None, "not on the map");
  let learned: Vec<_> =
    unit.learned_arts().iter().map(|art| art.known()).collect();
  assert_eq!(
    learned,
    [Some(fedit_echoes::Art::Hexblade), None],
    "learned"
  );
  let learning: Vec<_> = unit
    .learning_arts()
    .iter()
    .map(|learning| (learning.art().known(), learning.progress()))
    .collect();
  assert_eq!(
    learning,
    [(Some(fedit_echoes::Art::Flamberge), 14)],
    "still learning"
  );
  assert_eq!((unit.battles(), unit.victories()), (300, 299), "record");
  assert_eq!(unit.falls(), 298, "falls");
}

#[test]
fn reads_items() {
  let save = read(&full_save()).expect("valid save");
  let (_, holder) = save.units().next().expect("a unit");
  let [Some(held), None] = holder.inventory() else {
    panic!("only the first slot is filled: {:?}", holder.inventory());
  };
  assert_eq!(held.item(), item::ItemId(RAPIER.id), "item");
  assert_eq!(held.number(), 19, "number");
  assert_eq!(held.forge_level(), 3, "forge level");

  let filled = |army| -> Vec<_> {
    let slots = save.convoy(army).iter();
    slots.map(Option::is_some).collect()
  };
  assert_eq!(
    filled(fedit_echoes::Army::Alm),
    [true, false],
    "Alm's convoy"
  );
  assert_eq!(
    filled(fedit_echoes::Army::Celica),
    [false, false, true],
    "Celica's convoy"
  );
}

#[test]
fn units_of_different_lengths_line_up() {
  let save = read(&full_save()).expect("valid save");
  let units: Vec<_> = save
    .units()
    .map(|(_, unit)| (unit.character().known(), unit.position()))
    .collect();
  assert_eq!(
    units,
    [
      (Some(fedit_echoes::Character::Alm), Some((4, 9))),
      (Some(fedit_echoes::Character::Celica), None),
      (None, None),
    ],
    "units"
  );
}

#[test]
fn keeps_blocks_it_does_not_understand() {
  let built = full_save().container();
  let save = fedit_echoes::Save::from_container(&built).expect("valid save");
  assert_eq!(
    save.container().expect("save builds").payload,
    built.payload,
    "every byte is kept"
  );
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
      let save = fedit_echoes::Save::from_container(&changed);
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
  let awakening = fedit_echoes::Save::from_bytes(AWAKENING);
  assert!(
    matches!(
      awakening,
      Err(fedit_echoes::Error::WrongGame {
        found: fedit_save::Game::Awakening
      })
    ),
    "an Awakening save: {awakening:?}"
  );

  let blocks = [b"RESU".to_vec(), b"80KL".to_vec(), b"43AC".to_vec()];
  let fates = synthetic::container(vec![0; 0xC0], &blocks);
  let fates = fedit_echoes::Save::from_container(&fates);
  assert!(
    matches!(
      fates,
      Err(fedit_echoes::Error::WrongGame {
        found: fedit_save::Game::Fates
      })
    ),
    "a Fates save: {fates:?}"
  );

  let mut global =
    synthetic::container(vec![], &synthetic::Save::default().blocks());
  global.kind = fedit_compress::ContainerKind::Global;
  let global = fedit_echoes::Save::from_container(&global);
  assert!(
    matches!(global, Err(fedit_echoes::Error::NotChapterSave)),
    "a file without a preview: {global:?}"
  );

  let other = synthetic::container(vec![0; 0xC0], &[b"TINU".to_vec()]);
  let other = fedit_echoes::Save::from_container(&other);
  assert!(
    matches!(other, Err(fedit_echoes::Error::UnknownGame)),
    "a save from no known game: {other:?}"
  );
}

#[test]
fn refuses_a_missing_block() {
  for missing in READ_BLOCKS {
    let save = synthetic::Save::default().container();
    let mut blocks = synthetic::Save::default().blocks();
    let removed = blocks.remove(missing);
    let built = synthetic::container(save.preview, &blocks);
    let result = fedit_echoes::Save::from_container(&built);
    assert!(
      matches!(
        result,
        Err(fedit_echoes::Error::Index(fedit_save::Error::MissingBlock {
          tag
        })) if removed.starts_with(&tag.0)
      ),
      "without block {missing}: {result:?}"
    );
  }
}

#[test]
fn refuses_a_layout_it_does_not_know() {
  for changed in &READ_BLOCKS[..3] {
    let changed = *changed;
    let mut blocks = synthetic::Save::default().blocks();
    blocks[changed][4] += 1;
    let built = synthetic::container(vec![0; 0xC0], &blocks);
    let result = fedit_echoes::Save::from_container(&built);
    assert!(
      matches!(
        result,
        Err(fedit_echoes::Error::Index(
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
      difficulty: 2,
      ..Default::default()
    },
    synthetic::Save {
      army: 3,
      ..Default::default()
    },
    synthetic::Save {
      supports: vec![(1, [4, 98, 98, 99])],
      ..Default::default()
    },
  ];
  for save in cases {
    let result = read(&save);
    assert!(
      matches!(result, Err(fedit_echoes::Error::UnknownValue { .. })),
      "{result:?}"
    );
  }
}

/// Every part of a record with a layout number of its own is checked, so a
/// record of another shape is refused instead of being misread.
#[test]
fn refuses_records_of_another_shape() {
  let first_unit = b"TINU\x01\x03\x01".len();
  let arts = first_unit + 0x31;
  let items = arts + 5;
  let record = items + 4 + 0x18;
  let cases = [
    ("unit layout", first_unit),
    ("art list layout", arts + 3),
    ("item layout", items),
    ("item slot", items + 1),
    ("battle record layout", record + 5),
  ];
  for (name, at) in cases {
    let mut blocks = synthetic::Save::default().blocks();
    blocks[2][at] = 0x77;
    let built = synthetic::container(vec![0; 0xC0], &blocks);
    let result = fedit_echoes::Save::from_container(&built);
    assert!(
      matches!(
        result,
        Err(fedit_echoes::Error::UnknownValue { field, value: 0x77 })
          if field == name
      ),
      "{name}: {result:?}"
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
      Err(fedit_echoes::Error::RepeatedGroup { group: Group::Camp })
    ),
    "a unit's place would mean two units: {result:?}"
  );
}

#[test]
fn refuses_blocks_with_bytes_left_over() {
  for longer in [2, 3, 5] {
    let mut blocks = full_save().blocks();
    blocks[longer].push(0);
    let built = synthetic::container(vec![0; 0xC0], &blocks);
    let result = fedit_echoes::Save::from_container(&built);
    assert!(
      matches!(
        result,
        Err(fedit_echoes::Error::Block {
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
  for len in 0..whole.payload.len() {
    let mut cut = whole.clone();
    cut.payload.truncate(len);
    let result = fedit_echoes::Save::from_container(&cut);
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
      if let Ok(save) = fedit_echoes::Save::from_container(&damaged) {
        assert!(save.units().count() <= 3 * 255, "units fit");
      }
    }
  }
}
