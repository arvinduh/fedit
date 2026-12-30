//! Tests for what players choose for their avatar.
//!
//! The avatar's section is written out again here, so a wrong offset in the
//! crate makes a test fail.

use fedit_fates::AvatarCustomization;
use fedit_fates::Character;
use fedit_fates::Class;
use fedit_fates::Edit;
use fedit_fates::Error;
use fedit_fates::Group;
use fedit_fates::Rgb;
use fedit_fates::Rule;
use fedit_fates::Save;
use fedit_fates::StatKind;
use fedit_fates::UnitId;

mod synthetic;

/// An avatar's section.
type Section = [u8; 0x2C];

/// Number of characters that Corrin supports.
const PARTNERS: usize = 67;

/// HP of a Corrin at level 1 as a Nohr Prince, without a boon or bane in it.
const HP: u8 = 19;

/// Returns the section of the player's avatar, a man called Kamui.
fn kamui() -> Section {
  let mut section = synthetic::avatar("Kamui");
  // Class for Heart Seals, gender, build, face and hair style.
  section[0x1C..0x22].copy_from_slice(&[13, 0, 0, 1, 4, 9]);
  section[0x22..0x26].copy_from_slice(&[0x33, 0x31, 0x30, 0xFF]);
  // Decoration, a number that isn't known, and voice.
  section[0x26..0x29].copy_from_slice(&[0, 3, 2]);
  section
}

/// Returns the section of another player's avatar, who only has another
/// birthday.
fn stranger() -> Section {
  let mut section = kamui();
  section[0x2A] = 26;
  section
}

/// Builds the description of a unit that is in a castle.
fn card(character: Character, section: Section) -> Vec<u8> {
  let [low, high] = character.id().0.to_le_bytes();
  let class = Class::NohrPrince.id().0;
  [&[2, low, high, class, 0, 4][..], &section].concat()
}

/// Builds a castle block with the player's own castle and another one.
fn castle(own: &[Section], other: &[Section]) -> Vec<u8> {
  let cards = |sections: &[Section]| {
    let cards = sections.iter();
    let cards = cards.map(|&of| [card(Character::CorrinMale, of), vec![9; 7]]);
    cards.flatten().flatten().collect::<Vec<_>>()
  };
  let own = [&b"\x17\x05\x14\x20"[..], &cards(own)].concat();
  let len = u16::try_from(own.len())
    .expect("small castle")
    .to_le_bytes();
  let mut block = b"43AC".to_vec();
  block.resize(0x66, 0x11);
  block.extend(len);
  block.extend([0x0B, 0, 0, 0]);
  block.extend(own);
  block.extend(cards(other));
  block
}

/// Builds a save with these units in the camp:
///
/// 0. The player's avatar.
/// 1. Another player's avatar, who has no supports.
/// 2. Kana, whose father is the player's avatar.
/// 3. Kiragi, whose mother is a female Corrin.
/// 4. Shigure, whose father is a stranger with another boon.
///
/// The avatar has `section` and its children know of `traits`.
fn sample_with(section: Section, name: &'static str) -> synthetic::Save {
  let traits = [section[0x1A], section[0x1B]];
  let unit = |character: Character, class: Class| synthetic::Unit {
    character: character.id().0,
    class: class.id().0,
    hp: HP,
    ..Default::default()
  };
  let avatar = |section, partners| synthetic::Unit {
    supports: vec![0; partners],
    ending: synthetic::Ending::Avatar { name: "" },
    avatar: Some(section),
    ..unit(Character::CorrinMale, Class::NohrPrince)
  };
  let child = |character, [father, mother]: [Character; 2], parent_traits| {
    synthetic::Unit {
      ending: synthetic::Ending::Child {
        father: father.id().0,
        mother: mother.id().0,
      },
      parent_traits,
      ..unit(character, Class::CavalierMale)
    }
  };
  let camp = vec![
    avatar(section, PARTNERS),
    avatar(stranger(), 0),
    child(
      Character::KanaMale,
      [Character::CorrinMale, Character::Azura],
      [traits, [0, 0]],
    ),
    child(
      Character::Kiragi,
      [Character::Takumi, Character::CorrinFemale],
      [[0, 0], [2, 7]],
    ),
    child(
      Character::Shigure,
      [Character::CorrinMale, Character::Azura],
      [[3, 7], [0, 0]],
    ),
  ];
  synthetic::Save {
    avatar_name: name,
    groups: vec![(3, camp)],
    castle: castle(&[section, stranger(), section], &[kamui(), stranger()]),
    ..Default::default()
  }
}

/// Builds the save that edits start from.
fn sample() -> synthetic::Save {
  sample_with(kamui(), "Kamui")
}

/// Opens a save.
fn open(save: &synthetic::Save) -> Save {
  Save::from_container(&save.container()).expect("save opens")
}

/// Returns the avatar of the sample as it is read.
fn choices() -> AvatarCustomization {
  AvatarCustomization {
    name: "Kamui".to_string(),
    boon: Some(StatKind::Strength),
    bane: Some(StatKind::Defense),
    build: 1,
    face: 4,
    hair: 9,
    hair_color: Rgb::new(0x33, 0x31, 0x30),
    decoration: 0,
    voice: 2,
    birthday_month: 6,
    birthday_day: 25,
  }
}

/// Makes an edit that breaks rules, and returns those.
fn broken_rules(save: &mut Save, choices: &AvatarCustomization) -> Vec<Rule> {
  let result = save.edit(|draft| draft.set_avatar(choices));
  let Err(Error::Rejected(rejected)) = result else {
    panic!("{choices:?} should break a rule: {result:?}");
  };
  rejected.blocking().map(|problem| problem.rule).collect()
}

#[test]
fn reading_the_avatar() {
  let save = open(&sample());
  assert_eq!(save.avatar().ok(), Some(choices()), "every choice");
  let camp = |index| UnitId {
    group: Group::Camp,
    index,
  };
  assert_eq!(save.avatar_id(), Some(camp(0)), "not the other player's");
  let unit = save.unit(camp(1)).expect("the other one");
  let other = unit.avatar().expect("an avatar too").choices();
  assert_eq!(other.birthday_day, 26, "their birthday");
  assert_eq!(save.problems(), [], "the sample follows every rule");
}

#[test]
fn telling_the_own_avatar_from_others() {
  let mut save = sample();
  save.groups[0].1.remove(0);
  let mut nobody = open(&save);
  assert_eq!(nobody.avatar_id(), None, "nobody has supports");
  assert!(
    matches!(nobody.avatar(), Err(Error::AvatarNotFound)),
    "nobody is"
  );
  let result = nobody.edit(|draft| draft.set_avatar(&choices()));
  assert!(matches!(result, Err(Error::AvatarNotFound)), "{result:?}");

  let mut save = sample();
  save.groups[0].1[1].supports = vec![0; PARTNERS];
  save.groups[0].1[0].avatar = Some(synthetic::avatar("Rival"));
  let named = open(&save);
  let found = named.avatar_id().map(|id| id.index);
  assert_eq!(found, Some(1), "the one in the header");
  save.avatar_name = "Someone";
  assert_eq!(open(&save).avatar_id(), None, "it could be either");
}

#[test]
fn every_copy_of_the_avatar_changes() {
  let new = AvatarCustomization {
    name: "Kana's father".chars().take(12).collect(),
    boon: Some(StatKind::Skill),
    bane: Some(StatKind::Luck),
    build: 0,
    face: 6,
    hair: 11,
    hair_color: Rgb::new(1, 2, 3),
    decoration: 0,
    voice: 1,
    birthday_month: 2,
    birthday_day: 29,
  };
  let mut section = synthetic::avatar("Kana's fathe");
  section[0x1A..0x22].copy_from_slice(&[4, 6, 13, 0, 0, 0, 6, 11]);
  section[0x22..0x26].copy_from_slice(&[1, 2, 3, 0xFF]);
  section[0x26..0x2B].copy_from_slice(&[0, 3, 1, 2, 29]);

  let mut save = open(&sample());
  let applied = save.edit(|draft| draft.set_avatar(&new)).expect("allowed");
  let warned: Vec<_> = applied.warnings.iter().map(|of| of.rule).collect();
  assert_eq!(warned, [Rule::StatCap], "the caps change");
  assert_eq!(save.avatar().ok(), Some(new.clone()), "it reads back");
  // The boon is in Skill and the bane in Luck, so the HP stays.
  let expected = sample_with(section, "Kana's fathe").container();
  let saved = save.container().expect("save builds");
  assert_eq!(saved.preview, expected.preview, "header");
  assert!(saved.payload == expected.payload, "the rest of the save");

  let mut by_value = open(&sample());
  by_value
    .edit(|draft| draft.make(&Edit::Avatar(new.clone())))
    .expect("allowed");
  assert!(by_value == save, "a value does the same as the method");

  let edit = |save: &mut Save| save.edit(|draft| draft.set_avatar(&choices()));
  edit(&mut save).expect("back again");
  let back = save.container().expect("save builds");
  assert!(back == sample().container(), "nothing else had changed");
}

#[test]
fn a_boon_or_bane_in_hp_changes_the_hp() {
  use StatKind::Hp;
  use StatKind::Magic;
  let mut save = open(&sample());
  let hp = |save: &Save| {
    let id = save.avatar_id().expect("the avatar is there");
    save.unit(id).expect("it is a unit").current_hp()
  };
  for (boon, bane, expected) in [
    (Hp, Magic, HP + 3),
    (Magic, Hp, HP - 2),
    (Hp, Magic, HP + 3),
    (Magic, StatKind::Luck, HP),
  ] {
    let new = AvatarCustomization {
      boon: Some(boon),
      bane: Some(bane),
      ..choices()
    };
    save.edit(|draft| draft.set_avatar(&new)).expect("allowed");
    assert_eq!(hp(&save), expected, "good at {boon} and bad at {bane}");
  }
}

#[test]
fn names_have_to_fit() {
  let mut save = open(&sample());
  for name in ["", "Thirteen char", "A\0b"] {
    let new = AvatarCustomization {
      name: name.to_string(),
      ..choices()
    };
    let result = save.edit(|draft| draft.set_avatar(&new));
    let is_refused = matches!(result, Err(Error::InvalidName { max: 12 }));
    assert!(is_refused, "'{name}': {result:?}");
  }
  assert_eq!(save.avatar().ok(), Some(choices()), "nothing changed");
}

/// Problems are told apart by the unit's name, so the old one has to count.
#[test]
fn problems_from_before_do_not_stop_a_new_name() {
  let mut sample = sample();
  sample.groups[0].1[0].level = 60;
  let mut save = open(&sample);
  let problems = save.problems().len();
  assert_eq!(problems, 1, "the level is too high");
  let new = AvatarCustomization {
    name: "Corrin".to_string(),
    ..choices()
  };
  save.edit(|draft| draft.set_avatar(&new)).expect("allowed");
  assert_eq!(save.problems().len(), problems, "still only that");
}

#[test]
fn a_header_with_another_name_is_fixed() {
  let mut sample = sample();
  sample.avatar_name = "Corrin";
  let mut save = open(&sample);
  let problems = save.problems();
  let rules: Vec<_> = problems.iter().map(|problem| problem.rule).collect();
  assert_eq!(rules, [Rule::HeaderMatches], "the unit's name counts");
  let fix = problems[0].fixes[0].edit.clone();
  save
    .edit(|draft| draft.make(&fix))
    .expect("it can be fixed");
  assert_eq!(save.problems(), [], "nothing is left");
  assert_eq!(save.preview().avatar_name(), "Kamui", "the avatar's");
}

#[test]
fn choices_that_the_game_does_not_have_are_refused() {
  let mut save = open(&sample());
  let looks = [
    AvatarCustomization {
      build: 2,
      ..choices()
    },
    AvatarCustomization {
      face: 7,
      ..choices()
    },
    AvatarCustomization {
      hair: 12,
      ..choices()
    },
    AvatarCustomization {
      voice: 3,
      ..choices()
    },
    // Only women have these.
    AvatarCustomization {
      decoration: 1,
      ..choices()
    },
  ];
  for new in &looks {
    assert_eq!(broken_rules(&mut save, new), [Rule::AvatarChoice]);
  }
  for (month, day, nearest) in [
    (2, 30, (2, 29)),
    (4, 31, (4, 30)),
    (13, 1, (12, 1)),
    (0, 0, (1, 1)),
    (12, 32, (12, 31)),
  ] {
    let new = AvatarCustomization {
      birthday_month: month,
      birthday_day: day,
      hair: 12,
      ..choices()
    };
    let broken = broken_rules(&mut save, &new);
    assert_eq!(
      broken,
      [Rule::AvatarChoice, Rule::Birthday],
      "{month}/{day}"
    );
    let mut save = save.clone();
    let applied = save
      .edit_with_fixes(|draft| draft.set_avatar(&new))
      .expect("both can be fixed");
    assert_eq!(applied.fixed.len(), 2, "each once");
    let now = save.avatar().expect("the avatar is there");
    let birthday = (now.birthday_month, now.birthday_day);
    assert_eq!((birthday, now.hair), (nearest, 11), "the nearest ones");
  }
  let (hp, none) = (Some(StatKind::Hp), None);
  for (boon, bane) in [(hp, hp), (hp, none), (none, hp)] {
    let new = AvatarCustomization {
      boon,
      bane,
      ..choices()
    };
    assert_eq!(broken_rules(&mut save, &new), [Rule::BoonAndBane]);
  }
}

#[test]
fn women_have_hair_decorations() {
  let mut sample = sample();
  let avatar = &mut sample.groups[0].1[0];
  avatar.character = Character::CorrinFemale.id().0;
  avatar.class = Class::NohrPrincess.id().0;
  let mut save = open(&sample);
  let with = |decoration| AvatarCustomization {
    decoration,
    ..choices()
  };
  save
    .edit(|draft| draft.set_avatar(&with(5)))
    .expect("she can");
  assert_eq!(save.avatar().ok(), Some(with(5)), "the last one");
  assert_eq!(broken_rules(&mut save, &with(6)), [Rule::AvatarChoice]);
}

#[test]
fn a_damaged_castle_is_left_alone() {
  let mut sample = sample();
  let long = 0xFFFF_u16.to_le_bytes();
  sample.castle[0x66..0x68].copy_from_slice(&long);
  let castle = sample.castle.clone();
  let mut save = open(&sample);
  let new = AvatarCustomization {
    name: "Corrin".to_string(),
    ..choices()
  };
  save.edit(|draft| draft.set_avatar(&new)).expect("allowed");
  let mut blocks = save.other_blocks();
  let block = blocks.find(|(tag, _)| tag.0 == *b"43AC");
  assert_eq!(
    block.map(|(_, bytes)| bytes),
    Some(&castle[..]),
    "as it was"
  );
}
