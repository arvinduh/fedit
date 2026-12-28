//! Why something the person asked for didn't happen.

use fedit_awakening::Group;
use fedit_awakening::check;
use fedit_awakening::global;
use fedit_awakening::save;
use thiserror;

/// Why a file couldn't be opened, changed or saved.
#[derive(Debug, thiserror::Error)]
pub enum Error {
  /// A file couldn't be read or written.
  #[error(transparent)]
  Core(#[from] fedit_core::Error),
  /// The save refused a change.
  #[error("{}", explain(.0))]
  Save(#[from] save::Error),
  /// The file that all slots share refused a change.
  #[error(transparent)]
  Global(#[from] global::Error),
  /// The folder has no save that can be opened, only the shared file.
  #[error("There is no chapter or battle save in this folder.")]
  NoSlots,
  /// The screen asked for something that isn't there.
  #[error("There is no {0} here.")]
  Missing(&'static str),
  /// There are changes that opening another save would lose.
  #[error("Save or undo your changes first.")]
  Unsaved,
}

/// Words a refusal for the person who asked, leaving out the fixes that the
/// command line offers.
fn explain(error: &save::Error) -> String {
  let save::Error::Rejected(rejected) = error else {
    return capitalize(&error.to_string());
  };
  let problems: Vec<String> = rejected.blocking().map(describe).collect();
  problems.join(". ")
}

/// Words a problem, without the place that tells units with one name apart.
fn describe(problem: &check::Problem) -> String {
  let subject = without_place(&problem.subject);
  capitalize(&format!("{subject}: {}", problem.detail))
}

/// Removes the place in the save from the name of a unit.
pub(crate) fn without_place(subject: &str) -> &str {
  let place = |group: Group| subject.rfind(&format!(" ({group}, unit "));
  let end = Group::ALL.into_iter().find_map(place);
  &subject[..end.unwrap_or(subject.len())]
}

/// Starts a sentence with a capital.
pub(crate) fn capitalize(text: &str) -> String {
  let mut chars = text.chars();
  chars.next().map_or_else(String::new, |first| {
    first.to_uppercase().chain(chars).collect()
  })
}
