//! Tests for the classes of units.

use fedit_echoes::Art;
use fedit_echoes::Character;
use fedit_echoes::Class;
use fedit_echoes::Edit;
use fedit_echoes::Error;
use fedit_echoes::Group;
use fedit_echoes::Item;
use fedit_echoes::Rule;
use fedit_echoes::Save;
use fedit_echoes::UnitEdit;
use fedit_echoes::UnitId;
use fedit_echoes::character::Gender;
use fedit_echoes::class::ClassId;
use fedit_echoes::class::Restriction;

mod synthetic;

/// Builds a unit that has fought a while.
fn veteran(character: Character, class: Class) -> synthetic::Unit {
  synthetic::Unit {
    character: character.id().0,
    class: class.id().0,
    level: 9,
    exp: 45,
    gained: [5, 4, 3, 2, 1, 0, 1, 0],
    current_hp: 27,
    learned: vec![Art::Subdue.id().0],
    learning: vec![(Art::Swap.id().0, 3)],
    ..Default::default()
  }
}

/// Opens a save with one unit.
fn open(unit: synthetic::Unit) -> Save {
  let save = synthetic::Save {
    groups: vec![(3, vec![unit])],
    ..Default::default()
  };
  Save::from_container(&save.container()).expect("save opens")
}

/// Where that unit is.
const ONLY: UnitId = UnitId {
  group: Group::Camp,
  index: 0,
};

/// Lists the rules that a change to the unit breaks, or those it warns about.
fn rules(save: &mut Save, edit: UnitEdit) -> Result<Vec<Rule>, Vec<Rule>> {
  let edit = Edit::Unit(ONLY, edit);
  match save.edit(|draft| draft.make(&edit)) {
    Ok(applied) => Ok(applied.warnings.iter().map(|it| it.rule).collect()),
    Err(Error::Rejected(why)) => {
      Err(why.blocking().map(|it| it.rule).collect())
    }
    Err(other) => panic!("{edit:?} failed: {other}"),
  }
}

#[test]
fn only_the_class_changes() {
  let mut save = open(veteran(Character::Gray, Class::MercenaryMale));
  let warned = rules(&mut save, UnitEdit::Class(Class::ArcherMale));
  assert_eq!(warned, Ok(vec![Rule::ClassStats]), "he chose as a villager");
  let expected = open(veteran(Character::Gray, Class::ArcherMale));
  let built = save.container().expect("save builds");
  assert!(
    built == expected.container().expect("save builds"),
    "all else"
  );
}

#[test]
fn a_hero_with_an_amiibo_has_one_usual_class() {
  let mut save = open(veteran(Character::Marth, Class::IllusoryMarth));
  let warned = rules(&mut save, UnitEdit::Class(Class::MercenaryMale));
  assert_eq!(warned, Ok(vec![Rule::ClassUsual, Rule::ClassStats]));
}

#[test]
fn a_promoted_unit_starts_over() {
  let mut save = open(veteran(Character::Python, Class::ArcherMale));
  save
    .edit(|draft| draft.unit(ONLY)?.promote(Class::SniperMale))
    .expect("the next one");
  let expected = synthetic::Unit {
    level: 1,
    exp: 0,
    ..veteran(Character::Python, Class::SniperMale)
  };
  let built = save.container().expect("save builds");
  let expected = open(expected).container().expect("save builds");
  assert!(built == expected, "only the class, level and EXP");

  for wrong in [Class::ArcherMale, Class::SniperMale, Class::BaronMale] {
    let refused = save.edit(|draft| draft.unit(ONLY)?.promote(wrong)).err();
    let Some(Error::CannotPromote { from, class, .. }) = refused else {
      panic!("Snipers don't become {wrong}: {refused:?}");
    };
    assert_eq!((from, class), (Class::SniperMale.id(), wrong), "which");
  }
  assert!(save.container().expect("save builds") == built, "unchanged");
}

#[test]
fn a_class_has_to_suit_the_unit() {
  let mut save = open(veteran(Character::Mathilda, Class::PaladinFemale));
  for (class, rule) in [
    (Class::SageMale, Rule::ClassAllowed),
    (Class::Balrog, Rule::ClassAllowed),
    (Class::Girl, Rule::ClassAllowed),
    (Class::SkogulFemale, Rule::ClassAllowed),
    (Class::IllusoryLucina, Rule::ClassAllowed),
  ] {
    let refused = rules(&mut save, UnitEdit::Class(class));
    assert_eq!(refused, Err(vec![rule]), "{class:?}");
  }
  let unusual = rules(&mut save, UnitEdit::Class(Class::Saint));
  let warned = vec![Rule::ClassUsual, Rule::ClassStats];
  assert_eq!(unusual, Ok(warned), "she isn't a cleric");
  let back = rules(&mut save, UnitEdit::Class(Class::PaladinFemale));
  assert_eq!(back, Ok(vec![]), "as it was opened");

  let applied = save
    .edit_with_fixes(|draft| {
      draft.unit(ONLY)?.set_class(Class::GoldKnightMale);
      Ok(())
    })
    .expect("there is one for women");
  assert_eq!(applied.fixed[0].rule, Rule::ClassAllowed, "{applied:?}");
  let now = save.unit(ONLY).expect("it is there").class();
  assert_eq!(now, Class::GoldKnightFemale.id(), "the right one");
}

#[test]
fn a_unit_of_unknown_gender_keeps_its_class() {
  let mut save = open(veteran(Character::Creation, Class::FellDragon));
  let refused = rules(&mut save, UnitEdit::Class(Class::HeroMale));
  assert_eq!(refused, Err(vec![Rule::ClassAllowed]), "it could be either");

  // Someone fedit doesn't know has the gender of their class.
  let stranger = synthetic::Unit {
    character: 0xAB,
    ..veteran(Character::Alm, Class::MageFemale)
  };
  let mut save = open(stranger);
  let unit = save.unit(ONLY).expect("it is there");
  assert_eq!(unit.gender(), Some(Gender::Female), "from the class");
  let warned = rules(&mut save, UnitEdit::Class(Class::Saint));
  assert_eq!(warned, Ok(vec![Rule::ClassStats]), "anything can be usual");
  let refused = rules(&mut save, UnitEdit::Class(Class::SageMale));
  assert_eq!(refused, Err(vec![Rule::ClassAllowed]), "still a woman");
}

#[test]
fn a_downloaded_class_can_stay_or_go() {
  let mut save = open(veteran(Character::Alm, Class::Conqueror));
  assert_eq!(save.problems(), [], "it was there");
  assert_eq!(rules(&mut save, UnitEdit::Level(20)), Ok(vec![]));
  let warned = rules(&mut save, UnitEdit::Class(Class::HeroMale));
  assert_eq!(warned, Ok(vec![Rule::ClassStats]), "the one before");
  let promoted = save.edit(|draft| draft.unit(ONLY)?.promote(Class::Conqueror));
  assert!(promoted.is_ok(), "he had it when the save was opened");

  let mut save = open(veteran(Character::Alm, Class::HeroMale));
  let promote = UnitEdit::Promote(Class::Conqueror);
  let refused = rules(&mut save, promote);
  assert_eq!(
    refused,
    Err(vec![Rule::ClassAllowed]),
    "it needs a download"
  );
}

#[test]
fn a_held_weapon_has_to_fit_the_class() {
  let sword = synthetic::Item {
    id: Item::SilverSword.id().0,
    number: Item::SilverSword.number(),
    ..Default::default()
  };
  let gray = synthetic::Unit {
    item: Some(sword),
    ..veteran(Character::Gray, Class::MercenaryMale)
  };
  let mut save = open(gray.clone());
  let change = UnitEdit::Class(Class::ArcherMale);
  let refused = rules(&mut save, change);
  assert_eq!(refused, Err(vec![Rule::EquippedItem]), "archers use bows");
  let promoted = rules(&mut save, UnitEdit::Promote(Class::MyrmidonMale));
  assert_eq!(promoted, Ok(vec![Rule::ClassStats]), "another swordsman");
  save
    .edit(|draft| {
      let mut gray = draft.unit(ONLY)?;
      gray.set_class(Class::ArcherMale);
      gray.take(0)?;
      gray.give(Item::SilverBow).map(drop)
    })
    .expect("a bow instead");

  // One that never fit doesn't get in the way.
  let misfit = synthetic::Unit {
    class: Class::MageMale.id().0,
    ..gray
  };
  let mut save = open(misfit);
  let warned = rules(&mut save, UnitEdit::Class(Class::ArcherMale));
  assert_eq!(warned, Ok(vec![Rule::ClassStats]), "no worse than before");
}

#[test]
fn every_class_leads_to_one_that_suits() {
  for &class in Class::ALL {
    let known = class.gender();
    let is_enemy = class.restriction() == Some(Restriction::Enemy);
    assert_eq!(class.is_enemy_only(), is_enemy, "{class:?}");
    assert!(!is_enemy || known.is_none(), "{class:?} is for enemies");
    if let Some(gender) = known {
      assert_eq!(class.for_gender(gender), Some(class), "{class:?} is one");
      let other = match gender {
        Gender::Male => Gender::Female,
        Gender::Female => Gender::Male,
      };
      if let Some(twin) = class.for_gender(other) {
        assert_eq!(twin.name(), class.name(), "{class:?} and its twin");
        assert_eq!(twin.gender(), Some(other), "{class:?} and its twin");
        assert_eq!(twin.restriction(), class.restriction(), "{class:?}");
      }
    }
    for next in class.promotions() {
      assert_eq!(next.gender(), known, "{class:?} to {next:?}");
      assert!(!next.is_enemy_only(), "{class:?} to {next:?}");
      assert_eq!(next.restriction().is_some(), next.promotions().is_empty());
    }
  }
}

#[test]
fn everyone_has_a_usual_class_of_their_gender() {
  for &character in Character::ALL {
    let save = open(synthetic::Unit {
      character: character.id().0,
      class: Class::Balrog.id().0,
      ..Default::default()
    });
    let unit = save.unit(ONLY).expect("it is there");
    assert_eq!(unit.gender(), character.gender(), "{character:?}");
    let usual = Class::ALL.iter().copied();
    let usual = usual.filter(|&class| unit.is_usual_class(class));
    let usual: Vec<Class> = usual.collect();
    let is_guest = matches!(
      character,
      Character::Marth
        | Character::Ike
        | Character::Lucina
        | Character::Robin
        | Character::CorrinMale
        | Character::CorrinFemale
        | Character::Roy
        | Character::Creation
    );
    if is_guest {
      assert_eq!(usual, [Class::Balrog], "{character:?} keeps theirs");
      continue;
    }
    let mut genders = usual.iter().map(|class| class.gender());
    assert!(genders.any(|own| own == unit.gender()), "{character:?}");
  }
  let stranger = open(synthetic::Unit::default());
  let stranger = stranger.unit(ONLY).expect("it is there");
  assert_eq!((stranger.class(), stranger.gender()), (ClassId(1), None));
  assert!(stranger.is_usual_class(Class::Saint), "nobody knows");
}
