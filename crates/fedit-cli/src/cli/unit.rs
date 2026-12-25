//! Character unit stat inspection and modification command.

use std::fs;
use std::io;
use std::path;

use awakening;
use awakening::roster::StatKind;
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
    let slot = awakening::Save::from_bytes(&fs::read(&self.file)?)?;
    let index = self.find_unit(&slot)?;
    let u = &slot.roster()[index];
    let id = awakening::check::UnitId::camp(index);
    let edits: Vec<awakening::Edit> = [
      (StatKind::Hp, self.hp),
      (StatKind::Strength, self.strength),
      (StatKind::Magic, self.magic),
      (StatKind::Skill, self.skill),
      (StatKind::Speed, self.speed),
      (StatKind::Luck, self.luck),
      (StatKind::Defense, self.defense),
      (StatKind::Resist, self.resistance),
    ]
    .into_iter()
    .filter_map(|(kind, total)| {
      let edit = awakening::UnitEdit::Stat(kind, total?);
      Some(awakening::Edit::Unit(id, edit))
    })
    .collect();
    if !edits.is_empty() {
      let character = u.character();
      let dest = self.output.as_ref().unwrap_or(&self.file);
      write::edit_and_write(slot, &edits, dest, self.fix)?;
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

  /// Finds the unit that the arguments name, as an index in the camp.
  fn find_unit(&self, slot: &awakening::Save) -> Result<usize, error::Error> {
    let roster = slot.roster();
    let (index, missing) = if let Some(index) = self.index {
      let found = (index < roster.len()).then_some(index);
      (found, format!("unit index {index} out of range"))
    } else if let Some(ref name) = self.name {
      let found = roster
        .iter()
        .position(|u| u.name().eq_ignore_ascii_case(name));
      (found, format!("character '{name}' not found in roster"))
    } else {
      return Err(
        io::Error::new(
          io::ErrorKind::InvalidInput,
          "must specify --index or --name",
        )
        .into(),
      );
    };
    let error = || io::Error::new(io::ErrorKind::NotFound, missing);
    Ok(index.ok_or_else(error)?)
  }
}
