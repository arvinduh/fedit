//! Tests that code written for one game also works for the others.
//!
//! The games share no type for a save, because their saves hold different
//! things. What they do share has the same names and rules everywhere, and
//! compiling the same code for each game keeps it that way. The conventions
//! themselves are in `docs/game-crates.md`.

use fedit_compress;
use fedit_echoes;
use fedit_fates;

#[path = "../../fedit-echoes/tests/synthetic/mod.rs"]
mod echoes;
#[path = "../../fedit-fates/tests/synthetic/mod.rs"]
mod fates;

/// Returns a real Awakening save.
fn awakening_save() -> fedit_compress::Container {
  let file: &[u8] = include_bytes!(
    "../../fedit-awakening/tests/fixtures/20200831-225628/Chapter0"
  );
  fedit_compress::unpack(file).expect("fixture unpacks")
}

/// Builds a Fates save with a unit on the map, and with one of each kind and
/// one that is there twice in the camp.
fn fates_save() -> fedit_compress::Container {
  let unit = |character: fedit_fates::Character| fates::Unit {
    character: character.id().0,
    class: fedit_fates::Class::SamuraiMale.id().0,
    learned: vec![1, 2],
    ..Default::default()
  };
  let avatar = fates::Unit {
    ending: fates::Ending::Avatar { name: "Tester" },
    ..unit(fedit_fates::Character::CorrinMale)
  };
  let child = fates::Unit {
    ending: fates::Ending::Child {
      father: fedit_fates::Character::Leo.id().0,
      mother: fedit_fates::Character::Sakura.id().0,
    },
    ..unit(fedit_fates::Character::Forrest)
  };
  let mut camp = [
    fedit_fates::Character::Takumi,
    fedit_fates::Character::Leo,
    fedit_fates::Character::Leo,
  ]
  .map(unit)
  .to_vec();
  camp.push(child);
  let save = fates::Save {
    groups: vec![(0, vec![avatar]), (3, camp)],
    ..Default::default()
  };
  save.container()
}

/// Builds a Fates save with the player's own avatar.
fn fates_avatar_save() -> fedit_compress::Container {
  let avatar = fates::Unit {
    character: fedit_fates::Character::CorrinFemale.id().0,
    class: fedit_fates::Class::NohrPrincess.id().0,
    supports: vec![0; 67],
    ending: fates::Ending::Avatar { name: "Tester" },
    ..Default::default()
  };
  let save = fates::Save {
    groups: vec![(3, vec![avatar])],
    ..Default::default()
  };
  save.container()
}

/// Builds a Fates save where Takumi, Oboro and Azura aren't married, and the
/// story has reached the children.
fn fates_couple_save() -> fedit_compress::Container {
  let unit =
    |character: fedit_fates::Character, class: fedit_fates::Class, len| {
      fates::Unit {
        character: character.id().0,
        class: class.id().0,
        supports: vec![0; len],
        ..Default::default()
      }
    };
  let camp = vec![
    unit(
      fedit_fates::Character::Takumi,
      fedit_fates::Class::ArcherMale,
      19,
    ),
    unit(
      fedit_fates::Character::Oboro,
      fedit_fates::Class::SpearFighterFemale,
      19,
    ),
    unit(
      fedit_fates::Character::Azura,
      fedit_fates::Class::Songstress,
      24,
    ),
  ];
  let chapter = |chapter: fedit_fates::Chapter| chapter.id().0;
  let won = chapter(fedit_fates::Chapter::Birthright7);
  let kiragis = chapter(fedit_fates::Chapter::Paralogue8);
  let save = fates::Save {
    cleared: vec![(won, 9)],
    places: vec![(won, 2), (kiragis, 0)],
    groups: vec![(3, camp)],
    ..Default::default()
  };
  save.container()
}

/// Builds an Echoes save with two units, of whom one is there twice.
fn echoes_save() -> fedit_compress::Container {
  let unit = |character: fedit_echoes::Character| echoes::Unit {
    character: character.id().0,
    ..Default::default()
  };
  let camp = [
    fedit_echoes::Character::Alm,
    fedit_echoes::Character::Celica,
    fedit_echoes::Character::Celica,
  ];
  let save = echoes::Save {
    groups: vec![(3, camp.map(unit).to_vec())],
    ..Default::default()
  };
  save.container()
}

/// Builds an Echoes save in act 4, where Mae and Boey have no support yet.
fn echoes_friends_save() -> fedit_compress::Container {
  let unit = |character: fedit_echoes::Character| echoes::Unit {
    character: character.id().0,
    current_hp: 20,
    ..Default::default()
  };
  let camp = [fedit_echoes::Character::Mae, fedit_echoes::Character::Boey];
  let save = echoes::Save {
    act: 4,
    groups: vec![(3, camp.map(unit).to_vec())],
    supports: vec![(0x53F9_AC18_F8BC_E896, [0, 0, 0, 20])],
    ..Default::default()
  };
  save.container()
}

/// Tests what every game's crate has.
///
/// `$present` is a character with one unit in the save, and `$missing` one with
/// none.
macro_rules! works_in {
  ($name:ident, $game:ident, $save:ident, $present:ident, $missing:ident) => {
    mod $name {
      use $game::Character;
      use $game::Error;
      use $game::Save;

      /// Opens the save.
      fn open() -> Save {
        Save::from_container(&super::$save()).expect("save opens")
      }

      /// Returns the unit that the tests change.
      fn unit(save: &Save) -> $game::UnitId {
        save.find(Character::$present).expect("there is one")
      }

      #[test]
      fn modes() {
        let mut save = open();
        for mode in [$game::Mode::Casual, $game::Mode::Classic] {
          save
            .edit(|draft| {
              draft.set_mode(mode);
              Ok(())
            })
            .expect("nobody fell");
          assert_eq!(save.mode(), mode, "the new one");
          let edit = $game::Edit::Mode(mode);
          let applied = save.edit(|draft| draft.make(&edit));
          assert!(applied.is_ok(), "it was {mode} already: {applied:?}");
        }
      }

      #[test]
      fn opening_and_writing() {
        let save = open();
        let built = save.container().expect("save builds");
        assert!(built == super::$save(), "every byte is accounted for");
        assert!(save.other_blocks().next().is_some(), "some aren't read");
        let file: Vec<u8> = save.to_bytes().expect("save packs");
        let again = Save::from_bytes(&file).expect("save opens again");
        assert!(again == save, "nothing is different");

        let nothing = Save::from_bytes(b"");
        assert!(matches!(nothing, Err(Error::Container(_))), "{nothing:?}");
      }

      #[test]
      fn saves_of_other_games_are_refused() {
        let games = [
          (fedit_save::Game::Awakening, super::awakening_save()),
          (fedit_save::Game::Fates, super::fates_save()),
          (fedit_save::Game::Echoes, super::echoes_save()),
        ];
        let mut refused = 0;
        for (game, save) in games {
          match Save::from_container(&save) {
            Ok(_) => assert!(save == super::$save(), "{game} opened"),
            Err(Error::WrongGame { found }) => {
              assert_eq!(found, game, "the right one is named");
              refused += 1;
            }
            Err(other) => panic!("refused for another reason: {other}"),
          }
        }
        assert_eq!(refused, 2, "all but its own");
      }

      #[test]
      fn reading() {
        let save = open();
        let _: $game::Difficulty = save.difficulty();
        let time: $game::PlayTime = save.play_time();
        assert!(time < $game::PlayTime::MAX, "within the limit");
        assert_eq!(save.problems(), [], "no problems");

        let id = unit(&save);
        assert_eq!(id, $game::UnitId::camp(id.index), "in the camp");
        let place = format!("{}, unit {}", id.group, id.index);
        assert_eq!(id.to_string(), place, "written out");
        let unit: &$game::Unit = save.unit(id).expect("it is there");
        assert_eq!(unit, &save.group($game::Group::Camp)[id.index], "same");
        let listed = save.units().any(|(other, _)| other == id);
        assert!(listed, "it is among all units");

        let name: String = unit.name();
        assert!(!name.is_empty(), "it has a name");
        let _: (u8, u8) = (unit.level(), unit.exp());
        let _: (u16, u16) = (unit.battles(), unit.victories());
        let on_the_map: Option<(u8, u8)> = unit.position();
        assert_eq!(on_the_map, None, "it is in the camp");
        let _ = (unit.character(), unit.class());
        for item in unit.inventory().iter().flatten() {
          let item: &$game::HeldItem = item;
          assert!(!item.item().to_string().is_empty(), "it has a name");
        }
      }

      #[test]
      fn looking_for_units_that_are_not_there() {
        let save = open();
        let missing = save.find(Character::$missing);
        assert!(
          matches!(
            missing,
            Err(Error::NotInSave { character: Character::$missing })
          ),
          "{missing:?}"
        );
        let id = $game::UnitId {
          group: $game::Group::Camp,
          index: 999,
        };
        assert!(save.unit(id).is_none(), "no unit 999");
        let refused = open().edit(|draft| draft.unit(id).map(drop));
        assert!(
          matches!(refused, Err(Error::NoSuchUnit { id: named }) if named == id),
          "{refused:?}"
        );
      }

      #[test]
      fn changing() {
        let mut save = open();
        let id = unit(&save);
        let applied: $game::Applied = save
          .edit(|draft: &mut $game::Draft<'_>| {
            draft.set_difficulty($game::Difficulty::Hard);
            let mut unit: $game::UnitDraft<'_> = draft.unit(id)?;
            unit.set_level(3);
            unit.set_exp(45);
            assert_eq!((unit.level(), unit.exp()), (3, 45), "so far");
            assert_eq!(draft.difficulty(), $game::Difficulty::Hard, "so far");
            Ok(())
          })
          .expect("allowed");
        assert_eq!(applied, $game::Applied::default(), "nothing to say");
        let file = save.to_bytes().expect("save packs");
        let again = Save::from_bytes(&file).expect("save opens");
        assert_eq!(again.difficulty(), $game::Difficulty::Hard, "difficulty");
        let unit = again.unit(id).expect("still there");
        assert_eq!((unit.level(), unit.exp()), (3, 45), "level and EXP");

        let mut by_values = open();
        let edits = [
          $game::Edit::Difficulty($game::Difficulty::Hard),
          $game::Edit::Unit(id, $game::UnitEdit::Level(3)),
          $game::Edit::Unit(id, $game::UnitEdit::Exp(45)),
        ];
        by_values
          .edit(|draft| draft.make_all(&edits))
          .expect("allowed");
        assert!(by_values == save, "values do the same as methods");
      }

      #[test]
      fn records() {
        let mut save = open();
        let id = unit(&save);
        let time = $game::PlayTime::from_secs(5000);
        let limit = $game::PlayTime::MAX;
        save
          .edit(|draft| {
            draft.set_play_time(time);
            let mut unit = draft.unit(id)?;
            unit.set_battles(300);
            unit.set_victories(299);
            Ok(())
          })
          .expect("allowed");
        assert_eq!(save.play_time(), time, "play time");
        let found = save.unit(id).expect("it is there");
        assert_eq!((found.battles(), found.victories()), (300, 299));

        let mut by_values = open();
        let edits = [
          $game::Edit::PlayTime(time),
          $game::Edit::Unit(id, $game::UnitEdit::Battles(300)),
          $game::Edit::Unit(id, $game::UnitEdit::Victories(299)),
        ];
        by_values
          .edit(|draft| draft.make_all(&edits))
          .expect("allowed");
        assert!(by_values == save, "values do the same as methods");

        let too_long = $game::PlayTime::from_frames(limit.frames() + 1);
        let applied = save
          .edit_with_fixes(|draft| {
            draft.set_play_time(too_long);
            Ok(())
          })
          .expect("it can be fixed");
        let rules = [applied.fixed[0].rule];
        assert_eq!(rules, [$game::Rule::PlayTimeLimit], "{applied:?}");
        assert_eq!(save.play_time(), limit, "the longest");
      }

      #[test]
      fn points_gained() {
        let mut save = open();
        let id = unit(&save);
        assert_eq!($game::StatKind::ALL.len(), 8, "there are eight stats");
        let result = save.edit(|draft| {
          let mut unit = draft.unit(id)?;
          let change = $game::UnitEdit::Growth($game::StatKind::Speed, 3);
          unit.make(&change)?;
          unit.set_growth($game::StatKind::Speed, 2)
        });
        result.expect("nobody has a problem with that");

        let before = save.clone();
        let refused = save.edit(|draft| {
          draft.unit(id)?.set_growth($game::StatKind::Luck, u8::MAX)
        });
        assert!(refused.is_err(), "that many don't fit: {refused:?}");
        assert!(save == before, "a refused edit changes nothing");
      }

      #[test]
      fn going_past_a_limit() {
        let id = unit(&open());
        let edit = |edit| $game::Edit::Unit(id, edit);
        for (value, rule, limit) in [
          (
            edit($game::UnitEdit::Exp(200)),
            $game::Rule::ExpLimit,
            edit($game::UnitEdit::Exp(99)),
          ),
          (
            edit($game::UnitEdit::Level(0)),
            $game::Rule::LevelLimit,
            edit($game::UnitEdit::Level(1)),
          ),
        ] {
          let mut save = open();
          let refused = save.edit(|draft| draft.make(&value));
          let Err(Error::Rejected(rejected)) = refused else {
            panic!("{value:?} is past the limit: {refused:?}");
          };
          assert!(save == open(), "a refused edit changes nothing");
          let rejected: $game::Rejected = rejected;
          let problems: Vec<&$game::Problem> = rejected.blocking().collect();
          assert_eq!(problems.len(), 1, "{problems:?}");
          assert_eq!(problems[0].rule, rule, "{problems:?}");
          assert!(!problems[0].existing, "the edit caused it");
          let unit = save.unit(id).expect("it is there");
          let subject = format!("{} ({id})", unit.name());
          assert_eq!(problems[0].subject, subject, "who it is about");
          let fix: &$game::Fix = &problems[0].fixes[0];
          assert_eq!(fix.edit, limit, "the closest value allowed");

          let applied = save
            .edit_with_fixes(|draft| draft.make(&value))
            .expect("it can be fixed");
          assert_eq!(applied.fixed.len(), 1, "{applied:?}");
          assert_eq!(applied.fixed[0].rule, rule, "{applied:?}");
        }
      }
    }
  };
}

/// Tests what every game's crate has for supports.
///
/// `$a` and `$b` can reach rank A but have no rank yet, and `$a` has no support
/// with `$stranger`.
macro_rules! supports_in {
  (
    $name:ident, $game:ident, $save:ident,
    $a:ident, $b:ident, $stranger:ident
  ) => {
    mod $name {
      use $game::Character;
      use $game::Edit;
      use $game::Save;
      use $game::Support;
      use $game::SupportRank;

      #[test]
      fn changing_a_support() {
        let (a, b) = (Character::$a, Character::$b);
        assert!(a.highest_support_with(b) >= SupportRank::A, "they can");
        let opened = Save::from_container(&super::$save());
        let opened = opened.expect("save opens");
        let mut save = opened.clone();
        let before = save.support(a, b).expect("known");
        assert_eq!(before, SupportRank::None, "nothing yet");
        let is_listed = |save: &Save| {
          let supports: Vec<Support> = save.supports_of(b);
          let own = |s: &Support| (s.character, s.partner) == (b, a);
          supports.iter().any(|s| own(s) && s.rank == SupportRank::A)
        };
        assert!(!is_listed(&save), "so it isn't listed");
        let rank = SupportRank::A;
        save
          .edit(|draft| draft.set_support(a, b, rank))
          .expect("allowed");
        assert_eq!(save.support(b, a).expect("known"), rank, "both ways");
        assert!(is_listed(&save), "it is listed now");

        let mut by_value = opened.clone();
        let edit = Edit::Support { a: b, b: a, rank };
        by_value.edit(|draft| draft.make(&edit)).expect("allowed");
        assert!(by_value == save, "a value does the same as the method");
        let none = SupportRank::None;
        save
          .edit(|draft| draft.set_support(a, b, none))
          .expect("allowed");
        assert!(save == opened, "it can be taken back");
      }

      #[test]
      fn strangers_have_no_support() {
        let (a, stranger) = (Character::$a, Character::$stranger);
        let none = SupportRank::None;
        assert_eq!(a.highest_support_with(stranger), none, "they can't");
        let mut save =
          Save::from_container(&super::$save()).expect("save opens");
        let rank = SupportRank::C;
        let refused = save.edit(|draft| draft.set_support(a, stranger, rank));
        assert!(refused.is_err(), "there is no place for it");
      }
    }
  };
}

/// Tests what the crates of games with marriages have.
///
/// `$a` can marry `$b` or `$other`, and is always a parent of `$child`.
macro_rules! couples_in {
  (
    $name:ident, $game:ident, $save:ident,
    $a:ident, $b:ident, $other:ident, $child:ident
  ) => {
    mod $name {
      use $game::Character;
      use $game::Edit;
      use $game::Error;
      use $game::ParalogueNeed;
      use $game::ParalogueState;
      use $game::Rule;
      use $game::Save;
      use $game::Support;
      use $game::SupportRank;

      /// Opens the save.
      fn open() -> Save {
        Save::from_container(&super::$save()).expect("save opens")
      }

      #[test]
      fn marrying() {
        let (a, b) = (Character::$a, Character::$b);
        assert_eq!(a.highest_support_with(b), SupportRank::S, "they can");
        let mut save = open();
        assert_eq!(save.spouse_of(a), None, "not married yet");
        let applied = save
          .edit(|draft| draft.set_support(a, b, SupportRank::S))
          .expect("allowed");
        let rules = applied.warnings.iter().map(|problem| problem.rule);
        let rules: Vec<Rule> = rules.collect();
        assert_eq!(rules, [Rule::ParalogueOpen], "it can be opened now");
        assert_eq!(save.support(b, a).expect("known"), SupportRank::S);
        assert_eq!(save.spouse_of(a), Some(b), "married");
        assert_eq!(save.spouse_of(b), Some(a), "married");
        let supports: Vec<Support> = save.supports_of(a);
        let theirs = supports.iter().find(|support| support.partner == b);
        let theirs = theirs.expect("it is listed");
        assert_eq!((theirs.character, theirs.rank), (a, SupportRank::S));

        let again = Character::$other;
        let refused =
          save.edit(|draft| draft.set_support(a, again, SupportRank::S));
        let Err(Error::Rejected(rejected)) = refused else {
          panic!("nobody marries twice: {refused:?}");
        };
        let mut rules = rejected.blocking().map(|problem| problem.rule);
        assert!(rules.any(|rule| rule == Rule::OneSpouse), "{rejected}");
      }

      #[test]
      fn opening_a_paralogue() {
        let (a, b) = (Character::$a, Character::$b);
        let child = Character::$child;
        assert_eq!(child.primary_parent(), Some(a), "always the same");
        let number: u8 = child.paralogue().expect("they join in one");
        let mut save = open();
        assert_eq!(save.paralogue_child(number), Some(child), "in this one");
        let need = save.paralogue_need(number);
        assert!(matches!(need, ParalogueNeed::Missing(_)), "{need:?}");
        let state = save.paralogue(number).expect("it exists");
        assert_eq!(state, ParalogueState::Locked, "locked until then");
        let refused = save
          .edit(|draft| draft.set_paralogue(number, ParalogueState::Unlocked));
        assert!(matches!(refused, Err(Error::Rejected(_))), "{refused:?}");

        save
          .edit(|draft| {
            draft.set_paralogue(number, ParalogueState::Unlocked)?;
            draft.set_support(a, b, SupportRank::S)
          })
          .expect("the rules only look at the result");
        let need = save.paralogue_need(number);
        assert_eq!(need, ParalogueNeed::Nothing, "they are married");
        let mut paralogues = save.paralogues();
        let is_open = (number, ParalogueState::Unlocked);
        assert!(paralogues.any(|own| own == is_open), "it is unlocked");
        drop(paralogues);

        let mut by_values = open();
        let rank = SupportRank::S;
        let state = ParalogueState::Unlocked;
        let edits = [
          Edit::Support { a, b, rank },
          Edit::Paralogue { number, state },
        ];
        by_values
          .edit(|draft| draft.make_all(&edits))
          .expect("allowed");
        assert!(by_values == save, "values do the same as methods");

        let mut fixed = open();
        fixed
          .edit_with_fixes(|draft| draft.set_support(a, b, rank))
          .expect("allowed");
        assert!(fixed == save, "the fix unlocks it");
      }
    }
  };
}

works_in!(awakening, fedit_awakening, awakening_save, Stahl, Donnel);
works_in!(fates_game, fedit_fates, fates_save, Takumi, Elise);
works_in!(echoes_game, fedit_echoes, echoes_save, Alm, Mae);

supports_in!(
  awakening_supports,
  fedit_awakening,
  awakening_save,
  Lissa,
  Vaike,
  Owain
);
supports_in!(
  fates_supports,
  fedit_fates,
  fates_couple_save,
  Takumi,
  Oboro,
  Kiragi
);
supports_in!(
  echoes_supports,
  fedit_echoes,
  echoes_friends_save,
  Mae,
  Boey,
  Alm
);

couples_in!(
  awakening_couples,
  fedit_awakening,
  awakening_save,
  Lissa,
  Vaike,
  Stahl,
  Owain
);
couples_in!(
  fates_couples,
  fedit_fates,
  fates_couple_save,
  Takumi,
  Oboro,
  Azura,
  Kiragi
);

/// Tests what more than one of the games has, but not all.
macro_rules! more_works_in {
  (
    $name:ident, $game:ident, $save:ident, $present:ident, $skill:ident,
    $weapon:ident
  ) => {
    mod $name {
      use $game::Save;

      /// Opens the save.
      fn open() -> Save {
        Save::from_container(&super::$save()).expect("save opens")
      }

      #[test]
      fn gold() {
        let mut save = open();
        save
          .edit(|draft| {
            draft.set_gold(5000);
            Ok(())
          })
          .expect("allowed");
        assert_eq!(save.gold(), 5000, "gold");
        let applied = save
          .edit_with_fixes(|draft| {
            draft.set_gold(u32::MAX);
            Ok(())
          })
          .expect("allowed with a fix");
        assert_eq!(applied.fixed[0].rule, $game::Rule::GoldLimit, "too much");
        assert_eq!(save.gold(), 999_999, "the most allowed");
      }

      #[test]
      fn skills() {
        let mut save = open();
        let id = save.find($game::Character::$present).expect("there is one");
        let skill = $game::Skill::$skill;
        let equipped = |save: &Save| {
          let unit = save.unit(id).expect("it is there");
          let slots = unit.equipped_skills();
          slots.map(|slot| slot.map(|skill| skill.to_string()))
        };
        let once = [Some(skill.to_string()), None, None, None, None];
        save
          .edit(|draft| draft.unit(id)?.equip_skills([skill]))
          .expect("it learned that");
        assert_eq!(equipped(&save), once, "only that");

        let twice = save
          .edit_with_fixes(|draft| draft.unit(id)?.equip_skills([skill; 2]))
          .expect("allowed with a fix");
        assert_eq!(twice.fixed[0].rule, $game::Rule::SkillOnce, "{twice:?}");
        assert_eq!(equipped(&save), once, "still only that");

        let too_many = save.edit(|draft| {
          let mut unit = draft.unit(id)?;
          unit.equip_skills([skill; 6])
        });
        assert!(too_many.is_err(), "there are five slots: {too_many:?}");
      }

      #[test]
      fn movement_from_boots() {
        let mut save = open();
        let id = save.find($game::Character::$present).expect("there is one");
        let boots = |save: &Save| save.unit(id).expect("it is there").boots();
        save
          .edit(|draft| {
            draft.unit(id)?.set_boots(2);
            Ok(())
          })
          .expect("one or two are fine");
        assert_eq!(boots(&save), 2, "extra movement");
        let change = $game::Edit::Unit(id, $game::UnitEdit::Boots(200));
        let applied = save
          .edit_with_fixes(|draft| draft.make(&change))
          .expect("allowed with a fix");
        assert_eq!(applied.fixed[0].rule, $game::Rule::BootsLimit, "too many");
        assert_eq!(applied.fixed.len(), 1, "{applied:?}");
        assert!(boots(&save) < 200, "the most allowed");
      }

      #[test]
      fn learning_and_forgetting() {
        let mut save = open();
        let id = save.find($game::Character::$present).expect("there is one");
        let skill = $game::Skill::$skill;
        let knows = |save: &Save| {
          let unit = save.unit(id).expect("it is there");
          let mut learned = unit.learned_skills().into_iter();
          learned.any(|own| own.to_string() == skill.to_string())
        };
        let forgotten = $game::UnitEdit::Forget(skill.into());
        let edit = $game::Edit::Unit(id, forgotten);
        save
          .edit(|draft| {
            draft.unit(id)?.equip_skills([skill])?;
            draft.make(&edit)
          })
          .expect("anyone can forget");
        assert!(!knows(&save), "it is forgotten");
        let unit = save.unit(id).expect("it is there");
        assert_eq!(unit.equipped_skills(), [None; 5], "nothing is equipped");

        let learned = $game::UnitEdit::Learn(skill.into());
        let edit = $game::Edit::Unit(id, learned);
        save
          .edit(|draft| draft.make(&edit))
          .expect("it can be learned");
        assert!(knows(&save), "it is learned again");
      }

      #[test]
      fn equipping() {
        let mut save = open();
        let id = save.find($game::Character::$present).expect("there is one");
        let equipped = |save: &Save| -> usize {
          let unit = save.unit(id).expect("it is there");
          let slots = 0..unit.inventory().len();
          slots.filter(|&slot| unit.is_slot_equipped(slot)).count()
        };
        save
          .edit(|draft| draft.unit(id)?.equip(None))
          .expect("nobody needs a weapon");
        assert_eq!(equipped(&save), 0, "nothing");
        let applied = save
          .edit(|draft| {
            let mut unit = draft.unit(id)?;
            let slot = unit.give($game::Item::$weapon)?;
            unit.make(&$game::UnitEdit::Equip(Some(slot)))
          })
          .expect("the class can use it");
        assert_eq!(applied.fixed, [], "nothing had to be fixed");
        assert_eq!(equipped(&save), 1, "only that");
        let empty = save.edit(|draft| draft.unit(id)?.equip(Some(9)));
        assert!(empty.is_err(), "there are five slots: {empty:?}");
      }

      #[test]
      fn items() {
        let mut save = open();
        let id = save.find($game::Character::$present).expect("there is one");
        let item = $game::Item::SilverSword;
        let count = |save: &Save| {
          let unit = save.unit(id).expect("it is there");
          let items = unit.inventory();
          let held = items.iter().flatten().map(|held| held.item());
          held.filter(|held| *held == item.into()).count()
        };
        let before = count(&save);
        save
          .edit(|draft| {
            let slot: usize = draft.unit(id)?.give(item)?;
            let held = draft.unit(id)?.inventory()[slot];
            assert_eq!(held, Some($game::HeldItem::from(item)), "a new one");
            Ok(())
          })
          .expect("there is room");
        assert_eq!(count(&save), before + 1, "one more");

        let mut slot = 0;
        save
          .edit(|draft| {
            let mut unit = draft.unit(id)?;
            let slots = unit.inventory();
            let place = slots.iter().position(|held| {
              held.is_some_and(|held| held.item() == item.into())
            });
            slot = place.expect("it was given one");
            let taken: $game::HeldItem = unit.take(slot)?;
            draft.convoy().add(taken)?;
            Ok(())
          })
          .expect("it can be stored");
        assert_eq!(count(&save), before, "as many as at first");

        let missing = save.edit(|draft| draft.unit(id)?.take(9).map(drop));
        assert!(missing.is_err(), "there are five slots: {missing:?}");
        let too_many = save.edit(|draft| {
          let mut unit = draft.unit(id)?;
          (0..6).try_for_each(|_| unit.give(item).map(drop))
        });
        assert!(too_many.is_err(), "there are five slots: {too_many:?}");
      }
    }
  };
}

more_works_in!(
  awakening_more,
  fedit_awakening,
  awakening_save,
  Stahl,
  Discipline,
  IronLance
);
more_works_in!(
  fates_more,
  fedit_fates,
  fates_save,
  Takumi,
  HpPlus5,
  IronKatana
);

/// Tests changing the class to `$class`, and to `$enemy_class`, which only
/// enemies have.
macro_rules! reclasses_in {
  (
    $name:ident, $game:ident, $save:ident, $present:ident, $class:ident,
    $enemy_class:ident
  ) => {
    #[test]
    fn $name() {
      use $game::Save;
      let mut save = Save::from_container(&$save()).expect("save opens");
      let id = save.find($game::Character::$present).expect("there is one");
      let class = $game::Class::$class;
      let change = |class| {
        let change = $game::UnitEdit::Class(class);
        $game::Edit::Unit(id, change)
      };
      // A weapon that the new class can't use has to be unequipped.
      let applied = save
        .edit_with_fixes(|draft| draft.make(&change(class)))
        .expect("allowed with fixes");
      let mut rules = applied.fixed.iter().map(|problem| problem.rule);
      let is_refused = rules.any(|rule| rule == $game::Rule::ClassAllowed);
      assert!(!is_refused, "the class was fine: {applied:?}");
      let unit = save.unit(id).expect("it is there");
      assert_eq!(unit.class(), class.into(), "the new one");
      let hp: u8 = unit.current_hp();
      assert!(hp > 0, "it is alive");

      let enemy = $game::Class::$enemy_class;
      assert!(enemy.is_enemy_only() && !class.is_enemy_only(), "which is");
      let refused = save.edit(|draft| draft.make(&change(enemy)));
      let Err($game::Error::Rejected(rejected)) = refused else {
        panic!("it isn't for players: {refused:?}");
      };
      let mut rules = rejected.blocking().map(|problem| problem.rule);
      let is_broken = rules.any(|rule| rule == $game::Rule::ClassAllowed);
      assert!(is_broken, "{rejected}");
    }
  };
}

reclasses_in!(
  awakening_classes,
  fedit_awakening,
  awakening_save,
  Stahl,
  Archer,
  Soldier
);
reclasses_in!(
  fates_classes,
  fedit_fates,
  fates_save,
  Takumi,
  ArcherMale,
  Faceless
);
reclasses_in!(
  echoes_classes,
  fedit_echoes,
  echoes_friends_save,
  Mae,
  PriestessFemale,
  Balrog
);

/// Tests changing the avatar.
macro_rules! avatars_in {
  ($name:ident, $game:ident, $save:ident) => {
    #[test]
    fn $name() {
      use $game::Edit;
      use $game::Save;
      let mut save = Save::from_container(&$save()).expect("save opens");
      let old = save.avatar().expect("the avatar is there");
      let mut new = old.clone();
      new.name = "Twelve chars".to_string();
      (new.build, new.face, new.hair, new.voice) = (1, 4, 4, 2);
      new.hair_color = $game::avatar::Rgb::new(1, 2, 3);
      (new.birthday_month, new.birthday_day) = (2, 29);
      save
        .edit(|draft| draft.set_avatar(&new))
        .expect("the game has all of these");
      assert_eq!(save.avatar().ok(), Some(new.clone()), "it reads back");
      assert_eq!(save.preview().avatar_name(), new.name, "in the header");
      save
        .edit(|draft| draft.make(&Edit::Avatar(old.clone())))
        .expect("a value works too");
      let container = save.container().expect("save builds");
      assert!(container == $save(), "nothing else had changed");

      let changes: [fn(&mut $game::AvatarCustomization); 5] = [
        |new| new.name = "Thirteen char".to_string(),
        |new| new.name = String::new(),
        |new| new.build = 7,
        |new| new.face = 7,
        |new| (new.birthday_month, new.birthday_day) = (2, 30),
      ];
      for change in changes {
        let mut wrong = old.clone();
        change(&mut wrong);
        let refused = save.edit(|draft| draft.set_avatar(&wrong));
        assert!(refused.is_err(), "it isn't possible: {wrong:?}");
      }
    }
  };
}

avatars_in!(awakening_avatar, fedit_awakening, awakening_save);
avatars_in!(fates_avatar, fedit_fates, fates_avatar_save);

/// Tests giving a unit something that anyone can hold, and taking it again.
macro_rules! gives_in {
  ($name:ident, $game:ident, $save:ident, $present:ident, $item:ident) => {
    #[test]
    fn $name() {
      use $game::Edit;
      use $game::HeldItem;
      use $game::Save;
      use $game::UnitEdit;
      let mut save = Save::from_container(&$save()).expect("save opens");
      let id = save.find($game::Character::$present).expect("there is one");
      let item = $game::Item::$item;
      let mut slot: usize = 0;
      save
        .edit(|draft| {
          slot = draft.unit(id)?.give(item)?;
          Ok(())
        })
        .expect("there is room");
      let held = save.unit(id).expect("it is there").inventory()[slot];
      assert_eq!(held, Some(HeldItem::from(item)), "a new one");

      let take = Edit::Unit(id, UnitEdit::Take { slot });
      save.edit(|draft| draft.make(&take)).expect("it can go");
      let container = save.container().expect("save builds");
      assert!(container == $save(), "as before");
      let give = Edit::Unit(id, UnitEdit::Give(item.into()));
      save
        .edit(|draft| {
          draft.make(&give)?;
          let taken: HeldItem = draft.unit(id)?.take(slot)?;
          assert_eq!(taken, item.into(), "what it was given");
          Ok(())
        })
        .expect("nothing changed");

      let missing = save.edit(|draft| draft.unit(id)?.take(9).map(drop));
      assert!(missing.is_err(), "there is no such slot: {missing:?}");
      let too_many = save.edit(|draft| {
        let mut unit = draft.unit(id)?;
        (0..6).try_for_each(|_| unit.give(item).map(drop))
      });
      assert!(too_many.is_err(), "there are fewer slots: {too_many:?}");
    }
  };
}

gives_in!(
  awakening_gives,
  fedit_awakening,
  awakening_save,
  Stahl,
  Vulnerary
);
gives_in!(fates_gives, fedit_fates, fates_save, Takumi, Vulnerary);
gives_in!(echoes_gives, fedit_echoes, echoes_save, Alm, Soup);
