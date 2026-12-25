//! Shared last steps of every command that edits a save.
//!
//! Makes the edits as one step, reports what they led to, and writes the save.

use std::path;

use awakening;
use fedit_core;

use crate::cli::error;

/// Makes all edits on a save, and writes it to `target`.
///
/// With `fix`, the first fix offered for each problem the edits cause is
/// applied and printed. Without it, only the edits are made.
///
/// # Errors
///
/// Returns an error, and leaves `target` as it was, if an edit is refused or
/// the write fails.
pub fn edit_and_write(
  mut save: awakening::Save,
  edits: &[awakening::Edit],
  target: &path::Path,
  fix: bool,
) -> Result<(), error::Error> {
  let result = if fix {
    save.apply_all_with_fixes(edits)
  } else {
    save.apply_all(edits)
  };
  let applied = result.map_err(|err| match err {
    awakening::save::Error::Rejected(rejected) => error::Error::Rejected {
      can_fix: !fix && rejected.blocking().any(|p| !p.fixes.is_empty()),
      rejected,
    },
    other => other.into(),
  })?;
  for problem in &applied.fixed {
    if let Some(fix) = problem.fixes.first() {
      println!("Fixed {problem} ({})", fix.description);
    }
  }
  for problem in &applied.warnings {
    if let Some(fix) = problem.fixes.first() {
      eprintln!("[WARN] {problem} (add --fix to {})", fix.description);
    } else {
      eprintln!("[WARN] {problem}");
    }
  }
  fedit_core::write_save(&save, target)?;
  Ok(())
}
