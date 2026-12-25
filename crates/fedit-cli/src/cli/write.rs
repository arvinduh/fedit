//! Shared options and last steps of every command that edits a save.
//!
//! Makes the edits as one step, reports what they led to, and writes the save.

use std::fmt;
use std::fs;
use std::path;

use clap;
use fedit_core;
use fedit_save::edit;
use fedit_save::problem;

use crate::cli::error;

/// Options of every command that edits a save.
#[derive(Debug, clap::Args)]
pub struct WriteArgs {
  /// Destination output path (defaults to in-place overwrite).
  #[arg(short, long)]
  pub output: Option<path::PathBuf>,
  /// Keep a copy of the original next to it, with the extension "bak".
  #[arg(long)]
  pub backup: bool,
  /// Apply the suggested fix for every problem the edit causes.
  #[arg(long)]
  pub fix: bool,
}

impl WriteArgs {
  /// Makes all edits on the save that was opened from `file`, and writes it.
  ///
  /// With `--fix`, the first fix offered for each problem the edits cause is
  /// applied and printed. Without it, only the edits are made.
  ///
  /// # Errors
  ///
  /// Returns an error, and changes no file, if an edit is refused or the write
  /// fails.
  pub fn write<S>(
    &self,
    file: &path::Path,
    mut save: S,
    edits: &[S::Edit],
  ) -> Result<(), error::Error>
  where
    S: edit::Editable<Error: Into<fedit_core::Error>> + fedit_core::Packable,
  {
    let result = if self.fix {
      edit::apply_all_with_fixes(&mut save, edits)
    } else {
      edit::apply_all(&mut save, edits)
    };
    let applied = match result {
      Ok(applied) => applied,
      Err(reason) => {
        let can_fix =
          !self.fix && edit::apply_all_with_fixes(&mut save, edits).is_ok();
        let reason = Box::new(reason.into());
        return Err(error::Error::Refused { reason, can_fix });
      }
    };
    report(&applied);
    let target = self.output.as_deref().unwrap_or(file);
    if self.backup && target == file {
      let copy = file.with_extension("bak");
      fs::copy(file, &copy)?;
      println!("Backup created at {}", copy.display());
    }
    fedit_core::write_save(&save, target)?;
    Ok(())
  }
}

/// Prints the fixes made along with an edit, and what it warns about.
fn report<R, E>(applied: &problem::Applied<R, E>)
where
  problem::Problem<R, E>: fmt::Display,
{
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
}
