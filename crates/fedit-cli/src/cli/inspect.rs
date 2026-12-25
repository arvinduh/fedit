//! Save file inspection command.
//!
//! Parses and validates Nintendo 3DS Fire Emblem save files, printing
//! header metadata, play statistics, and CRC-32 integrity status.

use std::path;

use awakening;
use clap;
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
      ("Chapter", p.chapter_title()),
      (
        "Difficulty",
        p.difficulty()
          .map_or_else(|| "Unknown".to_string(), |d| d.to_string()),
      ),
      ("Mode", p.mode().to_string()),
      ("Gold", slot.gold().to_string()),
      ("Play Time", p.play_time().to_string()),
      ("Roster Count", slot.player_units().count().to_string()),
      ("Paralogues", describe_paralogues(&slot)),
      ("CRC-32", "Valid".to_string()),
    ]);
    Ok(())
  }
}

/// Lists the paralogues that are unlocked or completed.
fn describe_paralogues(save: &awakening::Save) -> String {
  let states = [
    (awakening::ParalogueState::Completed, "completed"),
    (awakening::ParalogueState::Unlocked, "unlocked"),
  ];
  let parts: Vec<String> = states
    .into_iter()
    .filter_map(|(state, label)| {
      let numbers: Vec<String> = save
        .paralogues()
        .filter(|&(_, s)| s == state)
        .map(|(number, _)| number.to_string())
        .collect();
      (!numbers.is_empty()).then(|| format!("{} {label}", numbers.join(", ")))
    })
    .collect();
  if parts.is_empty() {
    "None".to_string()
  } else {
    parts.join("; ")
  }
}
