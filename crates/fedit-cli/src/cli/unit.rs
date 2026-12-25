//! Character unit stat inspection and modification command.

use std::fs;
use std::io;
use std::path;

use awakening;
use awakening::roster::StatKind;
use awakening::roster::Unit;
use clap;
use fedit_core;

use crate::cli::error;
use crate::cli::open;
use crate::cli::view;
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
  ///
  /// # Errors
  ///
  /// Returns an error if the save file cannot be read, the unit isn't in it, or
  /// an edit is refused.
  pub fn run(self) -> Result<(), error::Error> {
    let file = open::open(&self.file)?;
    let stats = self.stats();
    if !stats.is_empty() {
      return self.edit(file.into_editable()?, &stats);
    }
    match file {
      fedit_core::SaveFile::Fates(save) => {
        let unit = self.find_unit(save.units(), |unit, name| {
          view::fates::unit_name(unit).eq_ignore_ascii_case(name)
            || unit.character().to_string().eq_ignore_ascii_case(name)
        })?;
        view::print_fields(&view::fates::unit(&save, unit));
      }
      fedit_core::SaveFile::Echoes(save) => {
        let unit = self.find_unit(save.units(), |unit, name| {
          unit.character().to_string().eq_ignore_ascii_case(name)
        })?;
        view::print_fields(&view::echoes::unit(unit));
      }
      other => self.show(&other.into_editable()?)?,
    }
    Ok(())
  }

  /// Lists the stats to change, with their new values.
  fn stats(&self) -> Vec<(StatKind, u8)> {
    [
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
    .filter_map(|(kind, total)| Some((kind, total?)))
    .collect()
  }

  /// Changes stats of an Awakening unit.
  fn edit(
    &self,
    slot: awakening::Save,
    stats: &[(StatKind, u8)],
  ) -> Result<(), error::Error> {
    let (id, unit) = self.find_awakening_unit(&slot)?;
    let name = unit.display_name();
    if self.backup
      && (self.output.is_none() || self.output.as_ref() == Some(&self.file))
    {
      let bak = self.file.with_extension("bak");
      fs::copy(&self.file, &bak)?;
      println!("Backup created at {}", bak.display());
    }
    let edits: Vec<awakening::Edit> = stats
      .iter()
      .map(|&(kind, total)| {
        awakening::Edit::Unit(id, awakening::UnitEdit::Stat(kind, total))
      })
      .collect();
    let dest = self.output.as_ref().unwrap_or(&self.file);
    write::edit_and_write(slot, &edits, dest, self.fix)?;
    println!("Updated {name} stats");
    Ok(())
  }

  /// Prints an Awakening unit.
  fn show(&self, slot: &awakening::Save) -> Result<(), error::Error> {
    let (_, u) = self.find_awakening_unit(slot)?;
    println!("Unit: {}  Class: {}", u.display_name(), u.class());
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

  /// Finds the Awakening unit that the arguments name.
  fn find_awakening_unit<'a>(
    &self,
    slot: &'a awakening::Save,
  ) -> Result<(awakening::check::UnitId, &'a Unit), error::Error> {
    self.find_unit(slot.player_units(), |(_, unit), name| {
      unit.display_name().eq_ignore_ascii_case(name)
    })
  }

  /// Finds the unit that the arguments name, by its place in the list that
  /// `roster` prints or by its name.
  fn find_unit<T>(
    &self,
    mut units: impl Iterator<Item = T>,
    is_named: impl Fn(&T, &str) -> bool,
  ) -> Result<T, error::Error> {
    let (unit, missing) = if let Some(index) = self.index {
      (units.nth(index), format!("unit index {index} out of range"))
    } else if let Some(ref name) = self.name {
      let found = units.find(|unit| is_named(unit, name));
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
    Ok(unit.ok_or_else(error)?)
  }
}
