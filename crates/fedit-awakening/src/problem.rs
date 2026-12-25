//! Problems found in a save, and the fixes offered for them.
//!
//! These types name nothing from Awakening. The rules a game checks and the
//! actions that fix them are type parameters, so another game can supply its
//! own.

use std::fmt;

/// Whether a problem stops a save from being written.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Severity {
  /// The save can't be written until the problem is gone.
  Block,
  /// The save can be written, but the person should know.
  Warn,
}

/// A change that would remove a problem.
///
/// Fixes are only ever offered. Nothing applies one without being told to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fix<A> {
  /// What the fix does, in words.
  pub description: String,
  /// The change itself.
  pub action: A,
}

/// Something wrong with a save.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Problem<R, A> {
  /// Whether the problem stops the save from being written.
  pub severity: Severity,
  /// The rule that was broken.
  pub rule: R,
  /// The unit, slot or block the problem is in.
  pub subject: String,
  /// What is wrong there.
  pub detail: String,
  /// Fixes for the problem, best first. Empty if there are none.
  pub fixes: Vec<Fix<A>>,
  /// Whether the save already had this problem when it was opened.
  pub existing: bool,
}

impl<R: PartialEq, A> Problem<R, A> {
  /// Returns whether both describe the same fault in the same place.
  #[must_use]
  pub fn is_same_fault(&self, other: &Self) -> bool {
    self.rule == other.rule
      && self.subject == other.subject
      && self.detail == other.detail
  }
}

impl<R, A> Problem<R, A> {
  /// Returns whether the problem stops the save from being written.
  #[must_use]
  pub fn is_blocking(&self) -> bool {
    self.severity == Severity::Block
  }
}

impl<R, A> fmt::Display for Problem<R, A> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}: {}", self.subject, self.detail)
  }
}
