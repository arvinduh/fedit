//! Character unit roster inspection command.

use std::path;

use clap;
use fedit_core;
use serde_json;

use crate::cli::error;
use crate::cli::open;
use crate::cli::view;

/// Arguments for the `roster` subcommand.
#[derive(Debug, clap::Args)]
pub struct RosterArgs {
  /// Path to save slot file.
  pub file: path::PathBuf,
  /// Output roster as JSON.
  #[arg(long)]
  pub json: bool,
}

impl RosterArgs {
  /// Executes the roster command.
  ///
  /// # Errors
  ///
  /// Returns an error if the save file cannot be read or parsed.
  pub fn run(self) -> Result<(), error::Error> {
    let slot = match open::open(&self.file)? {
      fedit_core::SaveFile::Fates(save) => {
        return view::fates::print_roster(&save, self.json);
      }
      fedit_core::SaveFile::Echoes(save) => {
        return view::echoes::print_roster(&save, self.json);
      }
      other => other.into_awakening()?,
    };
    if self.json {
      let rows: Vec<serde_json::Value> = slot
        .player_units()
        .enumerate()
        .map(|(i, (id, u))| {
          serde_json::json!({
            "index": i,
            "group": id.group.to_string(),
            "name": u.display_name(),
            "class": u.class().name(),
            "hp": u.hp.total(),
            "strength": u.strength.total(),
            "magic": u.magic.total(),
            "skill": u.skill.total(),
            "speed": u.speed.total(),
            "luck": u.luck.total(),
            "defense": u.defense.total(),
            "resistance": u.resistance.total(),
          })
        })
        .collect();
      println!("{}", serde_json::to_string_pretty(&rows)?);
      return Ok(());
    }
    println!(
      "Idx  Unit Name       Class          HP Str Mag Skl Spd Lck Def Res"
    );
    println!(
      "------------------------------------------------------------------"
    );
    for (i, (_, u)) in slot.player_units().enumerate() {
      let name = u.display_name();
      let class_name = u.class().name();
      println!(
        "{i:3}  {:<15} {:<14} {:3} {:3} {:3} {:3} {:3} {:3} {:3} {:3}",
        name,
        class_name,
        u.hp.total(),
        u.strength.total(),
        u.magic.total(),
        u.skill.total(),
        u.speed.total(),
        u.luck.total(),
        u.defense.total(),
        u.resistance.total()
      );
    }
    Ok(())
  }
}
