//! Character unit stat inspection and modification command.

use std::fs;
use std::io;
use std::path;

use awakening;
use clap;

use crate::cli::error;
use crate::cli::write;

/// Arguments for the `unit` subcommand.
#[derive(Debug, clap::Args)]
pub struct UnitArgs {
  /// Path to save file or archive directory.
  pub file: path::PathBuf,
  /// Target unit roster index.
  #[arg(long)]
  pub index: Option<usize>,
  /// Target unit character name (case-insensitive).
  #[arg(short, long)]
  pub name: Option<String>,
  /// New max hit points stat.
  #[arg(long)]
  pub hp: Option<u8>,
  /// New strength stat.
  #[arg(long)]
  pub strength: Option<u8>,
  /// New magic stat.
  #[arg(long)]
  pub magic: Option<u8>,
  /// New skill stat.
  #[arg(long)]
  pub skill: Option<u8>,
  /// New speed stat.
  #[arg(long)]
  pub speed: Option<u8>,
  /// New luck stat.
  #[arg(long)]
  pub luck: Option<u8>,
  /// New defense stat.
  #[arg(long)]
  pub defense: Option<u8>,
  /// New resistance stat.
  #[arg(long)]
  pub resistance: Option<u8>,
  /// Destination output path.
  #[arg(short, long)]
  pub output: Option<path::PathBuf>,
  /// Create a backup before mutating.
  #[arg(long)]
  pub backup: bool,
  /// Apply the suggested fix for every problem the edit causes.
  #[arg(long)]
  pub fix: bool,
}

impl UnitArgs {
  /// Executes the unit command.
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
    let mut slot = awakening::Save::from_bytes(&fs::read(&self.file)?)?;
    let u = if let Some(idx) = self.index {
      slot.roster.get_mut(idx).ok_or_else(|| {
        io::Error::new(
          io::ErrorKind::NotFound,
          format!("unit index {idx} out of range"),
        )
      })?
    } else if let Some(ref target) = self.name {
      slot.find_unit_by_name_mut(target).ok_or_else(|| {
        io::Error::new(
          io::ErrorKind::NotFound,
          format!("character '{target}' not found in roster"),
        )
      })?
    } else {
      return Err(
        io::Error::new(
          io::ErrorKind::InvalidInput,
          "must specify --index or --name",
        )
        .into(),
      );
    };
    let mut m = false;
    if let Some(v) = self.hp {
      u.hp.set_total(v)?;
      m = true;
    }
    if let Some(v) = self.strength {
      u.strength.set_total(v)?;
      m = true;
    }
    if let Some(v) = self.magic {
      u.magic.set_total(v)?;
      m = true;
    }
    if let Some(v) = self.skill {
      u.skill.set_total(v)?;
      m = true;
    }
    if let Some(v) = self.speed {
      u.speed.set_total(v)?;
      m = true;
    }
    if let Some(v) = self.luck {
      u.luck.set_total(v)?;
      m = true;
    }
    if let Some(v) = self.defense {
      u.defense.set_total(v)?;
      m = true;
    }
    if let Some(v) = self.resistance {
      u.resistance.set_total(v)?;
      m = true;
    }
    let character = u.character();
    if m {
      let dest = self.output.as_ref().unwrap_or(&self.file);
      write::check_and_write(slot, dest, self.fix)?;
      println!("Updated {character} stats");
      return Ok(());
    }
    println!("Unit: {}  Class: {}", u.character(), u.class());
    println!(
      "HP:  {:2}  Str: {:2}  Mag: {:2}  Skl: {:2}",
      u.hp.total(),
      u.strength.total(),
      u.magic.total(),
      u.skill.total()
    );
    println!(
      "Spd: {:2}  Lck: {:2}  Def: {:2}  Res: {:2}",
      u.speed.total(),
      u.luck.total(),
      u.defense.total(),
      u.resistance.total()
    );
    Ok(())
  }
}
