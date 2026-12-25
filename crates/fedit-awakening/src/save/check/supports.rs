//! The rules about supports, marriages, children and paralogues.

use crate::save::Edit;
use crate::save::ParalogueState;
use crate::save::Save;
use crate::save::campaign::PARALOGUE_COUNT;
use crate::save::check::Fix;
use crate::save::check::Problem;
use crate::save::check::Rule;
use crate::save::check::rules::blocked;
use crate::save::check::rules::warning;
use crate::save::roster::Character;
use crate::save::roster::Unit;
use crate::save::social::SupportRank;
use crate::save::social::paralogue::ParalogueNeed;
use crate::save::social::support;

/// Finds everything wrong with who supports whom, and what follows from it.
pub(super) fn find(save: &Save) -> Vec<Problem> {
  let mut problems = Vec::new();
  let units: Vec<&Unit> = save
    .player_units()
    .map(|(_, unit)| unit)
    .filter(|unit| unit.character().is_unique())
    .collect();
  for (index, unit) in units.iter().enumerate() {
    problems.extend(spouses(save, unit.character()));
    problems.extend(family(save, unit));
    for other in &units[index + 1..] {
      problems.extend(matching(unit, other));
      problems.extend(siblings(save, unit, other));
    }
  }
  for unit in save.all_units() {
    problems.extend(parents(save, unit));
  }
  problems.extend((1..=PARALOGUE_COUNT).filter_map(|n| paralogue(save, n)));
  problems
}

/// Names a pair of characters.
fn pair(a: Character, b: Character) -> String {
  format!("{a} and {b}")
}

/// Checks that both units of a pair store the same points.
fn matching(a: &Unit, b: &Unit) -> Option<Problem> {
  let (a_id, b_id) = (a.character(), b.character());
  let (in_a, in_b) = support::places(a_id, b_id).ok()?;
  let (points_a, points_b) = (a.support_points(in_a), b.support_points(in_b));
  (points_a != points_b).then(|| {
    let detail = format!("have {points_a} and {points_b} support points");
    blocked(Rule::SupportMatches, pair(a_id, b_id), detail)
  })
}

/// Checks that a character has one spouse at most.
fn spouses(save: &Save, character: Character) -> Option<Problem> {
  let spouses = save.spouses_of(character);
  (spouses.len() > 1).then(|| {
    let names: Vec<&str> = spouses.iter().map(|s| s.name()).collect();
    let detail = format!("is married to {}", names.join(" and "));
    blocked(Rule::OneSpouse, character.name(), detail)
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

/// Builds the problem of a support between family members.
fn family_problem(a: Character, b: Character, relation: &str) -> Problem {
  let detail = format!("are {relation}, who don't support each other this way");
  let mut problem = blocked(Rule::SupportFamily, pair(a, b), detail);
  if support::places(a, b).is_ok() {
    problem.fixes.push(Fix {
      description: "remove their support".to_string(),
      edit: Edit::Support {
        a,
        b,
        rank: SupportRank::None,
      },
    });
  }
  problem
}

/// Checks that a child has no usual support with its parents.
fn family(save: &Save, child: &Unit) -> Vec<Problem> {
  let parents = child
    .parents()
    .map_or([None; 2], |parents| parents.characters().map(Some));
  parents
    .into_iter()
    .flatten()
    .filter(|parent| have_support(save, child.character(), *parent))
    .map(|parent| family_problem(child.character(), parent, "child and parent"))
    .collect()
}

/// Checks that siblings have no usual support.
fn siblings(save: &Save, a: &Unit, b: &Unit) -> Option<Problem> {
  let are_siblings = a.parents()?.are_shared_with(b.parents()?);
  let (a, b) = (a.character(), b.character());
  (are_siblings && have_support(save, a, b))
    .then(|| family_problem(a, b, "siblings"))
}

/// Checks that the parents recorded with a child are married.
///
/// Says nothing about parents who aren't in the army, or whose support fedit
/// can't find.
fn parents(save: &Save, child: &Unit) -> Option<Problem> {
  let [father, mother] = child.parents()?.characters();
  let rank = save.support(father, mother).ok()?;
  (rank != SupportRank::S).then(|| {
    let detail = format!("their parents {father} and {mother} aren't married");
    blocked(Rule::ParentsMarried, child.character().name(), detail)
  })
}

/// Checks that a paralogue is open exactly when the story has reached it.
///
/// During a battle its state can't be edited, so there is no fix then, and no
/// word of one that could be open already.
fn paralogue(save: &Save, number: u8) -> Option<Problem> {
  let subject = save.paralogue_child(number).map_or_else(
    || format!("paralogue {number}"),
    |child| format!("paralogue {number} ({child})"),
  );
  let (mut problem, state, description) = match (
    save.paralogue_state(number).ok()?,
    save.paralogue_need(number),
  ) {
    (ParalogueState::Unlocked, ParalogueNeed::Missing(reason)) => {
      let detail = format!("is unlocked, but {reason}");
      let problem = blocked(Rule::ParalogueReached, subject, detail);
      (problem, ParalogueState::Locked, "lock it")
    }
    (ParalogueState::Locked, ParalogueNeed::Nothing) => {
      let detail = "is locked, but the story has reached it";
      let problem = warning(Rule::ParalogueOpen, subject, detail);
      (problem, ParalogueState::Unlocked, "unlock it")
    }
    _ => return None,
  };
  if !save.is_bookmark() {
    problem.fixes.push(Fix {
      description: description.to_string(),
      edit: Edit::Paralogue { number, state },
    });
  }
  Some(problem)
}
