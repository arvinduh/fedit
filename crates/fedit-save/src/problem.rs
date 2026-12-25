//! Problems found in a save, and the fixes offered for them.
//!
//! Every game's crate owns its rules and its edits, which are the type
//! parameters `R` and `E` here.

use std::error;
use std::fmt;

/// Whether a problem stops the edit that causes it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Severity {
  /// The edit is refused.
  Block,
  /// The edit is made, but the person should know.
  Warn,
}

/// An edit that would solve a problem.
///
/// Fixes are only ever offered. Nothing applies one without being told to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fix<E> {
  /// What the fix does, in words.
  pub description: String,
  /// The edit itself.
  pub edit: E,
}

/// Something wrong with a save.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Problem<R, E> {
  /// Whether the problem stops the edit.
  pub severity: Severity,
  /// The rule that was broken.
  pub rule: R,
  /// The unit, slot or block the problem is in.
  pub subject: String,
  /// What is wrong there.
  pub detail: String,
  /// Fixes for the problem, best first. Empty if there are none.
  pub fixes: Vec<Fix<E>>,
  /// Whether the save already had this problem when it was opened.
  pub existing: bool,
}

impl<R: PartialEq, E> Problem<R, E> {
  /// Returns whether both describe the same fault in the same place.
  #[must_use]
  pub fn is_same_fault(&self, other: &Self) -> bool {
    self.rule == other.rule
      && self.subject == other.subject
      && self.detail == other.detail
  }
}

impl<R, E> Problem<R, E> {
  /// Returns whether the problem stops the edit.
  #[must_use]
  pub fn is_blocking(&self) -> bool {
    self.severity == Severity::Block
  }
}

impl<R, E> fmt::Display for Problem<R, E> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}: {}", self.subject, self.detail)
  }
}

/// An edit that was refused, with the problems it would have caused.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Rejected<R, E> {
  /// All problems, including those that wouldn't stop it on their own.
  problems: Vec<Problem<R, E>>,
}

impl<R, E> Rejected<R, E> {
  /// Refuses an edit because of these problems.
  #[must_use]
  pub const fn new(problems: Vec<Problem<R, E>>) -> Self {
    Self { problems }
  }

  /// Returns every problem, including warnings.
  #[must_use]
  pub fn problems(&self) -> &[Problem<R, E>] {
    &self.problems
  }

  /// Returns the problems that stop the edit.
  pub fn blocking(&self) -> impl Iterator<Item = &Problem<R, E>> {
    self.problems.iter().filter(|p| p.is_blocking())
  }
}

impl<R, E> fmt::Display for Rejected<R, E> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str("the save would not be valid")?;
    for problem in self.blocking() {
      write!(f, "\n  {problem}")?;
      if let Some(fix) = problem.fixes.first() {
        write!(f, " (fix: {})", fix.description)?;
      }
    }
    Ok(())
  }
}

impl<R: fmt::Debug, E: fmt::Debug> error::Error for Rejected<R, E> {}

/// What an accepted edit led to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Applied<R, E> {
  /// Problems the edit caused that were solved by their first fix.
  pub fixed: Vec<Problem<R, E>>,
  /// Problems the edit caused that the person should know about.
  pub warnings: Vec<Problem<R, E>>,
}

impl<R, E> Default for Applied<R, E> {
  fn default() -> Self {
    Self {
      fixed: Vec::new(),
      warnings: Vec::new(),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn problem(severity: Severity, fixes: &[&str]) -> Problem<u8, u8> {
    let fixes = fixes.iter().map(|description| Fix {
      description: (*description).to_string(),
      edit: 0,
    });
    Problem {
      severity,
      rule: 0,
      subject: "gold".to_string(),
      detail: format!("{severity:?}"),
      fixes: fixes.collect(),
      existing: false,
    }
  }

  #[test]
  fn a_refusal_names_what_blocks_and_the_best_fix() {
    let refused = Rejected::new(vec![
      problem(Severity::Warn, &[]),
      problem(Severity::Block, &["best", "second"]),
    ]);
    assert_eq!(refused.problems().len(), 2, "warnings are kept");
    assert_eq!(
      refused.to_string(),
      "the save would not be valid\n  gold: Block (fix: best)",
      "only what blocks is printed"
    );
  }

  #[test]
  fn the_same_fault_can_change_severity() {
    let old = problem(Severity::Warn, &[]);
    let mut new = Problem {
      severity: Severity::Block,
      ..old.clone()
    };
    assert!(new.is_same_fault(&old), "severity and fixes don't matter");
    new.detail = "another value".to_string();
    assert!(!new.is_same_fault(&old), "a new value is a new fault");
  }
}
