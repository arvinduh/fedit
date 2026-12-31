//! Why something the person asked for didn't happen.

use std::fmt;

use fedit_awakening::global;
use fedit_awakening::save;
use fedit_save::problem;
use thiserror;

/// Why a file couldn't be opened, changed or saved.
#[derive(Debug, thiserror::Error)]
pub enum Error {
  /// A file couldn't be read or written.
  #[error("{}", capitalize(&.0.to_string()))]
  Core(#[from] fedit_core::Error),
  /// An Awakening save refused a change.
  #[error("{}", explain(.0, match .0 {
    save::Error::Rejected(rejected) => Some(rejected),
    _ => None,
  }))]
  Awakening(#[from] save::Error),
  /// A Fates save refused a change.
  #[error("{}", explain(.0, match .0 {
    fedit_fates::Error::Rejected(rejected) => Some(rejected),
    _ => None,
  }))]
  Fates(#[from] fedit_fates::Error),
  /// An Echoes save refused a change.
  #[error("{}", explain(.0, match .0 {
    fedit_echoes::Error::Rejected(rejected) => Some(rejected),
    _ => None,
  }))]
  Echoes(#[from] fedit_echoes::Error),
  /// The file that all slots share refused a change.
  #[error(transparent)]
  Global(#[from] global::Error),
  /// The folder has no save that can be opened, only the shared file.
  #[error("There is no chapter or battle save in this folder.")]
  NoSlots,
  /// The screen asked for something that isn't there.
  #[error("There is no {0} here.")]
  Missing(&'static str),
  /// The screen asked for a change that fedit can't make in this game's saves.
  #[error("fedit can’t change that in this game yet.")]
  NotYet,
  /// There are changes that opening another save would lose.
  #[error("Save or undo your changes first.")]
  Unsaved,
}

/// Words a refusal for the person who asked, leaving out the fixes that the
/// command line offers.
fn explain<R, E>(
  error: &impl fmt::Display,
  rejected: Option<&problem::Rejected<R, E>>,
) -> String {
  let Some(rejected) = rejected else {
    return capitalize(&typeset(&error.to_string()));
  };
  let problems: Vec<String> = rejected.blocking().map(describe).collect();
  problems.join(". ")
}

/// Words a problem, without the place that tells units with one name apart.
fn describe<R, E>(problem: &problem::Problem<R, E>) -> String {
  let subject = without_place(&problem.subject);
  capitalize(&format!("{subject}: {}", typeset(&problem.detail)))
}

/// Gives a text from a game's crate the apostrophes that the screens have.
pub(crate) fn typeset(text: &str) -> String {
  text.replace('\'', "’")
}

/// Removes the place in the save from the name of a unit, such as
/// "Chrom (Camp, unit 0)".
pub(crate) fn without_place(subject: &str) -> &str {
  match subject.rsplit_once(" (") {
    Some((name, place)) if place.contains(", unit ") => name,
    _ => subject,
  }
}

/// Starts a sentence with a capital.
pub(crate) fn capitalize(text: &str) -> String {
  let mut chars = text.chars();
  chars.next().map_or_else(String::new, |first| {
    first.to_uppercase().chain(chars).collect()
  })
}
