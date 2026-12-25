//! Options that only work on the saves of some games.

use clap;
use fedit_save;

use crate::cli::error;

/// Refuses the first option in use that a game's saves don't support.
///
/// Each option comes with whether it was used.
///
/// # Errors
///
/// Fails if any was used.
pub fn refuse(
  game: fedit_save::Game,
  options: &[(&str, bool)],
) -> Result<(), error::Error> {
  match options.iter().find(|(_, is_used)| *is_used) {
    Some((option, _)) => Err(error::Error::NotAvailable {
      option: (*option).to_string(),
      game,
    }),
    None => Ok(()),
  }
}

/// Returns what the value of an option stands for in a game.
///
/// # Errors
///
/// Fails if `meaning` is `None`, because the game has nothing like it.
pub fn require<T>(
  game: fedit_save::Game,
  option: &str,
  value: &impl clap::ValueEnum,
  meaning: Option<T>,
) -> Result<T, error::Error> {
  meaning.ok_or_else(|| {
    let name = value.to_possible_value();
    let name = name.map(|value| format!(" {}", value.get_name()));
    error::Error::NotAvailable {
      option: format!("{option}{}", name.unwrap_or_default()),
      game,
    }
  })
}
