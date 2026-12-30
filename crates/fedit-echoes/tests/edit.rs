//! Tests for editing chapter saves.
//!
//! Each accepted edit is compared byte by byte with the save it started from, so
//! a change to anything the edit doesn't name makes a test fail.

use std::slice;

use fedit_compress;
use fedit_echoes::Character;
use fedit_echoes::Difficulty;
use fedit_echoes::Edit;
use fedit_echoes::Error;
use fedit_echoes::Group;
use fedit_echoes::Marks;
use fedit_echoes::Mode;
use fedit_echoes::PlayTime;
use fedit_echoes::Rule;
use fedit_echoes::Save;
use fedit_echoes::StatKind;
use fedit_echoes::UnitEdit;
use fedit_echoes::UnitId;

mod synthetic;

/// Offset of the campaign block's progress section after two script variables.
const PROGRESS: usize = 5 + 4 + 12 + 2 + 2 * 13;

/// Offset of the shared purse, after labels of 3, 1 and four times 0 letters
/// and a list of two items.
const PURSE: usize = PROGRESS + 0x37 + 4 * 24 + (4 + 2 + 4) + 2 + 2 * 2;

/// Offset of the first unit's record in the unit block.
const FIRST_UNIT: usize = 5 + 2;

/// Builds a save with units in three groups, and every list filled.
fn sample() -> synthetic::Save {
  let item = synthetic::Item {
    id: 0x0102_0304_0506_0708,
    number: 19,
    name: 0,
    forge_level: 3,
  };
  let first = synthetic::Unit {
    level: 10,
    exp: 50,
    learned: vec![11, 12],
    learning: vec![(13, 14)],
    item: Some(item),
    gained: [3, 2, 1, 0, 0, 0, 0, 0],
    current_hp: 25,
    battles: 7,
    victories: 6,
    ..Default::default()
  };
  let second = synthetic::Unit {
    army: 2,
    level: 20,
    exp: 99,
    gained: [30, 0, 0, 0, 0, 0, 0, 0],
    current_hp: 52,
    ..Default::default()
  };
  synthetic::Save {
    variables: 2,
    difficulty: 1,
    act: 6,
    map_labels: [b"abc", b"d", b"", b"", b"", b""],
    listed_items: vec![5, 6],
    marks: [(10, 20), (30, 40), (50, 60)],
    groups: vec![
      (0, vec![first]),
      (3, vec![second.clone()]),
      (9, vec![second]),
    ],
    convoys: [vec![Some(item), None], vec![None]],
    ..Default::default()
  }
}

/// Opens a save.
fn open(save: &synthetic::Save) -> Save {
  Save::from_container(&save.container()).expect("synthetic save opens")
}

/// The units of the sample, in file order, and one that isn't there.
const UNITS: [UnitId; 4] = [
  UnitId {
    group: Group::Deployed,
    index: 0,
  },
  UnitId::camp(0),
  UnitId {
    group: Group::Other(9),
    index: 0,
  },
  MISSING,
];

/// A place with no unit in the sample.
const MISSING: UnitId = UnitId::camp(1);

/// Returns an edit to a unit.
fn unit(place: usize, edit: UnitEdit) -> Edit {
  Edit::Unit(UNITS[place], edit)
}

/// Returns an edit to the shared purse.
fn purse(gold: u16, silver: u16) -> Edit {
  Edit::JointMarks(Marks { gold, silver })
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

/// Lists where two files differ: the header, or a block's tag, and the offset.
fn differences(
  old: &fedit_compress::Container,
  new: &fedit_compress::Container,
) -> Vec<(String, usize)> {
  assert_eq!(old.payload.len(), new.payload.len(), "nothing was resized");
  let differ = |(a, b): (&u8, &u8)| a != b;
  let header = old.preview.iter().zip(&new.preview);
  let header = header.enumerate().filter(|&(_, pair)| differ(pair));
  let mut found: Vec<_> =
    header.map(|(at, _)| ("header".to_string(), at)).collect();
  let parse = |container: &fedit_compress::Container| {
    let payload = container.payload.clone();
    fedit_save::BlockIndex::parse(payload, container.preview.len())
      .expect("index is intact")
  };
  let (old, new) = (parse(old), parse(new));
  assert_eq!(old.index_bytes(), new.index_bytes(), "nothing was moved");
  for (old, new) in old.blocks().zip(new.blocks()) {
    let bytes = old.bytes().iter().zip(new.bytes());
    let bytes = bytes.enumerate().filter(|&(_, pair)| differ(pair));
    let tag = String::from_utf8_lossy(&old.tag().0).into_owned();
    found.extend(bytes.map(|(at, _)| (tag.clone(), at)));
  }
  found
}

#[test]
fn a_save_without_edits_is_written_as_it_was() {
  let built = sample().container();
  let save = open(&sample());
  assert_eq!(save.problems(), [], "the sample follows every rule");
  assert_eq!(save.container().expect("save builds"), built, "same bytes");
  let packed = save.to_bytes().expect("save packs");
  let unpacked = fedit_compress::unpack(&packed).expect("file unpacks");
  assert_eq!(unpacked, built, "same bytes after packing");
}

#[test]
fn each_edit_changes_only_what_it_names() {
  let campaign = |offset: usize| ("2RSU".to_string(), offset);
  let tinu = |offset: usize| ("TINU".to_string(), offset);
  let header = |offset: usize| ("header".to_string(), offset);
  // The unit has two arts, learns a third, holds an item and is on the map.
  let arts = 0x31 + (1 + 2 * 8) + 2 + (2 + 9);
  let record = FIRST_UNIT + arts + (2 + 12) + 2 + 0x18 + 0x36;
  for (edit, expected) in [
    (
      Edit::Difficulty(Difficulty::Normal),
      vec![header(0x0F), campaign(PROGRESS + 0x05)],
    ),
    (purse(11, 20), vec![campaign(PURSE)]),
    (purse(10, 21), vec![campaign(PURSE + 2)]),
    (
      purse(999, 9999),
      (0..4).map(|i| campaign(PURSE + i)).collect(),
    ),
    (unit(0, UnitEdit::Level(20)), vec![tinu(FIRST_UNIT + 1)]),
    (unit(0, UnitEdit::Exp(99)), vec![tinu(FIRST_UNIT + 2)]),
    (
      Edit::PlayTime(PlayTime::from_frames(0x0102)),
      vec![header(0x05), header(0x06), campaign(5), campaign(6)],
    ),
    (unit(0, UnitEdit::Battles(8)), vec![tinu(record + 6)]),
    (
      unit(0, UnitEdit::Battles(0x0101)),
      vec![tinu(record + 6), tinu(record + 7)],
    ),
    (unit(0, UnitEdit::Victories(5)), vec![tinu(record + 8)]),
  ] {
    let mut save = open(&sample());
    let applied = save
      .edit(|draft| draft.make(&edit))
      .expect("edit is allowed");
    assert_eq!(applied.warnings, [], "{edit:?}");
    let found = differences(
      &sample().container(),
      &save.container().expect("save builds"),
    );
    assert_eq!(found, expected, "{edit:?}");
    let reopened = Save::from_bytes(&save.to_bytes().expect("save packs"));
    let reopened = reopened.expect("edited save opens");
    assert_eq!(
      reopened.container().expect("save builds"),
      save.container().expect("save builds"),
      "{edit:?} is kept"
    );
  }
}

/// The header has the mode twice, and the campaign has it once. Other flags
/// next to it stay.
#[test]
fn the_mode_changes_in_all_its_places() {
  let camp_only = |flags| synthetic::Save {
    flags,
    groups: vec![(3, vec![synthetic::Unit::default()])],
    ..sample()
  };
  for (flags, before, after) in [
    (0x40, Mode::Classic, Mode::Casual),
    (0xC0, Mode::Casual, Mode::Classic),
  ] {
    let mut save = open(&camp_only(flags));
    assert_eq!(save.problems(), [], "the header says the same");
    assert_eq!(save.mode(), before, "mode before");
    let opened = save.clone();
    save
      .edit(|draft| draft.make(&Edit::Mode(before)))
      .expect("nothing changes");
    assert!(save == opened, "it was {before} already");
    save
      .edit(|draft| {
        draft.set_mode(after);
        Ok(())
      })
      .expect("mode can change");
    assert_eq!(save.mode(), after, "mode after");
    let expected = camp_only(flags ^ 0x80).container();
    assert_eq!(save.container().expect("save builds"), expected);
  }
}

#[test]
fn the_mode_stays_while_units_are_away_from_camp() {
  for group in [0, 9] {
    let units = vec![synthetic::Unit::default()];
    let mut save = open(&synthetic::Save {
      groups: vec![(3, units.clone()), (group, units)],
      ..Default::default()
    });
    let broken = broken_rules(&mut save, &[Edit::Mode(Mode::Casual)]);
    assert_eq!(broken, [Rule::ModeAtCamp], "group {group}");
  }
}

/// Where Classic mode keeps the units that fell isn't known, so nobody can say
/// that they return.
#[test]
fn leaving_classic_warns_of_units_that_fell() {
  for (flags, mode, rules) in [
    (0x00, Mode::Casual, vec![Rule::FallenInClassic]),
    (0x80, Mode::Classic, Vec::new()),
  ] {
    let unit = synthetic::Unit {
      falls: 1,
      ..Default::default()
    };
    let mut save = open(&synthetic::Save {
      flags,
      groups: vec![(3, vec![unit])],
      ..Default::default()
    });
    let applied = save
      .edit(|draft| draft.make(&Edit::Mode(mode)))
      .expect("it is only a warning");
    let warned = applied.warnings.iter().map(|problem| problem.rule);
    assert_eq!(warned.collect::<Vec<_>>(), rules, "to {mode}");
  }
}

#[test]
fn edited_values_read_back() {
  let mut save = open(&sample());
  let edits = [
    Edit::Difficulty(Difficulty::Normal),
    purse(0, 7),
    unit(1, UnitEdit::Level(3)),
    unit(2, UnitEdit::Exp(4)),
  ];
  save
    .edit(|draft| draft.make_all(&edits))
    .expect("edits are allowed");
  assert_eq!(save.difficulty(), Difficulty::Normal, "difficulty");
  let marks = save.joint_marks();
  assert_eq!((marks.gold, marks.silver), (0, 7), "shared purse");
  let levels: Vec<_> =
    save.units().map(|(_, u)| (u.level(), u.exp())).collect();
  assert_eq!(levels, [(10, 50), (3, 99), (20, 4)], "levels and EXP");
}

#[test]
fn units_are_found_by_character() {
  let named = |character: Character| synthetic::Unit {
    character: character.id().0,
    ..Default::default()
  };
  let units = [Character::Alm, Character::Celica, Character::Alm].map(named);
  let save = open(&synthetic::Save {
    groups: vec![(3, units.to_vec())],
    ..Default::default()
  });
  let found = save.find(Character::Celica).expect("there is one");
  assert_eq!(found, UnitId::camp(1), "place in its group");
  let several = save.find(Character::Alm);
  assert!(
    matches!(several, Err(Error::SeveralUnits { count: 2, .. })),
    "there are two: {several:?}"
  );
  let missing = save.find(Character::Clair);
  assert!(
    matches!(missing, Err(Error::NotInSave { .. })),
    "there is none: {missing:?}"
  );
}

#[test]
fn a_draft_changes_everything_in_one_step() {
  let mut save = open(&sample());
  let applied = save.edit(|draft| {
    draft.set_difficulty(Difficulty::Normal);
    draft.set_joint_marks(Marks { gold: 1, silver: 2 })?;
    let mut first = draft.unit(UNITS[0])?;
    first.set_level(first.level() + 1);
    first.set_exp(0);
    assert_eq!((first.level(), first.exp()), (11, 0), "changes so far");
    Ok(())
  });
  assert_eq!(applied.expect("allowed").warnings, [], "nothing to say");
  let edits = [
    Edit::Difficulty(Difficulty::Normal),
    purse(1, 2),
    unit(0, UnitEdit::Level(11)),
    unit(0, UnitEdit::Exp(0)),
  ];
  let mut by_values = open(&sample());
  by_values
    .edit(|draft| draft.make_all(&edits))
    .expect("allowed");
  assert!(save == by_values, "values do the same");

  let before = save.clone();
  let refused = save.edit(|draft| {
    draft.set_difficulty(Difficulty::Hard);
    draft.unit(UNITS[0])?.set_level(21);
    Ok(())
  });
  assert!(
    matches!(refused, Err(Error::Rejected(_))),
    "level 20 is the limit: {refused:?}"
  );
  assert!(save == before, "the difficulty wasn't kept");
}

#[test]
fn values_past_a_limit_are_refused() {
  for (edit, rule) in [
    (purse(1000, 0), Rule::MarksLimit),
    (purse(0, 10_000), Rule::MarksLimit),
    (unit(0, UnitEdit::Level(0)), Rule::LevelLimit),
    (unit(0, UnitEdit::Level(21)), Rule::LevelLimit),
    (unit(0, UnitEdit::Exp(100)), Rule::ExpLimit),
    (
      Edit::PlayTime(PlayTime::from_secs(3_600_000)),
      Rule::PlayTimeLimit,
    ),
  ] {
    let mut save = open(&sample());
    let broken = broken_rules(&mut save, slice::from_ref(&edit));
    assert_eq!(broken, [rule], "{edit:?}");
    let applied = save
      .edit_with_fixes(|draft| draft.make_all(&[edit]))
      .expect("can be fixed");
    assert_eq!(applied.fixed[0].rule, rule, "{edit:?} is fixed");
    assert_eq!(save.problems(), [], "nothing is left of {edit:?}");
  }
}

#[test]
fn edits_without_a_place_are_refused() {
  let mut save = open(&sample());
  let before = save.clone();
  let missing = save.edit(|draft| draft.make(&unit(3, UnitEdit::Level(5))));
  assert!(
    matches!(missing, Err(Error::NoSuchUnit { id: MISSING })),
    "there are three units: {missing:?}"
  );
  assert!(save == before, "nothing changed");
}

#[test]
fn the_purse_has_to_be_shared_already() {
  for (act, joint, is_shared) in [
    (4, (0, 0), false),
    (5, (0, 0), false),
    (5, (0, 1), true),
    (6, (0, 0), true),
  ] {
    let mut built = sample();
    built.act = act;
    built.marks[0] = joint;
    let mut save = open(&built);
    let result = save.edit(|draft| draft.make(&purse(5, 5)));
    if is_shared {
      assert!(result.is_ok(), "act {act} with {joint:?}: {result:?}");
    } else {
      assert!(
        matches!(result, Err(Error::NoJointPurse)),
        "act {act} with {joint:?}: {result:?}"
      );
    }
  }
}

#[test]
fn problems_from_before_do_not_stop_edits() {
  let mut built = sample();
  built.marks[0] = (999, 60_000);
  built.groups[0].1[0].level = 99;
  let mut container = built.container();
  container.preview[0x0F] = 0;
  container.preview[0x05] += 1;
  let mut save = Save::from_container(&container).expect("save opens");
  let rules: Vec<Rule> = save.problems().iter().map(|p| p.rule).collect();
  let expected = [
    Rule::HeaderMatches,
    Rule::HeaderMatches,
    Rule::MarksLimit,
    Rule::LevelLimit,
  ];
  assert_eq!(rules, expected, "everything is listed");
  let problems = save.problems();
  assert!(
    problems.iter().all(|p| p.existing && !p.is_blocking()),
    "as warnings: {problems:?}"
  );
  save
    .edit(|draft| draft.make(&unit(1, UnitEdit::Exp(0))))
    .expect("another unit");
  let broken = broken_rules(&mut save, &[unit(0, UnitEdit::Level(98))]);
  assert_eq!(broken, [Rule::LevelLimit], "still too high");
  save
    .edit(|draft| draft.make(&Edit::Difficulty(Difficulty::Hard)))
    .expect("an edit writes both copies");
  assert_eq!(save.problems().len(), 3, "the difficulty matches now");
  let time = save.play_time();
  save
    .edit(|draft| draft.make(&Edit::PlayTime(time)))
    .expect("that one does too");
  assert_eq!(save.problems().len(), 2, "the header matches now");
}

#[test]
fn points_gained_in_hp_change_the_current_hp() {
  // The first unit has 25 HP with 3 points gained, and the second 52 with 30.
  for (place, points, hp) in [
    (0, 3, 25),
    (0, 10, 32),
    (0, 0, 22),
    (0, 52, 52),
    (1, 52, 52),
    (1, 0, 22),
  ] {
    let mut save = open(&sample());
    let applied = save
      .edit(|draft| draft.unit(UNITS[place])?.set_growth(StatKind::Hp, points))
      .expect("allowed");
    let raised = points > [3, 30][place];
    assert_eq!(applied.warnings.len(), usize::from(raised), "{applied:?}");
    let unit = save.unit(UNITS[place]).expect("still there");
    let gained = i8::try_from(points).expect("few points");
    assert_eq!(unit.gained_stats().hp, gained, "points gained");
    assert_eq!(unit.current_hp(), hp, "{points} for unit {place}");
  }
}

#[test]
fn points_gained_have_a_limit_and_a_warning() {
  let mut save = open(&sample());
  let raise = [
    unit(0, UnitEdit::Growth(StatKind::Speed, 9)),
    unit(0, UnitEdit::Growth(StatKind::Attack, 1)),
    unit(0, UnitEdit::Growth(StatKind::Movement, 1)),
  ];
  let applied = save.edit(|draft| draft.make_all(&raise)).expect("allowed");
  assert_eq!(applied.warnings.len(), 1, "one for the unit: {applied:?}");
  let warning = &applied.warnings[0];
  assert_eq!(warning.rule, Rule::StatCap, "{warning:?}");
  assert!(
    warning.detail.starts_with("Speed, Movement may"),
    "{warning:?}"
  );
  let gained = save.unit(UNITS[0]).expect("still there").gained_stats();
  let found = StatKind::ALL.map(|stat| gained.get(stat));
  assert_eq!(found, [3, 1, 1, 9, 0, 0, 0, 1], "only those changed");

  let too_high = unit(0, UnitEdit::Growth(StatKind::Luck, 53));
  let broken = broken_rules(&mut save, slice::from_ref(&too_high));
  assert_eq!(broken, [Rule::StatLimit], "nobody can use that many");
  save
    .edit_with_fixes(|draft| draft.make(&too_high))
    .expect("can be fixed");
  let gained = save.unit(UNITS[0]).expect("still there").gained_stats();
  assert_eq!(gained.luck, 52, "the limit");

  let no_place = save
    .edit(|draft| draft.make(&unit(0, UnitEdit::Growth(StatKind::Luck, 128))));
  assert!(
    matches!(no_place, Err(Error::TooManyPoints { points: 128, .. })),
    "more than fit: {no_place:?}"
  );
}

#[test]
fn winning_more_than_fighting_is_only_a_warning() {
  let mut save = open(&sample());
  let edit = unit(0, UnitEdit::Victories(8));
  let applied = save.edit(|draft| draft.make(&edit)).expect("allowed");
  assert_eq!(applied.warnings.len(), 1, "8 of 7 battles: {applied:?}");
  assert_eq!(applied.warnings[0].rule, Rule::Victories, "{applied:?}");
  let mut save = open(&sample());
  let edits = [edit, unit(0, UnitEdit::Battles(8))];
  let applied = save.edit(|draft| draft.make_all(&edits)).expect("allowed");
  assert_eq!(applied.warnings, [], "8 of 8 battles");
}
