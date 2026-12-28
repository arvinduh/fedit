//! Tests that need more than the public API.
//!
//! Some set up a save that no sample file shows, by moving units to another
//! group. The others are for the setters behind edits that are still disabled,
//! which [`Save::edit`] refuses.

use super::*;
use crate::save::avatar::StatFocus;
use crate::save::check::Rule;
use crate::save::roster::Availability;
use crate::save::roster::Character;
use crate::save::roster::Class;
use crate::save::roster::Gender;
use crate::save::roster::Group;
use crate::save::roster::GroupError;
use crate::save::roster::Unit;
use crate::save::roster::UnitId;
use crate::save::roster::UnitStatus;
use crate::save::roster::groups::UnitGroups;

const CHAPTER0: &[u8] =
  include_bytes!("../../tests/fixtures/20200831-225628/Chapter0");
const MAP0: &[u8] = include_bytes!("../../tests/fixtures/20200831-225628/Map0");

fn load(raw: &[u8]) -> Save {
  Save::from_bytes(raw).expect("parse save")
}

fn index_of(save: &Save, character: Character) -> usize {
  let camp = save.group(Group::Camp).iter();
  let mut characters = camp.map(Unit::character);
  let index = characters.position(|other| other == character);
  index.expect("character in the camp")
}

/// Returns a unit in the camp.
fn camp(save: &Save, index: usize) -> &Unit {
  &save.group(Group::Camp)[index]
}

/// Sets the mode in both places that store it.
const fn set_mode(save: &mut Save, mode: Mode) {
  save.preview.set_mode(mode);
  save.campaign.set_mode(mode);
}

/// Opens a save as if its units had been stored in other groups.
fn load_regrouped(mode: Mode, change: impl Fn(&mut UnitGroups)) -> Save {
  let mut save = load(CHAPTER0);
  set_mode(&mut save, mode);
  change(save.roster.groups_mut());
  let container = save.container().expect("build save");
  Save::from_container(&container).expect("read regrouped save")
}

#[test]
fn test_units_still_deployed_after_a_chapter_can_be_edited() {
  let mut save = load_regrouped(Mode::Casual, |groups| {
    let party: Vec<Unit> = groups.main.drain(..2).collect();
    groups.blue.extend(party);
  });
  assert!(!save.is_bookmark(), "there is no battle map");
  assert_eq!(save.problems(), []);
  assert_eq!(save.units().count(), 25);
  let (chrom, _) = save
    .units()
    .find(|(_, u)| u.character() == Character::Chrom)
    .expect("Chrom is deployed");
  assert_eq!(chrom.group, Group::Deployed);

  let edits = [
    Edit::Unit(chrom, UnitEdit::Level(5)),
    Edit::Unit(
      chrom,
      UnitEdit::Forge {
        slot: 2,
        forging: Forging {
          might: 1,
          ..Forging::default()
        },
      },
    ),
  ];
  save
    .edit(|draft| draft.make_all(&edits))
    .expect("edit Chrom");
  let position = save.forges()[0].position();
  assert!(save.is_forge_in_use(position), "Chrom carries it");
  let reopened = Save::from_bytes(&save.to_bytes().expect("pack save"))
    .expect("open packed save");
  assert_eq!(reopened.unit(chrom).map(Unit::level), Some(5));
}

#[test]
fn test_group_decides_who_has_fallen() {
  let expected = [
    (Mode::Casual, UnitStatus::Retreated),
    (Mode::Classic, UnitStatus::Dead),
  ];
  for (mode, status) in expected {
    let mut save = load_regrouped(mode, |groups| {
      let fallen = |u: &mut Unit| {
        matches!(u.character(), Character::Lucina | Character::Virion)
      };
      let units: Vec<Unit> = groups.main.extract_if(.., fallen).collect();
      groups.fallen.extend(units);
    });
    let status_of = |save: &Save, character| {
      let mut units = save.group(Group::Fallen).iter();
      units.find(|u| u.character() == character).map(Unit::status)
    };
    assert_eq!(status_of(&save, Character::Virion), Some(status));
    let lucina = status_of(&save, Character::Lucina);
    assert_eq!(lucina, Some(UnitStatus::Retreated));
    assert!(save.group(Group::Fallen).iter().all(|u| u.current_hp() > 0));

    assert_eq!(save.problems(), []);
    save
      .edit(|draft| draft.make(&Edit::Gold(5)))
      .expect("set gold");
    let id = UnitId {
      group: Group::Fallen,
      index: 0,
    };
    let result = save.edit(|draft| draft.unit(id).map(drop));
    assert!(matches!(result, Err(Error::UnsupportedEdit { .. })));
  }
}

#[test]
fn test_logbook_units_use_their_own_record() {
  let mut save = load_regrouped(Mode::Casual, |groups| {
    let robin = groups
      .main
      .iter()
      .find(|u| u.character().is_robin())
      .expect("Robin in camp");
    let mut custom = robin.avatar().expect("read avatar");
    custom.name = "Roy".to_string();
    custom.gender = Gender::Male;
    custom.asset = StatFocus::Hp;
    let mut bytes = robin.to_bytes();
    bytes[1..3].copy_from_slice(&Character::Logbook.id().to_le_bytes());
    let mut unit = Unit::from_bytes(&bytes, 0).expect("read unit");
    assert_eq!(unit.gender(), Gender::Female);
    unit.set_avatar(&custom).expect("write avatar");
    groups.main.extend([unit.clone(), unit]);
  });
  let id = UnitId::camp(save.group(Group::Camp).len() - 1);
  let unit = save.unit(id).expect("logbook unit");
  assert_eq!(unit.name(), "Roy");
  assert_eq!(unit.gender(), Gender::Male);
  let class_hp = unit.class().base_stats(Gender::Male)[0];
  assert_eq!(
    unit.hp.base(),
    class_hp + 3 + 5,
    "Robin's share and the asset"
  );

  let rules: Vec<Rule> = save.problems().iter().map(|p| p.rule).collect();
  assert!(!rules.contains(&Rule::UniqueCharacter), "{rules:?}");
  assert!(!rules.contains(&Rule::StoryUnits), "{rules:?}");

  // The class is stored with the number for the unit's own gender.
  let edits = [
    Edit::Unit(id, UnitEdit::Class(Class::Cavalier)),
    Edit::Unit(id, UnitEdit::Equip(None)),
    Edit::Unit(id, UnitEdit::CurrentHp(1)),
  ];
  save
    .edit(|draft| draft.make_all(&edits))
    .expect("change class");
  let raw_class = save.unit(id).expect("logbook unit").to_bytes()[3];
  assert_eq!(raw_class, Class::Cavalier.id(Gender::Male));
  let bride = Edit::Unit(id, UnitEdit::Class(Class::Bride));
  assert!(save.edit(|draft| draft.make(&bride)).is_err());
}

#[test]
fn test_casual_mode_and_story_anchor_safeguards() {
  let mut save = load(CHAPTER0);
  assert_eq!(save.preview().mode(), Mode::Casual);
  set_mode(&mut save, Mode::Classic);

  let chrom = index_of(&save, Character::Chrom);
  assert!(save.set_unit_status(chrom, UnitStatus::Dead).is_err());

  let virion = index_of(&save, Character::Virion);
  save
    .set_unit_status(virion, UnitStatus::Dead)
    .expect("kill Virion");
  assert_eq!(camp(&save, virion).status(), UnitStatus::Dead);

  set_mode(&mut save, Mode::Casual);
  let vaike = index_of(&save, Character::Vaike);
  assert!(save.set_unit_status(vaike, UnitStatus::Dead).is_err());
}

#[test]
fn test_mode_waits_for_fallen_units() {
  // A unit in this group is dead in Classic mode and only away in Casual mode.
  let mut save = load_regrouped(Mode::Classic, |groups| {
    let virion = groups.main.pop().expect("a unit in the camp");
    groups.fallen.push(virion);
  });
  assert_eq!(save.problems(), []);
  let error = save
    .edit(|draft| draft.make(&Edit::Mode(Mode::Casual)))
    .expect_err("a unit has fallen");
  let expected = "changing the game mode while units have fallen";
  assert!(error.to_string().contains(expected), "{error}");
  assert_eq!(save.preview().mode(), Mode::Classic);
}

#[test]
fn test_killing_then_reviving_keeps_stats() {
  let mut save = load(CHAPTER0);
  set_mode(&mut save, Mode::Classic);
  let unit = index_of(&save, Character::Frederick);
  let growths = camp(&save, unit).growths();
  for status in [UnitStatus::Dead, UnitStatus::Active] {
    save.set_unit_status(unit, status).expect("set status");
  }
  assert_eq!(camp(&save, unit).growths(), growths);
}

#[test]
fn test_availability_abstraction_and_force_deploy_protection() {
  let mut save = load(CHAPTER0);
  set_mode(&mut save, Mode::Classic);
  let chrom = index_of(&save, Character::Chrom);
  assert!(save.set_unit_active(chrom, false).is_err());

  let frederick = index_of(&save, Character::Frederick);
  assert!(save.set_unit_active(frederick, false).is_ok());
  let unit = camp(&save, frederick);
  assert_eq!(unit.availability(), Availability::Inactive);
  assert_eq!(unit.status(), UnitStatus::Dead);

  assert!(save.set_unit_active(frederick, true).is_ok());
  let unit = camp(&save, frederick);
  assert_eq!(unit.availability(), Availability::Active);
  assert_eq!(unit.status(), UnitStatus::Active);
  assert!(unit.hp.total() > 0);
  assert!(unit.strength.total() > 0);
}

#[test]
fn test_chapter_rollback_dead_recruitment_conflict() {
  let mut save = load(CHAPTER0);
  set_mode(&mut save, Mode::Classic);
  let cordelia = index_of(&save, Character::Cordelia);
  let olivia = index_of(&save, Character::Olivia);
  assert!(save.set_unit_active(cordelia, false).is_ok());
  assert!(save.set_unit_active(olivia, false).is_ok());

  assert!(save.set_chapter(6).is_err());
  assert!(save.set_chapter(10).is_err());
  assert!(save.set_chapter(27).is_err());
  assert!(save.set_chapter(15).is_ok());

  for index in [cordelia, olivia] {
    assert!(save.set_unit_active(index, true).is_ok());
  }
  assert!(save.set_chapter(6).is_ok());
}

#[test]
fn test_avatar_gender_needs_a_fitting_class() {
  let mut save = load(CHAPTER0);
  let robin = index_of(&save, Character::RobinF);
  let mut custom = save.avatar().expect("read avatar");
  custom.gender = Gender::Male;
  let set_class = |save: &mut Save, class| {
    let unit = save.roster.get_mut(robin).expect("Robin in roster");
    unit.set_class(class).expect("set class");
  };

  set_class(&mut save, Class::PegasusKnight);
  assert!(matches!(
    save.set_avatar(&custom),
    Err(Error::Unit(roster::UnitError::ClassGenderMismatch { .. }))
  ));

  set_class(&mut save, Class::Grandmaster);
  save.set_avatar(&custom).expect("set avatar customization");
  assert_eq!(camp(&save, robin).gender(), Gender::Male);
}

/// Offset of the character in a unit's record.
const RECORD_ID: usize = 1;

/// Offset of the equipped skills in a unit's record.
const RECORD_SKILLS: usize = 51;

/// Returns the edit that gives two characters a support rank.
fn support(a: Character, b: Character, rank: SupportRank) -> Edit {
  Edit::Support { a, b, rank }
}

/// Lists the rules that an edit breaks.
fn broken_rules(save: &mut Save, edit: &Edit) -> Vec<Rule> {
  match save.edit(|draft| draft.make(edit)) {
    Err(Error::Rejected(rejected)) => {
      rejected.blocking().map(|problem| problem.rule).collect()
    }
    other => panic!("expected {edit:?} to be refused, not {other:?}"),
  }
}

#[test]
fn test_marriages_stay_consistent() {
  use Character as C;
  let mut save = load(CHAPTER0);
  assert_eq!(save.spouse_of(C::Chrom), Some(C::RobinF));
  assert_eq!(save.spouse_of(C::RobinF), Some(C::Chrom));
  assert_eq!(save.spouse_of(C::Lissa), None);
  assert_eq!(save.support(C::Frederick, C::Chrom), Ok(SupportRank::A));

  // One spouse each.
  let second = support(C::RobinF, C::Stahl, SupportRank::S);
  assert_eq!(broken_rules(&mut save, &second), [Rule::OneSpouse]);
  let first = support(C::Lissa, C::Stahl, SupportRank::S);
  save.edit(|draft| draft.make(&first)).expect("marry Lissa");
  let second = support(C::Lissa, C::Vaike, SupportRank::S);
  assert_eq!(broken_rules(&mut save, &second), [Rule::OneSpouse]);
  save
    .edit(|draft| {
      draft.make_all(&[support(C::Lissa, C::Stahl, SupportRank::A), second])
    })
    .expect("marry someone else");
  assert_eq!(save.spouse_of(C::Stahl), None);
  assert_eq!(save.spouse_of(C::Lissa), Some(C::Vaike));

  // Lucina's parents stay married.
  let divorce = support(C::Chrom, C::RobinF, SupportRank::None);
  let rules = broken_rules(&mut save, &divorce);
  assert!(rules.contains(&Rule::ParentsMarried), "{rules:?}");
  assert!(rules.contains(&Rule::DisabledEdit), "{rules:?}");

  // Pairs that can't have the rank, and one that isn't in the army.
  for (a, b, rank) in [
    (C::Chrom, C::Cordelia, SupportRank::C),
    (C::Chrom, C::Frederick, SupportRank::S),
    (C::Lucina, C::Owain, SupportRank::C),
    (C::RobinF, C::Lucina, SupportRank::C),
  ] {
    let result = save.edit(|draft| draft.make(&support(a, b, rank)));
    assert!(matches!(result, Err(Error::Support(_))), "{result:?}");
  }
}

#[test]
fn test_support_points_match_in_both_records() {
  let mut save = load(CHAPTER0);
  let (lissa, _) = save.player_unit(Character::Lissa).expect("Lissa");
  let unit = save.unit_mut(lissa).expect("Lissa in the camp");
  unit.set_support_points(4, 9);
  let problems = save.problems();
  assert_eq!(problems.len(), 1, "{problems:?}");
  assert_eq!(problems[0].rule, Rule::SupportMatches);
}

#[test]
fn test_supports_that_were_given_can_be_taken_back() {
  use Character as C;
  let mut save = load(CHAPTER0);
  let original = save.container().expect("build save");
  let pair = |rank| support(C::Olivia, C::Stahl, rank);
  assert_eq!(save.support(C::Olivia, C::Stahl), Ok(SupportRank::None));
  for rank in SupportRank::ALL {
    save
      .edit(|draft| draft.make(&pair(rank)))
      .expect("set support");
    let reopened = Save::from_bytes(&save.to_bytes().expect("pack save"))
      .expect("open packed save");
    for (a, b) in [(C::Olivia, C::Stahl), (C::Stahl, C::Olivia)] {
      assert_eq!(reopened.support(a, b), Ok(rank));
    }
  }
  save
    .edit(|draft| draft.make(&pair(SupportRank::None)))
    .expect("take it back");
  let container = save.container().expect("build save");
  assert!(container == original, "every byte is back");
}

#[test]
fn test_family_has_no_usual_support() {
  // A second child of Lucina's parents, made from Lucina's own record.
  let mut save = load_regrouped(Mode::Casual, |groups| {
    let is_lucina = |unit: &&Unit| unit.character() == Character::Lucina;
    let lucina = groups.main.iter().find(is_lucina).expect("Lucina");
    let mut record = lucina.to_bytes();
    let id = Character::Kjelle.raw_id().to_le_bytes();
    record[RECORD_ID..RECORD_ID + 2].copy_from_slice(&id);
    let mut kjelle = Unit::from_bytes(&record, 0).expect("read Kjelle");
    kjelle.set_current_hp(kjelle.max_hp());
    groups.main.push(kjelle);
  });
  assert!(save.player_unit(Character::Kjelle).is_some());
  assert_eq!(save.problems(), []);

  save
    .set_support(Character::Lucina, Character::Kjelle, SupportRank::C)
    .expect("set support");
  let problems = save.problems();
  assert_eq!(problems.len(), 1, "{problems:?}");
  assert_eq!(problems[0].rule, Rule::SupportFamily);
  let fix = Edit::Support {
    a: Character::Lucina,
    b: Character::Kjelle,
    rank: SupportRank::None,
  };
  assert_eq!(problems[0].fixes[0].edit, fix);
}

#[test]
fn test_paralogues_follow_the_story() {
  let owain = Character::Owain;
  let mut save = load(CHAPTER0);
  let state = |save: &Save, n| save.paralogue(n).expect("paralogue");
  assert_eq!(state(&save, 1), ParalogueState::Unlocked);
  assert_eq!(state(&save, 5), ParalogueState::Locked);
  assert_eq!(state(&save, 12), ParalogueState::Unlocked, "Morgan's");
  assert_eq!(save.paralogue_child(12), Some(Character::MorganM));
  assert!(save.is_chapter_done(17));
  assert!(!save.is_chapter_done(18));

  // Not before the parents marry, and not before its chapter.
  for number in [5, 17] {
    let state = ParalogueState::Unlocked;
    let open = Edit::Paralogue { number, state };
    assert_eq!(broken_rules(&mut save, &open), [Rule::ParalogueReached]);
  }
  assert_eq!(save.child_parents(owain), (Some(Character::Lissa), None));

  let father = Edit::Father {
    child: owain,
    father: Character::Vaike,
  };
  let applied = save
    .clone()
    .edit(|draft| draft.make(&father))
    .expect("marry Lissa");
  let rules: Vec<Rule> = applied.warnings.iter().map(|p| p.rule).collect();
  assert_eq!(rules, [Rule::ParalogueOpen]);
  let applied = save
    .edit_with_fixes(|draft| draft.make_all(&[father]))
    .expect("marry Lissa and open the paralogue");
  assert_eq!(applied.fixed.len(), 1);
  assert_eq!(state(&save, 5), ParalogueState::Unlocked);
  let parents = (Some(Character::Lissa), Some(Character::Vaike));
  assert_eq!(save.child_parents(owain), parents);

  // Undoing the marriage locks it again.
  let undo = support(Character::Lissa, Character::Vaike, SupportRank::A);
  assert_eq!(broken_rules(&mut save, &undo), [Rule::ParalogueReached]);
  save
    .edit_with_fixes(|draft| draft.make_all(&[undo]))
    .expect("lock it as well");
  assert_eq!(state(&save, 5), ParalogueState::Locked);

  for number in [0, 24] {
    let error = save.paralogue(number);
    assert!(matches!(error, Err(Error::ParalogueOutOfBounds { .. })));
  }
}

#[test]
fn test_battle_edits_need_a_battle_save() {
  let mut save = load(CHAPTER0);
  assert!(!save.is_bookmark());
  let results = [
    save
      .bookmark_spawn_enemy(Character::Gangrel, Class::Barbarian, [5, 5])
      .map(drop),
    save.bookmark_deploy_unit(0, [5, 5]),
    save.bookmark_undeploy_unit(0),
    save.bookmark_kill_unit(0),
  ];
  for result in results {
    assert!(matches!(result, Err(Error::NotABookmarkSave)));
  }
  assert!(load(MAP0).is_bookmark());
}

#[test]
fn test_bosses_and_recruits_cannot_be_removed() {
  let mut save = load(MAP0);
  let gangrel = save
    .bookmark_spawn_enemy(Character::Gangrel, Class::Barbarian, [10, 15])
    .expect("spawn Gangrel");
  assert!(matches!(
    save.bookmark_remove_enemy(gangrel),
    Err(Error::Group(GroupError::CannotRemoveChapterBoss {
      character: Character::Gangrel
    }))
  ));

  let tharja = save
    .bookmark_spawn_enemy(Character::Tharja, Class::DarkMage, [11, 15])
    .expect("spawn Tharja");
  assert!(matches!(
    save.bookmark_remove_enemy(tharja),
    Err(Error::Group(GroupError::CannotRemoveRecruitmentTarget {
      character: Character::Tharja
    }))
  ));
}

/// The rules and the read-back would catch a setter that skips them, but
/// `to_bytes` has to notice even if no edit was checked.
#[test]
fn test_unchecked_changes_cannot_be_packed() {
  let mut save = load(CHAPTER0);
  assert!(save.to_bytes().is_ok());
  let unit = save.roster.get_mut(0).expect("first unit");
  unit.set_level(30);
  assert!(matches!(save.to_bytes(), Err(Error::Rejected(_))));
}

#[test]
fn test_damaged_block_index_is_refused() {
  let container = load(CHAPTER0).container().expect("build save");
  let payload = &container.payload;
  let open = |payload| {
    Save::from_container(&fedit_compress::Container {
      payload,
      ..container.clone()
    })
  };
  open(payload.clone()).expect("the sample is valid");
  for tag in WRITTEN {
    let at = payload.windows(4).position(|word| *word == tag.0);
    let mut renamed = payload.clone();
    renamed[at.expect("the block is there")] = b'?';
    match open(renamed) {
      // The blocks are also how the games are told apart.
      Err(Error::UnknownGame) => {}
      Err(Error::Index(fedit_save::Error::MissingBlock { tag: missing })) => {
        assert_eq!(missing, tag, "the block that is gone");
      }
      other => panic!("opened without {tag}: {other:?}"),
    }
  }

  // The first two entries of the index, after its own tag.
  let mut empty = payload.clone();
  empty[4..8].fill(0);
  let refused = open(empty);
  assert!(
    matches!(refused, Err(Error::Index(fedit_save::Error::NoBlocks))),
    "no entries: {refused:?}"
  );
  let mut backwards = payload.clone();
  backwards[4..12].rotate_left(4);
  let refused = open(backwards);
  assert!(
    matches!(refused, Err(Error::Index(_))),
    "out of order: {refused:?}"
  );
}

/// Opens a save after a change that no edit can make.
fn load_damaged(change: impl Fn(&mut Save)) -> Save {
  let mut save = load(CHAPTER0);
  change(&mut save);
  let container = save.container().expect("build save");
  Save::from_container(&container).expect("read damaged save")
}

/// Limits are rules, so a save that is past one still opens, and an edit past
/// one comes with a fix.
#[test]
fn test_values_past_a_limit_can_be_fixed() {
  type Damage = fn(&mut Save);
  let cases: [(Rule, Damage, Edit); 11] = [
    (
      Rule::GoldLimit,
      |save| save.campaign.set_gold(1_000_000),
      Edit::Gold(999_999),
    ),
    (
      Rule::RenownLimit,
      |save| save.campaign.set_renown(u32::MAX),
      Edit::Renown(999_999),
    ),
    (
      Rule::PlayTimeLimit,
      |save| {
        let time = PlayTime::from_frames(u32::MAX);
        save.campaign.set_play_time(time);
        save.preview.set_play_time(time);
      },
      Edit::PlayTime(PlayTime::MAX),
    ),
    (
      Rule::LevelLimit,
      |save| stahl(save).set_level(0),
      on_stahl(UnitEdit::Level(1)),
    ),
    (
      Rule::LevelLimit,
      |save| stahl(save).set_level(21),
      on_stahl(UnitEdit::Level(20)),
    ),
    (
      Rule::ExpLimit,
      |save| stahl(save).set_exp(100),
      on_stahl(UnitEdit::Exp(99)),
    ),
    (
      Rule::BootsLimit,
      |save| stahl(save).set_boots(92),
      on_stahl(UnitEdit::Boots(91)),
    ),
    (
      Rule::WeaponRank,
      |save| {
        let result = stahl(save).set_weapon_exp(convoy::ItemKind::Sword, 91);
        result.expect("swords have a rank");
      },
      on_stahl(UnitEdit::WeaponExp(convoy::ItemKind::Sword, 90)),
    ),
    (
      Rule::SkillOnce,
      |save| {
        let skill = stahl(save).learned_skills()[0];
        let result = stahl(save).set_equipped_skills(&[skill, skill]);
        result.expect("two skills fit");
      },
      on_stahl(UnitEdit::Skills(vec![roster::Skill::Discipline])),
    ),
    (
      Rule::SkillGap,
      |save| {
        let unit = stahl(save);
        let mut record = unit.to_bytes();
        record[RECORD_SKILLS..RECORD_SKILLS + 4].rotate_right(2);
        *unit = Unit::from_bytes(&record, 0).expect("read unit");
      },
      on_stahl(UnitEdit::Skills(vec![roster::Skill::Discipline])),
    ),
    (
      Rule::SkillLearned,
      |save| {
        let result = stahl(save).set_equipped_skills(&[roster::Skill::Aether]);
        result.expect("one skill fits");
      },
      on_stahl(UnitEdit::Learn(roster::Skill::Aether)),
    ),
  ];
  for (rule, damage, fix) in cases {
    let mut save = load_damaged(damage);
    let problems = save.problems();
    let rules: Vec<Rule> = problems.iter().map(|p| p.rule).collect();
    assert_eq!(rules, [rule], "{problems:?}");
    assert!(problems[0].existing, "it was like this: {problems:?}");
    assert_eq!(problems[0].fixes[0].edit, fix, "{problems:?}");
    save.edit(|draft| draft.make(&fix)).expect("fix it");
    assert_eq!(save.problems(), [], "after {fix:?}");
  }
}

/// Where Stahl is in the sample.
const STAHL: usize = 19;

/// Returns Stahl's record.
fn stahl(save: &mut Save) -> &mut Unit {
  let unit = save.unit_mut(UnitId::camp(STAHL)).expect("Stahl");
  assert_eq!(unit.character(), Character::Stahl);
  unit
}

/// Returns an edit to Stahl.
const fn on_stahl(edit: UnitEdit) -> Edit {
  Edit::Unit(UnitId::camp(STAHL), edit)
}

#[test]
fn test_header_must_match_the_campaign() {
  type Damage = fn(&mut Save);
  let cases: [Damage; 3] = [
    |save| save.preview.set_mode(Mode::Classic),
    |save| save.preview.set_difficulty(Difficulty::Normal),
    |save| save.preview.set_play_time(PlayTime::from_secs(1)),
  ];
  for damage in cases {
    let mut save = load_damaged(damage);
    let problems = save.problems();
    let rules: Vec<Rule> = problems.iter().map(|p| p.rule).collect();
    assert_eq!(rules, [Rule::HeaderMatches], "{problems:?}");
    let fix = problems[0].fixes[0].edit.clone();
    save.edit(|draft| draft.make(&fix)).expect("fix it");
    assert_eq!(save.problems(), [], "after {fix:?}");
  }
}
