//! Making edits so that a save never holds a state its rules refuse.
//!
//! Every edit goes through [`edit`] or [`edit_with_fixes`]. They lend out a
//! draft, which is a copy of the save that can be changed, and check the copy
//! once the changes are done. Only if nothing blocks it does the copy replace
//! the save, so a refused edit changes nothing.
//!
//! Each game's save has methods for these two, and those are what most code
//! should call. [`apply_all`] and [`apply_all_with_fixes`] take changes that are
//! already values, which suits tools that work on the saves of several games.

use crate::problem;

/// How often fixes are tried for the problems that earlier fixes caused.
const FIX_ROUNDS: usize = 4;

/// Shows that a draft is part of an edit that will be checked.
///
/// Only this module can make one. A game's crate has to lend out its drafts
/// through a public trait, and this keeps everyone else from getting one.
///
/// ```compile_fail,E0423
/// let permit = fedit_save::edit::Permit(());
/// ```
#[derive(Debug)]
pub struct Permit(());

/// A save that can be edited.
pub trait Editable: Clone + 'static {
  /// A copy of the save while it is being changed. Its methods are the changes
  /// that can be made.
  type Draft<'a>;
  /// One change to a save, as a value.
  type Edit;
  /// A rule that every save must follow.
  type Rule: PartialEq;
  /// Why an edit couldn't be made.
  type Error: From<problem::Rejected<Self::Rule, Self::Edit>>;

  /// The rule that a save reads back exactly as it was written.
  const READS_BACK: Self::Rule;

  /// Lends the save out for changes that aren't checked.
  fn draft<'a>(&'a mut self, permit: &'a Permit) -> Self::Draft<'a>;

  /// Makes a change that is given as a value.
  ///
  /// # Errors
  ///
  /// Fails if the save has no place for the change, such as a unit that isn't
  /// there. The draft can be left half changed.
  fn make(
    draft: &mut Self::Draft<'_>,
    edit: &Self::Edit,
  ) -> Result<(), Self::Error>;

  /// Cleans up what the changes left behind, once they are all made.
  ///
  /// Does nothing unless a game needs it.
  fn finish(_draft: &mut Self::Draft<'_>) {}

  /// Lists what is wrong with the save.
  ///
  /// Problems that the save was opened with must only be warnings, or it
  /// couldn't be edited at all.
  fn find_problems(&self) -> Vec<problem::Problem<Self::Rule, Self::Edit>>;

  /// Writes the save out, reads it again and compares the two.
  ///
  /// # Errors
  ///
  /// Fails with what went wrong if the save can't be read again, or holds
  /// anything different then.
  fn read_back(&self) -> Result<(), String>;
}

/// Checks that nothing in a save blocks edits, and that it can be stored.
///
/// The save is written out and read again, so an edit that can't be stored is
/// refused even if it breaks no rule.
///
/// # Errors
///
/// Fails with everything that is wrong if any of it is blocking.
pub fn check<S: Editable>(save: &S) -> Result<(), Rejected<S>> {
  let mut problems = save.find_problems();
  if !problems.iter().any(problem::Problem::is_blocking) {
    match save.read_back() {
      Ok(()) => return Ok(()),
      Err(detail) => {
        problems.push(problem::Problem::block(S::READS_BACK, "save", detail));
      }
    }
  }
  Err(problem::Rejected::new(problems))
}

/// Why an edit to a save was refused.
type Rejected<S> =
  problem::Rejected<<S as Editable>::Rule, <S as Editable>::Edit>;

/// What a save says about edits it accepted.
type Applied<S> =
  problem::Applied<<S as Editable>::Rule, <S as Editable>::Edit>;

/// The problems of a save.
type Problems<S> =
  Vec<problem::Problem<<S as Editable>::Rule, <S as Editable>::Edit>>;

/// Makes changes as one step, or changes nothing if the result isn't safe.
///
/// The changes are made in order, but the rules only look at the result.
///
/// # Errors
///
/// Fails if a change can't be made, or if the result breaks a rule.
pub fn edit<S: Editable>(
  save: &mut S,
  change: impl FnOnce(&mut S::Draft<'_>) -> Result<(), S::Error>,
) -> Result<Applied<S>, S::Error> {
  let mut copy = save.clone();
  make_changes(&mut copy, change)?;
  replace(save, copy)
}

/// Makes changes as one step, together with the first fix offered for each
/// problem they cause.
///
/// # Errors
///
/// Same as [`edit`], if a problem is left after the fixes.
pub fn edit_with_fixes<S: Editable>(
  save: &mut S,
  change: impl FnOnce(&mut S::Draft<'_>) -> Result<(), S::Error>,
) -> Result<Applied<S>, S::Error> {
  let mut copy = save.clone();
  make_changes(&mut copy, change)?;
  let mut fixed = Vec::new();
  for _ in 0..FIX_ROUNDS {
    let mut problems = problems_added(save, &copy);
    problems.retain(|problem| !problem.fixes.is_empty());
    if problems.is_empty() {
      break;
    }
    make_changes(&mut copy, |draft| {
      let mut first = problems.iter().filter_map(|p| p.fixes.first());
      first.try_for_each(|fix| S::make(draft, &fix.edit))
    })?;
    fixed.extend(problems);
  }
  let applied = replace(save, copy)?;
  Ok(problem::Applied { fixed, ..applied })
}

/// Same as [`edit`], for changes that are already values.
///
/// # Errors
///
/// Same as [`edit`].
pub fn apply_all<S: Editable>(
  save: &mut S,
  edits: &[S::Edit],
) -> Result<Applied<S>, S::Error> {
  edit(save, |draft| make_all::<S>(draft, edits))
}

/// Same as [`edit_with_fixes`], for changes that are already values.
///
/// # Errors
///
/// Same as [`edit_with_fixes`].
pub fn apply_all_with_fixes<S: Editable>(
  save: &mut S,
  edits: &[S::Edit],
) -> Result<Applied<S>, S::Error> {
  edit_with_fixes(save, |draft| make_all::<S>(draft, edits))
}

/// Lends a copy out for changes, and cleans up after them.
fn make_changes<S: Editable>(
  copy: &mut S,
  change: impl FnOnce(&mut S::Draft<'_>) -> Result<(), S::Error>,
) -> Result<(), S::Error> {
  let permit = Permit(());
  let mut draft = copy.draft(&permit);
  change(&mut draft)?;
  S::finish(&mut draft);
  Ok(())
}

/// Makes changes that are given as values, in order.
fn make_all<S: Editable>(
  draft: &mut S::Draft<'_>,
  edits: &[S::Edit],
) -> Result<(), S::Error> {
  edits.iter().try_for_each(|edit| S::make(draft, edit))
}

/// Replaces a save with an edited copy if nothing blocks the copy.
fn replace<S: Editable>(save: &mut S, copy: S) -> Result<Applied<S>, S::Error> {
  check(&copy)?;
  let warnings = problems_added(save, &copy);
  *save = copy;
  Ok(problem::Applied {
    fixed: Vec::new(),
    warnings,
  })
}

/// Lists the problems of an edited copy that the save itself doesn't have.
fn problems_added<S: Editable>(save: &S, copy: &S) -> Problems<S> {
  let problems = copy.find_problems();
  let are_old = problem::find_old(&problems, &save.find_problems());
  let problems = problems.into_iter().zip(are_old);
  problems
    .filter_map(|(new, is_old)| (!is_old).then_some(new))
    .collect()
}

#[cfg(test)]
mod tests {
  use super::*;

  /// A save with two numbers. Neither can be over 9, their sum can't be over
  /// 12, and an odd sum gets a warning. A 100 is tidied up to a 0.
  #[derive(Clone, Debug, Default, Eq, PartialEq)]
  struct Numbers([u8; 2]);

  /// Numbers that can be changed.
  struct Draft<'a>(&'a mut [u8; 2]);

  impl Draft<'_> {
    fn set(&mut self, place: usize, number: u8) -> Result<(), Error> {
      *self.0.get_mut(place).ok_or(Error::NoSuchNumber)? = number;
      Ok(())
    }
  }

  /// Sets one of the numbers.
  #[derive(Clone, Copy, Debug, Eq, PartialEq)]
  struct Set(usize, u8);

  #[derive(Clone, Copy, Debug, Eq, PartialEq)]
  enum Rule {
    Limit,
    Sum,
    Odd,
    ReadsBack,
  }

  #[derive(Debug, Eq, PartialEq)]
  enum Error {
    NoSuchNumber,
    Rejected(problem::Rejected<Rule, Set>),
  }

  impl From<problem::Rejected<Rule, Set>> for Error {
    fn from(rejected: problem::Rejected<Rule, Set>) -> Self {
      Self::Rejected(rejected)
    }
  }

  impl Editable for Numbers {
    type Draft<'a> = Draft<'a>;
    type Edit = Set;
    type Rule = Rule;
    type Error = Error;

    const READS_BACK: Rule = Rule::ReadsBack;

    fn draft<'a>(&'a mut self, _: &'a Permit) -> Draft<'a> {
      Draft(&mut self.0)
    }

    fn make(draft: &mut Draft<'_>, edit: &Set) -> Result<(), Error> {
      draft.set(edit.0, edit.1)
    }

    fn finish(draft: &mut Draft<'_>) {
      for number in draft.0.iter_mut().filter(|number| **number == 100) {
        *number = 0;
      }
    }

    fn find_problems(&self) -> Vec<problem::Problem<Rule, Set>> {
      let sum = u32::from(self.0[0]) + u32::from(self.0[1]);
      let problem = |rule, severity, detail: u32, fix: Option<Set>| {
        let fixes = fix.map(|edit| problem::Fix {
          description: format!("{edit:?}"),
          edit,
        });
        problem::Problem {
          severity,
          rule,
          subject: "numbers".to_string(),
          detail: detail.to_string(),
          fixes: fixes.into_iter().collect(),
          existing: false,
          items: 0,
        }
      };
      let over = (0..2).filter(|&i| self.0[i] > 9).map(|i| {
        let value = self.0[i].into();
        problem(
          Rule::Limit,
          problem::Severity::Block,
          value,
          Some(Set(i, 9)),
        )
      });
      let mut problems: Vec<_> = over.collect();
      if problems.is_empty() && sum > 12 {
        let fix = Some(Set(1, 12 - self.0[0]));
        problems.push(problem(Rule::Sum, problem::Severity::Block, sum, fix));
      }
      if sum % 2 == 1 {
        problems.push(problem(Rule::Odd, problem::Severity::Warn, sum, None));
      }
      problems
    }

    /// Pretends that a 7 in front can't be stored.
    fn read_back(&self) -> Result<(), String> {
      if self.0[0] == 7 {
        return Err("7 is lost".to_string());
      }
      Ok(())
    }
  }

  #[test]
  fn changes_are_kept_once_they_are_all_made() {
    let mut save = Numbers([4, 4]);
    let applied = edit(&mut save, |draft| {
      draft.set(0, 9)?;
      draft.set(1, 1)
    });
    assert_eq!(applied, Ok(problem::Applied::default()), "10 is fine");
    assert_eq!(save, Numbers([9, 1]), "both numbers were set");
    let refused = edit(&mut save, |draft| {
      draft.set(0, 2)?;
      Err(Error::NoSuchNumber)
    });
    assert_eq!(refused, Err(Error::NoSuchNumber), "the caller gave up");
    assert_eq!(save, Numbers([9, 1]), "nothing changed");
  }

  #[test]
  fn leftovers_are_gone_before_the_rules_are_checked() {
    let edits = [Set(0, 100), Set(1, 20)];
    let mut save = Numbers([4, 4]);
    let Err(Error::Rejected(rejected)) = apply_all(&mut save, &edits) else {
      panic!("20 is over the limit");
    };
    assert_eq!(rejected.problems().len(), 1, "the 100 isn't one");
    let applied = apply_all_with_fixes(&mut save, &edits).expect("fixed");
    assert_eq!(applied.fixed.len(), 1, "the 100 isn't one");
    assert_eq!(save, Numbers([0, 9]), "both were changed");
  }

  #[test]
  fn a_refused_edit_changes_nothing() {
    let mut save = Numbers([4, 4]);
    let edits = [Set(0, 5), Set(1, 9)];
    let Err(Error::Rejected(rejected)) = apply_all(&mut save, &edits) else {
      panic!("14 is over the limit for the sum");
    };
    assert_eq!(rejected.problems()[0].rule, Rule::Sum, "the broken rule");
    assert_eq!(
      apply_all(&mut save, &[Set(0, 5), Set(2, 1)]),
      Err(Error::NoSuchNumber),
      "the second edit can't be made"
    );
    assert_eq!(save, Numbers([4, 4]), "the first edits weren't kept");
  }

  #[test]
  fn an_edit_that_cannot_be_stored_is_refused() {
    let mut save = Numbers([4, 4]);
    let Err(Error::Rejected(rejected)) = apply_all(&mut save, &[Set(0, 7)])
    else {
      panic!("a 7 doesn't read back");
    };
    let reason = rejected.blocking().next().expect("a reason");
    assert_eq!(reason.rule, Rule::ReadsBack, "the broken rule");
    assert_eq!(reason.detail, "7 is lost", "what went wrong");
    assert_eq!(save, Numbers([4, 4]), "nothing changed");
  }

  #[test]
  fn only_the_result_has_to_follow_the_rules() {
    let mut save = Numbers([6, 6]);
    let applied = apply_all(&mut save, &[Set(0, 9), Set(1, 1)]);
    assert_eq!(applied, Ok(problem::Applied::default()), "15 in between");
    assert_eq!(save, Numbers([9, 1]), "both edits were made");
  }

  #[test]
  fn only_new_warnings_are_reported() {
    let mut save = Numbers([1, 0]);
    let applied = apply_all(&mut save, &[Set(0, 2), Set(1, 1)]);
    let warnings = applied.expect("allowed").warnings;
    assert_eq!(warnings.len(), 1, "3 is odd");
    let applied = apply_all(&mut save, &[Set(0, 1), Set(1, 2)]);
    assert_eq!(applied, Ok(problem::Applied::default()), "3 already was");
  }

  #[test]
  fn fixes_also_solve_problems_that_fixes_cause() {
    let mut save = Numbers([0, 8]);
    let refused = apply_all(&mut save, &[Set(0, 20)]);
    assert!(refused.is_err(), "no fix is made without being asked for");
    let applied = apply_all_with_fixes(&mut save, &[Set(0, 20)]);
    let applied = applied.expect("fixed");
    let rules: Vec<_> = applied.fixed.iter().map(|p| p.rule).collect();
    assert_eq!(rules, [Rule::Limit, Rule::Sum], "20, then 9 and 8");
    assert_eq!(save, Numbers([9, 3]), "both numbers were lowered");
    assert_eq!(applied.warnings, [], "nothing is left");
  }
}
