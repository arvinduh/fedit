//! Tests for what units gain by fighting: stats, weapon ranks and skills.

use fedit_fates::Character;
use fedit_fates::Class;
use fedit_fates::Edit;
use fedit_fates::Error;
use fedit_fates::PlayTime;
use fedit_fates::Rule;
use fedit_fates::Save;
use fedit_fates::Skill;
use fedit_fates::StatKind;
use fedit_fates::Unit;
use fedit_fates::UnitEdit;
use fedit_fates::UnitId;
use fedit_fates::WeaponKind;
use fedit_fates::skill::SkillId;

mod synthetic;

/// Builds a samurai with 5 of their own HP, and 10 gained.
fn hana() -> synthetic::Unit {
  let class = Class::SamuraiFemale;
  synthetic::Unit {
    character: Character::Hana.id().0,
    class: class.id().0,
    level: 10,
    gained: [10, 4, 0, 6, -1, 0, 0, 2],
    hp: 5 + class.base_hp() + 10,
    learned: vec![1, 2, 3],
    equipped: [2, 1, 3, 0, 0],
    battles: 20,
    victories: 15,
    ..Default::default()
  }
}

/// Opens a save in which this is the only unit.
fn open(unit: synthetic::Unit) -> Save {
  // The unit in the sample has "HP +5" equipped.
  let hp = unit.hp + if unit.equipped.contains(&1) { 5 } else { 0 };
  let save = synthetic::Save {
    groups: vec![(3, vec![synthetic::Unit { hp, ..unit }])],
    ..Default::default()
  };
  Save::from_container(&save.container()).expect("synthetic save opens")
}

/// Returns the unit.
fn only(save: &Save) -> &Unit {
  save.unit(UnitId::camp(0)).expect("it is there")
}

/// Returns an edit to the unit.
fn edit(edit: UnitEdit) -> Edit {
  Edit::Unit(UnitId::camp(0), edit)
}

/// Returns the rules that a refused edit breaks, and checks that it changed
/// nothing.
fn broken_rules(save: &mut Save, edits: &[Edit]) -> Vec<Rule> {
  let before = save.clone();
  let result = save.edit(|draft| draft.make_all(edits));
  assert!(*save == before, "a refused edit changes nothing: {edits:?}");
  match result {
    Err(Error::Rejected(rejected)) => {
      rejected.blocking().map(|problem| problem.rule).collect()
    }
    other => panic!("{edits:?} should break a rule: {other:?}"),
  }
}

#[test]
fn play_time_has_a_limit() {
  let mut save = open(hana());
  save
    .edit(|draft| {
      draft.set_play_time(PlayTime::from_secs(3661));
      Ok(())
    })
    .expect("allowed");
  assert_eq!(save.play_time().to_string(), "01:01:01", "play time");
  assert_eq!(save.problems(), [], "the header has it too");
  let too_long = Edit::PlayTime(PlayTime::from_secs(3_600_000));
  let broken = broken_rules(&mut save, std::slice::from_ref(&too_long));
  assert_eq!(broken, [Rule::PlayTimeLimit], "1000 hours");
  save
    .edit_with_fixes(|draft| draft.make(&too_long))
    .expect("can be fixed");
  assert_eq!(save.play_time(), PlayTime::MAX, "the longest there is");
}

#[test]
fn points_gained_are_set_one_stat_at_a_time() {
  let mut save = open(hana());
  let applied = save
    .edit(|draft| {
      let mut hana = draft.unit(UnitId::camp(0))?;
      hana.set_growth(StatKind::Strength, 3)?;
      hana.set_growth(StatKind::Speed, 20)?;
      hana.set_growth(StatKind::Resist, 5)?;
      assert_eq!(hana.gained_stats().speed, 20, "so far");
      Ok(())
    })
    .expect("allowed");
  let gained = only(&save).gained_stats();
  let found = StatKind::ALL.map(|stat| gained.get(stat));
  assert_eq!(found, [10, 3, 0, 6, 20, 0, 0, 5], "only those changed");
  assert_eq!(applied.warnings.len(), 1, "one for the unit: {applied:?}");
  let warning = &applied.warnings[0];
  assert_eq!(warning.rule, Rule::StatCap, "{warning:?}");
  let is_right = warning.detail.starts_with("Speed, Resistance may");
  assert!(is_right, "what went up: {warning:?}");
}

#[test]
fn points_gained_have_a_limit() {
  let mut save = open(hana());
  let too_high = edit(UnitEdit::Growth(StatKind::Magic, 81));
  let broken = broken_rules(&mut save, std::slice::from_ref(&too_high));
  assert_eq!(broken, [Rule::StatLimit], "no class can use that many");
  save
    .edit_with_fixes(|draft| draft.make(&too_high))
    .expect("can be fixed");
  assert_eq!(only(&save).gained_stats().magic, 80, "the limit");
  let highest = Class::ALL.iter().map(|class| class.max_hp()).max();
  assert_eq!(highest, Some(80), "the limit is that of the highest class");

  let no_place = save
    .edit(|draft| draft.unit(UnitId::camp(0))?.set_growth(StatKind::Hp, 128));
  assert!(
    matches!(
      no_place,
      Err(Error::TooManyPoints {
        stat: StatKind::Hp,
        points: 128
      })
    ),
    "more than fit: {no_place:?}"
  );
}

#[test]
fn points_gained_in_hp_change_the_current_hp() {
  let class = Class::SamuraiFemale;
  let (own, limit) = (5 + class.base_hp(), class.max_hp());
  for (points, hp) in [
    (0, own),
    (9, own + 9),
    (10, own + 10),
    (limit - own, limit),
    (80, limit),
  ] {
    for (equipped, extra) in [([0; 5], 0), ([1, 0, 0, 0, 0], 5)] {
      let mut save = open(synthetic::Unit { equipped, ..hana() });
      let change = edit(UnitEdit::Growth(StatKind::Hp, points));
      save.edit(|draft| draft.make(&change)).expect("allowed");
      let found = only(&save).current_hp();
      assert_eq!(
        found,
        hp + extra,
        "{points} points, and {extra} from skills"
      );
    }
  }

  // At the limit, how far the maximum is above it isn't known. So the HP can
  // end up too low, but never too high.
  let mut save = open(hana());
  for (points, hp) in [(80, limit), (70, limit - 10)] {
    let change = edit(UnitEdit::Growth(StatKind::Hp, points));
    save.edit(|draft| draft.make(&change)).expect("allowed");
    let found = only(&save).current_hp() - 5;
    assert_eq!(found, hp, "{points} points");
  }

  let mut fallen = open(synthetic::Unit {
    hp: 0,
    equipped: [0; 5],
    ..hana()
  });
  let change = edit(UnitEdit::Growth(StatKind::Hp, 30));
  fallen.edit(|draft| draft.make(&change)).expect("allowed");
  assert_eq!(only(&fallen).current_hp(), 0, "nobody is brought back");
}

#[test]
fn weapon_exp_is_between_two_ranks() {
  let mut save = open(hana());
  for (place, kind) in WeaponKind::ALL.into_iter().enumerate() {
    let exp = 10 + u8::try_from(place).expect("few kinds");
    save
      .edit(|draft| {
        draft.unit(UnitId::camp(0))?.set_weapon_exp(kind, exp);
        Ok(())
      })
      .expect("allowed");
    assert_eq!(only(&save).weapon_exp().get(kind), exp, "{kind}");
  }
  let all = only(&save).weapon_exp();
  let kinds = WeaponKind::ALL.map(|kind| all.get(kind));
  let expected = [10, 11, 12, 13, 14, 15, 16, 18, 18];
  assert_eq!(kinds, expected, "both stones have the same");

  for (exp, limit) in [(0, 1), (252, 251)] {
    let change = edit(UnitEdit::WeaponExp(WeaponKind::Beaststone, exp));
    let broken = broken_rules(&mut save, std::slice::from_ref(&change));
    assert_eq!(broken, [Rule::WeaponRank], "{exp}");
    save
      .edit_with_fixes(|draft| draft.make(&change))
      .expect("can be fixed");
    assert_eq!(only(&save).weapon_exp().stone, limit, "{exp} is fixed");
  }
}

#[test]
fn boots_add_up_to_two_movement() {
  let worn = synthetic::Unit { boots: 1, ..hana() };
  let mut save = open(worn);
  assert_eq!(only(&save).boots(), 1, "as it was opened");
  for bonus in [2, 0, 1] {
    let applied = save.edit(|draft| {
      draft.unit(UnitId::camp(0))?.set_boots(bonus);
      Ok(())
    });
    assert_eq!(applied.expect("allowed").warnings, [], "{bonus}");
    assert_eq!(only(&save).boots(), bonus, "{bonus}");
  }
  let change = edit(UnitEdit::Boots(3));
  let broken = broken_rules(&mut save, std::slice::from_ref(&change));
  assert_eq!(broken, [Rule::BootsLimit], "nobody can use a third pair");
  save
    .edit_with_fixes(|draft| draft.make(&change))
    .expect("can be fixed");
  assert_eq!(only(&save).boots(), 2, "the most allowed");
}

#[test]
fn winning_more_than_fighting_is_only_a_warning() {
  let mut save = open(hana());
  let applied = save
    .edit(|draft| {
      let mut hana = draft.unit(UnitId::camp(0))?;
      hana.set_battles(300);
      hana.set_victories(299);
      Ok(())
    })
    .expect("allowed");
  assert_eq!(applied.warnings, [], "299 of 300");
  let unit = only(&save);
  assert_eq!((unit.battles(), unit.victories()), (300, 299), "record");
  let change = edit(UnitEdit::Victories(301));
  let applied = save.edit(|draft| draft.make(&change)).expect("allowed");
  assert_eq!(applied.warnings.len(), 1, "301 of 300: {applied:?}");
  assert_eq!(applied.warnings[0].rule, Rule::Victories, "{applied:?}");
}

#[test]
fn a_skill_can_be_learned_and_equipped_at_once() {
  let mut save = open(hana());
  let applied = save
    .edit(|draft| {
      let mut hana = draft.unit(UnitId::camp(0))?;
      hana.learn(Skill::Astra)?;
      hana.learn(Skill::Astra)?;
      hana.equip_skills([Skill::Astra, Skill::HpPlus5])
    })
    .expect("allowed");
  assert_eq!(applied.warnings, [], "nothing to say");
  let learned: Vec<SkillId> = only(&save).learned_skills().collect();
  let expected = [SkillId(1), SkillId(2), SkillId(3), Skill::Astra.id()];
  assert_eq!(learned, expected, "learned once");
  assert_eq!(only(&save).equipped_skills()[0], Some(Skill::Astra.id()));
}

#[test]
fn forgetting_a_skill_unequips_it() {
  let mut save = open(hana());
  let hp = only(&save).current_hp();
  save
    .edit(|draft| {
      let mut hana = draft.unit(UnitId::camp(0))?;
      hana.forget(Skill::HpPlus5);
      // Not learning something doesn't matter.
      hana.forget(Skill::Astra);
      hana.forget(SkillId(0));
      hana.forget(SkillId(500));
      Ok(())
    })
    .expect("allowed");
  let unit = only(&save);
  let learned: Vec<u16> = unit.learned_skills().map(|skill| skill.0).collect();
  assert_eq!(learned, [2, 3], "the others stay");
  let equipped = unit.equipped_skills().map(|skill| skill.map(|own| own.0));
  let expected = [Some(2), Some(3), None, None, None];
  assert_eq!(equipped, expected, "without a gap");
  assert_eq!(unit.current_hp(), hp - 5, "its HP are gone too");
}

#[test]
fn skills_that_nobody_can_learn_are_refused() {
  let mut save = open(hana());
  let dragonskin = edit(UnitEdit::Learn(Skill::Dragonskin.id()));
  let broken = broken_rules(&mut save, std::slice::from_ref(&dragonskin));
  assert_eq!(broken, [Rule::SkillAllowed], "only for enemies");
  let equip = edit(UnitEdit::Skills(vec![Skill::Dragonskin.id()]));
  save
    .edit_with_fixes(|draft| draft.make_all(&[dragonskin, equip]))
    .expect("can be fixed");
  let unit = only(&save);
  assert_eq!(unit.learned_skills().count(), 3, "it isn't learned");
  assert_eq!(unit.equipped_skills(), [None; 5], "and isn't equipped");

  // A unit that already has one can keep it.
  let edited = synthetic::Unit {
    learned: vec![
      1,
      2,
      3,
      u8::try_from(Skill::Dragonskin.id().0).expect("114"),
    ],
    ..hana()
  };
  let mut save = open(edited);
  assert_eq!(save.problems(), [], "it was there before");
  let learn = edit(UnitEdit::Learn(Skill::Sol.id()));
  save.edit(|draft| draft.make(&learn)).expect("allowed");

  for (skill, is_empty) in
    [(0, true), (160, false), (Skill::Haiku.id().0, false)]
  {
    let learn = edit(UnitEdit::Learn(SkillId(skill)));
    let refused = save.edit(|draft| draft.make(&learn));
    let is_right = match refused {
      Err(Error::NotASkill) => is_empty,
      Err(Error::PersonalSkill { skill: named }) => {
        !is_empty && named.0 == skill
      }
      _ => false,
    };
    assert!(is_right, "there is no place for {skill}: {refused:?}");
  }
}

#[test]
fn some_classes_are_only_for_certain_units() {
  let child = synthetic::Unit {
    character: Character::Velouria.id().0,
    ending: synthetic::Ending::Child {
      father: Character::Keaton.id().0,
      mother: Character::Elise.id().0,
    },
    ..hana()
  };
  let corrin = synthetic::Unit {
    character: Character::CorrinFemale.id().0,
    ending: synthetic::Ending::Avatar { name: "Tester" },
    ..hana()
  };
  for (unit, class, is_usual) in [
    (hana(), Class::SamuraiFemale, true),
    (hana(), Class::WolfskinFemale, false),
    (hana(), Class::NohrPrincess, false),
    (corrin.clone(), Class::NohrPrincess, true),
    (corrin, Class::Songstress, false),
    (child.clone(), Class::WolfskinFemale, true),
    (child, Class::Songstress, false),
  ] {
    let mut save = open(unit);
    let name = only(&save).name();
    assert_eq!(
      only(&save).is_usual_class(class),
      is_usual,
      "{name} {class}"
    );
    let change = edit(UnitEdit::Class(class));
    let applied = save
      .edit_with_fixes(|draft| draft.make(&change))
      .expect("it is for women");
    let mut rules = applied.warnings.iter().map(|problem| problem.rule);
    let is_warned = rules.any(|rule| rule == Rule::ClassUsual);
    assert_eq!(is_warned, !is_usual, "{name} {class}: {applied:?}");
  }
}

#[test]
fn every_skill_says_whether_it_can_be_taught() {
  let mut taught = 0;
  for &skill in Skill::ALL {
    let mut save = open(hana());
    let result = save.edit(|draft| draft.unit(UnitId::camp(0))?.learn(skill));
    assert_eq!(result.is_ok(), skill.can_be_taught(), "{skill}: {result:?}");
    taught += usize::from(skill.can_be_taught());
  }
  assert_eq!(taught, 147, "159 can be stored, and 12 aren't for players");
}
