//! Tests of the setters behind edits that are still disabled.
//!
//! [`Save::apply`] refuses these edits, so only tests in this crate can reach
//! what the setters do.

use super::*;
use crate::save::roster::Availability;
use crate::save::roster::Character;
use crate::save::roster::Class;
use crate::save::roster::GroupError;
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
  custom.gender = roster::Gender::Male;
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
  assert_eq!(save.roster[robin].gender(), roster::Gender::Male);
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
