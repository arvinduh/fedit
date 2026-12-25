//! Tests that saves survive a no-edit write and that harmful edits are refused.

use fedit_awakening as awakening;
use fedit_compress as compress;

use awakening::Save;
use awakening::avatar::Rgb;
use awakening::check::Rule;
use awakening::convoy::ItemType;
use awakening::roster::Character;
use awakening::roster::Class;
use awakening::roster::Gender;
use awakening::roster::UnitStatus;

const GLOBAL: &[u8] = include_bytes!("fixtures/20200831-225628/Global");
const CHAPTER0: &[u8] = include_bytes!("fixtures/20200831-225628/Chapter0");
const CHAPTER1: &[u8] = include_bytes!("fixtures/20200831-225628/Chapter1");
const CHAPTER2: &[u8] = include_bytes!("fixtures/20200831-225628/Chapter2");
const MAP0: &[u8] = include_bytes!("fixtures/20200831-225628/Map0");
const MAP1: &[u8] = include_bytes!("fixtures/20200831-225628/Map1");

fn load(raw: &[u8]) -> Save {
  Save::from_bytes(raw).expect("parse save")
}

fn index_of(save: &Save, character: Character) -> usize {
  save
    .roster
    .iter()
    .position(|u| u.character() == character)
    .expect("character in roster")
}

/// Checks a save and returns its file contents.
fn write(save: &Save) -> Vec<u8> {
  let checked = save.clone().check().expect("save passes the check");
  checked.as_bytes().to_vec()
}

/// Applies `edit` and asserts that writing is refused for the `expected` reason.
fn assert_refused(raw: &[u8], expected: &str, edit: impl FnOnce(&mut Save)) {
  let mut save = load(raw);
  edit(&mut save);
  let rejected = save.check().expect_err("edit is refused");
  let disabled: Vec<&str> = rejected
    .blocking()
    .filter(|p| p.rule == Rule::DisabledEdit)
    .map(|p| p.detail.as_str())
    .collect();
  assert!(
    disabled.iter().any(|detail| detail.starts_with(expected)),
    "expected '{expected}', got {disabled:?}"
  );
}

#[test]
fn test_no_edit_write_preserves_every_byte() {
  let slots = [
    ("Chapter0", CHAPTER0),
    ("Chapter1", CHAPTER1),
    ("Chapter2", CHAPTER2),
    ("Map0", MAP0),
    ("Map1", MAP1),
  ];
  for (name, raw) in slots {
    let written = write(&load(raw));
    let before = compress::unpack(raw).expect("unpack original");
    let after = compress::unpack(&written).expect("unpack written");
    assert!(before == after, "{name} changed without an edit");
  }

  let global = awakening::GlobalSave::from_bytes(GLOBAL).expect("parse global");
  let written = global.to_bytes().expect("write global");
  assert_eq!(
    compress::unpack(GLOBAL).expect("unpack original"),
    compress::unpack(&written).expect("unpack written")
  );
}

#[test]
fn test_supported_edits_still_write() {
  let mut save = load(MAP1);
  save.set_gold(1234).expect("set gold");
  save.roster[0].set_level(5).expect("set level");
  let reloaded = load(&write(&save));
  assert_eq!(reloaded.gold(), 1234);
  assert_eq!(reloaded.roster[0].level(), 5);
}

#[test]
fn test_campaign_edits_refused() {
  assert_refused(CHAPTER0, "changing the game mode", |s| {
    s.set_mode(awakening::GameMode::Classic);
  });
  assert_refused(CHAPTER0, "changing the chapter", |s| {
    s.set_chapter(12).expect("set chapter");
  });
  let mut save = load(CHAPTER0);
  assert!(
    save
      .set_difficulty(awakening::Difficulty::LunaticPlus)
      .is_err()
  );
}

#[test]
fn test_avatar_gender_edits_refused() {
  let expected = "changing the avatar's gender";
  assert_refused(CHAPTER0, expected, |s| {
    let mut custom = s.avatar_customization().expect("read avatar");
    custom.gender = Gender::Male;
    s.set_avatar_customization(&custom).expect("set avatar");
  });
  assert_refused(CHAPTER0, expected, |s| {
    let robin = index_of(s, Character::RobinF);
    s.roster[robin]
      .set_gender(Gender::Male)
      .expect("set gender");
  });
}

#[test]
fn test_status_edits_refused() {
  let expected = "killing, retreating or reviving a unit";
  for status in [UnitStatus::Dead, UnitStatus::Retreated] {
    assert_refused(CHAPTER0, expected, |s| {
      let unit = index_of(s, Character::Frederick);
      s.roster[unit].set_status(status).expect("set status");
    });
  }
}

#[test]
fn test_killing_then_reviving_keeps_stats() {
  let mut save = load(CHAPTER0);
  let unit = index_of(&save, Character::Frederick);
  let growths = save.roster[unit].growths();
  save.roster[unit]
    .set_status(UnitStatus::Dead)
    .expect("kill unit");
  save.roster[unit].revive();
  assert_eq!(save.roster[unit].growths(), growths);
}

#[test]
fn test_support_edits_refused() {
  assert_refused(CHAPTER0, "changing supports or marriages", |s| {
    s.supports
      .set_rank(
        Character::Chrom,
        Character::Sumia,
        awakening::SupportRank::S,
      )
      .expect("set rank");
  });
}

#[test]
fn test_unit_membership_edits_refused() {
  let expected = "adding, removing or replacing units";
  assert_refused(MAP0, expected, |s| {
    s.bookmark_spawn_enemy(Character::Unknown(100), Class::Soldier, [31, 31])
      .expect("spawn enemy");
  });
  assert_refused(MAP0, expected, |s| {
    s.bookmark_deploy_unit(0, [31, 31]).expect("deploy unit");
  });
  assert_refused(MAP1, expected, |s| {
    let unit = s
      .deployed_units()
      .iter()
      .position(|u| u.character() == Character::Frederick)
      .expect("Frederick deployed");
    s.bookmark_undeploy_unit(unit).expect("undeploy unit");
  });
  assert_refused(CHAPTER0, expected, |s| {
    s.roster
      .add_unit(Character::Donnel, Class::Villager)
      .expect("add unit");
  });
  assert_refused(CHAPTER0, expected, |s| {
    let vaike = index_of(s, Character::Vaike);
    s.roster[vaike]
      .set_character(Character::Chrom)
      .expect("rename unit");
  });
}

#[test]
fn test_moving_units_in_battle_refused() {
  assert_refused(MAP1, "moving units on the battle map", |s| {
    s.bookmark_move_unit(0, [0, 0]).expect("move unit");
  });
}

/// Unpacked contents of a save: the preview header, then the payload.
fn unpacked(raw: &[u8]) -> Vec<u8> {
  let container = compress::unpack(raw).expect("unpack save");
  [container.preview, container.payload].concat()
}

/// Finds a block in an unpacked save by its tag.
fn block(bytes: &[u8], tag: [u8; 4]) -> usize {
  bytes
    .windows(4)
    .position(|w| w == tag)
    .expect("block present")
}

/// Applies `edit` and returns the unpacked offsets it changed on disk.
fn changed_bytes(raw: &[u8], edit: impl FnOnce(&mut Save)) -> Vec<usize> {
  let mut save = load(raw);
  edit(&mut save);
  let before = unpacked(raw);
  let after = unpacked(&write(&save));
  assert_eq!(before.len(), after.len(), "edit resized the save");
  (0..before.len())
    .filter(|&i| before[i] != after[i])
    .collect()
}

#[test]
fn test_difficulty_changes_only_its_two_bytes() {
  for (raw, difficulty) in [
    (CHAPTER0, awakening::Difficulty::Normal),
    (MAP0, awakening::Difficulty::Lunatic),
  ] {
    let changed = changed_bytes(raw, |s| {
      s.set_difficulty(difficulty).expect("set difficulty");
    });
    let bytes = unpacked(raw);
    // The campaign copy sits right in front of the gold amount.
    let gold = load(raw).gold().to_le_bytes();
    assert_eq!(changed.len(), 2, "one header and one campaign byte");
    assert_eq!(changed[0], 13);
    assert_eq!(bytes[changed[1] + 1..changed[1] + 5], gold);

    let mut save = load(raw);
    save.set_difficulty(difficulty).expect("set difficulty");
    let reloaded = load(&write(&save));
    assert_eq!(reloaded.preview().difficulty(), Some(difficulty));
    assert_eq!(reloaded.preview().mode(), load(raw).preview().mode());
  }
}

#[test]
fn test_removing_convoy_item_empties_only_its_slot() {
  let changed = changed_bytes(CHAPTER0, |s| {
    s.convoy.set_durability(1, 0).expect("remove item");
  });
  let slot = block(&unpacked(CHAPTER0), *b"NART") + 7 + 2;
  assert_eq!(changed, [slot], "48 uses fit the low byte");
}

#[test]
fn test_forging_convoy_item_moves_it() {
  let mut save = load(CHAPTER0);
  let position = save.forge_convoy_item(2, "Copy", 1, 0, 0).expect("forge");
  let reloaded = load(&write(&save));
  assert!(reloaded.convoy.find_by_id(2).is_none());
  assert!(reloaded.convoy.contains_forged_weapon(position));
}

#[test]
fn test_avatar_changes_only_its_record_and_header_name() {
  for raw in [CHAPTER0, MAP1] {
    let edit = |s: &mut Save| {
      let mut custom = s.avatar_customization().expect("read avatar");
      custom.name = "Morgan".to_string();
      custom.build = 2;
      custom.hair_color = Rgb::new(1, 2, 3);
      s.set_avatar_customization(&custom).expect("set avatar");
    };
    let bytes = unpacked(raw);
    let name: Vec<u8> =
      "Robin".encode_utf16().flat_map(u16::to_le_bytes).collect();
    let record = 0xC0
      + bytes[0xC0..]
        .windows(name.len())
        .position(|w| w == name)
        .expect("avatar record");
    for i in changed_bytes(raw, edit) {
      let in_header = (0x10..0x2A).contains(&i);
      let in_name = (record..record + 26).contains(&i);
      let is_build = i == record + 26 + 3;
      let is_hair = (record + 26 + 6..record + 26 + 9).contains(&i);
      assert!(in_header || in_name || is_build || is_hair, "byte {i:#x}");
    }

    let mut save = load(raw);
    edit(&mut save);
    let reloaded = load(&write(&save));
    let custom = reloaded.avatar_customization().expect("read avatar");
    assert_eq!(reloaded.preview().avatar_name(), "Morgan");
    assert_eq!(custom.name, "Morgan");
    assert_eq!(custom.build, 2);
    assert_eq!(custom.hair_color, Rgb::new(1, 2, 3));
  }
}

#[test]
fn test_out_of_range_avatar_values_rejected() {
  let mut save = load(CHAPTER0);
  let current = save.avatar_customization().expect("read avatar");
  let mut cases = vec![current; 5];
  cases[0].name = String::new();
  cases[1].name = "ThirteenChars".to_string();
  cases[2].face = 5;
  cases[3].voice = 3;
  cases[4].birthday_month = 2;
  cases[4].birthday_day = 30;
  for custom in &cases {
    assert!(save.set_avatar_customization(custom).is_err(), "{custom:?}");
  }
}

#[test]
fn test_forging_in_battle_save_moves_later_blocks() {
  let mut save = load(MAP1);
  let forges = save.forges.len();
  let items = save.convoy.len();
  save
    .forge_and_store(ItemType::IronSword, "New", 1, 0, 0, None)
    .expect("forge weapon");
  let written = write(&save);

  let before = unpacked(MAP1);
  let after = unpacked(&written);
  let tags = |bytes: &[u8]| -> Vec<[u8; 4]> {
    bytes[0xC4..]
      .as_chunks::<4>()
      .0
      .iter()
      .map(|&word| u32::from_le_bytes(word) as usize)
      .take_while(|&offset| offset != 0)
      .map(|o| [bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]])
      .collect()
  };
  assert_eq!(tags(&after), tags(&before), "every pointer finds its block");
  let map = |bytes: &[u8]| {
    bytes[block(bytes, *b" PAM")..block(bytes, *b"62UD")].to_vec()
  };
  assert_eq!(map(&after), map(&before), "battle map unchanged");

  let reloaded = load(&written);
  assert_eq!(reloaded.forges.len(), forges + 1);
  assert_eq!(reloaded.convoy.len(), items + 1);
}
