//! Tests that saves survive a no-edit write and that harmful edits are refused.

use fedit_awakening as awakening;
use fedit_compress as compress;

use awakening::Save;
use awakening::avatar::Rgb;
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

/// Applies `edit` and asserts that writing is refused for the `expected` reason.
fn assert_refused(raw: &[u8], expected: &str, edit: impl FnOnce(&mut Save)) {
  let mut save = load(raw);
  edit(&mut save);
  match save.to_bytes() {
    Err(awakening::save::Error::UnsupportedEdit { edit }) => {
      assert_eq!(edit, expected, "refused for the wrong reason");
    }
    other => panic!("expected '{expected}' to be refused, got {other:?}"),
  }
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
    let written = load(raw).to_bytes().expect("write save");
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
  save.bookmark_move_unit(0, [0, 0]).expect("move unit");
  let reloaded = load(&save.to_bytes().expect("write save"));
  assert_eq!(reloaded.gold(), 1234);
  assert_eq!(reloaded.roster[0].level(), 5);
  assert_eq!(reloaded.deployed_units()[0].coordinates(), Some([0, 0]));
}

#[test]
fn test_campaign_edits_refused() {
  assert_refused(CHAPTER0, "changing the difficulty", |s| {
    s.preview_mut()
      .set_difficulty(awakening::Difficulty::Lunatic);
  });
  assert_refused(CHAPTER0, "changing the game mode", |s| {
    s.set_mode(awakening::GameMode::Casual);
  });
  assert_refused(CHAPTER0, "changing the chapter", |s| {
    s.set_chapter(12).expect("set chapter");
  });
}

#[test]
fn test_avatar_edits_refused() {
  assert_refused(CHAPTER0, "changing the avatar name", |s| {
    s.preview_mut().set_avatar_name("Morgan");
  });
  assert_refused(CHAPTER0, "changing the avatar", |s| {
    let mut custom = s.avatar_customization().expect("read avatar");
    custom.hair_color = Rgb::new(1, 2, 3);
    s.set_avatar_customization(&custom).expect("set avatar");
  });
  assert_refused(CHAPTER0, "changing the avatar", |s| {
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
      s.set_unit_status(unit, status).expect("set status");
    });
  }
}

#[test]
fn test_killing_then_reviving_keeps_stats() {
  let mut save = load(CHAPTER0);
  let unit = index_of(&save, Character::Frederick);
  let growths = save.roster[unit].growths();
  save
    .set_unit_status(unit, UnitStatus::Dead)
    .expect("kill unit");
  save
    .set_unit_status(unit, UnitStatus::Active)
    .expect("revive unit");
  assert_eq!(save.roster[unit].growths(), growths);
}

#[test]
fn test_storage_edits_refused() {
  assert_refused(CHAPTER0, "changing supports or marriages", |s| {
    s.supports
      .set_rank(
        Character::Chrom,
        Character::Sumia,
        awakening::SupportRank::S,
      )
      .expect("set rank");
  });
  let removed = "removing items from the convoy";
  assert_refused(CHAPTER0, removed, |s| {
    s.convoy.set_durability(1, 0).expect("remove item");
  });
  assert_refused(CHAPTER0, removed, |s| {
    s.forge_convoy_item(2, "Copy", 1, 0, 0).expect("forge item");
  });
}

#[test]
fn test_battle_save_resizing_refused() {
  let units = "adding, removing or replacing units in a battle save";
  assert_refused(MAP0, units, |s| {
    s.bookmark_spawn_enemy(Character::Unknown(100), Class::Soldier, [31, 31])
      .expect("spawn enemy");
  });
  assert_refused(MAP0, units, |s| {
    s.bookmark_deploy_unit(0, [31, 31]).expect("deploy unit");
  });
  assert_refused(MAP1, units, |s| {
    let unit = s
      .deployed_units()
      .iter()
      .position(|u| u.character() == Character::Frederick)
      .expect("Frederick deployed");
    s.bookmark_undeploy_unit(unit).expect("undeploy unit");
  });
  assert_refused(
    MAP0,
    "adding or removing forged weapons in a battle save",
    |s| {
      s.forge_and_store(ItemType::IronSword, "New", 1, 0, 0, None)
        .expect("forge weapon");
    },
  );
}
