//! The rules about supports, marriages, children and paralogues.

use fedit_save::SupportRank;

use crate::character::Character;
use crate::character::CharacterId;
use crate::check::Problem;
use crate::check::Rule;
use crate::edit::Edit;
use crate::edit::UnitEdit;
use crate::error;
use crate::paralogue::PARALOGUE_COUNT;
use crate::paralogue::ParalogueNeed;
use crate::paralogue::ParalogueState;
use crate::roster::UnitId;
use crate::save::Save;
use crate::support;
use crate::unit::Unit;

/// Finds everything wrong with who supports whom, and what follows from it.
pub(super) fn find(save: &Save) -> Vec<Problem> {
  let mut problems = Vec::new();
  let units = save.supporters();
  for (index, &(character, id, unit)) in units.iter().enumerate() {
    problems.extend(spouses(save, character));
    problems.extend(a_plus(save, character, id, unit));
    problems.extend(family(save, character, unit));
    problems.extend(parents(save, character));
    for &(other, _, other_unit) in &units[index + 1..] {
      problems.extend(matching((character, unit), (other, other_unit)));
      problems.extend(siblings(save, (character, unit), (other, other_unit)));
    }
  }
  problems.extend((1..=PARALOGUE_COUNT).filter_map(|n| paralogue(save, n)));
  problems
}

/// Names a pair of characters.
fn pair(a: Character, b: Character) -> String {
  format!("{a} and {b}")
}

/// Checks that both units of a pair store the same points.
fn matching(
  (a, in_a): (Character, &Unit),
  (b, in_b): (Character, &Unit),
) -> Option<Problem> {
  let (points_a, _) = support::read(in_a, b).ok()?;
  let (points_b, _) = support::read(in_b, a).ok()?;
  (points_a != points_b).then(|| {
    let detail = format!("have {points_a} and {points_b} support points");
    Problem::block(Rule::SupportMatches, pair(a, b), detail)
  })
}

/// Checks that a character has one spouse at most.
fn spouses(save: &Save, character: Character) -> Option<Problem> {
  let spouses = save.spouses_of(character);
  let unnamed = save.unnamed_spouses(character);
  (spouses.len() + unnamed > 1).then(|| {
    let mut names: Vec<&str> = spouses.iter().map(|s| s.name()).collect();
    if unnamed > 0 {
      names.push("someone whose name fedit doesn't know");
    }
    let detail = format!("is married to {}", names.join(" and "));
    Problem::block(Rule::OneSpouse, character.name(), detail)
  })
}

/// Checks the friend that a unit has rank A+ with.
fn a_plus(
  save: &Save,
  character: Character,
  id: UnitId,
  unit: &Unit,
) -> Option<Problem> {
  let friend = unit.a_plus_partner()?;
  let name = format!("{} ({id})", unit.name());
  let without = Edit::Unit(id, UnitEdit::APlusPartner(None));
  let known = friend.known()?;
  let refused = |detail| {
    Problem::block(Rule::APlusPartner, &name, detail)
      .with_fix("take rank A+ away", without.clone())
  };
  match support::check_a_plus(unit, known) {
    Err(error::Error::UnknownSupport { .. }) => return None,
    Err(_) => return Some(refused(format!("can't have rank A+ with {known}"))),
    Ok(()) => {}
  }
  let (_, rank) = support::read(unit, known).ok()?;
  if rank >= SupportRank::A {
    return None;
  }
  let problem = Problem::block(
    Rule::APlusPartner,
    &name,
    format!("has rank A+ with {known}, which needs rank A"),
  );
  let raised = Edit::Support {
    a: character,
    b: known,
    rank: SupportRank::A,
  };
  // A fix must not undo what was asked for.
  let before = save.opened().unit(id).and_then(Unit::a_plus_partner);
  Some(if before == Some(friend) {
    problem.with_fix("take rank A+ away", without)
  } else if save.supporter(known).is_ok() {
    problem.with_fix("raise their support to A", raised)
  } else {
    problem
  })
}

/// Returns whether either record gives two characters a support of the usual
/// kind.
fn have_support(save: &Save, a: Character, b: Character) -> bool {
  let lists = |one, other| {
    let supports = save.supports_of(one);
    supports.iter().any(|support| support.partner == other)
  };
  lists(a, b) || lists(b, a)
}

/// Checks that two family members have no usual support.
fn relatives(
  save: &Save,
  a: Character,
  b: Character,
  relation: &str,
) -> Option<Problem> {
  if !have_support(save, a, b) {
    return None;
  }
  let detail = format!("are {relation}, who don't support each other this way");
  let problem = Problem::block(Rule::SupportFamily, pair(a, b), detail);
  // Without it, the fix would only undo the edit.
  let is_old = have_support(save.opened(), a, b);
  Some(if is_old {
    let rank = SupportRank::None;
    problem.with_fix("remove their support", Edit::Support { a, b, rank })
  } else {
    problem
  })
}

/// Returns the parents of a unit that are characters with a name.
fn known_parents(unit: &Unit) -> [Option<Character>; 2] {
  let parents = unit.parents();
  parents.map_or([None; 2], |parents| parents.map(CharacterId::known))
}

/// Checks that a child has no usual support with its parents.
fn family(save: &Save, child: Character, unit: &Unit) -> Vec<Problem> {
  let parents = known_parents(unit).into_iter().flatten();
  parents
    .filter_map(|parent| relatives(save, child, parent, "child and parent"))
    .collect()
}

/// Checks that siblings have no usual support.
fn siblings(
  save: &Save,
  (a, in_a): (Character, &Unit),
  (b, in_b): (Character, &Unit),
) -> Option<Problem> {
  let (of_a, of_b) = (known_parents(in_a), known_parents(in_b));
  let share_one = |(one, other): (&Option<Character>, &Option<Character>)| {
    // The parents of children from another save can have the numbers of
    // characters who aren't in this game.
    let can_marry = |parent: &Character| parent.has_supports();
    one == other && one.as_ref().is_some_and(can_marry)
  };
  let are_siblings = of_a.iter().zip(&of_b).any(share_one);
  are_siblings
    .then(|| relatives(save, a, b, "siblings"))
    .flatten()
}

/// Checks that the parents recorded with a child are married.
///
/// Says nothing about parents who aren't in the save, or whose support fedit
/// can't find.
fn parents(save: &Save, child: Character) -> Option<Problem> {
  let [father, mother] = save.recorded_parents(child)?;
  let (father, mother) = (father.known()?, mother.known()?);
  let rank = save.support(father, mother).ok()?;
  (rank != SupportRank::S).then(|| {
    let detail = format!("their parents {father} and {mother} aren't married");
    Problem::block(Rule::ParentsMarried, child.name(), detail)
  })
}

/// Checks that a paralogue is open exactly when the story has reached it, and
/// that no edit completes one.
fn paralogue(save: &Save, number: u8) -> Option<Problem> {
  let state = save.paralogue(number).ok()?;
  let child = save.paralogue_child(number);
  let subject = child.map_or_else(
    || format!("paralogue {number}"),
    |child| format!("paralogue {number} ({child})"),
  );
  let before = save.opened().paralogue(number).ok()?;
  let is_done = |state| state == ParalogueState::Completed;
  if is_done(before) != is_done(state) {
    let detail = if is_done(state) {
      "can only be completed by winning it in the game"
    } else {
      "was completed, which can't be undone"
    };
    return Some(Problem::block(Rule::ParalogueCompleted, subject, detail));
  }
  // Without this, a fix would only undo the edit.
  let is_old = before == state;
  match (state, save.paralogue_need(number)) {
    (ParalogueState::Unlocked, ParalogueNeed::Missing(reason)) => {
      let detail = format!("is unlocked, but {reason}");
      let state = ParalogueState::Locked;
      let problem = Problem::block(Rule::ParalogueReached, subject, detail);
      Some(if is_old {
        problem.with_fix("lock it", Edit::Paralogue { number, state })
      } else {
        problem
      })
    }
    (ParalogueState::Locked, ParalogueNeed::Nothing) => {
      let detail = "is locked, but the story has reached it";
      let state = ParalogueState::Unlocked;
      let problem = Problem::warn(Rule::ParalogueOpen, subject, detail);
      Some(if is_old {
        problem.with_fix("unlock it", Edit::Paralogue { number, state })
      } else {
        problem
      })
    }
    _ => None,
  }
}
