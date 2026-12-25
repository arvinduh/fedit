//! Making edits so that a save never holds a state its rules refuse.
//!
//! Every edit goes through [`apply_all`] or [`apply_all_with_fixes`]. They make
//! it on a copy and check the copy. Only if nothing blocks it does the copy
//! replace the save, so a refused edit changes nothing.

use crate::problem;

/// How often fixes are tried for the problems that earlier fixes caused.
const FIX_ROUNDS: usize = 4;

/// Shows that a change is part of an edit that will be checked.
///
/// Only this module can make one. A game's crate has to put its unchecked
/// changes in a public trait, and this keeps everyone else from calling them.
///
/// ```compile_fail,E0423
/// let permit = fedit_save::edit::Permit(());
/// ```
#[derive(Debug)]
pub struct Permit(());

/// A save that can be edited.
pub trait Editable: Clone {
  /// One change to a save.
  type Edit;
  /// A rule that every save must follow.
  type Rule: PartialEq;
  /// Why an edit couldn't be made.
  type Error: From<problem::Rejected<Self::Rule, Self::Edit>>;

  /// The rule that a save reads back exactly as it was written.
  const READS_BACK: Self::Rule;

  /// Makes one change without checking the result.
  ///
  /// # Errors
  ///
  /// Fails if the save has no place for the change, such as a unit that isn't
  /// there. The save can be left half changed.
  fn change(
    &mut self,
    edit: &Self::Edit,
    permit: &Permit,
  ) -> Result<(), Self::Error>;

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

/// Makes several edits as one step, or changes nothing if the result isn't safe.
///
/// The edits are made in order, but the rules only look at the result.
///
/// # Errors
///
/// Fails if an edit can't be made, or if the result breaks a rule.
pub fn apply_all<S: Editable>(
  save: &mut S,
  edits: &[S::Edit],
) -> Result<Applied<S>, S::Error> {
  let draft = edited(save, edits)?;
  replace(save, draft)
}

/// Makes several edits as one step, together with the first fix offered for
/// each problem they cause.
///
/// # Errors
///
/// Same as [`apply_all`], if a problem is left after the fixes.
pub fn apply_all_with_fixes<S: Editable>(
  save: &mut S,
  edits: &[S::Edit],
) -> Result<Applied<S>, S::Error> {
  let mut draft = edited(save, edits)?;
  let mut fixed = Vec::new();
  for _ in 0..FIX_ROUNDS {
    let mut problems = problems_added(save, &draft);
    problems.retain(|problem| !problem.fixes.is_empty());
    if problems.is_empty() {
      break;
    }
    for problem in problems {
      if let Some(fix) = problem.fixes.first() {
        draft.change(&fix.edit, &Permit(()))?;
      }
      fixed.push(problem);
    }
  }
  let applied = replace(save, draft)?;
  Ok(problem::Applied { fixed, ..applied })
}

/// Returns an unchecked copy of a save with the edits made.
fn edited<S: Editable>(save: &S, edits: &[S::Edit]) -> Result<S, S::Error> {
  let mut draft = save.clone();
  for edit in edits {
    draft.change(edit, &Permit(()))?;
  }
  Ok(draft)
}

/// Replaces a save with an edited copy if nothing blocks the copy.
fn replace<S: Editable>(
  save: &mut S,
  draft: S,
) -> Result<Applied<S>, S::Error> {
  check(&draft)?;
  let warnings = problems_added(save, &draft);
  *save = draft;
  Ok(problem::Applied {
    fixed: Vec::new(),
    warnings,
  })
}

/// Lists the problems of an edited copy that the save itself doesn't have.
fn problems_added<S: Editable>(save: &S, draft: &S) -> Problems<S> {
  let before = save.find_problems();
  let mut problems = draft.find_problems();
  problems.retain(|new| !before.iter().any(|old| old.is_same_fault(new)));
  problems
}

#[cfg(test)]
mod tests {
  use super::*;

  /// A save with two numbers. Neither can be over 9, their sum can't be over
  /// 12, and an odd sum gets a warning.
  #[derive(Clone, Debug, Default, Eq, PartialEq)]
  struct Numbers([u8; 2]);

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
    type Edit = Set;
    type Rule = Rule;
    type Error = Error;

    const READS_BACK: Rule = Rule::ReadsBack;

    fn change(&mut self, edit: &Set, _: &Permit) -> Result<(), Error> {
      *self.0.get_mut(edit.0).ok_or(Error::NoSuchNumber)? = edit.1;
      Ok(())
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
