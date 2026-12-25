//! Tests that need more than the public API.
//!
//! Some set up a save that no sample file shows, by moving units to another
//! group. The others are for the setters behind edits that are still disabled,
//! which [`Save::apply`] refuses.

use super::*;
use crate::save::avatar::StatFocus;
use crate::save::check::Rule;
use crate::save::check::UnitId;
use crate::save::roster::Availability;
use crate::save::roster::Character;
use crate::save::roster::Class;
use crate::save::roster::Gender;
use crate::save::roster::Group;
use crate::save::roster::GroupError;
use crate::save::roster::Unit;
use crate::save::roster::UnitGroups;
use crate::save::roster::UnitStatus;
use crate::save::social::ParalogueError;

const CHAPTER0: &[u8] =
  include_bytes!("../../tests/fixtures/20200831-225628/Chapter0");
const MAP0: &[u8] = include_bytes!("../../tests/fixtures/20200831-225628/Map0");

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

/// Opens a save as if its units had been stored in other groups.
fn load_regrouped(mode: GameMode, change: impl Fn(&mut UnitGroups)) -> Save {
  let mut save = load(CHAPTER0);
  save.preview_mut().set_mode(mode);
  change(save.roster.groups_mut());
  let payload = save.payload_bytes();
  Save::from_parts(save.preview, payload).expect("read regrouped save")
}

#[test]
fn test_units_still_deployed_after_a_chapter_can_be_edited() {
  let mut save = load_regrouped(GameMode::Casual, |groups| {
    let party: Vec<Unit> = groups.main.drain(..2).collect();
    groups.blue.extend(party);
  });
  assert!(!save.is_bookmark(), "there is no battle map");
  assert_eq!(save.problems(), []);
  assert_eq!(save.player_units().count(), 25);
  let (chrom, _) = save
    .player_units()
    .find(|(_, u)| u.character() == Character::Chrom)
    .expect("Chrom is deployed");
  assert_eq!(chrom.group, Group::Deployed);
  assert!(save.find_unit_by_name("chrom").is_some());

  let edits = [
    Edit::Unit(chrom, UnitEdit::Level(5)),
    Edit::Forge(ForgeEdit::Carried {
      unit: chrom,
      slot: 2,
      forging: Forging {
        might: 1,
        ..Forging::default()
      },
    }),
  ];
  save.apply_all(&edits).expect("edit Chrom");
  let position = save.forges()[0].position();
  assert!(save.is_forge_in_use(position), "Chrom carries it");
  let reopened = Save::from_bytes(&save.to_bytes().expect("pack save"))
    .expect("open packed save");
  assert_eq!(reopened.unit(chrom).map(Unit::level), Some(5));
}

#[test]
fn test_group_decides_who_has_fallen() {
  let expected = [
    (GameMode::Casual, UnitStatus::Retreated),
    (GameMode::Classic, UnitStatus::Dead),
  ];
  for (mode, status) in expected {
    let mut save = load_regrouped(mode, |groups| {
      let fallen = |u: &mut Unit| {
        matches!(u.character(), Character::Lucina | Character::Virion)
      };
      let units: Vec<Unit> = groups.main.extract_if(.., fallen).collect();
      groups.dead.extend(units);
    });
    let status_of = |save: &Save, character| {
      let mut units = save.dead_units().iter();
      units.find(|u| u.character() == character).map(Unit::status)
    };
    assert_eq!(status_of(&save, Character::Virion), Some(status));
    let lucina = status_of(&save, Character::Lucina);
    assert_eq!(lucina, Some(UnitStatus::Retreated));
    assert!(save.dead_units().iter().all(|u| u.current_hp() > 0));

    assert_eq!(save.problems(), []);
    save.apply(&Edit::Gold(5)).expect("set gold");
    let id = UnitId {
      group: Group::Dead,
      index: 0,
    };
    let result = save.apply(&Edit::Unit(id, UnitEdit::Level(5)));
    assert!(matches!(result, Err(Error::UnsupportedEdit { .. })));
  }
}

#[test]
fn test_logbook_units_use_their_own_record() {
  let mut save = load_regrouped(GameMode::Casual, |groups| {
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
  let id = UnitId::camp(save.roster.len() - 1);
  let unit = save.unit(id).expect("logbook unit");
  assert_eq!(unit.display_name(), "Roy");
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
  save.apply_all(&edits).expect("change class");
  let raw_class = save.unit(id).expect("logbook unit").to_bytes()[3];
  assert_eq!(raw_class, Class::Cavalier.id(Gender::Male));
  let bride = Edit::Unit(id, UnitEdit::Class(Class::Bride));
  assert!(save.apply(&bride).is_err());
}

#[test]
fn test_casual_mode_and_story_anchor_safeguards() {
  let mut save = load(CHAPTER0);
  assert_eq!(save.preview().mode(), GameMode::Casual);
  save.set_mode(GameMode::Classic);

  let chrom = index_of(&save, Character::Chrom);
  assert!(save.set_unit_status(chrom, UnitStatus::Dead).is_err());

  let virion = index_of(&save, Character::Virion);
  save
    .set_unit_status(virion, UnitStatus::Dead)
    .expect("kill Virion");
  assert_eq!(save.roster[virion].status(), UnitStatus::Dead);

  save.set_mode(GameMode::Casual);
  assert_eq!(save.preview().mode(), GameMode::Casual);
  assert_eq!(save.roster[virion].status(), UnitStatus::Active);
  assert!(save.roster[virion].hp.total() > 0);
  assert!(save.set_unit_status(virion, UnitStatus::Dead).is_err());
}

#[test]
fn test_killing_then_reviving_keeps_stats() {
  let mut save = load(CHAPTER0);
  save.set_mode(GameMode::Classic);
  let unit = index_of(&save, Character::Frederick);
  let growths = save.roster[unit].growths();
  for status in [UnitStatus::Dead, UnitStatus::Active] {
    save.set_unit_status(unit, status).expect("set status");
  }
  assert_eq!(save.roster[unit].growths(), growths);
}

#[test]
fn test_availability_abstraction_and_force_deploy_protection() {
  let mut save = load(CHAPTER0);
  save.set_mode(GameMode::Classic);
  let chrom = index_of(&save, Character::Chrom);
  assert!(save.set_unit_active(chrom, false).is_err());

  let frederick = index_of(&save, Character::Frederick);
  assert!(save.set_unit_active(frederick, false).is_ok());
  let unit = &save.roster[frederick];
  assert_eq!(unit.availability(), Availability::Inactive);
  assert_eq!(unit.status(), UnitStatus::Dead);

  assert!(save.set_unit_active(frederick, true).is_ok());
  let unit = &save.roster[frederick];
  assert_eq!(unit.availability(), Availability::Active);
  assert_eq!(unit.status(), UnitStatus::Active);
  assert!(unit.hp.total() > 0);
  assert!(unit.strength.total() > 0);
}

#[test]
fn test_chapter_rollback_dead_recruitment_conflict() {
  let mut save = load(CHAPTER0);
  save.set_mode(GameMode::Classic);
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
  let mut custom = save.avatar_customization().expect("read avatar");
  custom.gender = Gender::Male;
  let set_class = |save: &mut Save, class| {
    let unit = save.roster.get_mut(robin).expect("Robin in roster");
    unit.set_class(class).expect("set class");
  };

  set_class(&mut save, Class::PegasusKnight);
  assert!(matches!(
    save.set_avatar_customization(&custom),
    Err(Error::Unit(roster::UnitError::ClassGenderMismatch { .. }))
  ));

  set_class(&mut save, Class::Grandmaster);
  save
    .set_avatar_customization(&custom)
    .expect("set avatar customization");
  assert_eq!(save.roster[robin].gender(), Gender::Male);
}

#[test]
fn test_paralogue_lifecycle_and_child_safeguards() {
  let mut save = load(CHAPTER0);
  let owain = Character::Owain;
  let unlocked = ParalogueState::Unlocked;
  assert_eq!(save.paralogue_state(1).expect("paralogue 1"), unlocked);

  save.set_chapter(10).expect("set chapter 10");
  assert!(matches!(
    save.set_paralogue_state(5, unlocked),
    Err(Error::Paralogue(
      ParalogueError::ChildParalogueGatedByChapter13 { paralogue: 5 }
    ))
  ));

  save.set_chapter(19).expect("set chapter 19");
  assert_eq!(save.child_parents(owain), (Some(Character::Lissa), None));
  assert!(matches!(
    save.set_paralogue_state(5, unlocked),
    Err(Error::Paralogue(ParalogueError::ParentsNotMarried { .. }))
  ));

  save
    .set_child_father(owain, Character::Frederick)
    .expect("marry parents");
  assert_eq!(
    save.child_parents(owain),
    (Some(Character::Lissa), Some(Character::Frederick))
  );
  for state in [unlocked, ParalogueState::Completed] {
    save.set_paralogue_state(5, state).expect("set state");
    assert_eq!(save.paralogue_state(5).expect("read state"), state);
  }

  save
    .roster
    .add_unit(owain, Class::Myrmidon)
    .expect("add owain");
  assert!(matches!(
    save.set_paralogue_state(5, ParalogueState::Locked),
    Err(Error::Paralogue(
      ParalogueError::ChildInRosterParalogueConflict { .. }
    ))
  ));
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
  unit.set_level(30).expect("set level");
  assert!(matches!(save.to_bytes(), Err(Error::Rejected(_))));
}
