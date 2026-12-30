//! Tests for supports, marriages, rank A+ and paralogues.
//!
//! The places of the supports are spelled out here, so a mistake in the crate's
//! table of partners makes a test fail.

use fedit_compress;
use fedit_fates::Character;
use fedit_fates::Class;
use fedit_fates::Edit;
use fedit_fates::Error;
use fedit_fates::ParalogueNeed;
use fedit_fates::ParalogueState;
use fedit_fates::Rule;
use fedit_fates::Save;
use fedit_fates::Support;
use fedit_fates::SupportRank;
use fedit_fates::UnitEdit;
use fedit_fates::UnitId;

mod synthetic;

/// Number of the Revelation chapter that has to be won before paralogues open.
const REVELATION_7: u8 = 55;

/// Builds a unit that supports as many characters as `len`, with points in some
/// of the places.
fn unit(
  character: Character,
  class: Class,
  len: usize,
  points: &[(usize, u8)],
) -> synthetic::Unit {
  let mut supports = vec![0; len];
  for &(place, points) in points {
    supports[place] = points;
  }
  synthetic::Unit {
    character: character.id().0,
    class: class.id().0,
    supports,
    ..Default::default()
  }
}

/// Builds a save with these units in the camp:
///
/// 0. Takumi, who is married to Oboro and has rank B with Hinata.
/// 1. Oboro, who has one point less with Hinata than rank C takes.
/// 2. Hinata, who has rank A with Subaki and rank A+ too.
/// 3. Subaki, who has rank A+ with nobody.
/// 4. Kiragi, the child of Takumi and Oboro.
/// 5. Azura, who isn't married.
/// 6. Corrin, a woman, who has rank A with Azura.
/// 7. Another player's Corrin, who has no supports.
/// 8. Shigure, who comes from another save.
///
/// The paralogues of Kiragi and Subaki's child are there, and Shigure's.
fn sample() -> synthetic::Save {
  let mut hinata = unit(
    Character::Hinata,
    Class::SamuraiMale,
    19,
    &[(2, 10), (4, 14), (13, 3)],
  );
  hinata.a_plus = Character::Subaki.id().0;
  let mut kiragi = unit(Character::Kiragi, Class::ArcherMale, 15, &[(2, 7)]);
  kiragi.ending = synthetic::Ending::Child {
    father: Character::Takumi.id().0,
    mother: Character::Oboro.id().0,
  };
  let corrin = synthetic::Unit {
    ending: synthetic::Ending::Avatar { name: "Tester" },
    ..unit(
      Character::CorrinFemale,
      Class::NohrPrincess,
      67,
      &[(28, 12)],
    )
  };
  let guest = synthetic::Unit {
    supports: vec![],
    ending: synthetic::Ending::Avatar { name: "Guest" },
    ..corrin.clone()
  };
  let mut shigure = unit(Character::Shigure, Class::SkyKnightMale, 0, &[]);
  shigure.ending = synthetic::Ending::Child {
    father: 251,
    mother: Character::Azura.id().0,
  };
  let camp = vec![
    unit(
      Character::Takumi,
      Class::ArcherMale,
      19,
      &[(3, 10), (13, 18)],
    ),
    unit(
      Character::Oboro,
      Class::SpearFighterFemale,
      19,
      &[(3, 18), (6, 3)],
    ),
    hinata,
    unit(Character::Subaki, Class::SkyKnightMale, 19, &[(4, 14)]),
    kiragi,
    unit(Character::Azura, Class::Songstress, 24, &[(1, 12)]),
    corrin,
    guest,
    shigure,
  ];
  synthetic::Save {
    route: 2,
    cleared: vec![(REVELATION_7, 9), (84, 11)],
    // Chapter 77 is the first paralogue. Kana, Shigure, Kiragi, and Caeldori
    // join in the others.
    places: vec![(55, 2), (77, 1), (78, 0), (79, 0), (84, 2), (89, 0)],
    groups: vec![(3, camp)],
    ..Default::default()
  }
}

/// Opens a save.
fn open(save: &synthetic::Save) -> Save {
  Save::from_container(&save.container()).expect("synthetic save opens")
}

/// Lists how the payloads of two saves differ, as the old and the new byte.
fn changes(before: &Save, after: &Save) -> Vec<(u8, u8)> {
  let payload = |save: &Save| {
    let container: fedit_compress::Container =
      save.container().expect("save builds");
    container.payload
  };
  let (before, after) = (payload(before), payload(after));
  assert_eq!(before.len(), after.len(), "nothing moves");
  let pairs = before.into_iter().zip(after);
  pairs.filter(|(old, new)| old != new).collect()
}

/// Makes an edit that is allowed, and returns the save, what changed in the
/// file, and the rules it was warned about.
fn accepted(edit: &Edit) -> (Save, Vec<(u8, u8)>, Vec<Rule>) {
  let before = open(&sample());
  let mut save = before.clone();
  let applied = save.edit(|draft| draft.make(edit));
  let applied = applied.unwrap_or_else(|err| panic!("{edit:?}: {err}"));
  let again = Save::from_bytes(&save.to_bytes().expect("save packs"));
  let again = again.expect("it opens");
  assert_eq!(changes(&save, &again), [], "it is stored as it is");
  let warnings = applied.warnings.iter().map(|problem| problem.rule);
  let changed = changes(&before, &save);
  (save, changed, warnings.collect())
}

/// Tries an edit that breaks rules, and returns them with the fixes offered.
fn refused(save: &Save, edit: &Edit) -> Vec<(Rule, Vec<Edit>)> {
  let mut changed = save.clone();
  let result = changed.edit(|draft| draft.make(edit));
  let Err(Error::Rejected(rejected)) = result else {
    panic!("{edit:?} should break a rule: {result:?}");
  };
  assert!(changed == *save, "a refused edit changes nothing");
  let problems = rejected.blocking().map(|problem| {
    let fixes = problem.fixes.iter().map(|fix| fix.edit.clone());
    (problem.rule, fixes.collect())
  });
  problems.collect()
}

/// Tries an edit that has no place in the save, and returns why.
fn impossible(edit: &Edit) -> String {
  let before = open(&sample());
  let mut save = before.clone();
  let result = save.edit(|draft| draft.make(edit));
  assert!(save == before, "a refused edit changes nothing");
  match result {
    Err(Error::Rejected(rejected)) => panic!("{edit:?}: {rejected}"),
    Err(err) => err.to_string(),
    Ok(_) => panic!("{edit:?} is impossible"),
  }
}

/// Returns an edit of the support between two characters.
const fn support(a: Character, b: Character, rank: SupportRank) -> Edit {
  Edit::Support { a, b, rank }
}

#[test]
fn reading_supports() {
  use Character as C;
  let save = open(&sample());
  assert_eq!(save.problems(), [], "the sample follows every rule");
  let takumis = save.supports_of(C::Takumi);
  let with = |partner, rank| Support {
    character: C::Takumi,
    partner,
    rank,
    is_a_plus: false,
  };
  let expected = [
    with(C::Hinata, SupportRank::B),
    with(C::Oboro, SupportRank::S),
  ];
  assert_eq!(takumis, expected, "in the order of the record");
  let hinatas = save.supports_of(C::Hinata);
  let best: Vec<_> = hinatas
    .iter()
    .filter(|support| support.is_a_plus)
    .map(|support| (support.partner, support.rank))
    .collect();
  assert_eq!(best, [(C::Subaki, SupportRank::A)], "rank A+ needs rank A");
  let subakis = save.supports_of(C::Subaki);
  assert_eq!(subakis.len(), 1, "{subakis:?}");
  assert!(!subakis[0].is_a_plus, "it doesn't go both ways");

  for (a, b, rank) in [
    (C::Oboro, C::Takumi, SupportRank::S),
    (C::Oboro, C::Hinata, SupportRank::None),
    (C::CorrinFemale, C::Azura, SupportRank::A),
    // Only one of the two is there.
    (C::Takumi, C::Hinoka, SupportRank::None),
    (C::Hinoka, C::Takumi, SupportRank::None),
  ] {
    assert_eq!(save.support(a, b).expect("known"), rank, "{a} and {b}");
  }
  let nobody = save.support(C::Hinoka, C::Sakura);
  assert!(matches!(nobody, Err(Error::NotInSave { .. })), "{nobody:?}");

  assert_eq!(save.spouse_of(C::Oboro), Some(C::Takumi), "married");
  assert_eq!(save.spouse_of(C::Hinata), None, "not married");
  let parents = save.recorded_parents(C::Kiragi);
  let expected = [C::Takumi.id(), C::Oboro.id()];
  assert_eq!(parents, Some(expected), "father and mother");
  assert_eq!(save.recorded_parents(C::Takumi), None, "not a child");
  assert_eq!(save.recorded_parents(C::Shigure), None, "from elsewhere");
}

#[test]
fn what_a_pair_can_reach() {
  use Character as C;
  for (a, b, rank) in [
    (C::Takumi, C::Oboro, SupportRank::S),
    (C::Takumi, C::Hinata, SupportRank::A),
    (C::Takumi, C::Hinoka, SupportRank::A),
    (C::CorrinMale, C::Niles, SupportRank::S),
    (C::Takumi, C::Xander, SupportRank::None),
    // They support each other, but no save tells where.
    (C::Shiro, C::Siegbert, SupportRank::None),
  ] {
    assert_eq!(a.highest_support_with(b), rank, "{a} and {b}");
    assert_eq!(b.highest_support_with(a), rank, "{b} and {a}");
  }
}

#[test]
fn a_support_changes_both_records_and_nothing_else() {
  use Character as C;
  let raise = support(C::Oboro, C::Hinata, SupportRank::A);
  let (save, changed, warnings) = accepted(&raise);
  assert_eq!(changed, [(3, 13), (3, 13)], "they are a fast couple");
  assert_eq!(warnings, [], "nothing to say");
  let rank = save.support(C::Hinata, C::Oboro).expect("known");
  assert_eq!(rank, SupportRank::A);

  let end = support(C::Hinata, C::Takumi, SupportRank::None);
  assert_eq!(accepted(&end).1, [(10, 0), (10, 0)], "no points are left");
  let keep = support(C::Hinata, C::Oboro, SupportRank::None);
  assert_eq!(accepted(&keep).1, [], "points towards C stay");
}

#[test]
fn points_that_differ_are_made_the_same() {
  use Character as C;
  let mut sample = sample();
  sample.groups[0].1[2].supports[2] = 12;
  let mut save = open(&sample);
  let problems = save.problems();
  assert_eq!(problems.len(), 1, "{problems:?}");
  assert_eq!(problems[0].rule, Rule::SupportMatches);
  assert_eq!(problems[0].subject, "Hinata and Takumi");
  assert_eq!(problems[0].detail, "have 12 and 10 support points");
  save
    .edit(|draft| draft.set_support(C::Takumi, C::Hinata, SupportRank::B))
    .expect("the problem was there before");
  assert_eq!(save.problems(), [], "both have the higher number");
}

#[test]
fn supports_that_have_no_place() {
  use Character as C;
  for (a, b, rank, reason) in [
    (
      C::Takumi,
      C::Xander,
      SupportRank::C,
      "can't support each other",
    ),
    (
      C::Takumi,
      C::Takumi,
      SupportRank::C,
      "can't support each other",
    ),
    (C::Takumi, C::Hinata, SupportRank::S, "can't marry"),
    (
      C::Takumi,
      C::Hinoka,
      SupportRank::C,
      "Hinoka is not in this save",
    ),
    (C::Kiragi, C::Hisame, SupportRank::C, "doesn't know where"),
    (
      C::Shigure,
      C::Sophie,
      SupportRank::C,
      "Shigure has no supports",
    ),
  ] {
    let message = impossible(&support(a, b, rank));
    assert!(message.contains(reason), "{a} and {b}: {message}");
  }
}

#[test]
fn nobody_marries_twice() {
  use Character as C;
  let save = open(&sample());
  let again = support(C::Takumi, C::Azura, SupportRank::S);
  assert_eq!(refused(&save, &again), [(Rule::OneSpouse, vec![])]);

  // Whoever the first spouse is, there is only one.
  let mut sample = sample();
  sample.groups[0].1[6].supports[58] = 20;
  let save = open(&sample);
  let marry = support(C::CorrinFemale, C::Subaki, SupportRank::S);
  assert_eq!(refused(&save, &marry), [(Rule::OneSpouse, vec![])]);
}

#[test]
fn the_parents_of_a_child_stay_married() {
  use Character as C;
  let save = open(&sample());
  let part = support(C::Takumi, C::Oboro, SupportRank::A);
  assert_eq!(refused(&save, &part), [(Rule::ParentsMarried, vec![])]);
}

#[test]
fn family_members_have_no_usual_support() {
  use Character as C;
  let mut sample = sample();
  let mut sophie = unit(C::Sophie, Class::CavalierFemale, 16, &[]);
  sophie.ending = synthetic::Ending::Child {
    father: C::Silas.id().0,
    mother: C::CorrinFemale.id().0,
  };
  let mut kana = unit(C::KanaMale, Class::NohrPrince, 13, &[]);
  kana.ending = sophie.ending;
  let silas = unit(C::Silas, Class::CavalierMale, 24, &[(1, 20)]);
  let camp = &mut sample.groups[0].1;
  camp[6].supports[9] = 20;
  camp.extend([sophie, kana, silas]);
  let opened = open(&sample);
  let left_locked = opened.problems().into_iter().map(|p| p.rule);
  let left_locked: Vec<Rule> = left_locked.collect();
  assert_eq!(left_locked, [Rule::ParalogueOpen], "Kana's is locked");
  for (a, b) in [(C::Sophie, C::CorrinFemale), (C::Sophie, C::KanaMale)] {
    let edit = support(a, b, SupportRank::C);
    let broken = refused(&opened, &edit);
    assert_eq!(broken, [(Rule::SupportFamily, vec![])], "{a} and {b}");
  }

  // One that was there before can be removed.
  let camp = &mut sample.groups[0].1;
  camp[9].supports[8] = 5;
  camp[10].supports[7] = 5;
  let mut save = open(&sample);
  let problems = save.problems();
  let problem = problems.iter().find(|p| p.rule == Rule::SupportFamily);
  let fix = &problem.expect("they are siblings").fixes[0].edit;
  save.edit(|draft| draft.make(fix)).expect("allowed");
  let rules = save.problems().into_iter().map(|p| p.rule);
  assert_eq!(rules.collect::<Vec<_>>(), left_locked, "it is solved");
}

#[test]
fn rank_a_plus() {
  use Character as C;
  let save = open(&sample());
  let of = |index, friend| {
    Edit::Unit(UnitId::camp(index), UnitEdit::APlusPartner(friend))
  };
  let hinata = save.unit(UnitId::camp(2)).expect("Hinata");
  assert_eq!(hinata.a_plus_partner(), Some(C::Subaki.id()));

  let (_, changed, _) = accepted(&of(3, Some(C::Hinata)));
  let [hinatas, ..] = C::Hinata.id().0.to_le_bytes();
  assert_eq!(changed, [(0, hinatas)], "only Subaki's record changes");
  let (_, changed, _) = accepted(&of(2, None));
  let [subakis, ..] = C::Subaki.id().0.to_le_bytes();
  assert_eq!(changed, [(subakis, 0)], "only Hinata's record changes");

  // Takumi only has rank B with Hinata.
  let too_early = of(0, Some(C::Hinata));
  let raise = support(C::Takumi, C::Hinata, SupportRank::A);
  let broken = refused(&save, &too_early);
  assert_eq!(broken, [(Rule::APlusPartner, vec![raise])]);
  let mut fixed = save.clone();
  let applied = fixed.edit_with_fixes(|draft| draft.make(&too_early));
  assert_eq!(applied.expect("it can be fixed").fixed.len(), 1);
  let takumi = fixed.unit(UnitId::camp(0)).expect("Takumi");
  assert_eq!(takumi.a_plus_partner(), Some(C::Hinata.id()), "kept");
  let rank = fixed.support(C::Takumi, C::Hinata).expect("known");
  assert_eq!(rank, SupportRank::A, "raised");

  let lower = support(C::Hinata, C::Subaki, SupportRank::C);
  let broken = refused(&save, &lower);
  assert_eq!(broken, [(Rule::APlusPartner, vec![of(2, None)])]);

  for (index, friend, reason) in [
    (0, C::Oboro, "Takumi and Oboro can't reach rank A+"),
    (5, C::CorrinFemale, "can't reach rank A+"),
    (6, C::Azura, "can't reach rank A+"),
    (0, C::Xander, "can't support each other"),
    (4, C::Hisame, "doesn't know where"),
    (7, C::Azura, "Guest has no supports"),
  ] {
    let message = impossible(&of(index, Some(friend)));
    assert!(message.contains(reason), "{index} and {friend}: {message}");
  }
}

#[test]
fn reading_paralogues() {
  use ParalogueState as State;
  let save = open(&sample());
  let paralogues: Vec<_> = save.paralogues().collect();
  let expected = [
    (1, State::Unlocked),
    (2, State::Locked),
    (3, State::Locked),
    (8, State::Completed),
    (13, State::Locked),
  ];
  assert_eq!(paralogues, expected, "those of this story");
  assert_eq!(save.paralogue(8).expect("it exists"), State::Completed);
  let missing = save.paralogue(15);
  assert!(
    matches!(missing, Err(Error::NoSuchParalogue { number: 15 })),
    "{missing:?}"
  );
  let child = |number| save.paralogue_child(number);
  assert_eq!(child(1), None, "nobody's child");
  assert_eq!(child(2), Some(Character::KanaMale), "Corrin is a woman");
  assert_eq!(child(13), Some(Character::Caeldori), "Subaki's child");
  let need = |number| save.paralogue_need(number);
  assert_eq!(need(1), ParalogueNeed::Nothing, "chapter 7 is done");
  assert_eq!(need(8), ParalogueNeed::Nothing, "Takumi is married");
  let missing = "Subaki isn't married".to_string();
  assert_eq!(need(13), ParalogueNeed::Missing(missing));

  let mut early = sample();
  early.cleared.clear();
  let missing = "chapter 7 isn't done".to_string();
  let need = open(&early).paralogue_need(8);
  assert_eq!(need, ParalogueNeed::Missing(missing));
}

#[test]
fn a_marriage_opens_a_paralogue() {
  use Character as C;
  let marry = support(C::Azura, C::Subaki, SupportRank::S);
  let (save, changed, warnings) = accepted(&marry);
  assert_eq!(changed, [(0, 20), (0, 20)], "nothing else is changed");
  let locked = [Rule::ParalogueOpen, Rule::ParalogueOpen];
  assert_eq!(warnings, locked, "Shigure's and Caeldori's");

  let mut fixed = open(&sample());
  let applied = fixed.edit_with_fixes(|draft| draft.make(&marry));
  assert_eq!(applied.expect("allowed").fixed.len(), 2, "both unlocked");
  assert_eq!(changes(&save, &fixed), [(0, 1), (0, 1)], "their states");
  assert_eq!(fixed.problems(), [], "no problems are left");

  // Ending the marriage takes back what it opened.
  let end = support(C::Azura, C::Subaki, SupportRank::A);
  let lock = |number| Edit::Paralogue {
    number,
    state: ParalogueState::Locked,
  };
  let file = fixed.to_bytes().expect("save packs");
  let mut opened = Save::from_bytes(&file).expect("save opens");
  let broken = refused(&opened, &end);
  let expected = [
    (Rule::ParalogueReached, vec![lock(3)]),
    (Rule::ParalogueReached, vec![lock(13)]),
  ];
  assert_eq!(broken, expected, "nobody could join in them");
  opened
    .edit_with_fixes(|draft| draft.make(&end))
    .expect("it can be fixed");
  assert_eq!(opened.problems(), [], "no problems are left");
}

#[test]
fn changing_paralogues() {
  use ParalogueState as State;
  let save = open(&sample());
  let set = |number, state| Edit::Paralogue { number, state };
  let too_early = refused(&save, &set(13, State::Unlocked));
  assert_eq!(too_early, [(Rule::ParalogueReached, vec![])]);
  for edit in [
    set(1, State::Completed),
    set(8, State::Unlocked),
    set(8, State::Locked),
  ] {
    let broken = refused(&save, &edit);
    assert_eq!(broken, [(Rule::ParalogueCompleted, vec![])], "{edit:?}");
  }
  let (locked, changed, warnings) = accepted(&set(1, State::Locked));
  assert_eq!(changed, [(1, 0)], "only its state");
  assert_eq!(warnings, [Rule::ParalogueOpen], "the story has reached it");
  assert_eq!(locked.paralogue(1).expect("it exists"), State::Locked);
  let message = impossible(&set(15, State::Unlocked));
  assert_eq!(message, "there is no paralogue 15 in this story");
}

#[test]
fn a_map_with_an_unknown_state_is_refused() {
  let mut sample = sample();
  sample.places[0].1 = 3;
  let result = Save::from_container(&sample.container());
  let Err(Error::UnknownValue { field, value: 3 }) = result else {
    panic!("the state has no meaning: {result:?}");
  };
  assert_eq!(field, "chapter state", "which field it is");
}
