//! Tests that saves survive a no-edit write and that harmful edits are refused.

use std::slice;

use fedit_compress as compress;

use fedit_awakening::BattleEdit;
use fedit_awakening::Character;
use fedit_awakening::Class;
use fedit_awakening::ConvoyEdit;
use fedit_awakening::Difficulty;
use fedit_awakening::Edit;
use fedit_awakening::Error;
use fedit_awakening::Forging;
use fedit_awakening::Group;
use fedit_awakening::Item;
use fedit_awakening::Mode;
use fedit_awakening::ParalogueState;
use fedit_awakening::PlayTime;
use fedit_awakening::Rule;
use fedit_awakening::Save;
use fedit_awakening::StatKind;
use fedit_awakening::SupportRank;
use fedit_awakening::UnitEdit;
use fedit_awakening::UnitId;
use fedit_awakening::avatar::Rgb;
use fedit_awakening::avatar::StatFocus;
use fedit_awakening::roster::Gender;
use fedit_awakening::roster::UnitStatus;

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
  let id = save.find(character).expect("character in the army");
  assert_eq!(id.group, Group::Camp, "{character} is in the camp");
  id.index
}

/// Returns a save's file contents.
fn write(save: &Save) -> Vec<u8> {
  save.to_bytes().expect("pack save")
}

/// Asserts that `edit` is refused for the `expected` reason, and that the save
/// stays as it was.
fn assert_refused(raw: &[u8], expected: &str, edit: &Edit) {
  let mut save = load(raw);
  let Err(Error::Rejected(rejected)) = save.edit(|draft| draft.make(edit))
  else {
    panic!("{edit:?} is refused");
  };
  let disabled: Vec<&str> = rejected
    .blocking()
    .filter(|p| p.rule == Rule::DisabledEdit)
    .map(|p| p.detail.as_str())
    .collect();
  assert!(
    disabled.iter().any(|detail| detail.starts_with(expected)),
    "expected '{expected}', got {disabled:?}"
  );
  assert!(save == load(raw), "a refused edit changes nothing");
}

/// Edits a camp unit of a save that hasn't been edited yet.
fn unit(raw: &[u8], character: Character, edit: UnitEdit) -> Edit {
  Edit::Unit(UnitId::camp(index_of(&load(raw), character)), edit)
}

fn forging(name: &str) -> Forging {
  Forging {
    name: name.to_string(),
    might: 1,
    ..Forging::default()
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
    let written = write(&load(raw));
    let before = compress::unpack(raw).expect("unpack original");
    let after = compress::unpack(&written).expect("unpack written");
    assert!(before == after, "{name} changed without an edit");
  }

  let global =
    fedit_awakening::GlobalSave::from_bytes(GLOBAL).expect("parse global");
  let written = global.to_bytes().expect("write global");
  assert_eq!(
    compress::unpack(GLOBAL).expect("unpack original"),
    compress::unpack(&written).expect("unpack written")
  );
}

#[test]
fn test_supported_edits_are_written() {
  let mut save = load(MAP1);
  save
    .edit(|draft| {
      draft.set_gold(1234);
      draft.unit(UnitId::camp(0))?.set_level(5);
      Ok(())
    })
    .expect("set gold and level");
  let reloaded = load(&write(&save));
  assert_eq!(reloaded.gold(), 1234);
  assert_eq!(reloaded.group(Group::Camp)[0].level(), 5);
}

#[test]
fn test_campaign_edits_refused() {
  let mode = Edit::Mode(Mode::Classic);
  assert_refused(MAP1, "changing the game mode during a battle", &mode);
  assert_refused(CHAPTER0, "changing the chapter", &Edit::Chapter(12));
  for (raw, number, state, expected) in [
    (
      CHAPTER0,
      1,
      ParalogueState::Completed,
      "completing a paralogue",
    ),
    (
      CHAPTER0,
      18,
      ParalogueState::Unlocked,
      "changing SpotPass paralogues",
    ),
    (
      MAP1,
      1,
      ParalogueState::Locked,
      "changing paralogues during a battle",
    ),
  ] {
    let paralogue = Edit::Paralogue { number, state };
    assert_refused(raw, expected, &paralogue);
  }
  let difficulty = Edit::Difficulty(Difficulty::LunaticPlus);
  assert!(
    load(CHAPTER0)
      .edit(|draft| draft.make(&difficulty))
      .is_err()
  );
}

#[test]
fn test_avatar_gender_edits_refused() {
  let mut custom = load(CHAPTER0).avatar().expect("read avatar");
  custom.gender = Gender::Male;
  let expected = "changing the avatar's gender";
  assert_refused(CHAPTER0, expected, &Edit::Avatar(custom));
}

#[test]
fn test_status_edits_refused() {
  let expected = "killing, retreating or reviving a unit";
  for edit in [
    UnitEdit::Status(UnitStatus::Retreated),
    UnitEdit::Available(false),
  ] {
    let edit = unit(CHAPTER0, Character::Frederick, edit);
    assert_refused(CHAPTER0, expected, &edit);
  }
}

#[test]
fn test_chroms_marriage_is_settled_after_chapter_11() {
  let support = |b, rank| Edit::Support {
    a: Character::Chrom,
    b,
    rank,
  };
  let (none, s) = (SupportRank::None, SupportRank::S);
  let expected = "changing Chrom's marriage after chapter 11";
  assert_refused(CHAPTER0, expected, &support(Character::RobinF, none));
  assert_refused(CHAPTER0, expected, &support(Character::Sumia, s));

  // This save is from before chapter 11.
  let edits = [
    support(Character::RobinF, none),
    support(Character::Sumia, s),
  ];
  let mut save = load(CHAPTER1);
  save
    .edit(|draft| draft.make_all(&edits))
    .expect("marry someone else");
  let reloaded = load(&write(&save));
  assert_eq!(reloaded.spouse_of(Character::Chrom), Some(Character::Sumia));
  assert_eq!(reloaded.spouse_of(Character::RobinF), None);
}

#[test]
fn test_unit_membership_edits_refused() {
  let expected = "adding, removing or replacing units";
  let frederick = load(MAP1).find(Character::Frederick);
  let frederick = frederick.expect("Frederick is in the army");
  assert_eq!(frederick.group, Group::Deployed, "on the map");
  let frederick = frederick.index;
  let to = [31, 31];
  for (raw, edit) in [
    (
      MAP0,
      BattleEdit::AddEnemy {
        character: Character::Unknown(100),
        class: Class::Soldier,
        to,
      },
    ),
    (MAP0, BattleEdit::Deploy { unit: 0, to }),
    (MAP1, BattleEdit::Withdraw { unit: frederick }),
    (MAP1, BattleEdit::Defeat { unit: frederick }),
  ] {
    assert_refused(raw, expected, &Edit::Battle(edit));
  }
  let add = Edit::AddUnit {
    character: Character::Donnel,
    class: Class::Villager,
  };
  assert_refused(CHAPTER0, expected, &add);
  let vaike = UnitId::camp(index_of(&load(CHAPTER0), Character::Vaike));
  assert_refused(CHAPTER0, expected, &Edit::RemoveUnit(vaike));
}

#[test]
fn test_battle_map_edits_refused() {
  let edit = BattleEdit::Move {
    unit: 0,
    to: [0, 0],
  };
  let expected = "moving units on the battle map";
  assert_refused(MAP1, expected, &Edit::Battle(edit));

  for group in [Group::Deployed, Group::Enemy] {
    let mut save = load(MAP1);
    let id = UnitId { group, index: 0 };
    let result = save.edit(|draft| draft.unit(id).map(drop));
    assert!(matches!(result, Err(Error::UnsupportedEdit { .. })));
  }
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

/// Makes `edit` and returns the unpacked offsets it changed on disk.
fn changed_bytes(raw: &[u8], edit: &Edit) -> Vec<usize> {
  let mut save = load(raw);
  save.edit(|draft| draft.make(edit)).expect("make edit");
  let before = unpacked(raw);
  let after = unpacked(&write(&save));
  assert_eq!(before.len(), after.len(), "edit resized the save");
  (0..before.len())
    .filter(|&i| before[i] != after[i])
    .collect()
}

#[test]
fn test_play_time_is_stored_in_frames() {
  let time = PlayTime::from_secs(45_296);
  let edit = Edit::PlayTime(time);
  let mut save = load(CHAPTER0);
  save.edit(|draft| draft.make(&edit)).expect("set play time");
  let bytes = unpacked(&write(&save));
  let campaign = block(&bytes, *b"RESU") + 5;
  let frames = (45_296 * 60_u32).to_le_bytes();
  assert_eq!(bytes[1..5], frames);
  assert_eq!(bytes[campaign..campaign + 4], frames);
  for changed in changed_bytes(CHAPTER0, &edit) {
    let is_time = |start| (start..start + 4).contains(&changed);
    assert!(is_time(1) || is_time(campaign), "byte {changed:#x}");
  }
  assert_eq!(save.play_time().to_string(), "12:34:56");
}

#[test]
fn test_difficulty_changes_only_its_two_bytes() {
  for (raw, difficulty) in
    [(CHAPTER0, Difficulty::Normal), (MAP0, Difficulty::Lunatic)]
  {
    let edit = Edit::Difficulty(difficulty);
    let changed = changed_bytes(raw, &edit);
    let bytes = unpacked(raw);
    // The campaign copy sits right in front of the gold amount.
    let gold = load(raw).gold().to_le_bytes();
    assert_eq!(changed.len(), 2, "one header and one campaign byte");
    assert_eq!(changed[0], 13);
    assert_eq!(bytes[changed[1] + 1..changed[1] + 5], gold);

    let mut save = load(raw);
    save
      .edit(|draft| draft.make(&edit))
      .expect("set difficulty");
    let reloaded = load(&write(&save));
    assert_eq!(reloaded.preview().difficulty(), Some(difficulty));
    assert_eq!(reloaded.preview().mode(), load(raw).preview().mode());
  }
}

#[test]
fn test_mode_changes_only_its_two_bytes() {
  let classic = Edit::Mode(Mode::Classic);
  let bytes = unpacked(CHAPTER0);
  let user = block(&bytes, *b"RESU");
  let changed = changed_bytes(CHAPTER0, &classic);
  assert_eq!(changed.len(), 2, "{changed:?}");
  assert_eq!(changed[0], 8, "in the preview header");
  assert!(changed[1] > user, "in the campaign block");

  let mut save = load(CHAPTER0);
  save.edit(|draft| draft.make(&classic)).expect("set mode");
  let casual = Edit::Mode(Mode::Casual);
  save
    .edit(|draft| draft.make(&casual))
    .expect("set mode back");
  assert_eq!(unpacked(&write(&save)), bytes);
}

#[test]
fn test_paralogue_changes_only_its_state() {
  let lock = Edit::Paralogue {
    number: 1,
    state: ParalogueState::Locked,
  };
  assert_eq!(changed_bytes(CHAPTER0, &lock).len(), 1);
}

#[test]
fn test_removing_convoy_item_empties_only_its_slot() {
  let remove = Edit::Convoy(ConvoyEdit::Remove(Item::BronzeSword));
  let changed = changed_bytes(CHAPTER0, &remove);
  let slot = block(&unpacked(CHAPTER0), *b"NART") + 7 + 2;
  assert_eq!(changed, [slot], "48 uses fit the low byte");
}

#[test]
fn test_forging_convoy_item_moves_it() {
  let mut save = load(CHAPTER0);
  let forge = Edit::Convoy(ConvoyEdit::Forge {
    item: Item::from_id(2),
    forging: forging("Copy"),
  });
  save.edit(|draft| draft.make(&forge)).expect("forge weapon");
  let position = save.forges()[0].position();
  let reloaded = load(&write(&save));
  assert!(reloaded.convoy().find_by_id(2).is_none());
  assert!(reloaded.convoy().contains_forged_weapon(position));
}

#[test]
fn test_avatar_changes_only_its_record_and_header_name() {
  for raw in [CHAPTER0, MAP1] {
    let mut custom = load(raw).avatar().expect("read avatar");
    custom.name = "Morgan".to_string();
    custom.build = 2;
    custom.hair_color = Rgb::new(1, 2, 3);
    let edit = Edit::Avatar(custom.clone());
    let bytes = unpacked(raw);
    let record = avatar_record(&bytes);
    for i in changed_bytes(raw, &edit) {
      let in_header = (0x10..0x2A).contains(&i);
      let in_name = (record..record + 26).contains(&i);
      let is_build = i == record + 26 + 3;
      let is_hair = (record + 26 + 6..record + 26 + 9).contains(&i);
      assert!(in_header || in_name || is_build || is_hair, "byte {i:#x}");
    }

    let mut save = load(raw);
    save.edit(|draft| draft.make(&edit)).expect("set avatar");
    let reloaded = load(&write(&save));
    assert_eq!(reloaded.preview().avatar_name(), "Morgan");
    assert_eq!(reloaded.avatar().expect("read"), custom);
  }
}

/// Returns the offset of Robin's avatar record in an unpacked save.
fn avatar_record(bytes: &[u8]) -> usize {
  let name: Vec<u8> =
    "Robin".encode_utf16().flat_map(u16::to_le_bytes).collect();
  // The header has a copy of the name.
  let units = bytes[0xC0..].windows(name.len()).position(|w| w == name);
  0xC0 + units.expect("avatar record")
}

#[test]
fn test_asset_and_flaw_change_two_bytes_and_the_stats() {
  let original = load(CHAPTER0);
  let robin = index_of(&original, Character::RobinF);
  let mut custom = original.avatar().expect("read avatar");
  let record = avatar_record(&unpacked(CHAPTER0));
  let stored = &unpacked(CHAPTER0)[record + 26..record + 28];
  assert!(stored.iter().all(|raw| (1..=8).contains(raw)));
  let neutral = |kind: StatKind| {
    let stat = original.group(Group::Camp)[robin].stat(kind);
    let index = StatKind::ALL.iter().position(|k| *k == kind);
    let index = index.expect("one of eight stats");
    let base = stat.base().cast_signed();
    let asset = custom.asset.asset_additions()[index];
    base - asset - custom.flaw.flaw_additions()[index]
  };
  let (hp, luck) = (neutral(StatKind::Hp), neutral(StatKind::Luck));

  custom.asset = StatFocus::Luck;
  custom.flaw = StatFocus::Hp;
  let edit = Edit::Avatar(custom.clone());
  let mut save = load(CHAPTER0);
  save
    .edit_with_fixes(|draft| draft.make_all(slice::from_ref(&edit)))
    .expect("set asset and flaw");
  let bytes = unpacked(&write(&save));
  assert_eq!(bytes[record + 26..record + 28], [6, 1]);
  let unit = &save.group(Group::Camp)[robin];
  assert_eq!(unit.hp.base().cast_signed(), hp - 3);
  assert_eq!(unit.luck.base().cast_signed(), luck + 4);
  assert_eq!(unit.current_hp(), unit.max_hp());
  assert_eq!(unit.growths(), original.group(Group::Camp)[robin].growths());
  // Lucina is Robin's child here, and her record repeats both.
  let reloaded = load(&write(&save));
  let lucina =
    &reloaded.group(Group::Camp)[index_of(&reloaded, Character::Lucina)];
  let mother = lucina.parents().expect("Lucina's parents").mother;
  assert_eq!(mother.character, Character::RobinF);
  assert_eq!((mother.asset, mother.flaw), (custom.asset, custom.flaw));

  custom.asset = StatFocus::Unknown(0);
  assert!(save.edit(|draft| draft.set_avatar(&custom)).is_err());
}

#[test]
fn test_out_of_range_avatar_values_rejected() {
  let mut save = load(CHAPTER0);
  let current = save.avatar().expect("read avatar");
  let mut cases = vec![current; 5];
  cases[0].name = String::new();
  cases[1].name = "ThirteenChars".to_string();
  cases[2].face = 5;
  cases[3].voice = 3;
  cases[4].birthday_month = 2;
  cases[4].birthday_day = 30;
  for custom in cases {
    let edit = Edit::Avatar(custom);
    assert!(save.edit(|draft| draft.make(&edit)).is_err(), "{edit:?}");
  }
}

#[test]
fn test_forging_in_battle_save_moves_later_blocks() {
  let mut save = load(MAP1);
  let forges = save.forges().len();
  let items = save.convoy().len();
  let forge = Edit::Convoy(ConvoyEdit::AddForged {
    base: Item::IronSword,
    forging: forging("New"),
    uses: None,
  });
  save.edit(|draft| draft.make(&forge)).expect("forge weapon");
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
  assert_eq!(reloaded.forges().len(), forges + 1);
  assert_eq!(reloaded.convoy().len(), items + 1);
}
