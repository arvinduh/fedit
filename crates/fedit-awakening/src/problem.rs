//! Problems found in a save, and the fixes offered for them.
//!
//! These types name nothing from Awakening. The rules a game checks and the
//! edits that fix a problem are type parameters, so another game can supply its
//! own.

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
