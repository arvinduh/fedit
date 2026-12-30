//! Save file inspection command.
//!
//! Parses and validates Nintendo 3DS Fire Emblem save files, printing
//! header metadata, play statistics, and CRC-32 integrity status.

use std::path;

use clap;
use fedit_awakening;
use fedit_core;
use fedit_save;

use crate::cli::error;
use crate::cli::open;
use crate::cli::view;

/// Arguments for the `inspect` subcommand.
#[derive(Debug, clap::Args)]
pub struct InspectArgs {
  /// Path to the save file or archive directory to inspect.
  pub file: path::PathBuf,
}

impl InspectArgs {
  /// Executes the inspect command.
  ///
  /// # Errors
  ///
  /// Returns an error if the save file cannot be read or validated.
  pub fn run(self) -> Result<(), error::Error> {
    let slot = match open::open(&self.file)? {
      fedit_core::SaveFile::Awakening(slot) => slot,
      fedit_core::SaveFile::AwakeningGlobal(global) => {
        view::print_fields(&[
          ("Game", fedit_save::Game::Awakening.to_string()),
          ("Container Kind", "Global".to_string()),
          (
            "Decompressed Size",
            format!("{} bytes", global.payload_len()),
          ),
          ("CRC-32", "Valid".to_string()),
        ]);
        return Ok(());
      }
      fedit_core::SaveFile::Fates(save) => {
        view::print_fields(&view::fates::summary(&save));
        return Ok(());
      }
      fedit_core::SaveFile::Echoes(save) => {
        view::print_fields(&view::echoes::summary(&save));
        return Ok(());
      }
    };
    let p = slot.preview();
    view::print_fields(&[
      ("Game", fedit_save::Game::Awakening.to_string()),
      ("Container Kind", "Slot Save".to_string()),
      ("Avatar", p.avatar_name()),
      ("Chapter", fedit_core::saveset::chapter_name(p)),
      ("Difficulty", slot.difficulty().to_string()),
      ("Mode", slot.mode().to_string()),
      ("Gold", slot.gold().to_string()),
      ("Play Time", slot.play_time().to_string()),
      ("Roster Count", slot.units().count().to_string()),
      ("Paralogues", describe_paralogues(&slot)),
      ("CRC-32", "Valid".to_string()),
    ]);
    Ok(())
  }
}

/// Lists the paralogues that are unlocked or completed.
fn describe_paralogues(save: &fedit_awakening::Save) -> String {
  let numbers = |state| -> Vec<u8> {
    let paralogues = save.paralogues().filter(|&(_, own)| own == state);
    paralogues.map(|(number, _)| number).collect()
  };
  view::paralogues(
    &numbers(fedit_awakening::ParalogueState::Completed),
    &numbers(fedit_awakening::ParalogueState::Unlocked),
  )
}
