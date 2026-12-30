//! Save slot modification command.
//!
//! Applies changes to a whole playthrough: money, difficulty, mode, and what
//! else the game's saves support.

use std::path;

use clap;
use fedit_awakening;
use fedit_core;
use fedit_echoes;
use fedit_fates;
use fedit_save;

use crate::cli::error;
use crate::cli::open;
use crate::cli::options;
use crate::cli::write;

/// CLI difficulty setting argument.
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum DifficultyArg {
  /// Normal difficulty.
  Normal,
  /// Hard difficulty.
  Hard,
  /// Lunatic difficulty (Awakening and Fates).
  Lunatic,
  /// Lunatic+ difficulty (Awakening).
  LunaticPlus,
}

impl DifficultyArg {
  /// Returns the Awakening difficulty.
  const fn awakening(self) -> fedit_awakening::Difficulty {
    match self {
      Self::Normal => fedit_awakening::Difficulty::Normal,
      Self::Hard => fedit_awakening::Difficulty::Hard,
      Self::Lunatic => fedit_awakening::Difficulty::Lunatic,
      Self::LunaticPlus => fedit_awakening::Difficulty::LunaticPlus,
    }
  }

  /// Returns the Fates difficulty, if the game has it.
  const fn fates(self) -> Option<fedit_fates::Difficulty> {
    match self {
      Self::Normal => Some(fedit_fates::Difficulty::Normal),
      Self::Hard => Some(fedit_fates::Difficulty::Hard),
      Self::Lunatic => Some(fedit_fates::Difficulty::Lunatic),
      Self::LunaticPlus => None,
    }
  }

  /// Returns the Echoes difficulty, if the game has it.
  const fn echoes(self) -> Option<fedit_echoes::Difficulty> {
    match self {
      Self::Normal => Some(fedit_echoes::Difficulty::Normal),
      Self::Hard => Some(fedit_echoes::Difficulty::Hard),
      Self::Lunatic | Self::LunaticPlus => None,
    }
  }
}

/// CLI game mode argument.
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum ModeArg {
  /// Fallen units are gone for good, unless a shrine in Echoes revives them.
  Classic,
  /// Fallen units return after the battle.
  Casual,
  /// Fallen units return the next turn (Fates).
  Phoenix,
}

impl ModeArg {
  /// Returns the Awakening mode, if the game has it.
  const fn awakening(self) -> Option<fedit_awakening::Mode> {
    match self {
      Self::Classic => Some(fedit_awakening::Mode::Classic),
      Self::Casual => Some(fedit_awakening::Mode::Casual),
      Self::Phoenix => None,
    }
  }

  /// Returns the Fates mode.
  const fn fates(self) -> fedit_fates::Mode {
    match self {
      Self::Classic => fedit_fates::Mode::Classic,
      Self::Casual => fedit_fates::Mode::Casual,
      Self::Phoenix => fedit_fates::Mode::Phoenix,
    }
  }

  /// Returns the Echoes mode, if the game has it.
  const fn echoes(self) -> Option<fedit_echoes::Mode> {
    match self {
      Self::Classic => Some(fedit_echoes::Mode::Classic),
      Self::Casual => Some(fedit_echoes::Mode::Casual),
      Self::Phoenix => None,
    }
  }
}

/// Arguments for the `edit` subcommand.
#[derive(Debug, clap::Args)]
pub struct EditArgs {
  /// Path to the save slot file to edit.
  pub file: path::PathBuf,
  /// New gold amount to set, up to 999,999. In Echoes, the gold marks that both
  /// armies share, up to 999.
  #[arg(long)]
  pub gold: Option<u32>,
  /// New amount of silver marks that both armies share, up to 9,999 (Echoes).
  #[arg(long)]
  pub silver: Option<u32>,
  /// New avatar name to set, up to 12 characters (Awakening and Fates).
  #[arg(long)]
  pub avatar_name: Option<String>,
  /// New difficulty setting to set.
  #[arg(long)]
  pub difficulty: Option<DifficultyArg>,
  /// New game mode to set.
  #[arg(long)]
  pub mode: Option<ModeArg>,
  /// Unlock a paralogue that the story has reached (Awakening and Fates, can be
  /// repeated).
  #[arg(long, value_name = "NUMBER")]
  pub unlock_paralogue: Vec<u8>,
  /// Lock an unlocked paralogue (Awakening and Fates, can be repeated).
  #[arg(long, value_name = "NUMBER")]
  pub lock_paralogue: Vec<u8>,
  /// New play time, up to 999:59:59, as "hh:mm:ss" or total seconds.
  #[arg(long)]
  pub play_time: Option<String>,
  /// Where and how to write the save.
  #[command(flatten)]
  pub write: write::WriteArgs,
}

impl EditArgs {
  /// Executes the edit command.
  ///
  /// # Errors
  ///
  /// Returns an error if the save file cannot be read or mutated.
  pub fn run(self) -> Result<(), error::Error> {
    match open::open(&self.file)? {
      fedit_core::SaveFile::Fates(save) => {
        let edits = self.fates_edits(&save)?;
        self.write.write(&self.file, *save, &edits)
      }
      fedit_core::SaveFile::Echoes(save) => {
        let edits = self.echoes_edits(&save)?;
        self.write.write(&self.file, *save, &edits)
      }
      other => {
        let save = other.into_awakening()?;
        let edits = self.awakening_edits(&save)?;
        self.write.write(&self.file, save, &edits)
      }
    }
  }

  /// Lists the edits to an Awakening save.
  fn awakening_edits(
    &self,
    save: &fedit_awakening::Save,
  ) -> Result<Vec<fedit_awakening::Edit>, error::Error> {
    let game = fedit_save::Game::Awakening;
    options::refuse(game, &[("--silver", self.silver.is_some())])?;
    let mut edits = Vec::new();
    if let Some(gold) = self.gold {
      edits.push(fedit_awakening::Edit::Gold(gold));
    }
    if let Some(ref name) = self.avatar_name {
      let mut avatar = save.avatar()?;
      avatar.name.clone_from(name);
      edits.push(fedit_awakening::Edit::Avatar(avatar));
    }
    if let Some(arg) = self.difficulty {
      edits.push(fedit_awakening::Edit::Difficulty(arg.awakening()));
    }
    if let Some(arg) = self.mode {
      let mode = options::require(game, "--mode", &arg, arg.awakening())?;
      edits.push(fedit_awakening::Edit::Mode(mode));
    }
    for (numbers, state) in [
      (
        &self.unlock_paralogue,
        fedit_awakening::ParalogueState::Unlocked,
      ),
      (
        &self.lock_paralogue,
        fedit_awakening::ParalogueState::Locked,
      ),
    ] {
      edits.extend(
        numbers
          .iter()
          .map(|&number| fedit_awakening::Edit::Paralogue { number, state }),
      );
    }
    let time = self.new_play_time()?;
    edits.extend(time.map(fedit_awakening::Edit::PlayTime));
    Ok(edits)
  }

  /// Lists the edits to a Fates save.
  fn fates_edits(
    &self,
    save: &fedit_fates::Save,
  ) -> Result<Vec<fedit_fates::Edit>, error::Error> {
    let game = fedit_save::Game::Fates;
    options::refuse(game, &[("--silver", self.silver.is_some())])?;
    let mut edits = Vec::new();
    if let Some(gold) = self.gold {
      edits.push(fedit_fates::Edit::Gold(gold));
    }
    if let Some(ref name) = self.avatar_name {
      let mut avatar = save.avatar().map_err(fedit_core::Error::from)?;
      avatar.name.clone_from(name);
      edits.push(fedit_fates::Edit::Avatar(avatar));
    }
    if let Some(arg) = self.difficulty {
      let difficulty =
        options::require(game, "--difficulty", &arg, arg.fates())?;
      edits.push(fedit_fates::Edit::Difficulty(difficulty));
    }
    if let Some(arg) = self.mode {
      edits.push(fedit_fates::Edit::Mode(arg.fates()));
    }
    for (numbers, state) in [
      (
        &self.unlock_paralogue,
        fedit_fates::ParalogueState::Unlocked,
      ),
      (&self.lock_paralogue, fedit_fates::ParalogueState::Locked),
    ] {
      let numbers = numbers.iter();
      edits.extend(
        numbers.map(|&number| fedit_fates::Edit::Paralogue { number, state }),
      );
    }
    let time = self.new_play_time()?;
    edits.extend(time.map(fedit_fates::Edit::PlayTime));
    Ok(edits)
  }

  /// Lists the edits to an Echoes save.
  fn echoes_edits(
    &self,
    save: &fedit_echoes::Save,
  ) -> Result<Vec<fedit_echoes::Edit>, error::Error> {
    let game = fedit_save::Game::Echoes;
    let not_there = [
      ("--avatar-name", self.avatar_name.is_some()),
      ("--unlock-paralogue", !self.unlock_paralogue.is_empty()),
      ("--lock-paralogue", !self.lock_paralogue.is_empty()),
    ];
    options::refuse(game, &not_there)?;
    let mut edits = Vec::new();
    if self.gold.is_some() || self.silver.is_some() {
      // What isn't named stays. An amount too large to store is over the limit
      // too, so the rule for that refuses it.
      let mut marks = save.joint_marks();
      let amount = |new: u32| u16::try_from(new).unwrap_or(u16::MAX);
      marks.gold = self.gold.map_or(marks.gold, amount);
      marks.silver = self.silver.map_or(marks.silver, amount);
      edits.push(fedit_echoes::Edit::JointMarks(marks));
    }
    if let Some(arg) = self.difficulty {
      let difficulty =
        options::require(game, "--difficulty", &arg, arg.echoes())?;
      edits.push(fedit_echoes::Edit::Difficulty(difficulty));
    }
    if let Some(arg) = self.mode {
      let mode = options::require(game, "--mode", &arg, arg.echoes())?;
      edits.push(fedit_echoes::Edit::Mode(mode));
    }
    let time = self.new_play_time()?;
    edits.extend(time.map(fedit_echoes::Edit::PlayTime));
    Ok(edits)
  }

  /// Reads the new play time, if there is one.
  fn new_play_time(
    &self,
  ) -> Result<Option<fedit_save::PlayTime>, error::Error> {
    let input = self.play_time.as_ref();
    let time = input.map(|input| {
      parse_play_time(input).ok_or_else(|| error::Error::InvalidPlayTime {
        input: input.clone(),
      })
    });
    time.transpose()
  }
}

/// Parses a duration, as "hh:mm:ss" or whole seconds.
fn parse_play_time(s: &str) -> Option<fedit_save::PlayTime> {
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
  Some(fedit_save::PlayTime::from_secs(secs))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_play_time_parsing() {
    let secs = |s| parse_play_time(s).map(fedit_save::PlayTime::as_secs);
    assert_eq!(secs("90"), Some(90));
    assert_eq!(secs("150:01:02"), Some(540_062));
    assert_eq!(secs("999:59:59"), Some(3_599_999));
    for bad in ["", "abc", "1:2", "1:60:00", "-1"] {
      assert_eq!(secs(bad), None, "{bad} is refused");
    }
  }
}
