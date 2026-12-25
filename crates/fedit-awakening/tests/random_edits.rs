//! Applies thousands of random edits, and asserts that each one is either
//! refused or leaves a save that opens again and passes the check.
//!
//! The structure of every written file is also checked here without using any
//! of the code under test.

use std::thread;

use fedit_awakening as awakening;
use fedit_compress as compress;

use awakening::Save;
use awakening::check::Rule;
use awakening::convoy::Item;
use awakening::convoy::ItemType;
use awakening::roster::Character;
use awakening::roster::Class;
use awakening::roster::Gender;
use awakening::roster::Skill;
use awakening::roster::UnitStatus;

const SAVES: [&[u8]; 5] = [
  include_bytes!("fixtures/20200831-225628/Chapter0"),
  include_bytes!("fixtures/20200831-225628/Chapter1"),
  include_bytes!("fixtures/20200831-225628/Chapter2"),
  include_bytes!("fixtures/20200831-225628/Map0"),
  include_bytes!("fixtures/20200831-225628/Map1"),
];

/// Edits applied to each sample save.
const EDITS: usize = 800;

/// Accepted edits after which a sample save starts over.
const MAX_STACKED: usize = 25;

/// Small repeatable random number generator (xorshift).
struct Random(u64);

impl Random {
  fn next(&mut self) -> u64 {
    self.0 ^= self.0 << 13;
    self.0 ^= self.0 >> 7;
    self.0 ^= self.0 << 17;
    self.0
  }

  /// Returns a number below `end`.
  fn below(&mut self, end: usize) -> usize {
    usize::try_from(self.next() % end as u64).expect("fits usize")
  }

  /// Returns any byte, favoring the edges of its range.
  fn byte(&mut self) -> u8 {
    match self.below(8) {
      0 => 0,
      1 => u8::MAX,
      _ => self.next().to_le_bytes()[3],
    }
  }

  /// Returns a number of up to 16 bits, mostly small.
  fn word(&mut self) -> u16 {
    if self.below(6) == 0 {
      u16::from_le_bytes([self.byte(), self.byte()])
    } else {
      u16::from(self.byte())
    }
  }

  fn signed(&mut self) -> i8 {
    self.byte().cast_signed() / 8
  }

  fn name(&mut self) -> String {
    let letters = ['A', 'z', 'é', 'ル', '🐉', ' ', '\0'];
    let len = self.below(22);
    (0..len)
      .map(|_| letters[self.below(letters.len())])
      .collect()
  }
}

/// An edit that [`edit`] tried.
struct Edit {
  /// Which arm of [`edit`] ran.
  kind: usize,
  /// Whether the setter accepted it.
  accepted: bool,
  /// Description for failure messages.
  context: String,
}

/// Number of arms in [`edit`].
const KINDS: usize = 34;

/// Arms of [`edit`] that only make disabled edits: changing the chapter,
/// killing, adding and moving units.
const NEVER_WRITTEN: [usize; 4] = [4, 31, 32, 33];

/// Applies one random edit. A setter may refuse it, which changes nothing.
#[expect(clippy::too_many_lines, reason = "one arm per kind of edit")]
fn edit(save: &mut Save, random: &mut Random) -> Edit {
  let unit = random.below(save.roster.len());
  let slot = random.below(6);
  let (byte, word) = (random.byte(), random.word());
  let kind = random.below(KINDS);
  let accepted = match kind {
    0 => save.set_gold(u32::from(word) * 40).is_ok(),
    1 => {
      save.set_renown(u32::from(word));
      true
    }
    2 => {
      let time = awakening::PlayTime::from_secs(u64::from(word) * 99);
      save.set_play_time(time);
      true
    }
    3 => {
      let all = [
        awakening::Difficulty::Normal,
        awakening::Difficulty::Hard,
        awakening::Difficulty::Lunatic,
        awakening::Difficulty::LunaticPlus,
      ];
      save.set_difficulty(all[random.below(4)]).is_ok()
    }
    4 => save.set_chapter(word).is_ok(),
    5 => {
      let mut custom = save.avatar_customization().expect("read avatar");
      match random.below(5) {
        0 => custom.name = random.name(),
        1 => custom.build = byte,
        2 => custom.birthday_day = byte,
        3 => custom.asset = custom.flaw,
        _ => custom.gender = custom.gender.opposite(),
      }
      save.set_avatar_customization(&custom).is_ok()
    }
    6 | 7 => save.roster[unit].set_level(byte % 48).is_ok(),
    8 => save.roster[unit].set_exp(byte).is_ok(),
    9 | 10 => {
      let class = Class::from_id(byte % 90);
      save.roster[unit].set_class(class).is_ok()
    }
    11 | 12 => {
      let skill = Skill::from_id(word % 120);
      if random.below(2) == 0 {
        save.roster[unit].learn_skill(skill);
      }
      save.roster[unit].set_skill(slot, skill).is_ok()
    }
    13 => {
      save.roster[unit].learn_skill(Skill::from_id(word));
      true
    }
    14 => {
      let known = save.roster[unit].repertoire().to_vec();
      if let Some(&skill) = known.get(slot) {
        save.roster[unit].unlearn_skill(skill);
      }
      true
    }
    15..=17 => {
      let item = Item::new(ItemType::from_id(word % 400));
      save.roster[unit].set_item(slot, item).is_ok()
    }
    18 => save.roster[unit].clear_item(slot).is_ok(),
    19 => save.roster[unit].equip(slot).is_ok(),
    20 => save.roster[unit].set_growth(slot, byte).is_ok(),
    21 => save.roster[unit].hp.set_total(byte).is_ok(),
    22 => save.roster[unit].set_current_hp(byte).is_ok(),
    23 => save.roster[unit].set_weapon_rank(slot, byte).is_ok(),
    24 => save.roster[unit].set_boots_movement(byte).is_ok(),
    25 => {
      save.roster[unit].set_battles(word);
      save.roster[unit].set_victories(word);
      true
    }
    26 => {
      let item = usize::from(random.word() % 400);
      save.convoy.set_durability(item, word).is_ok()
    }
    27 | 28 => {
      let base = ItemType::from_id(word % 200);
      let (might, hit) = (random.signed(), random.signed());
      let name = random.name();
      save
        .forge_and_store(base, name, might, hit, 0, None)
        .is_ok()
    }
    29 => {
      let (might, hit) = (random.signed(), random.signed());
      let name = random.name();
      save
        .forge_unit_weapon(unit, slot, name, might, hit, 0)
        .is_ok()
    }
    30 => save.forges.remove_forge(slot).is_some(),
    31 => save.roster[unit].set_status(UnitStatus::Dead).is_ok(),
    32 => save
      .roster
      .add_unit(Character::from_id(word % 60), Class::Fighter)
      .is_ok(),
    _ => {
      let gender = Gender::Male;
      save.roster[unit].set_gender(gender).is_ok()
        && save.roster[unit].set_coordinates(byte, 0).is_ok()
    }
  };
  Edit {
    kind,
    accepted,
    context: format!("edit {kind} of unit {unit} with {byte} and {word}"),
  }
}

/// Splits a file into its blocks, following the table at its start.
fn blocks(raw: &[u8]) -> Vec<Vec<u8>> {
  let save = compress::unpack(raw).expect("unpack save");
  let bytes = [save.preview, save.payload].concat();
  let mut offsets: Vec<usize> = bytes[0xC4..]
    .as_chunks::<4>()
    .0
    .iter()
    .map(|&word| u32::from_le_bytes(word) as usize)
    .take_while(|&offset| offset != 0)
    .collect();
  assert!(offsets.is_sorted(), "blocks are in order");
  offsets.push(bytes.len());
  offsets
    .windows(2)
    .map(|pair| bytes[pair[0]..pair[1]].to_vec())
    .collect()
}

/// Asserts that the edited file has the same blocks as the original, and that
/// those fedit can't edit are unchanged.
fn assert_same_structure(original: &[u8], written: &[u8], context: &str) {
  let (before, after) = (blocks(original), blocks(written));
  assert_eq!(before.len(), after.len(), "{context}");
  for (old, new) in before.iter().zip(&after) {
    let tag = &old[..4];
    assert_eq!(tag, &new[..4], "{context}");
    match tag {
      b"RESU" | b"NART" => assert_eq!(old.len(), new.len(), "{context}"),
      b"IFER" => {
        assert_eq!(new.len(), 7 + usize::from(new[5]) * 0x2C, "{context}");
      }
      b"TINU" => {}
      _ => assert!(old == new, "{context}: {tag:?} changed"),
    }
  }
}

/// What happened to the edits of one sample save.
struct Outcome {
  /// How often each arm of [`edit`] changed the written file.
  written: [usize; KINDS],
  /// Rules that refused an edit.
  broken: Vec<Rule>,
}

/// Applies random edits to one sample save, starting over now and then.
fn run(raw: &[u8], mut random: Random) -> Outcome {
  let mut outcome = Outcome {
    written: [0; KINDS],
    broken: Vec::new(),
  };
  let original = Save::from_bytes(raw).expect("parse save");
  let mut save = original.clone();
  let mut previous = raw.to_vec();
  let mut stacked = 0;
  for step in 0..EDITS {
    let mut draft = save.clone();
    let edit = edit(&mut draft, &mut random);
    let context = format!("step {step}: {}", edit.context);
    match draft.check() {
      Ok(checked) => {
        let bytes = checked.as_bytes().to_vec();
        assert_same_structure(raw, &bytes, &context);
        let reopened = Save::from_bytes(&bytes).expect("save opens again");
        let again = reopened.check().expect("save passes again");
        assert_eq!(again.as_bytes(), bytes, "{context}");
        if edit.accepted && bytes != previous {
          outcome.written[edit.kind] += 1;
        }
        previous = bytes;
        save = checked.into_save();
        stacked += 1;
      }
      Err(rejected) => {
        let rules: Vec<Rule> = rejected.blocking().map(|p| p.rule).collect();
        assert!(!rules.is_empty(), "{context}");
        outcome.broken.extend(rules);
      }
    }
    if stacked == MAX_STACKED {
      save = original.clone();
      previous = raw.to_vec();
      stacked = 0;
    }
  }
  outcome
}

#[test]
fn test_random_edits_never_write_an_invalid_save() {
  let outcomes: Vec<Outcome> = thread::scope(|scope| {
    let runs: Vec<_> = (0x0FED_1700..)
      .zip(SAVES)
      .map(|(seed, raw)| scope.spawn(move || run(raw, Random(seed))))
      .collect();
    runs
      .into_iter()
      .map(|run| run.join().expect("no edit breaks a save"))
      .collect()
  });

  // Guards against a test that passes because nothing happened.
  for kind in 0..KINDS {
    let count: usize = outcomes.iter().map(|o| o.written[kind]).sum();
    let expected = !NEVER_WRITTEN.contains(&kind);
    assert_eq!(count > 0, expected, "edit {kind} was written {count} times");
  }
  for rule in [
    Rule::DisabledEdit,
    Rule::ReadsBack,
    Rule::KnownId,
    Rule::ClassAllowed,
    Rule::LevelLimit,
    Rule::CurrentHp,
    Rule::WeaponRank,
    Rule::EquippedItem,
    Rule::SkillLearned,
    Rule::SkillOnce,
    Rule::ForgeExists,
  ] {
    let refused = outcomes.iter().any(|o| o.broken.contains(&rule));
    assert!(refused, "no edit broke {rule:?}");
  }
}
