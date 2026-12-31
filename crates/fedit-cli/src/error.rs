//! CLI error types aggregating I/O and domain library errors.
//!
//! Maps low-level I/O failures, compression errors, and Fire Emblem save
//! validation errors into a unified CLI diagnostic type.

use std::io;

use fedit_awakening;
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
  /// Awakening save could not be read.
  #[error(transparent)]
  Awakening(#[from] fedit_awakening::Error),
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
  /// Name is that of several characters.
  #[error(
    "several characters in this save are called '{name}'. \
     Add \"(male)\" or \"(female)\" to the name"
  )]
  SeveralCharacters {
    /// Name as typed.
    name: String,
  },
  /// Class isn't one that the game has.
  #[error("there is no class called '{name}'")]
  NoSuchClass {
    /// Name as typed.
    name: String,
  },
  /// Skill isn't one that the game has.
  #[error("there is no skill called '{name}'")]
  NoSuchSkill {
    /// Name as typed.
    name: String,
  },
  /// Item isn't one that the game has.
  #[error("there is no item called '{name}'")]
  NoSuchItem {
    /// Name as typed.
    name: String,
  },
  /// Name isn't one of those that an option takes.
  #[error("there is no '{name}'. Use one of: {names}")]
  NoSuchName {
    /// Name as typed.
    name: String,
    /// Those that there are.
    names: String,
  },
  /// Edit would remove more items than there are.
  #[error("entry {entry} of the convoy only has {quantity}")]
  NotThatMany {
    /// Place in the convoy.
    entry: usize,
    /// How many there are.
    quantity: u8,
  },
  /// Edit was for a convoy entry, but didn't say what to change.
  #[error(
    "nothing to change about entry {entry}. Use --forge, or in Fates also --uses \
     or --weapon-name"
  )]
  NothingToChange {
    /// Place in the convoy.
    entry: usize,
  },
  /// Edit was for a convoy, but not for a certain one.
  #[error("each army has its own convoy. Pick one with --army")]
  NoArmy,
  /// Play time argument was not a duration.
  #[error("invalid play time '{input}': use hh:mm:ss or seconds")]
  InvalidPlayTime {
    /// Argument as typed.
    input: String,
  },
  /// Fire Emblem global save error occurred.
  #[error(transparent)]
  AwakeningGlobal(#[from] fedit_awakening::global::Error),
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
