//! Tests for changing a save through a draft.

use fedit_awakening as awakening;

use awakening::Difficulty;
use awakening::Draft;
use awakening::Edit;
use awakening::ForgeEdit;
use awakening::Forging;
use awakening::GameMode;
use awakening::ParalogueState;
use awakening::PlayTime;
use awakening::Save;
use awakening::SupportRank;
use awakening::UnitEdit;
use awakening::check::UnitId;
use awakening::convoy::Item;
use awakening::convoy::ItemKind;
use awakening::convoy::ItemType;
use awakening::roster::Character;
use awakening::roster::Class;
use awakening::roster::Skill;
use awakening::roster::StatKind;
use awakening::save::Error;

const CHAPTER0: &[u8] = include_bytes!("fixtures/20200831-225628/Chapter0");

/// Makes a change by calling a method of the draft.
type Change = fn(&mut Draft<'_>) -> Result<(), Error>;

/// Opens the save.
fn load() -> Save {
  Save::from_bytes(CHAPTER0).expect("fixture opens")
}

/// Returns a forged weapon's name and stats.
fn forging(name: &str) -> Forging {
  Forging {
    name: name.to_string(),
    might: 3,
    hit: 5,
    crit: 0,
  }
}

/// Lists changes to a save, each as a call and as a value.
fn save_cases() -> Vec<(Change, Edit)> {
  vec![
    (|draft| draft.set_gold(1234), Edit::Gold(1234)),
    (|draft| draft.set_gold(u32::MAX), Edit::Gold(u32::MAX)),
    (|draft| draft.set_renown(77), Edit::Renown(77)),
    (
      |draft| draft.set_play_time(PlayTime::from_secs(3723)),
      Edit::PlayTime(PlayTime::from_secs(3723)),
    ),
    (
      |draft| draft.set_difficulty(Difficulty::Hard),
      Edit::Difficulty(Difficulty::Hard),
    ),
    (
      |draft| draft.set_mode(GameMode::Classic),
      Edit::Mode(GameMode::Classic),
    ),
    (
      |draft| draft.set_paralogue(3, ParalogueState::Locked),
      Edit::Paralogue {
        number: 3,
        state: ParalogueState::Locked,
      },
    ),
    (
      |draft| {
        draft.set_support(Character::Lissa, Character::Vaike, SupportRank::B)
      },
      Edit::Support {
        a: Character::Lissa,
        b: Character::Vaike,
        rank: SupportRank::B,
      },
    ),
    (
      |draft| draft.set_father(Character::Owain, Character::Vaike),
      Edit::Father {
        child: Character::Owain,
        father: Character::Vaike,
      },
    ),
    (
      |draft| draft.convoy().set_uses(ItemType::Vulnerary, 30),
      Edit::Convoy {
        item: ItemType::Vulnerary,
        uses: 30,
      },
    ),
    (
      |draft| {
        let mut convoy = draft.convoy();
        let base = ItemType::SteelAxe;
        convoy.add_forged(base, &forging("New"), None).map(drop)
      },
      Edit::Forge(ForgeEdit::New {
        base: ItemType::SteelAxe,
        forging: forging("New"),
        uses: None,
      }),
    ),
    (
      |draft| {
        draft.forges().remove_unused();
        Ok(())
      },
      Edit::Forge(ForgeEdit::RemoveUnused),
    ),
  ]
}

/// Lists changes to a unit, each as a call and as a value.
fn unit_cases() -> Vec<(Change, Edit)> {
  let unit = |edit| Edit::Unit(UnitId::camp(1), edit);
  let vulnerary = Item::with_durability(ItemType::Vulnerary, 3).ok();
  assert!(vulnerary.is_some(), "Vulneraries have 3 uses");
  vec![
    (
      |draft| draft.unit(UnitId::camp(1))?.set_class(Class::Cavalier),
      unit(UnitEdit::Class(Class::Cavalier)),
    ),
    (
      |draft| draft.unit(UnitId::camp(1))?.set_level(7),
      unit(UnitEdit::Level(7)),
    ),
    (
      |draft| draft.unit(UnitId::camp(1))?.set_exp(8),
      unit(UnitEdit::Exp(8)),
    ),
    (
      |draft| draft.unit(UnitId::camp(1))?.set_stat(StatKind::Speed, 20),
      unit(UnitEdit::Stat(StatKind::Speed, 20)),
    ),
    (
      |draft| draft.unit(UnitId::camp(1))?.set_growth(StatKind::Luck, 2),
      unit(UnitEdit::Growth(StatKind::Luck, 2)),
    ),
    (
      |draft| draft.unit(UnitId::camp(1))?.set_current_hp(1),
      unit(UnitEdit::CurrentHp(1)),
    ),
    (
      |draft| {
        let mut unit = draft.unit(UnitId::camp(1))?;
        unit.set_weapon_exp(ItemKind::Lance, 9)
      },
      unit(UnitEdit::WeaponExp(ItemKind::Lance, 9)),
    ),
    (
      |draft| draft.unit(UnitId::camp(1))?.set_boots(2),
      unit(UnitEdit::Boots(2)),
    ),
    (
      |draft| {
        draft.unit(UnitId::camp(1))?.set_battles(500);
        Ok(())
      },
      unit(UnitEdit::Battles(500)),
    ),
    (
      |draft| {
        draft.unit(UnitId::camp(1))?.set_victories(1);
        Ok(())
      },
      unit(UnitEdit::Victories(1)),
    ),
    (
      |draft| {
        draft.unit(UnitId::camp(1))?.learn(Skill::Aegis);
        Ok(())
      },
      unit(UnitEdit::Learn(Skill::Aegis)),
    ),
    (
      |draft| {
        draft.unit(UnitId::camp(1))?.forget(Skill::Discipline);
        Ok(())
      },
      unit(UnitEdit::Forget(Skill::Discipline)),
    ),
    (
      |draft| draft.unit(UnitId::camp(1))?.set_skill(4, Skill::None),
      unit(UnitEdit::Skill {
        slot: 4,
        skill: Skill::None,
      }),
    ),
    (
      |draft| {
        let item = Item::with_durability(ItemType::Vulnerary, 3).ok();
        draft.unit(UnitId::camp(1))?.set_item(4, item)
      },
      unit(UnitEdit::Item {
        slot: 4,
        item: vulnerary,
      }),
    ),
    (
      |draft| draft.unit(UnitId::camp(1))?.equip(None),
      unit(UnitEdit::Equip(None)),
    ),
  ]
}

#[test]
fn methods_do_the_same_as_values() {
  let cases = [save_cases(), unit_cases()].concat();
  let mut accepted = 0;
  for (change, edit) in &cases {
    let (mut by_method, mut by_value) = (load(), load());
    let left = by_method.edit(change);
    let right = by_value.edit(|draft| draft.make(edit));
    let (left, right) = (format!("{left:?}"), format!("{right:?}"));
    assert_eq!(left, right, "same answer to {edit:?}");
    assert!(by_method == by_value, "same save after {edit:?}");
    accepted += usize::from(left.starts_with("Ok"));
  }
  assert!(accepted > 20, "only {accepted} of {} accepted", cases.len());
}

#[test]
fn a_later_change_can_use_what_an_earlier_one_made() {
  let mut save = load();
  let mut position = None;
  save
    .edit(|draft| {
      let base = ItemType::SteelAxe;
      let made = draft.convoy().add_forged(base, &forging("Chop"), None)?;
      draft
        .unit(UnitId::camp(0))?
        .set_forged_item(4, made, None)?;
      draft.forges().change(made, &forging("Chop Chop"))?;
      position = Some(made);
      Ok(())
    })
    .expect("forge an axe and hand it out");
  let position = position.expect("the axe was made");
  assert!(save.is_forge_in_use(position), "somebody has it");
  assert_eq!(save.forges()[0].name(), "Chop Chop", "last name given");

  let removed = save.edit(|draft| draft.forges().remove(position));
  assert!(
    matches!(removed, Err(Error::ForgeInUse { .. })),
    "still carried: {removed:?}"
  );
}

#[test]
fn a_draft_shows_the_changes_so_far() {
  let mut save = load();
  let level = save.roster()[0].level();
  let applied = save.edit(|draft| {
    let mut unit = draft.unit(UnitId::camp(0))?;
    unit.set_level(1)?;
    assert_eq!(unit.level(), 1, "new level");
    let back = unit.level() + level - 1;
    unit.set_level(back)
  });
  applied.expect("the level is what it was");
  assert!(save == load(), "nothing is different");
}

#[test]
fn units_are_found_by_character() {
  let mut save = load();
  let id = save.find(Character::Frederick).expect("he is in the army");
  save
    .edit(|draft| draft.unit(id)?.set_exp(1))
    .expect("change his EXP");
  let unit = save.unit(id).expect("still there");
  assert_eq!(unit.character(), Character::Frederick, "the right unit");
  assert_eq!(unit.exp(), 1, "new EXP");
  let missing = save.find(Character::MorganM);
  assert!(
    matches!(missing, Err(Error::NotInSave { .. })),
    "Morgan isn't: {missing:?}"
  );
}
