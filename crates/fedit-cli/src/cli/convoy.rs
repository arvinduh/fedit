//! Convoy storage inspection command.

use std::path;

use awakening;
use clap;
use fedit_core;
use serde_json;

use crate::cli::error;
use crate::cli::open;
use crate::cli::view;
use crate::cli::write;

/// Arguments for the `convoy` subcommand.
#[derive(Debug, clap::Args)]
pub struct ConvoyArgs {
  /// Path to save slot file.
  pub file: path::PathBuf,
  /// Target convoy item identifier to mutate.
  #[arg(long, visible_alias = "slot", alias = "item-id")]
  pub item: Option<u16>,
  /// New uses count for the target convoy item.
  #[arg(long)]
  pub uses: Option<u16>,
  /// Output convoy storage as JSON.
  #[arg(long)]
  pub json: bool,
  /// Where and how to write the save.
  #[command(flatten)]
  pub write: write::WriteArgs,
}

impl ConvoyArgs {
  /// Executes the convoy command.
  ///
  /// # Errors
  ///
  /// Returns an error if the save file cannot be read or parsed.
  pub fn run(self) -> Result<(), error::Error> {
    if let (Some(target), Some(uses)) = (self.item, self.uses) {
      let slot = open::open(&self.file)?.into_awakening()?;
      let edit = awakening::Edit::Convoy {
        item: awakening::convoy::ItemType::from_id(target),
        uses,
      };
      self.write.write(&self.file, slot, &[edit])?;
      println!("Updated convoy item {target} uses to {uses}");
      return Ok(());
    }
    let slot = match open::open(&self.file)? {
      fedit_core::SaveFile::Fates(save) => {
        return view::fates::print_convoy(&save, self.json);
      }
      fedit_core::SaveFile::Echoes(save) => {
        return view::echoes::print_convoy(&save, self.json);
      }
      other => other.into_awakening()?,
    };
    if self.json {
      let rows: Vec<serde_json::Value> = slot
        .convoy()
        .iter()
        .map(|it| {
          serde_json::json!({
            "item_id": it.id(),
            "name": it.item_type().name(),
            "uses": it.durability(),
          })
        })
        .collect();
      println!("{}", serde_json::to_string_pretty(&rows)?);
      return Ok(());
    }
    println!("Item ID  Uses  Name");
    println!("-----------------------------------");
    for it in slot.convoy() {
      println!(
        "{:7}   {:4}  {}",
        it.id(),
        it.durability(),
        it.item_type().name()
      );
    }
    Ok(())
  }
}
