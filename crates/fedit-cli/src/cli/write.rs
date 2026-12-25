//! Shared last step of every command that edits a save.
//!
//! Checks the edited save, reports what is wrong with it, and writes it only if
//! nothing blocks it.

use std::path;

use awakening;
use fedit_core;

use crate::cli::error;

/// Checks a save and writes it to `target`.
///
/// With `fix`, the first fix offered for each problem the edit caused is
/// applied and printed. Without it, nothing is changed.
///
/// # Errors
///
/// Returns an error, and leaves `target` as it was, if a problem blocks the
/// save or the write fails.
pub fn check_and_write(
  mut save: awakening::Save,
  target: &path::Path,
  fix: bool,
) -> Result<(), error::Error> {
  if fix {
    for problem in save.problems().iter().filter(|p| !p.existing) {
      if let Some(fix) = problem.fixes.first() {
        save.apply_fix(fix);
        println!("Fixed {problem} ({})", fix.description);
      }
    }
  }
  let checked = save.check().map_err(|rejected| error::Error::Rejected {
    can_fix: !fix && rejected.blocking().any(|p| !p.fixes.is_empty()),
    rejected,
  })?;
  for problem in checked.warnings().iter().filter(|p| !p.existing) {
    if let Some(fix) = problem.fixes.first() {
      eprintln!("[WARN] {problem} (add --fix to {})", fix.description);
    } else {
      eprintln!("[WARN] {problem}");
    }
  }
  fedit_core::write_save(&checked, target)?;
  Ok(())
}
