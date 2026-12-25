//! CLI error types aggregating I/O and domain library errors.
//!
//! Maps low-level I/O failures, compression errors, and Fire Emblem save
//! validation errors into a unified CLI diagnostic type.

use std::io;

use awakening;
use fedit_compress;
use fedit_core;
use fedit_save;
use serde_json;
use thiserror;

/// Added to a refusal that `--fix` can resolve.
const FIX_HINT: &str = "\nAdd --fix to apply the suggested fixes.";

/// Top-level error type for `fedit` CLI operations.
#[derive(Debug, thiserror::Error)]
pub enum Error {
  /// Standard I/O error occurred while reading or writing files.
  #[error(transparent)]
  Io(#[from] io::Error),
  /// Compression or container error occurred.
  #[error(transparent)]
  Compress(#[from] fedit_compress::Error),
  /// Fire Emblem domain or save validation error occurred.
  #[error(transparent)]
  Awakening(#[from] awakening::Error),
  /// Fire Emblem save campaign error occurred.
  #[error(transparent)]
  AwakeningSave(#[from] awakening::save::Error),
  /// Edit was refused.
  #[error("{reason}{}", if *.can_fix { FIX_HINT } else { "" })]
  Refused {
    /// The problems it would cause, or why there is no place for it.
    reason: Box<fedit_core::Error>,
    /// Whether `--fix` would help.
    can_fix: bool,
  },
  /// Option was used on a save of a game that it doesn't work for.
  #[error("'{option}' doesn't work for {game} saves")]
  NotAvailable {
    /// The option as typed.
    option: String,
    /// Game the save belongs to.
    game: fedit_save::Game,
  },
  /// Edit named a unit, but several go by that name.
  #[error(
    "{} units are called '{name}'. Pick one with --index: {}",
    .indexes.len(),
    list(.indexes)
  )]
  SeveralUnits {
    /// Name as typed.
    name: String,
    /// Their places in the roster.
    indexes: Vec<usize>,
  },
  /// Skill isn't one that the game has.
  #[error("there is no skill called '{name}'")]
  NoSuchSkill {
    /// Name as typed.
    name: String,
  },
  /// Play time argument was not a duration.
  #[error("invalid play time '{input}': use hh:mm:ss or seconds")]
  InvalidPlayTime {
    /// Argument as typed.
    input: String,
  },
  /// Fire Emblem global save error occurred.
  #[error(transparent)]
  AwakeningGlobal(#[from] awakening::global::Error),
  /// Fire Emblem unit mutation error occurred.
  #[error(transparent)]
  AwakeningUnit(#[from] awakening::roster::UnitError),
  /// Fire Emblem stat mutation error occurred.
  #[error(transparent)]
  AwakeningStat(#[from] awakening::roster::StatError),
  /// Fire Emblem convoy item error occurred.
  #[error(transparent)]
  AwakeningItem(#[from] awakening::convoy::ItemError),
  /// Application core services error.
  #[error(transparent)]
  Core(#[from] fedit_core::Error),
  /// JSON serialization or deserialization error.
  #[error(transparent)]
  Json(#[from] serde_json::Error),
}

/// Joins numbers with commas.
fn list(numbers: &[usize]) -> String {
  let numbers: Vec<String> = numbers.iter().map(ToString::to_string).collect();
  numbers.join(", ")
}
