//! Tests for editing chapter saves.
//!
//! Each accepted edit is compared byte by byte with the save it started from, so
//! a change to anything the edit doesn't name makes a test fail.

use std::slice;

use fedit_compress;
use fedit_fates::Character;
use fedit_fates::Class;
use fedit_fates::ConvoyEdit;
use fedit_fates::Difficulty;
use fedit_fates::Edit;
use fedit_fates::Error;
use fedit_fates::Group;
use fedit_fates::HeldItem;
use fedit_fates::Item;
use fedit_fates::Mode;
use fedit_fates::PlayTime;
use fedit_fates::Rule;
use fedit_fates::Save;
use fedit_fates::StatKind;
use fedit_fates::UnitEdit;
use fedit_fates::UnitId;
use fedit_fates::WeaponKind;
use fedit_fates::skill::SkillId;

mod synthetic;

/// Offset of the campaign block's data after one cleared chapter.
const TAIL: usize = 5 + 4 + 4 + 1 + 4 + 1 + 0x10;

/// Offset of the first unit's record in the unit block.
const FIRST_UNIT: usize = 5 + 2;

/// HP that each unit of the sample has without its class and skills.
const OWN_HP: [u8; 4] = [10, 5, 12, 45];

/// Builds a save with a unit in each kind of place and of each sort.
///
/// The first unit can learn six skills and carries a sword, a staff and Yato.
fn sample() -> synthetic::Save {
  let first = synthetic::Unit {
    character: 5,
    class: Class::CavalierMale.id().0,
    level: 10,
    exp: 50,
    hp: OWN_HP[0] + 17,
    equipped: [2, 3, 0, 0, 0],
    learned: vec![1, 2, 3, 4, 5, 6],
    items: vec![
      (Item::SteelSword.id().0, 9, 0x43),
      (Item::Heal.id().0, 0, 12),
      (Item::Yato.id().0, 0, 0),
    ],
    supports: vec![7, 8, 9],
    battles: 40,
    victories: 38,
    ..Default::default()
  };
  let avatar = synthetic::Unit {
    character: Character::CorrinFemale.id().0,
    class: Class::NohrPrincess.id().0,
    level: 19,
    hp: OWN_HP[1] + 17,
    ending: synthetic::Ending::Avatar { name: "Robin" },
    ..Default::default()
  };
  let singer = synthetic::Unit {
    character: Character::Azura.id().0,
    class: Class::Songstress.id().0,
    level: 39,
    exp: 99,
    hp: OWN_HP[2] + 16,
    ending: synthetic::Ending::Child {
      father: 3,
      mother: 4,
    },
    ..Default::default()
  };
  let sealed = synthetic::Unit {
    character: Character::Peri.id().0,
    class: Class::PaladinFemale.id().0,
    level: 21,
    seals: 2,
    // More than a paladin can have.
    hp: 60,
    ..Default::default()
  };
  synthetic::Save {
    frames: 123_456,
    chapter: 9,
    cleared: vec![(8, 12)],
    death_flags: 0x80 | 0x01,
    difficulty: 1,
    route: 2,
    gold: 777,
    groups: vec![
      (0, vec![first]),
      (3, vec![avatar, singer]),
      (5, vec![sealed]),
    ],
    ..Default::default()
  }
}

/// Opens a save.
fn open(save: &synthetic::Save) -> Save {
  Save::from_container(&save.container()).expect("synthetic save opens")
}

/// The units of the sample, in file order, and one that isn't there.
const UNITS: [UnitId; 5] = [
  UnitId {
    group: Group::Deployed,
    index: 0,
  },
  UnitId::camp(0),
  UnitId::camp(1),
  UnitId {
    group: Group::Absent,
    index: 0,
  },
  MISSING,
];

/// A place with no unit in the sample.
const MISSING: UnitId = UnitId::camp(2);

/// Returns an edit to a unit.
fn unit(place: usize, edit: UnitEdit) -> Edit {
  Edit::Unit(UNITS[place], edit)
}

/// Returns an edit to the first unit's skills.
fn skills(raws: &[u16]) -> Edit {
  unit(
    0,
    UnitEdit::Skills(raws.iter().map(|&raw| SkillId(raw)).collect()),
  )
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
  let main = FIRST_UNIT;
  let (inventory, second) = (main + 0x63, main + 0x59 + 2);
  // The unit has three support bytes, and is on the map.
  let learned = inventory + 25 + 1 + 3 + 0x46;
  let record = learned + 0x14 + 0x36;
  let resu = |offset: usize| ("RESU".to_string(), TAIL + offset);
  let tinu = |offset: usize| ("TINU".to_string(), offset);
  let header = |offset: usize| ("header".to_string(), offset);
  for (edit, expected) in [
    (Edit::Gold(778), vec![resu(0xEE)]),
    (
      Edit::Gold(999_999),
      vec![resu(0xEE), resu(0xEF), resu(0xF0)],
    ),
    (
      Edit::Difficulty(Difficulty::Lunatic),
      vec![header(0x0C), resu(0xEA)],
    ),
    (Edit::Mode(Mode::Casual), vec![header(0x06), resu(0xE5)]),
    (unit(0, UnitEdit::Level(20)), vec![tinu(main + 0x09)]),
    (unit(0, UnitEdit::Exp(99)), vec![tinu(main + 0x0A)]),
    (skills(&[2, 6]), vec![tinu(second)]),
    (skills(&[2]), vec![tinu(second)]),
    (skills(&[2, 1]), vec![tinu(main + 0x47), tinu(second)]),
    (
      unit(0, UnitEdit::Forge { slot: 0, level: 7 }),
      vec![tinu(inventory + 4)],
    ),
    (unit(0, UnitEdit::Equip(None)), vec![tinu(inventory + 4)]),
    (unit(0, UnitEdit::Equip(Some(0))), vec![]),
    (
      unit(0, UnitEdit::Uses { slot: 1, uses: 3 }),
      vec![tinu(inventory + 9)],
    ),
    (
      Edit::PlayTime(PlayTime::from_frames(123_457)),
      vec![header(0x01), ("RESU".to_string(), 5)],
    ),
    (
      unit(0, UnitEdit::WeaponExp(WeaponKind::Bow, 21)),
      vec![tinu(main + 0x43)],
    ),
    (
      unit(0, UnitEdit::WeaponExp(WeaponKind::Beaststone, 251)),
      vec![tinu(main + 0x46)],
    ),
    (unit(0, UnitEdit::Battles(41)), vec![tinu(record + 0x0A)]),
    (
      unit(0, UnitEdit::Battles(0x0101)),
      vec![tinu(record + 0x0A), tinu(record + 0x0B)],
    ),
    (unit(0, UnitEdit::Victories(39)), vec![tinu(record + 0x0C)]),
    // Bits 1 to 6 of the first byte are set, and skill 9 is bit 1 of the next.
    (
      unit(0, UnitEdit::Learn(SkillId(9))),
      vec![tinu(learned + 1)],
    ),
    (unit(0, UnitEdit::Forget(SkillId(6))), vec![tinu(learned)]),
    (
      unit(0, UnitEdit::Forget(SkillId(3))),
      vec![tinu(second), tinu(learned)],
    ),
    (
      unit(0, UnitEdit::Class(Class::PaladinMale)),
      vec![tinu(main + 0x0F), tinu(main + 0x47)],
    ),
  ] {
    let mut save = open(&sample());
    let edits: Vec<Edit> = match edit {
      // A unit at its highest level has no EXP.
      Edit::Unit(_, UnitEdit::Level(_)) => {
        vec![edit.clone(), unit(0, UnitEdit::Exp(0))]
      }
      _ => vec![edit.clone()],
    };
    let applied = save
      .edit(|draft| draft.make_all(&edits))
      .expect("edit is allowed");
    assert_eq!(applied.warnings, [], "{edit:?}");
    let mut found = differences(
      &sample().container(),
      &save.container().expect("save builds"),
    );
    found.retain(|place| edits.len() == 1 || *place != tinu(main + 0x0A));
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

#[test]
fn edited_values_read_back() {
  let mut save = open(&sample());
  let edits = [
    Edit::Gold(5000),
    Edit::Difficulty(Difficulty::Normal),
    Edit::Mode(Mode::Phoenix),
    unit(0, UnitEdit::Level(12)),
    unit(0, UnitEdit::Exp(34)),
    skills(&[6, 5, 4, 3, 2]),
    unit(0, UnitEdit::Forge { slot: 0, level: 1 }),
    unit(3, UnitEdit::Level(30)),
  ];
  save
    .edit(|draft| draft.make_all(&edits))
    .expect("edits are allowed");
  assert_eq!(save.gold(), 5000, "gold");
  assert_eq!(save.difficulty(), Difficulty::Normal, "difficulty");
  assert_eq!(save.mode(), Mode::Phoenix, "mode");
  let units: Vec<_> = save.units().map(|(_, unit)| unit).collect();
  assert_eq!(
    (units[0].level(), units[0].exp()),
    (12, 34),
    "level and EXP"
  );
  let equipped = units[0].equipped_skills().map(|skill| skill.map(|s| s.0));
  assert_eq!(equipped, [6, 5, 4, 3, 2].map(Some), "skills");
  let sword = units[0].inventory()[0].expect("still carried");
  assert_eq!(sword.forge_or_uses(), 1, "forge level");
  assert!(sword.is_equipped(), "still equipped");
  assert_eq!(units[3].level(), 30, "20, and 5 for each Eternal Seal");
}

#[test]
fn units_are_found_by_character() {
  let named = |character: Character| synthetic::Unit {
    character: character.id().0,
    ..Default::default()
  };
  let units = [Character::Leo, Character::Takumi, Character::Leo].map(named);
  let save = open(&synthetic::Save {
    groups: vec![(3, units.to_vec())],
    ..Default::default()
  });
  let found = save.find(Character::Takumi).expect("there is one");
  assert_eq!(found, UnitId::camp(1), "place in its group");
  let several = save.find(Character::Leo);
  assert!(
    matches!(several, Err(Error::SeveralUnits { count: 2, .. })),
    "there are two: {several:?}"
  );
  let missing = save.find(Character::Elise);
  assert!(
    matches!(missing, Err(Error::NotInSave { .. })),
    "there is none: {missing:?}"
  );
}

#[test]
fn a_draft_changes_everything_in_one_step() {
  let mut save = open(&sample());
  let applied = save.edit(|draft| {
    draft.set_gold(5000);
    // Neither is allowed without the other in a Hard save.
    draft.set_mode(Mode::Phoenix);
    draft.set_difficulty(Difficulty::Normal);
    let mut first = draft.unit(UNITS[0])?;
    first.set_level(first.level() + 10);
    first.set_exp(0);
    assert_eq!((first.level(), first.exp()), (20, 0), "changes so far");
    first.equip_skills([SkillId(6), SkillId(2)])?;
    first.forge(0, 7)
  });
  assert_eq!(applied.expect("allowed").warnings, [], "nothing to say");
  let edits = [
    Edit::Gold(5000),
    Edit::Mode(Mode::Phoenix),
    Edit::Difficulty(Difficulty::Normal),
    unit(0, UnitEdit::Level(20)),
    unit(0, UnitEdit::Exp(0)),
    skills(&[6, 2]),
    unit(0, UnitEdit::Forge { slot: 0, level: 7 }),
  ];
  let mut by_values = open(&sample());
  by_values
    .edit(|draft| draft.make_all(&edits))
    .expect("allowed");
  assert!(save == by_values, "values do the same");
}

#[test]
fn a_draft_is_dropped_if_anything_in_it_fails() {
  let mut save = open(&sample());
  let before = save.clone();
  let missing = save.edit(|draft| {
    draft.set_gold(5000);
    draft.unit(MISSING)?.set_exp(0);
    Ok(())
  });
  assert!(
    matches!(missing, Err(Error::NoSuchUnit { id: MISSING })),
    "two units are at camp: {missing:?}"
  );
  let refused = save.edit(|draft| {
    draft.set_gold(5000);
    draft.unit(UNITS[0])?.set_level(21);
    Ok(())
  });
  assert!(
    matches!(refused, Err(Error::Rejected(_))),
    "level 20 is the limit: {refused:?}"
  );
  assert!(save == before, "the gold wasn't kept");
}

#[test]
fn values_past_a_limit_are_refused() {
  let forge = |slot, level| unit(0, UnitEdit::Forge { slot, level });
  for (edit, rule) in [
    (Edit::Gold(1_000_000), Rule::GoldLimit),
    (Edit::Gold(u32::MAX), Rule::GoldLimit),
    (Edit::Mode(Mode::Phoenix), Rule::PhoenixOnNormal),
    (unit(0, UnitEdit::Level(0)), Rule::LevelLimit),
    (unit(0, UnitEdit::Level(21)), Rule::LevelLimit),
    (unit(2, UnitEdit::Level(41)), Rule::LevelLimit),
    (unit(3, UnitEdit::Level(31)), Rule::LevelLimit),
    (unit(0, UnitEdit::Exp(100)), Rule::ExpLimit),
    // 40 is the highest level of a Songstress, who still has 99 EXP here.
    (unit(2, UnitEdit::Level(40)), Rule::ExpLimit),
    (skills(&[2, 7]), Rule::SkillLearned),
    (skills(&[2, 3, 2]), Rule::SkillOnce),
    (forge(0, 8), Rule::ForgeLimit),
    (forge(2, 1), Rule::ForgeLimit),
  ] {
    let broken = broken_rules(&mut open(&sample()), slice::from_ref(&edit));
    assert_eq!(broken, [rule], "{edit:?}");
  }
}

#[test]
fn edits_without_a_place_are_refused() {
  let mut save = open(&sample());
  let before = save.clone();
  let missing = save.edit(|draft| draft.make(&unit(4, UnitEdit::Level(5))));
  assert!(
    matches!(missing, Err(Error::NoSuchUnit { id: MISSING })),
    "two units are at camp: {missing:?}"
  );
  let too_many = save.edit(|draft| draft.make(&skills(&[2, 3, 4, 5, 6, 2])));
  assert!(
    matches!(too_many, Err(Error::TooManySkills { count: 6 })),
    "there are five slots: {too_many:?}"
  );
  let nothing = save.edit(|draft| draft.make(&skills(&[2, 0, 3])));
  assert!(matches!(nothing, Err(Error::NotASkill)), "0: {nothing:?}");
  // A staff, an empty slot, no slot, and a level that means "equipped".
  for (slot, level) in [(1, 1), (3, 1), (5, 1), (usize::MAX, 1), (0, 0x40)] {
    let refused =
      save.edit(|draft| draft.make(&unit(0, UnitEdit::Forge { slot, level })));
    assert!(
      matches!(refused, Err(Error::CannotForge { .. })),
      "slot {slot} to +{level}: {refused:?}"
    );
  }
  assert!(save == before, "nothing changed");
}

#[test]
fn edits_that_need_each_other_are_made_together() {
  let normal = Edit::Difficulty(Difficulty::Normal);
  let phoenix = Edit::Mode(Mode::Phoenix);
  for edits in [[normal.clone(), phoenix.clone()], [phoenix, normal]] {
    let mut save = open(&sample());
    save
      .edit(|draft| draft.make_all(&edits))
      .expect("Phoenix with Normal difficulty");
    let harder = [Edit::Difficulty(Difficulty::Hard)];
    let broken = broken_rules(&mut save, &harder);
    assert_eq!(broken, [Rule::PhoenixOnNormal], "Phoenix is on now");
  }
}

#[test]
fn only_classic_keeps_fallen_units() {
  let mut built = sample();
  built.groups.push((4, vec![synthetic::Unit::default()]));
  let mut save = open(&built);
  let broken = broken_rules(&mut save, &[Edit::Mode(Mode::Casual)]);
  assert_eq!(broken, [Rule::FallenInClassic], "a unit has fallen");
  let gold = save.edit(|draft| {
    draft.set_gold(1);
    Ok(())
  });
  gold.expect("other edits are fine");
}

#[test]
fn fixes_are_only_made_when_asked_for() {
  let edits = [
    Edit::Gold(2_000_000),
    unit(0, UnitEdit::Level(50)),
    unit(0, UnitEdit::Forge { slot: 0, level: 9 }),
    skills(&[9, 2, 8, 2, 3]),
  ];
  let mut save = open(&sample());
  let broken = broken_rules(&mut save, &edits);
  assert_eq!(broken.len(), 6, "gold, level, forge and three skills");

  let applied = save
    .edit_with_fixes(|draft| draft.make_all(&edits))
    .expect("all can be fixed");
  assert_eq!(applied.warnings, [], "nothing is left");
  let last = applied.fixed.last().expect("fixes were made");
  assert_eq!(last.rule, Rule::ExpLimit, "caused by the fix for the level");
  assert_eq!(save.problems(), [], "no problems");
  assert_eq!(save.gold(), 999_999, "gold is at the limit");
  let (_, first) = save.units().next().expect("first unit");
  assert_eq!((first.level(), first.exp()), (20, 0), "highest level");
  let sword = first.inventory()[0].expect("still carried");
  assert_eq!(sword.forge_or_uses(), 7, "highest forge level");
  let equipped = first.equipped_skills().map(|skill| skill.map(|s| s.0));
  assert_eq!(equipped, [Some(2), Some(3), None, None, None], "skills");
}

#[test]
fn problems_from_before_do_not_stop_edits() {
  let mut built = sample();
  built.gold = 5_000_000;
  built.groups[0].1[0].level = 235;
  built.groups[0].1[0].equipped = [0, 9, 2, 2, 0];
  let mut save = open(&built);
  let rules: Vec<Rule> = save.problems().iter().map(|p| p.rule).collect();
  let expected = [
    Rule::GoldLimit,
    Rule::LevelLimit,
    Rule::SkillLearned,
    Rule::SkillOnce,
    Rule::SkillGap,
  ];
  assert_eq!(rules, expected, "everything is listed");
  let problems = save.problems();
  assert!(
    problems.iter().all(|p| p.existing && !p.is_blocking()),
    "as warnings: {problems:?}"
  );
  let applied = save.edit(|draft| draft.make(&unit(1, UnitEdit::Level(20))));
  let applied = applied.expect("another unit can be edited");
  assert_eq!(applied.warnings, [], "nothing new");
  let broken = broken_rules(&mut save, &[unit(0, UnitEdit::Level(234))]);
  assert_eq!(broken, [Rule::LevelLimit], "still too high");
  save
    .edit(|draft| draft.make(&unit(0, UnitEdit::Level(9))))
    .expect("a fair level");
  assert_eq!(save.problems().len(), 4, "one problem fewer");
}

#[test]
fn a_header_that_differs_is_reported() {
  let mut built = sample().container();
  built.preview[0x05] += 1;
  built.preview[0x0C] += 1;
  let save = Save::from_container(&built).expect("save opens");
  let problems = save.problems();
  let rules: Vec<Rule> = problems.iter().map(|p| p.rule).collect();
  assert_eq!(rules, [Rule::HeaderMatches; 2], "{problems:?}");
  assert_eq!(problems[0].fixes, [], "the chapter can't be edited");
  let difficulty = &problems[1].fixes[0].edit;
  assert_eq!(
    *difficulty,
    Edit::Difficulty(Difficulty::Hard),
    "but this can"
  );
}

#[test]
fn only_known_weapons_can_be_forged() {
  for (item, limit) in [
    (Item::BronzeSword, Some(7)),
    (Item::IzanasScroll, Some(7)),
    (Item::RobinsPrimer, Some(7)),
    (Item::OmegaYato, Some(0)),
    (Item::Beaststone, Some(0)),
    (Item::Heal, None),
    (Item::PurificationRod, None),
    (Item::Vulnerary, None),
    (Item::EternalSeal, None),
  ] {
    assert_eq!(item.forge_limit(), limit, "{item}");
  }
}

/// Picks numbers that look random, the same ones in every run.
struct Dice(u64);

impl Dice {
  /// Returns a number below `sides`.
  fn roll(&mut self, sides: u16) -> u16 {
    self.0 ^= self.0 << 13;
    self.0 ^= self.0 >> 7;
    self.0 ^= self.0 << 17;
    u16::try_from(self.0 % u64::from(sides)).expect("below a u16")
  }

  /// Returns any edit, valid or not.
  fn edit(&mut self) -> Edit {
    let byte = |dice: &mut Self, sides| {
      u8::try_from(dice.roll(sides)).expect("at most 256 sides")
    };
    let place = usize::from(self.roll(5));
    match self.roll(24) {
      0 => Edit::Gold(u32::from(self.roll(1100)) * 1000),
      1 => Edit::Difficulty(Difficulty::ALL[usize::from(self.roll(3))]),
      2 => Edit::Mode(Mode::ALL[usize::from(self.roll(3))]),
      3 => unit(place, UnitEdit::Level(byte(self, 50))),
      4 => unit(place, UnitEdit::Exp(byte(self, 110))),
      5 => {
        let count = self.roll(7);
        let skills = (0..count).map(|_| SkillId(self.roll(9)));
        unit(place, UnitEdit::Skills(skills.collect()))
      }
      6 | 7 => unit(place, UnitEdit::Give(self.item())),
      8 => {
        let slot = usize::from(self.roll(6));
        unit(place, UnitEdit::Take { slot })
      }
      9 | 10 => Edit::Convoy(self.convoy_edit()),
      11 | 12 => unit(place, UnitEdit::Class(self.class())),
      13 => unit(place, UnitEdit::Promote(self.class())),
      14 => unit(place, UnitEdit::Equip(None)),
      15 => {
        let slot = usize::from(self.roll(6));
        unit(place, UnitEdit::Equip(Some(slot)))
      }
      16 | 17 => {
        let stat = StatKind::ALL[usize::from(self.roll(8))];
        unit(place, UnitEdit::Growth(stat, byte(self, 140)))
      }
      18 => {
        let kind = WeaponKind::ALL[usize::from(self.roll(9))];
        unit(place, UnitEdit::WeaponExp(kind, byte(self, 256)))
      }
      19 => unit(place, UnitEdit::Learn(SkillId(self.roll(180)))),
      20 => unit(place, UnitEdit::Forget(SkillId(self.roll(9)))),
      21 => {
        let slot = usize::from(self.roll(6));
        let uses = byte(self, 30);
        unit(place, UnitEdit::Uses { slot, uses })
      }
      22 => {
        let slot = usize::from(self.roll(6));
        let name = self.name();
        unit(place, UnitEdit::WeaponName { slot, name })
      }
      _ => {
        let slot = usize::from(self.roll(6));
        let level = byte(self, 10);
        unit(place, UnitEdit::Forge { slot, level })
      }
    }
  }

  /// Returns a name for a weapon, valid or not, or none.
  fn name(&mut self) -> Option<String> {
    let names = ["Fang", "Fang", "", "A name that is too long", "Tab\t", "\0"];
    let name = names.get(usize::from(self.roll(8)));
    name.map(ToString::to_string)
  }

  /// Returns any class, which can be one for enemies or the other gender.
  fn class(&mut self) -> Class {
    let count = u16::try_from(Class::ALL.len()).expect("few classes");
    Class::ALL[usize::from(self.roll(count))]
  }

  /// Returns a new item, which can be one that nobody should get.
  fn item(&mut self) -> HeldItem {
    let items = [Item::IronSword, Item::Heal, Item::Boots, Item::Yato];
    let item = items[usize::from(self.roll(4))];
    let level = u8::try_from(self.roll(9)).expect("a low level");
    HeldItem::forged(item, level).unwrap_or(item.into())
  }

  /// Returns any change to the convoy, valid or not.
  fn convoy_edit(&mut self) -> ConvoyEdit {
    let entry = usize::from(self.roll(4));
    let number = |dice: &mut Self, sides| {
      u8::try_from(dice.roll(sides)).expect("at most 256 sides")
    };
    match self.roll(8) {
      0 => ConvoyEdit::Remove { entry },
      3 => ConvoyEdit::Uses {
        entry,
        uses: number(self, 30),
      },
      4 => ConvoyEdit::WeaponName {
        entry,
        name: self.name(),
      },
      1 => ConvoyEdit::Forge {
        entry,
        level: number(self, 9),
      },
      2 => ConvoyEdit::Quantity {
        entry,
        quantity: number(self, 120),
      },
      _ => ConvoyEdit::Add(self.item()),
    }
  }
}

/// Checks that no unit of the sample has more HP than it can have.
fn check_hp(save: &Save) {
  for ((id, unit), own) in save.units().zip(OWN_HP) {
    let class = unit.class().known().expect("a class with a name");
    let gained = unit.gained_stats().hp;
    let gained = u8::try_from(gained).expect("nobody lost any");
    let max = (own + class.base_hp() + gained).min(class.max_hp());
    let hp_plus_5 = Some(SkillId(1));
    let has_skill = unit.equipped_skills().contains(&hp_plus_5);
    let max = if has_skill { max + 5 } else { max };
    let hp = unit.current_hp();
    assert!((1..=max).contains(&hp), "{id} has {hp} of {max} HP");
  }
}

#[test]
fn no_run_of_edits_leads_to_an_invalid_save() {
  let mut dice = Dice(0x5EED);
  let (mut accepted, mut refused) = (0, 0);
  for _ in 0..160 {
    let mut save = open(&sample());
    for _ in 0..40 {
      let edits: Vec<Edit> = (0..=dice.roll(2)).map(|_| dice.edit()).collect();
      let before = save.clone();
      let result = if dice.roll(2) == 0 {
        save.edit(|draft| draft.make_all(&edits))
      } else {
        save.edit_with_fixes(|draft| draft.make_all(&edits))
      };
      if result.is_err() {
        assert!(save == before, "a refused edit changes nothing: {edits:?}");
        refused += 1;
        continue;
      }
      accepted += 1;
      let reopened =
        Save::from_container(&save.container().expect("save builds"));
      let reopened = reopened.expect("an edited save opens");
      let mut problems = reopened.problems();
      // These are the warnings that don't go away.
      let lasting = [Rule::ClassUsual, Rule::Victories, Rule::WeaponNameCount];
      problems.retain(|problem| !lasting.contains(&problem.rule));
      assert_eq!(problems, [], "after {edits:?}");
      check_hp(&reopened);
    }
  }
  assert!(accepted > 300 && refused > 300, "{accepted} and {refused}");
}
