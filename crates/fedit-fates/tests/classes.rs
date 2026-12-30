//! Tests for changing classes.
//!
//! A class decides which weapons a unit can use, how high its level goes, and a
//! part of its HP. The HP numbers here are written out by hand, so a wrong one
//! in the crate makes a test fail.

use fedit_fates::Character;
use fedit_fates::Class;
use fedit_fates::Edit;
use fedit_fates::Error;
use fedit_fates::Gender;
use fedit_fates::Item;
use fedit_fates::Rule;
use fedit_fates::Save;
use fedit_fates::Skill;
use fedit_fates::Unit;
use fedit_fates::UnitEdit;
use fedit_fates::UnitId;
use fedit_fates::class::Kind;
use fedit_fates::item::WeaponKind;
use fedit_fates::item::WeaponKind::Axe;
use fedit_fates::item::WeaponKind::Beaststone;
use fedit_fates::item::WeaponKind::Bow;
use fedit_fates::item::WeaponKind::Dragonstone;
use fedit_fates::item::WeaponKind::Lance;
use fedit_fates::item::WeaponKind::Shuriken;
use fedit_fates::item::WeaponKind::Staff;
use fedit_fates::item::WeaponKind::Sword;
use fedit_fates::item::WeaponKind::Tome;

mod synthetic;

/// Every kind of weapon.
const KINDS: [WeaponKind; 9] = [
  Sword,
  Lance,
  Axe,
  Shuriken,
  Bow,
  Tome,
  Staff,
  Dragonstone,
  Beaststone,
];

/// The byte that marks an item as equipped.
const EQUIPPED: u8 = 0x40;

/// Silas, a cavalier with 10 HP of his own and a sword in hand.
fn silas() -> synthetic::Unit {
  synthetic::Unit {
    character: Character::Silas.id().0,
    class: Class::CavalierMale.id().0,
    level: 12,
    exp: 34,
    hp: 10 + 17,
    learned: vec![1, 2, 3],
    items: vec![
      (Item::IronSword.id().0, 0, EQUIPPED | 3),
      (Item::IronLance.id().0, 0, 0),
    ],
    ..Default::default()
  }
}

/// Opens a save with one unit.
fn open(unit: synthetic::Unit) -> Save {
  let save = synthetic::Save {
    groups: vec![(3, vec![unit])],
    ..Default::default()
  };
  Save::from_container(&save.container()).expect("synthetic save opens")
}

/// Returns the save's only unit.
fn only(save: &Save) -> &Unit {
  save.unit(UnitId::camp(0)).expect("there is one")
}

/// Returns an edit to the only unit.
fn edit(edit: UnitEdit) -> Edit {
  Edit::Unit(UnitId::camp(0), edit)
}

/// Returns the rules that a refused change of class breaks.
fn broken_rules(save: &mut Save, class: Class) -> Vec<Rule> {
  let before = save.clone();
  let result = save.edit(|draft| draft.make(&edit(UnitEdit::Class(class))));
  assert!(*save == before, "a refused edit changes nothing");
  match result {
    Err(Error::Rejected(rejected)) => {
      rejected.blocking().map(|problem| problem.rule).collect()
    }
    other => panic!("{class} should break a rule: {other:?}"),
  }
}

/// Returns the offset and new value of each byte of the unit that changed.
fn changes(old: &Save, new: &Save) -> Vec<(usize, u8)> {
  let block = |save: &Save| {
    let container = save.container().expect("save builds");
    fedit_save::BlockIndex::parse(
      container.payload.clone(),
      container.preview.len(),
    )
    .expect("index is intact")
    .blocks()
    .find(|block| &block.tag().0 == b"TINU")
    .expect("there is a unit block")
    .bytes()
    .to_vec()
  };
  // The unit follows the block's tag, version, group and count.
  let (old, new) = (block(old), block(new));
  assert_eq!(old.len(), new.len(), "nothing was resized");
  let pairs = old.into_iter().zip(new).enumerate().skip(7);
  let changed = pairs.filter(|(_, (old, new))| old != new);
  changed.map(|(at, (_, new))| (at - 7, new)).collect()
}

#[test]
fn both_versions_of_a_class_know_each_other() {
  for &class in Class::ALL {
    let versions = [Gender::Male, Gender::Female]
      .map(|gender| (gender, class.for_gender(gender)));
    assert!(
      versions.iter().any(|&(_, version)| version == Some(class)),
      "{class} is one of its own versions"
    );
    for (gender, version) in versions {
      let Some(version) = version else { continue };
      let facts = |class: Class| {
        (
          class.kind(),
          class.base_hp(),
          class.max_hp(),
          class.level_limit(),
        )
      };
      assert_eq!(facts(version), facts(class), "{class}");
      let expected = (!class.is_enemy_only()).then_some(gender);
      assert_eq!(version.gender(), expected, "{class}");
    }
  }
}

#[test]
fn facts_match_the_guides() {
  let mut usable: Vec<WeaponKind> = Vec::new();
  for (class, kind, weapons, hp, level) in [
    (
      Class::NohrPrincess,
      Kind::Base,
      &[Sword, Dragonstone][..],
      (17, 40),
      20,
    ),
    (Class::KnightMale, Kind::Base, &[Lance], (19, 45), 20),
    (Class::OutlawFemale, Kind::Base, &[Bow], (16, 35), 20),
    (Class::BerserkerMale, Kind::Advanced, &[Axe], (24, 70), 20),
    (
      Class::Maid,
      Kind::Advanced,
      &[Shuriken, Staff],
      (18, 50),
      20,
    ),
    (
      Class::Priestess,
      Kind::Advanced,
      &[Bow, Staff],
      (19, 50),
      20,
    ),
    (
      Class::GreatMaster,
      Kind::Advanced,
      &[Lance, Staff],
      (19, 55),
      20,
    ),
    (
      Class::NineTailsMale,
      Kind::Advanced,
      &[Beaststone],
      (19, 55),
      20,
    ),
    (Class::Songstress, Kind::Special, &[Lance], (16, 45), 40),
    (
      Class::Grandmaster,
      Kind::Special,
      &[Sword, Tome],
      (18, 55),
      40,
    ),
    (Class::Faceless, Kind::Enemy, &[], (18, 70), 20),
    (Class::EmptyVessel, Kind::Enemy, &[Axe], (19, 80), 40),
  ] {
    assert_eq!(class.kind(), kind, "{class}");
    let can_use = KINDS.into_iter().filter(|&kind| class.can_use(kind));
    assert_eq!(can_use.collect::<Vec<_>>(), weapons, "{class}");
    assert_eq!((class.base_hp(), class.max_hp()), hp, "{class}");
    assert_eq!(class.level_limit(), level, "{class}");
    usable.extend(weapons);
  }
  assert!(
    KINDS.iter().all(|kind| usable.contains(kind)),
    "all are used"
  );

  for (item, kind) in [
    (Item::BronzeSword, Some(Sword)),
    (Item::Yato, Some(Sword)),
    (Item::Ganglari2, Some(Sword)),
    (Item::Falchion, Some(Sword)),
    (Item::Thoron, Some(Tome)),
    (Item::RobinsPrimer, Some(Tome)),
    (Item::BronzeAxe, Some(Axe)),
    (Item::IronLance, Some(Lance)),
    (Item::IronShuriken, Some(Shuriken)),
    (Item::FujinYumi, Some(Bow)),
    (Item::Fire, Some(Tome)),
    (Item::PurificationRod, Some(Staff)),
    (Item::DragonstonePlus, Some(Dragonstone)),
    (Item::Beastrune, Some(Beaststone)),
    (Item::DraconicRage, None),
    (Item::Vulnerary, None),
    (Item::EternalSeal, None),
  ] {
    assert_eq!(item.weapon_kind(), kind, "{item}");
  }
  let without = Item::ALL.iter().filter(|item| item.weapon_kind().is_none());
  let forgeable = without.filter(|item| item.forge_limit() == Some(7));
  assert_eq!(forgeable.count(), 0, "every forgeable item is a weapon");
}

#[test]
fn a_new_class_brings_its_own_hp() {
  let before = open(silas());
  let mut save = before.clone();
  save
    .edit(|draft| {
      let mut silas = draft.unit(UnitId::camp(0))?;
      silas.set_class(Class::MercenaryMale);
      assert_eq!(silas.class().known(), Some(Class::MercenaryMale), "so far");
      Ok(())
    })
    .expect("a mercenary uses swords too");
  let class = Class::MercenaryMale.id().0;
  assert_eq!(changes(&before, &save), [(0x0F, class)], "both add 17 HP");

  save
    .edit(|draft| {
      draft
        .unit(UnitId::camp(0))?
        .set_class(Class::GreatKnightMale);
      Ok(())
    })
    .expect("so does a great knight");
  let class = Class::GreatKnightMale.id().0;
  let expected = [(0x0F, class), (0x47, 10 + 21)];
  assert_eq!(changes(&before, &save), expected, "the level stays");
  assert_eq!(only(&save).current_hp(), 31, "read back");

  save
    .edit(|draft| {
      draft.unit(UnitId::camp(0))?.set_class(Class::CavalierMale);
      Ok(())
    })
    .expect("back to the first");
  assert!(save == before, "everything is as it was");
}

#[test]
fn hp_never_passes_what_the_class_allows() {
  let strong = synthetic::Unit {
    class: Class::BerserkerMale.id().0,
    promoted_at: 20,
    hp: 24 + 40 + 5,
    equipped: [Skill::HpPlus5.id().0, 0, 0, 0, 0],
    items: vec![],
    ..silas()
  };
  for (class, hp) in [
    (Class::GeneralMale, 22 + 40 + 5),
    (Class::PaladinMale, 19 + 40 + 5),
    (Class::HeroMale, 60 + 5),
    (Class::StrategistMale, 45 + 5),
    (Class::OutlawMale, 35 + 5),
  ] {
    let mut save = open(strong.clone());
    let change = edit(UnitEdit::Class(class));
    save.edit(|draft| draft.make(&change)).expect("allowed");
    assert_eq!(only(&save).current_hp(), hp, "{class}");
  }

  // Someone hurt keeps at least what the class gives.
  let mut save = open(synthetic::Unit { hp: 1, ..silas() });
  let change = edit(UnitEdit::Class(Class::PaladinMale));
  save.edit(|draft| draft.make(&change)).expect("allowed");
  assert_eq!(only(&save).current_hp(), 19, "a paladin's share");
}

#[test]
fn a_skill_that_adds_hp_changes_the_current_hp() {
  let mut save = open(silas());
  let equip = |save: &mut Save, skills: &[Skill]| {
    save
      .edit(|draft| {
        let skills = skills.iter().copied();
        draft.unit(UnitId::camp(0))?.equip_skills(skills)
      })
      .expect("he learned them");
    only(save).current_hp()
  };
  let others = [2, 3].map(|raw| {
    let skill = fedit_fates::skill::SkillId(raw);
    skill.known().expect("it has a name")
  });
  assert_eq!(equip(&mut save, &others), 27, "neither adds HP");
  let all = [others[0], Skill::HpPlus5, others[1]];
  assert_eq!(equip(&mut save, &all), 32, "5 more");
  assert_eq!(equip(&mut save, &[Skill::HpPlus5]), 32, "still equipped");
  assert_eq!(equip(&mut save, &[]), 27, "as at first");

  for (hp, left) in [(0, 0), (1, 1), (3, 1), (5, 1), (6, 1), (7, 2)] {
    let mut save = open(synthetic::Unit {
      hp,
      equipped: [Skill::HpPlus5.id().0, 0, 0, 0, 0],
      ..silas()
    });
    assert_eq!(equip(&mut save, &[Skill::HpPlus5]), hp, "{hp} HP, kept");
    assert_eq!(equip(&mut save, &[]), left, "{hp} HP without the skill");
  }
}

#[test]
fn a_promoted_unit_starts_over() {
  let before = open(silas());
  assert_eq!(only(&before).promoted_at(), None, "never promoted");
  let mut save = before.clone();
  save
    .edit(|draft| draft.unit(UnitId::camp(0))?.promote(Class::PaladinMale))
    .expect("a cavalier promotes to that");
  let expected = [
    (0x09, 1),
    (0x0A, 0),
    (0x0B, 12),
    (0x0F, Class::PaladinMale.id().0),
    (0x47, 10 + 19),
  ];
  assert_eq!(
    changes(&before, &save),
    expected,
    "level, EXP, class and HP"
  );
  assert_eq!(only(&save).promoted_at(), Some(12), "read back");
  let mut by_value = before;
  let promote = edit(UnitEdit::Promote(Class::PaladinMale));
  by_value
    .edit(|draft| draft.make(&promote))
    .expect("allowed");
  assert!(by_value == save, "the value does the same");

  // Another advanced class keeps when it promoted. A base class doesn't.
  let to = |save: &mut Save, class| {
    save
      .edit(|draft| {
        draft.unit(UnitId::camp(0))?.set_class(class);
        Ok(())
      })
      .expect("allowed");
    only(save).promoted_at()
  };
  assert_eq!(to(&mut save, Class::BowKnightMale), Some(12), "advanced");
  assert_eq!(to(&mut save, Class::CavalierMale), None, "base");
}

#[test]
fn only_base_classes_promote() {
  for (from, class) in [
    (Class::PaladinMale, Class::GreatKnightMale),
    (Class::DreadFighterMale, Class::HeroMale),
    (Class::CavalierMale, Class::MercenaryMale),
    (Class::CavalierMale, Class::Lodestar),
    (Class::CavalierMale, Class::EmptyVessel),
  ] {
    let class_id = from.id();
    let mut save = open(synthetic::Unit {
      class: class_id.0,
      ..silas()
    });
    let before = save.clone();
    let refused =
      save.edit(|draft| draft.unit(UnitId::camp(0))?.promote(class));
    let Err(Error::CannotPromote {
      unit,
      from,
      class: to,
    }) = refused
    else {
      panic!("{from} to {class}: {refused:?}");
    };
    assert_eq!((from, to), (class_id, class), "both are named");
    assert_eq!(unit, "Silas", "so is the unit");
    assert!(save == before, "nothing changed");
  }
}

#[test]
fn the_class_has_to_match_the_gender() {
  let mut save = open(silas());
  let broken = broken_rules(&mut save, Class::PaladinFemale);
  assert_eq!(broken, [Rule::ClassAllowed], "Silas is a man");
  let applied = save
    .edit_with_fixes(|draft| {
      draft.make(&edit(UnitEdit::Class(Class::PaladinFemale)))
    })
    .expect("there is a version for men");
  assert_eq!(applied.fixed.len(), 1, "{applied:?}");
  let class = only(&save).class().known();
  assert_eq!(class, Some(Class::PaladinMale), "the same class");
  assert_eq!(only(&save).current_hp(), 10 + 19, "changed once");

  for class in [Class::Songstress, Class::Witch, Class::Faceless] {
    let broken = broken_rules(&mut save, class);
    assert!(broken.contains(&Rule::ClassAllowed), "{class}: {broken:?}");
    let refused =
      save.edit_with_fixes(|draft| draft.make(&edit(UnitEdit::Class(class))));
    assert!(refused.is_err(), "{class} has no version for him");
  }
}

#[test]
fn a_unit_without_a_known_name_keeps_its_gender() {
  let mut save = open(synthetic::Unit {
    character: 9999,
    class: Class::GeneralFemale.id().0,
    items: vec![],
    ..silas()
  });
  assert_eq!(save.problems(), [], "nothing is wrong with her");
  let broken = broken_rules(&mut save, Class::HeroMale);
  assert_eq!(broken, [Rule::ClassAllowed], "she had a class for women");
  let applied = save
    .edit(|draft| draft.make(&edit(UnitEdit::Class(Class::VillagerFemale))));
  assert_eq!(applied.expect("allowed").warnings, [], "it could be hers");
}

#[test]
fn a_class_that_is_not_usual_only_warns() {
  let azura = synthetic::Unit {
    character: Character::Azura.id().0,
    class: Class::Songstress.id().0,
    items: vec![],
    ..silas()
  };
  let child = |character: Character| synthetic::Unit {
    character: character.id().0,
    class: Class::ArcherMale.id().0,
    items: vec![],
    ending: synthetic::Ending::Child {
      father: 3,
      mother: 4,
    },
    ..silas()
  };
  let corrin = synthetic::Unit {
    character: Character::CorrinMale.id().0,
    items: vec![],
    ending: synthetic::Ending::Avatar { name: "Tester" },
    ..silas()
  };
  let silas = synthetic::Unit {
    items: vec![],
    ..silas()
  };
  for (unit, class, is_usual) in [
    (corrin.clone(), Class::NohrPrince, true),
    (corrin, Class::KitsuneMale, false),
    (azura.clone(), Class::SkyKnightFemale, true),
    (azura, Class::NohrNobleFemale, false),
    (silas.clone(), Class::KitsuneMale, false),
    (silas.clone(), Class::WolfssegnerMale, false),
    (silas.clone(), Class::VillagerMale, false),
    (silas.clone(), Class::HoshidoNobleMale, false),
    (silas.clone(), Class::Lodestar, true),
    (silas, Class::SamuraiMale, true),
    (child(Character::Kiragi), Class::WolfskinMale, true),
    (child(Character::KanaMale), Class::NohrPrince, true),
  ] {
    let mut save = open(unit);
    let applied = save
      .edit(|draft| draft.make(&edit(UnitEdit::Class(class))))
      .expect("it is allowed either way");
    let rules: Vec<_> = applied.warnings.iter().map(|p| p.rule).collect();
    let expected: &[Rule] = if is_usual { &[] } else { &[Rule::ClassUsual] };
    assert_eq!(rules, expected, "{class}");
  }
}

#[test]
fn a_weapon_the_class_cannot_use_is_unequipped() {
  let mut save = open(silas());
  let broken = broken_rules(&mut save, Class::KnightMale);
  assert_eq!(broken, [Rule::EquippedItem], "knights only use lances");
  let applied = save
    .edit_with_fixes(|draft| {
      draft.make(&edit(UnitEdit::Class(Class::KnightMale)))
    })
    .expect("it can be unequipped");
  assert_eq!(applied.fixed.len(), 1, "{applied:?}");
  let fix = &applied.fixed[0].fixes[0];
  assert_eq!(fix.edit, edit(UnitEdit::Equip(None)), "the fix");
  let [sword, lance, ..] = only(&save).inventory();
  let sword = sword.expect("he still carries it");
  assert!(!sword.is_equipped(), "but not in hand");
  assert_eq!(sword.item(), Item::IronSword.id(), "the same sword");
  assert_eq!(sword.forge_or_uses(), 3, "still +3");
  assert!(!lance.expect("untouched").is_equipped(), "nothing else is");

  // Doing both in one edit needs no fix.
  let mut save = open(silas());
  let applied = save.edit(|draft| {
    let mut silas = draft.unit(UnitId::camp(0))?;
    silas.equip(None)?;
    silas.set_class(Class::KnightMale);
    Ok(())
  });
  assert_eq!(applied.expect("allowed").warnings, [], "nothing to say");
}

#[test]
fn the_level_has_to_fit_the_class() {
  let special = synthetic::Unit {
    class: Class::DreadFighterMale.id().0,
    level: 33,
    seals: 1,
    ..silas()
  };
  for (class, level) in [(Class::HeroMale, 25), (Class::SamuraiMale, 20)] {
    let mut save = open(special.clone());
    assert_eq!(only(&save).level_limit(), Some(45), "40 and a seal");
    let broken = broken_rules(&mut save, class);
    assert_eq!(broken, [Rule::LevelLimit], "33 is too high for a {class}");
    save
      .edit_with_fixes(|draft| draft.make(&edit(UnitEdit::Class(class))))
      .expect("the level can be lowered");
    let unit = only(&save);
    let found = (unit.level(), unit.exp(), unit.level_limit());
    assert_eq!(found, (level, 0, Some(level)), "{class}");
  }
}
