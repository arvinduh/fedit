//! Integration tests for supports.

mod synthetic;

use fedit_echoes::Character;
use fedit_echoes::Edit;
use fedit_echoes::Error;
use fedit_echoes::Rule;
use fedit_echoes::Save;
use fedit_echoes::Support;
use fedit_echoes::SupportRank;

/// ID of the support between Celica and Mae.
const CELICA_MAE: u64 = 0x77C9_522B_3AED_F86D;

/// ID of the support between Mae and Boey.
const MAE_BOEY: u64 = 0x53F9_AC18_F8BC_E896;

/// ID of the support between Celica and Conrad.
const CELICA_CONRAD: u64 = 0x3032_8230_E019_C764;

/// ID of the support between Fernand and Clair.
const FERNAND_CLAIR: u64 = 0xAF9D_1FEC_E908_597C;

/// ID that no known pair has, such as one from a mod.
const UNKNOWN: u64 = 0x0102_0304_0506_0708;

/// Builds a save in act 3 with Celica, Mae, Boey and Clair.
fn sample() -> synthetic::Save {
  use Character as C;
  let army = [C::Celica, C::Mae, C::Boey, C::Clair];
  let army = army.map(|character| synthetic::Unit {
    character: character.id().0,
    ..Default::default()
  });
  synthetic::Save {
    act: 3,
    groups: vec![(3, army.to_vec())],
    supports: vec![
      (CELICA_MAE, [1, 29, 28, 45]),
      (MAE_BOEY, [2, 50, 50, 90]),
      (CELICA_CONRAD, [0, 0, 0, 10]),
      (UNKNOWN, [1, 2, 3, 4]),
      (FERNAND_CLAIR, [0, 0, 0, 15]),
    ],
    ..Default::default()
  }
}

/// Opens a save.
fn open(save: &synthetic::Save) -> Save {
  Save::from_container(&save.container()).expect("synthetic save opens")
}

/// Returns an edit that sets a support.
const fn support(a: Character, b: Character, rank: SupportRank) -> Edit {
  Edit::Support { a, b, rank }
}

/// Makes an edit to the sample, and returns the ranks and points in the saved
/// block afterwards, for the first three pairs.
fn accepted(edit: &Edit) -> [[u8; 4]; 3] {
  let mut save = open(&sample());
  let applied = save.edit(|draft| draft.make(edit)).expect("allowed");
  assert_eq!(applied.warnings, [], "nothing to say");
  let before = sample().container().payload;
  let after = save.container().expect("save builds").payload;
  assert_eq!(before.len(), after.len(), "nothing was resized");
  let block = sample().blocks()[5].len();
  let start = before.len() - block;
  assert_eq!(before[..start], after[..start], "only supports changed");
  let records = after[start + 8..].as_chunks::<16>().0;
  let untouched = before[start + 8..].as_chunks::<16>().0;
  for (record, old) in records.iter().zip(untouched) {
    assert_eq!(record[..12], old[..12], "the pairs stay where they are");
  }
  [0, 1, 2].map(|at| *records[at].last_chunk().expect("16 bytes"))
}

/// Returns the rules that a refused edit to the sample breaks.
fn broken_rules(edits: &[Edit]) -> Vec<Rule> {
  let mut save = open(&sample());
  match save.edit(|draft| draft.make_all(edits)) {
    Err(Error::Rejected(rejected)) => {
      assert!(save == open(&sample()), "a refused edit changes nothing");
      rejected.blocking().map(|problem| problem.rule).collect()
    }
    other => panic!("{edits:?} should break a rule: {other:?}"),
  }
}

#[test]
fn reads_supports() {
  use Character as C;
  let save = open(&sample());
  assert_eq!(save.problems(), [], "the sample follows every rule");
  let rank = |a, b| save.support(a, b).expect("known");
  assert_eq!(rank(C::Celica, C::Mae), SupportRank::C);
  assert_eq!(rank(C::Mae, C::Celica), SupportRank::C, "in either order");
  assert_eq!(rank(C::Conrad, C::Celica), SupportRank::None);
  let of_mae = |partner, rank| Support {
    character: C::Mae,
    partner,
    rank,
  };
  assert_eq!(
    save.supports_of(C::Mae),
    [
      of_mae(C::Celica, SupportRank::C),
      of_mae(C::Boey, SupportRank::B)
    ]
  );
  assert_eq!(save.supports_of(C::Conrad), [], "no rank yet");
}

#[test]
fn a_new_rank_starts_at_its_first_point() {
  use Character as C;
  let [old_celica_mae, old_mae_boey, old_celica_conrad] =
    [[1, 29, 28, 45], [2, 50, 50, 90], [0, 0, 0, 10]];
  for (rank, expected) in [
    (SupportRank::None, [0, 0, 0, 20]),
    (SupportRank::C, old_celica_mae),
    (SupportRank::B, [2, 45, 45, 90]),
    (SupportRank::A, [3, 90, 90, 99]),
  ] {
    let changed = accepted(&support(C::Mae, C::Celica, rank));
    assert_eq!(changed, [expected, old_mae_boey, old_celica_conrad]);
  }
}

#[test]
fn some_supports_have_no_place() {
  use Character as C;
  let mut save = open(&sample());
  let mut refuse = |a, b, rank| {
    let refused = save.edit(|draft| draft.set_support(a, b, rank));
    refused.expect_err("there is no place for it")
  };
  let c = SupportRank::C;
  assert!(matches!(
    refuse(C::Alm, C::Celica, c),
    Error::CannotSupport { .. }
  ));
  assert!(matches!(
    refuse(C::Mae, C::Mae, c),
    Error::CannotSupport { .. }
  ));
  let s = SupportRank::S;
  assert!(matches!(
    refuse(C::Celica, C::Mae, s),
    Error::CannotMarry { .. }
  ));
  // This is from downloadable content, which the sample doesn't have.
  assert!(matches!(
    refuse(C::Emma, C::Randal, c),
    Error::NoSupportRecord { .. }
  ));
}

#[test]
fn ranks_wait_for_the_story_and_for_both_characters() {
  use Character as C;
  let a = SupportRank::A;
  let too_early = [support(C::Mae, C::Boey, a)];
  assert_eq!(broken_rules(&too_early), [Rule::SupportReached], "act 4");
  let save = open(&sample());
  let now = |a, b| save.highest_support_now(a, b).expect("they can have one");
  assert_eq!(now(C::Mae, C::Boey), SupportRank::B, "until act 4");
  assert_eq!(now(C::Mae, C::Celica), SupportRank::A, "from act 3");
  assert_eq!(now(C::Clair, C::Fernand), SupportRank::A, "in any act");
  assert!(save.highest_support_now(C::Mae, C::Clair).is_err());
  let not_there = [support(C::Celica, C::Conrad, a)];
  assert_eq!(broken_rules(&not_there), [Rule::SupportJoined], "no Conrad");
  // Fernand is only in downloadable maps.
  accepted(&support(C::Clair, C::Fernand, a));

  // Who has fallen keeps their ranks, which can still be lowered.
  let mut fallen = sample();
  fallen.supports[2].1 = [2, 30, 30, 45];
  let mut save = open(&fallen);
  assert_eq!(save.problems(), [], "nothing is wrong");
  let c = SupportRank::C;
  save
    .edit(|draft| draft.set_support(C::Celica, C::Conrad, c))
    .expect("they only grow apart");
}

#[test]
fn points_that_do_not_go_with_the_rank_are_repaired() {
  use Character as C;
  for odd in [
    [1, 45, 45, 45],
    [1, 19, 19, 45],
    [1, 30, 31, 45],
    [1, 30, 30, 90],
  ] {
    let mut save = sample();
    save.supports[0].1 = odd;
    let mut save = open(&save);
    let problems = save.problems();
    let [problem] = &problems[..] else {
      panic!("{odd:?} is one problem: {problems:?}");
    };
    assert_eq!(problem.rule, Rule::SupportPoints, "{odd:?}");
    let fix = problem.fixes.first().expect("it can be fixed").edit;
    assert_eq!(fix, support(C::Celica, C::Mae, SupportRank::C));
    save
      .edit(|draft| draft.make(&fix))
      .expect("the fix is fine");
    assert_eq!(save.problems(), [], "{odd:?} was repaired");
  }
}
