//! Save slot modification command.
//!
//! Applies in-place mutations (gold, avatar name, difficulty) to save slots.

use std::fs;
use std::io;
use std::path;

use awakening;
use clap;

use crate::cli::error;
use crate::cli::write;

/// Longest play time the option accepts, in whole hours.
const MAX_HOURS: u32 = 999;

/// CLI difficulty setting argument.
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum DifficultyArg {
  /// Normal difficulty.
  Normal,
  /// Hard difficulty.
  Hard,
  /// Lunatic difficulty.
  Lunatic,
  /// Lunatic+ difficulty.
  LunaticPlus,
}

impl From<DifficultyArg> for awakening::Difficulty {
  fn from(arg: DifficultyArg) -> Self {
    match arg {
      DifficultyArg::Normal => Self::Normal,
      DifficultyArg::Hard => Self::Hard,
      DifficultyArg::Lunatic => Self::Lunatic,
      DifficultyArg::LunaticPlus => Self::LunaticPlus,
    }
  }
}

/// Arguments for the `edit` subcommand.
#[derive(Debug, clap::Args)]
pub struct EditArgs {
  /// Path to the save slot file to edit.
  pub file: path::PathBuf,
  /// New gold amount to set (clamped to 999,999).
  #[arg(long)]
  pub gold: Option<u32>,
  /// New avatar name to set.
  #[arg(long)]
  pub avatar_name: Option<String>,
  /// New difficulty setting to set.
  #[arg(long)]
  pub difficulty: Option<DifficultyArg>,
  /// New play time duration ("hh:mm:ss" or total seconds).
  #[arg(long)]
  pub play_time: Option<String>,
  /// Destination output path (defaults to in-place overwrite).
  #[arg(short, long)]
  pub output: Option<path::PathBuf>,
  /// Create a backup before mutating.
  #[arg(long)]
  pub backup: bool,
  /// Apply the suggested fix for every problem the edit causes.
  #[arg(long)]
  pub fix: bool,
}

impl EditArgs {
  /// Executes the edit command.
  ///
  /// # Errors
  ///
  /// Returns an error if the save file cannot be read or mutated.
  pub fn run(self) -> Result<(), error::Error> {
    if self.file.is_dir() {
      return Err(
        io::Error::new(
          io::ErrorKind::InvalidInput,
          "directories not supported; pass a single save slot file",
        )
        .into(),
      );
    }
    if self.backup
      && (self.output.is_none() || self.output.as_ref() == Some(&self.file))
    {
      let bak = self.file.with_extension("bak");
      fs::copy(&self.file, &bak)?;
      println!("Backup created at {}", bak.display());
    }

    let bytes = fs::read(&self.file)?;
    let mut slot = awakening::Save::from_bytes(&bytes)?;

    if let Some(gold) = self.gold {
      slot.set_gold(gold)?;
    }
    if let Some(ref name) = self.avatar_name {
      let mut avatar = slot.avatar_customization()?;
      avatar.name.clone_from(name);
      slot.set_avatar_customization(&avatar)?;
    }
    if let Some(diff) = self.difficulty {
      slot.set_difficulty(diff.into())?;
    }
    if let Some(ref input) = self.play_time {
      let time = parse_play_time(input).ok_or_else(|| {
        error::Error::InvalidPlayTime {
          input: input.clone(),
        }
      })?;
      slot.set_play_time(time);
    }

    let target = self.output.as_ref().unwrap_or(&self.file);
    write::check_and_write(slot, target, self.fix)
  }
}

/// Parses a duration of up to 999 hours, as "hh:mm:ss" or whole seconds.
fn parse_play_time(s: &str) -> Option<awakening::PlayTime> {
  let parts = s
    .split(':')
    .map(|part| part.parse().ok())
    .collect::<Option<Vec<u32>>>()?;
  let secs = match parts[..] {
    [secs] => secs,
    [h, m, s] if h <= MAX_HOURS && m < 60 && s < 60 => h * 3600 + m * 60 + s,
    _ => return None,
  };
  (secs < (MAX_HOURS + 1) * 3600)
    .then(|| awakening::PlayTime::from_secs(u64::from(secs)))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_play_time_parsing() {
    let secs = |s| parse_play_time(s).map(awakening::PlayTime::as_secs);
    assert_eq!(secs("90"), Some(90));
    assert_eq!(secs("150:01:02"), Some(540_062));
    assert_eq!(secs("999:59:59"), Some(3_599_999));
    for bad in ["", "abc", "1:2", "1:60:00", "1000:00:00", "3600000", "-1"] {
      assert_eq!(secs(bad), None, "{bad} is refused");
    }
  }
}
