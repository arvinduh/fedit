//! Support rank and marriage command.

use std::fs;
use std::io;
use std::path;

use awakening;
use awakening::Support;
use awakening::SupportRank;
use awakening::roster::Character;
use clap;
use serde_json;

use crate::cli::error;
use crate::cli::open;
use crate::cli::write;

/// CLI support rank argument.
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum RankArg {
  /// No rank.
  None,
  /// C rank.
  C,
  /// B rank.
  B,
  /// A rank.
  A,
  /// S rank, which marries the two.
  S,
}

impl From<RankArg> for SupportRank {
  fn from(arg: RankArg) -> Self {
    match arg {
      RankArg::None => Self::None,
      RankArg::C => Self::C,
      RankArg::B => Self::B,
      RankArg::A => Self::A,
      RankArg::S => Self::S,
    }
  }
}

/// Arguments for the `supports` subcommand.
#[derive(Debug, clap::Args)]
pub struct SupportsArgs {
  /// Path to save slot file.
  pub file: path::PathBuf,
  /// Character whose supports to list or change (case-insensitive).
  #[arg(short, long)]
  pub name: Option<String>,
  /// The other character of the support to change (case-insensitive).
  #[arg(short, long, requires = "name", requires = "rank")]
  pub with: Option<String>,
  /// New rank of the support.
  #[arg(short, long, requires = "with", ignore_case = true)]
  pub rank: Option<RankArg>,
  /// Output the supports as JSON.
  #[arg(long, conflicts_with = "rank")]
  pub json: bool,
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

impl SupportsArgs {
  /// Executes the supports command.
  ///
  /// # Errors
  ///
  /// Returns an error if the save file cannot be read or changed.
  pub fn run(self) -> Result<(), error::Error> {
    let save = open::open(&self.file)?.into_editable()?;
    let name = self.name.as_deref();
    let character = name.map(|n| find_character(&save, n)).transpose()?;
    if let (Some(a), Some(with), Some(rank)) =
      (character, &self.with, self.rank)
    {
      let b = find_character(&save, with)?;
      let rank = SupportRank::from(rank);
      return self.change(save, a, b, rank);
    }
    self.list(&save, character)
  }

  /// Changes one support and writes the save.
  fn change(
    &self,
    save: awakening::Save,
    a: Character,
    b: Character,
    rank: SupportRank,
  ) -> Result<(), error::Error> {
    if self.backup
      && (self.output.is_none() || self.output.as_ref() == Some(&self.file))
    {
      let bak = self.file.with_extension("bak");
      fs::copy(&self.file, &bak)?;
      println!("Backup created at {}", bak.display());
    }
    let edit = awakening::Edit::Support { a, b, rank };
    let target = self.output.as_ref().unwrap_or(&self.file);
    write::edit_and_write(save, &[edit], target, self.fix)?;
    println!("Set the support of {a} and {b} to {rank}");
    Ok(())
  }

  /// Prints the supports of one character, or of everyone.
  fn list(
    &self,
    save: &awakening::Save,
    character: Option<Character>,
  ) -> Result<(), error::Error> {
    let supports = match character {
      Some(character) => save.supports_of(character),
      None => every_support(save),
    };
    if self.json {
      let rows: Vec<serde_json::Value> = supports
        .iter()
        .map(|support| {
          serde_json::json!({
            "character": support.character.name(),
            "partner": support.partner.name(),
            "rank": support.rank.to_string(),
          })
        })
        .collect();
      println!("{}", serde_json::to_string_pretty(&rows)?);
      return Ok(());
    }
    println!("Rank  Characters");
    println!("----------------------------");
    for support in supports {
      println!(
        "{:<5} {} and {}",
        support.rank.to_string(),
        support.character,
        support.partner
      );
    }
    Ok(())
  }
}

/// Lists the supports of all characters, with each pair once.
fn every_support(save: &awakening::Save) -> Vec<Support> {
  let mut supports: Vec<Support> = Vec::new();
  for (_, unit) in save.player_units() {
    if !unit.character().is_unique() {
      continue;
    }
    for support in save.supports_of(unit.character()) {
      let is_listed = supports.iter().any(|s| {
        (s.character, s.partner) == (support.partner, support.character)
      });
      if !is_listed {
        supports.push(support);
      }
    }
  }
  supports
}

/// Finds a character in the army by the name that the save shows, or by the
/// character's usual name.
fn find_character(
  save: &awakening::Save,
  name: &str,
) -> Result<Character, error::Error> {
  save
    .player_units()
    .map(|(_, unit)| unit)
    .filter(|unit| unit.character().is_unique())
    .find(|unit| {
      unit.display_name().eq_ignore_ascii_case(name)
        || unit.name().eq_ignore_ascii_case(name)
    })
    .map(awakening::roster::Unit::character)
    .ok_or_else(|| {
      let missing = format!("character '{name}' not found in roster");
      io::Error::new(io::ErrorKind::NotFound, missing).into()
    })
}
