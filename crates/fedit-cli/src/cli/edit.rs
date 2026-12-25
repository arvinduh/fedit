//! Save slot modification command.
//!
//! Applies in-place mutations (gold, avatar name, difficulty, mode, paralogues)
//! to save slots.

use std::fs;
use std::path;

use awakening;
use clap;

use crate::cli::error;
use crate::cli::open;
use crate::cli::write;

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

/// CLI game mode argument.
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum ModeArg {
  /// Fallen units are gone for good.
  Classic,
  /// Fallen units return after the battle.
  Casual,
}

impl From<ModeArg> for awakening::GameMode {
  fn from(arg: ModeArg) -> Self {
    match arg {
      ModeArg::Classic => Self::Classic,
      ModeArg::Casual => Self::Casual,
    }
  }
}

/// Arguments for the `edit` subcommand.
#[derive(Debug, clap::Args)]
pub struct EditArgs {
  /// Path to the save slot file to edit.
  pub file: path::PathBuf,
  /// New gold amount to set, up to 999,999.
  #[arg(long)]
  pub gold: Option<u32>,
  /// New avatar name to set.
  #[arg(long)]
  pub avatar_name: Option<String>,
  /// New difficulty setting to set.
  #[arg(long)]
  pub difficulty: Option<DifficultyArg>,
  /// New game mode to set.
  #[arg(long)]
  pub mode: Option<ModeArg>,
  /// Unlock a paralogue that the story has reached (can be repeated).
  #[arg(long, value_name = "NUMBER")]
  pub unlock_paralogue: Vec<u8>,
  /// Lock an unlocked paralogue (can be repeated).
  #[arg(long, value_name = "NUMBER")]
  pub lock_paralogue: Vec<u8>,
  /// New play time, up to 999:59:59 ("hh:mm:ss" or total seconds).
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
    let slot = open::open(&self.file)?.into_editable()?;
    if self.backup
      && (self.output.is_none() || self.output.as_ref() == Some(&self.file))
    {
      let bak = self.file.with_extension("bak");
      fs::copy(&self.file, &bak)?;
      println!("Backup created at {}", bak.display());
    }

    let mut edits = Vec::new();
    if let Some(gold) = self.gold {
      edits.push(awakening::Edit::Gold(gold));
    }
    if let Some(ref name) = self.avatar_name {
      let mut avatar = slot.avatar_customization()?;
      avatar.name.clone_from(name);
      edits.push(awakening::Edit::Avatar(avatar));
    }
    if let Some(diff) = self.difficulty {
      edits.push(awakening::Edit::Difficulty(diff.into()));
    }
    if let Some(mode) = self.mode {
      edits.push(awakening::Edit::Mode(mode.into()));
    }
    for (numbers, state) in [
      (&self.unlock_paralogue, awakening::ParalogueState::Unlocked),
      (&self.lock_paralogue, awakening::ParalogueState::Locked),
    ] {
      edits.extend(
        numbers
          .iter()
          .map(|&number| awakening::Edit::Paralogue { number, state }),
      );
    }
    if let Some(ref input) = self.play_time {
      let time = parse_play_time(input).ok_or_else(|| {
        error::Error::InvalidPlayTime {
          input: input.clone(),
        }
      })?;
      edits.push(awakening::Edit::PlayTime(time));
    }

    let target = self.output.as_ref().unwrap_or(&self.file);
    write::edit_and_write(slot, &edits, target, self.fix)
  }
}

/// Parses a duration, as "hh:mm:ss" or whole seconds.
fn parse_play_time(s: &str) -> Option<awakening::PlayTime> {
  let parts = s
    .split(':')
    .map(|part| part.parse().ok())
    .collect::<Option<Vec<u32>>>()?;
  let secs = match parts[..] {
    [secs] => u64::from(secs),
    [h, m, s] if m < 60 && s < 60 => {
      u64::from(h) * 3600 + u64::from(m * 60 + s)
    }
    _ => return None,
  };
  Some(awakening::PlayTime::from_secs(secs))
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
    for bad in ["", "abc", "1:2", "1:60:00", "-1"] {
      assert_eq!(secs(bad), None, "{bad} is refused");
    }
  }
}
