//! Makes thousands of random edits, and asserts that each one is either refused
//! without changing anything, or leaves a save that can be written.
//!
//! The structure of every written file is also checked here without using any
//! of the code under test.

use std::collections::BTreeSet;
use std::thread;

use fedit_compress as compress;

use fedit_awakening::BattleEdit;
use fedit_awakening::Character;
use fedit_awakening::Class;
use fedit_awakening::ConvoyEdit;
use fedit_awakening::Difficulty;
use fedit_awakening::Edit;
use fedit_awakening::Error;
use fedit_awakening::ForgesEdit;
use fedit_awakening::Forging;
use fedit_awakening::Group;
use fedit_awakening::HeldItem;
use fedit_awakening::Item;
use fedit_awakening::ItemKind;
use fedit_awakening::Mode;
use fedit_awakening::ParalogueState;
use fedit_awakening::PlayTime;
use fedit_awakening::Problem;
use fedit_awakening::Rule;
use fedit_awakening::Save;
use fedit_awakening::Skill;
use fedit_awakening::StatKind;
use fedit_awakening::SupportRank;
use fedit_awakening::UnitEdit;
use fedit_awakening::UnitId;
use fedit_awakening::roster::UnitStatus;

const SAVES: [&[u8]; 5] = [
  include_bytes!("fixtures/20200831-225628/Chapter0"),
  include_bytes!("fixtures/20200831-225628/Chapter1"),
  include_bytes!("fixtures/20200831-225628/Chapter2"),
  include_bytes!("fixtures/20200831-225628/Map0"),
  include_bytes!("fixtures/20200831-225628/Map1"),
];

/// Edits tried on each sample save.
const EDITS: usize = 1200;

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

  /// Returns one of the given values.
  fn pick<T: Copy>(&mut self, values: &[T]) -> T {
    values[self.below(values.len())]
  }

  fn tile(&mut self) -> [u8; 2] {
    [self.byte() % 40, self.byte() % 40]
  }

  fn character(&mut self) -> Character {
    Character::from_id(self.word() % 60)
  }

  fn forging(&mut self) -> Forging {
    Forging {
      name: self.name(),
      might: self.signed(),
      hit: self.signed(),
      crit: 0,
    }
  }

  fn name(&mut self) -> String {
    let letters = ['A', 'z', 'é', 'ル', '🐉', ' ', '\0'];
    let len = self.below(22);
    (0..len)
      .map(|_| letters[self.below(letters.len())])
      .collect()
  }
}

/// Edits that fedit makes, by the name that [`name`] gives them.
const SUPPORTED: [&str; 36] = [
  "gold",
  "renown",
  "play time",
  "difficulty",
  "mode",
  "paralogue",
  "support",
  "father",
  "avatar",
  "class",
  "level",
  "exp",
  "stat",
  "growth",
  "current HP",
  "weapon exp",
  "boots",
  "battles",
  "victories",
  "learn",
  "forget",
  "skills",
  "give",
  "take",
  "item",
  "forged item",
  "forge",
  "equip",
  "convoy add",
  "convoy remove",
  "convoy uses",
  "convoy add forged",
  "convoy forge",
  "change forge",
  "remove forge",
  "remove unused forges",
];

/// Edits that are always refused, unless they change nothing.
const DISABLED: [&str; 6] = [
  "chapter",
  "add unit",
  "remove unit",
  "status",
  "available",
  "battle",
];

/// Names a kind of edit.
///
/// A new variant doesn't compile until it is named here. Add it to
/// [`random_edit`] and to one of the two lists as well.
fn name(edit: &Edit) -> &'static str {
  match edit {
    Edit::Gold(_) => "gold",
    Edit::Renown(_) => "renown",
    Edit::PlayTime(_) => "play time",
    Edit::Difficulty(_) => "difficulty",
    Edit::Mode(_) => "mode",
    Edit::Chapter(_) => "chapter",
    Edit::Paralogue { .. } => "paralogue",
    Edit::Avatar(_) => "avatar",
    Edit::Support { .. } => "support",
    Edit::Father { .. } => "father",
    Edit::AddUnit { .. } => "add unit",
    Edit::RemoveUnit(_) => "remove unit",
    Edit::Battle(_) => "battle",
    Edit::Unit(_, edit) => match edit {
      UnitEdit::Class(_) => "class",
      UnitEdit::Level(_) => "level",
      UnitEdit::Exp(_) => "exp",
      UnitEdit::Stat(..) => "stat",
      UnitEdit::Growth(..) => "growth",
      UnitEdit::CurrentHp(_) => "current HP",
      UnitEdit::WeaponExp(..) => "weapon exp",
      UnitEdit::Boots(_) => "boots",
      UnitEdit::Battles(_) => "battles",
      UnitEdit::Victories(_) => "victories",
      UnitEdit::Learn(_) => "learn",
      UnitEdit::Forget(_) => "forget",
      UnitEdit::Skills(_) => "skills",
      UnitEdit::Give(_) => "give",
      UnitEdit::Take { .. } => "take",
      UnitEdit::Item { .. } => "item",
      UnitEdit::ForgedItem { .. } => "forged item",
      UnitEdit::Forge { .. } => "forge",
      UnitEdit::Equip(_) => "equip",
      UnitEdit::Status(_) => "status",
      UnitEdit::Available(_) => "available",
    },
    Edit::Convoy(edit) => match edit {
      ConvoyEdit::Add(_) => "convoy add",
      ConvoyEdit::Remove(_) => "convoy remove",
      ConvoyEdit::Uses { .. } => "convoy uses",
      ConvoyEdit::AddForged { .. } => "convoy add forged",
      ConvoyEdit::Forge { .. } => "convoy forge",
    },
    Edit::Forges(edit) => match edit {
      ForgesEdit::Change { .. } => "change forge",
      ForgesEdit::Remove { .. } => "remove forge",
      ForgesEdit::RemoveUnused => "remove unused forges",
    },
  }
}

/// Returns any edit, valid or not.
fn random_edit(save: &Save, random: &mut Random) -> Edit {
  match random.below(18) {
    0 => campaign_edit(save, random),
    1 => disabled_edit(save, random),
    2 | 3 => social_edit(save, random),
    4 | 5 => Edit::Convoy(convoy_edit(save, random)),
    6 | 7 => Edit::Forges(forges_edit(random)),
    _ => Edit::Unit(unit_id(save, random), unit_edit(save, random)),
  }
}

/// Returns a unit that is mostly in the camp.
fn unit_id(save: &Save, random: &mut Random) -> UnitId {
  if random.below(20) == 0 {
    let group = random.pick(&Group::ALL);
    UnitId { group, index: 0 }
  } else {
    UnitId::camp(random.below(save.group(Group::Camp).len() + 1))
  }
}

fn campaign_edit(save: &Save, random: &mut Random) -> Edit {
  let (byte, word) = (random.byte(), random.word());
  match random.below(6) {
    0 => Edit::Gold(u32::from(word) * 40),
    1 => Edit::Renown(u32::from(word) * 40),
    2 => {
      let secs = u64::from(word) * 990;
      Edit::PlayTime(PlayTime::from_secs(secs))
    }
    3 => Edit::Difficulty(random.pick(&[
      Difficulty::Normal,
      Difficulty::Hard,
      Difficulty::Lunatic,
      Difficulty::LunaticPlus,
    ])),
    4 => Edit::Mode(random.pick(&[Mode::Classic, Mode::Casual])),
    _ => {
      let mut custom = save.avatar().expect("read avatar");
      match random.below(5) {
        0 => custom.name = random.name(),
        1 => custom.build = byte % 4,
        2 => custom.birthday_day = byte,
        3 => custom.asset = custom.flaw,
        _ => custom.gender = custom.gender.opposite(),
      }
      Edit::Avatar(custom)
    }
  }
}

/// Returns an edit of supports, marriages or paralogues, mostly between
/// characters who are in the save.
fn social_edit(save: &Save, random: &mut Random) -> Edit {
  let mut character = || match random.below(8) {
    0 => random.character(),
    _ => save.group(Group::Camp)[random.below(save.group(Group::Camp).len())]
      .character(),
  };
  let (a, b) = (character(), character());
  match random.below(4) {
    0 => Edit::Paralogue {
      number: random.byte() % 25,
      state: random.pick(&[
        ParalogueState::Locked,
        ParalogueState::Unlocked,
        ParalogueState::Completed,
      ]),
    },
    1 => Edit::Father {
      child: random.pick(&[
        Character::Owain,
        Character::Severa,
        Character::Gerome,
        Character::Nah,
      ]),
      father: b,
    },
    _ => Edit::Support {
      a,
      b,
      rank: random.pick(&SupportRank::ALL),
    },
  }
}

fn disabled_edit(save: &Save, random: &mut Random) -> Edit {
  let index = random.below(save.group(Group::Camp).len());
  let id = UnitId::camp(index);
  let character = random.character();
  let class = Class::from_id(random.byte() % 90);
  let status = [UnitStatus::Dead, UnitStatus::Retreated];
  match random.below(6) {
    0 => Edit::Chapter(random.byte() % 30),
    1 => Edit::AddUnit { character, class },
    2 => Edit::RemoveUnit(id),
    3 => Edit::Unit(id, UnitEdit::Status(random.pick(&status))),
    4 => Edit::Unit(id, UnitEdit::Available(false)),
    _ => Edit::Battle(battle_edit(random)),
  }
}

fn battle_edit(random: &mut Random) -> BattleEdit {
  let (unit, to) = (random.below(5), random.tile());
  let (character, class) = (random.character(), Class::Fighter);
  match random.below(8) {
    0 => BattleEdit::Deploy { unit, to },
    1 => BattleEdit::Withdraw { unit },
    2 => BattleEdit::Move { unit, to },
    3 => BattleEdit::Defeat { unit },
    4 => BattleEdit::AddEnemy {
      character,
      class,
      to,
    },
    5 => BattleEdit::RemoveEnemy { unit },
    6 => BattleEdit::AddAlly {
      character,
      class,
      to,
    },
    _ => BattleEdit::RemoveAlly { unit },
  }
}

fn convoy_edit(save: &Save, random: &mut Random) -> ConvoyEdit {
  let any = Item::from_id(random.word() % 400);
  let stored = save.convoy().items();
  let item = match stored.get(random.below(stored.len() + 4)) {
    Some(stored) => stored.item(),
    None => any,
  };
  match random.below(6) {
    0 => ConvoyEdit::Add(HeldItem::new(any)),
    1 => ConvoyEdit::Remove(item),
    2 => ConvoyEdit::Uses {
      item,
      uses: random.word(),
    },
    3 | 4 => ConvoyEdit::AddForged {
      base: Item::from_id(random.word() % 200),
      forging: random.forging(),
      uses: None,
    },
    _ => ConvoyEdit::Forge {
      item,
      forging: random.forging(),
    },
  }
}

fn forges_edit(random: &mut Random) -> ForgesEdit {
  let position = random.below(4);
  match random.below(4) {
    0 | 1 => ForgesEdit::Change {
      position,
      forging: random.forging(),
    },
    2 => ForgesEdit::Remove { position },
    _ => ForgesEdit::RemoveUnused,
  }
}

fn unit_edit(save: &Save, random: &mut Random) -> UnitEdit {
  let slot = random.below(6);
  let (byte, word) = (random.byte(), random.word());
  let stat = random.pick(&StatKind::ALL);
  let skill = Skill::from_id(word % 120);
  match random.below(24) {
    0 | 1 => UnitEdit::Class(Class::from_id(byte % 90)),
    2 => UnitEdit::Level(byte % 48),
    3 => UnitEdit::Exp(byte),
    4 => UnitEdit::Stat(stat, byte),
    5 => UnitEdit::Growth(stat, byte),
    6 => UnitEdit::CurrentHp(byte),
    7 => {
      let kinds = [ItemKind::Sword, ItemKind::Staff, ItemKind::Seal];
      UnitEdit::WeaponExp(random.pick(&kinds), byte)
    }
    8 => UnitEdit::Boots(byte),
    9 => UnitEdit::Battles(word),
    10 => UnitEdit::Victories(word),
    11 => UnitEdit::Learn(Skill::from_id(word)),
    12 => {
      let known = save.group(Group::Camp)[0].learned_skills();
      UnitEdit::Forget(known.get(slot).copied().unwrap_or(skill))
    }
    13 | 14 => {
      let known = save.group(Group::Camp)[0].learned_skills();
      let count = random.below(7);
      let skills = (0..count).map(|_| {
        let known = known.get(random.below(8)).copied();
        known.unwrap_or(skill)
      });
      UnitEdit::Skills(skills.collect())
    }
    15 | 16 => {
      let item = HeldItem::new(Item::from_id(word % 400));
      let item = (random.below(4) > 0).then_some(item);
      UnitEdit::Item { slot, item }
    }
    17 | 18 => UnitEdit::Give(HeldItem::new(Item::from_id(word % 400))),
    19 => UnitEdit::Take { slot },
    20 => UnitEdit::ForgedItem {
      slot,
      position: random.below(4),
      uses: Some(random.word()),
    },
    21 => UnitEdit::Forge {
      slot,
      forging: random.forging(),
    },
    _ => UnitEdit::Equip((slot < 5).then_some(slot)),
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
      b"PAMG" => {
        // Only the states of paralogues 1 to 17 can change.
        let states: Vec<usize> =
          (27..=43).map(|map| 62 + map * 29 + 1).collect();
        let mut changed =
          (0..old.len().max(new.len())).filter(|&i| old.get(i) != new.get(i));
        assert!(changed.all(|i| states.contains(&i)), "{context}");
      }
      _ => assert!(old == new, "{context}: {tag:?} changed"),
    }
  }
}

/// What happened to the edits of one sample save.
#[derive(Default)]
struct Outcome {
  /// Edits that were tried.
  tried: BTreeSet<&'static str>,
  /// Edits that changed the written file.
  written: BTreeSet<&'static str>,
  /// Rules that refused an edit.
  broken: Vec<Rule>,
}

/// Makes random edits to one sample save, starting over now and then.
fn run(raw: &[u8], mut random: Random) -> Outcome {
  let mut outcome = Outcome::default();
  let original = Save::from_bytes(raw).expect("parse save");
  let mut save = original.clone();
  let mut bytes = raw.to_vec();
  let mut stacked = 0;
  for step in 0..EDITS {
    let edit = random_edit(&save, &mut random);
    let context = format!("step {step}: {edit:?}");
    let before = save.clone();
    outcome.tried.insert(name(&edit));
    match save.edit(|draft| draft.make(&edit)) {
      Ok(applied) => {
        let blocked = applied.warnings.iter().any(Problem::is_blocking);
        assert!(!blocked, "{context}: accepted with a blocking problem");
        if save == before {
          continue;
        }
        // Whatever is accepted can be written: this never finds a problem that
        // the edit wasn't refused for.
        let written = save.to_bytes().expect(&context);
        assert_same_structure(raw, &written, &context);
        let reopened = Save::from_bytes(&written).expect("save opens again");
        let again = reopened.to_bytes().expect("save is written again");
        assert_eq!(again, written, "{context}");
        if written != bytes {
          outcome.written.insert(name(&edit));
        }
        bytes = written;
        stacked += 1;
      }
      Err(err) => {
        assert!(save == before, "{context}: refused, but changed the save");
        if let Error::Rejected(rejected) = err {
          outcome.broken.extend(rejected.blocking().map(|p| p.rule));
        }
      }
    }
    if stacked == MAX_STACKED {
      save = original.clone();
      bytes = raw.to_vec();
      stacked = 0;
    }
  }
  outcome
}

#[test]
fn test_random_edits_are_refused_or_safe() {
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
  let all = |names: fn(&Outcome) -> &BTreeSet<&'static str>| {
    outcomes
      .iter()
      .flat_map(names)
      .copied()
      .collect::<BTreeSet<_>>()
  };

  // Guards against a test that passes because nothing happened.
  let every: BTreeSet<_> = SUPPORTED.into_iter().chain(DISABLED).collect();
  assert_eq!(all(|o| &o.tried), every, "every kind of edit is tried");
  assert_eq!(all(|o| &o.written), BTreeSet::from(SUPPORTED));
  for rule in [
    Rule::DisabledEdit,
    Rule::ReadsBack,
    Rule::KnownId,
    Rule::ClassAllowed,
    Rule::LevelLimit,
    Rule::ExpLimit,
    Rule::BootsLimit,
    Rule::GoldLimit,
    Rule::RenownLimit,
    Rule::PlayTimeLimit,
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
