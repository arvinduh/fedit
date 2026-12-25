//! Integration tests for the enums of named values.

use std::collections;

use fedit_fates;
use fedit_fates::chapter;
use fedit_fates::character;
use fedit_fates::class;
use fedit_fates::item;
use fedit_fates::skill;

/// Checks that an enum and its numbers match one to one.
macro_rules! check_numbers {
  ($name:ty, $id:path, $raw:ty) => {
    let mut known = 0;
    for raw in <$raw>::MIN..=<$raw>::MAX {
      if let Some(value) = $id(raw).known() {
        assert_eq!(value.id(), $id(raw), "{value} keeps its number");
        assert_eq!($id(raw).to_string(), value.name(), "{raw} has a name");
        known += 1;
      } else {
        assert_eq!($id(raw).to_string(), format!("#{raw}"), "{raw} has none");
      }
    }
    assert_eq!(known, <$name>::ALL.len(), "every value can be read");
    let numbers: collections::HashSet<_> =
      <$name>::ALL.iter().map(|value| value.id()).collect();
    assert_eq!(numbers.len(), <$name>::ALL.len(), "no number is shared");
  };
}

#[test]
fn every_value_has_its_own_number() {
  check_numbers!(fedit_fates::Chapter, chapter::ChapterId, u8);
  check_numbers!(fedit_fates::Character, character::CharacterId, u16);
  check_numbers!(fedit_fates::Class, class::ClassId, u8);
  check_numbers!(fedit_fates::Item, item::ItemId, u16);
  check_numbers!(fedit_fates::Skill, skill::SkillId, u16);
}

#[test]
fn an_empty_slot_is_not_a_value() {
  assert_eq!(item::ItemId(0).known(), None, "item");
  assert_eq!(skill::SkillId(0).known(), None, "skill");
}

/// Numbers read from real saves, each with something in the same save that
/// shows what it means: a unit holding a weapon only one character can use, or
/// the chapter title.
#[test]
fn numbers_match_real_saves() {
  use fedit_fates::Chapter;
  use fedit_fates::Character;
  use fedit_fates::Class;
  use fedit_fates::Item;
  let owners = [
    (21, 192, Character::Takumi, Item::FujinYumi),
    (25, 43, Character::Ryoma, Item::Raijinto),
    (41, 211, Character::Leo, Item::Brynhildr),
    (43, 14, Character::Xander, Item::Siegfried),
    (250, 339, Character::Marth, Item::Falchion),
    (251, 340, Character::Ike, Item::Ragnell),
    (252, 341, Character::Lucina, Item::ParallelFalchion),
    (253, 342, Character::Robin, Item::Thoron),
  ];
  for (owner_id, weapon_id, owner, weapon) in owners {
    let seen = (character::CharacterId(owner_id), item::ItemId(weapon_id));
    assert_eq!(seen, (owner.id(), weapon.id()), "{owner} holds {weapon}");
  }
  assert_eq!(class::ClassId(125).known(), Some(Class::Vanguard), "Ike's");
  let titles = [
    (24, Chapter::Birthright22),
    (29, Chapter::Birthright27),
    (55, Chapter::Revelation7),
    (63, Chapter::Revelation15),
    (75, Chapter::Revelation27),
    (85, Chapter::Paralogue9),
  ];
  for (id, chapter) in titles {
    let known = chapter::ChapterId(id).known();
    assert_eq!(known, Some(chapter), "{chapter}");
  }
}
