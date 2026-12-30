//! Support rank and marriage command.

mod echoes;
mod fates;

use std::io;
use std::path;

use clap;
use fedit_awakening;
use fedit_awakening::Character;
use fedit_awakening::Support;
use fedit_awakening::SupportRank;
use fedit_awakening::Unit;
use fedit_core;
use fedit_echoes;
use fedit_fates;
use fedit_save;
use serde_json;

use crate::cli::error;
use crate::cli::open;
use crate::cli::options;
use crate::cli::write;

/// CLI support rank argument.
#[derive(Clone, Copy, Debug, Eq, PartialEq, clap::ValueEnum)]
pub enum RankArg {
  /// No rank.
  None,
  /// C rank.
  C,
  /// B rank.
  B,
  /// A rank.
  A,
  /// A+ rank, which the first character has with the other one (Fates).
  #[value(name = "a+")]
  APlus,
  /// S rank, which marries the two.
  S,
}

impl From<RankArg> for SupportRank {
  fn from(arg: RankArg) -> Self {
    match arg {
      RankArg::None => Self::None,
      RankArg::C => Self::C,
      RankArg::B => Self::B,
      // A+ is stored on its own, for pairs with rank A.
      RankArg::A | RankArg::APlus => Self::A,
      RankArg::S => Self::S,
    }
  }
}

/// A support to print.
#[derive(Debug)]
struct Row {
  /// Name of a character.
  character: &'static str,
  /// Name of the other one.
  partner: &'static str,
  /// The rank they have.
  rank: String,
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
  /// Where and how to write the save.
  #[command(flatten)]
  pub write: write::WriteArgs,
}

impl SupportsArgs {
  /// Executes the supports command.
  ///
  /// # Errors
  ///
  /// Returns an error if the save file cannot be read or changed.
  pub fn run(self) -> Result<(), error::Error> {
    match open::open(&self.file)? {
      fedit_core::SaveFile::Fates(save) => self.run_on_fates(*save),
      fedit_core::SaveFile::Echoes(save) => self.run_on_echoes(*save),
      other => self.run_on_awakening(other.into_awakening()?),
    }
  }

  /// Runs the command on an Awakening save.
  fn run_on_awakening(
    &self,
    save: fedit_awakening::Save,
  ) -> Result<(), error::Error> {
    let name = self.name.as_deref();
    let character = name.map(|n| find_character(&save, n)).transpose()?;
    if let (Some(a), Some(with), Some(rank)) =
      (character, &self.with, self.rank)
    {
      let b = find_character(&save, with)?;
      let rank = without_a_plus(fedit_save::Game::Awakening, rank)?;
      let edit = fedit_awakening::Edit::Support { a, b, rank };
      self.write.write(&self.file, save, &[edit])?;
      println!("Set the support of {a} and {b} to {rank}");
      return Ok(());
    }
    let supports = match character {
      Some(character) => save.supports_of(character),
      None => every_support(&save),
    };
    let rows = supports.into_iter().map(|support| Row {
      character: support.character.name(),
      partner: support.partner.name(),
      rank: support.rank.to_string(),
    });
    self.print(&rows.collect::<Vec<_>>())
  }

  /// Runs the command on a Fates save.
  fn run_on_fates(&self, save: fedit_fates::Save) -> Result<(), error::Error> {
    let name = self.name.as_deref();
    let found = name.map(|n| fates::find_character(&save, n));
    let found = found.transpose()?;
    if let (Some(found), Some(with), Some(rank)) =
      (found, &self.with, self.rank)
    {
      let (_, a) = found;
      let (_, b) = fates::find_character(&save, with)?;
      let edits = fates::edits(&save, found, b, rank);
      self.write.write(&self.file, save, &edits)?;
      if rank == RankArg::APlus {
        println!("Gave {a} rank A+ with {b}");
      } else {
        let rank = SupportRank::from(rank);
        println!("Set the support of {a} and {b} to {rank}");
      }
      return Ok(());
    }
    let character = found.map(|(_, character)| character);
    self.print(&fates::rows(&save, character))
  }

  /// Runs the command on an Echoes save.
  fn run_on_echoes(
    &self,
    save: fedit_echoes::Save,
  ) -> Result<(), error::Error> {
    let name = self.name.as_deref();
    let character = name.map(echoes::find_character).transpose()?;
    if let (Some(a), Some(with), Some(rank)) =
      (character, &self.with, self.rank)
    {
      let b = echoes::find_character(with)?;
      let rank = without_a_plus(fedit_save::Game::Echoes, rank)?;
      let edit = fedit_echoes::Edit::Support { a, b, rank };
      self.write.write(&self.file, save, &[edit])?;
      println!("Set the support of {a} and {b} to {rank}");
      return Ok(());
    }
    self.print(&echoes::rows(&save, character))
  }

  /// Prints supports.
  fn print(&self, supports: &[Row]) -> Result<(), error::Error> {
    if self.json {
      let rows: Vec<serde_json::Value> = supports
        .iter()
        .map(|support| {
          serde_json::json!({
            "character": support.character,
            "partner": support.partner,
            "rank": support.rank,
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
        support.rank, support.character, support.partner
      );
    }
    Ok(())
  }
}

/// Returns the rank for a game that has no A+.
fn without_a_plus(
  game: fedit_save::Game,
  rank: RankArg,
) -> Result<SupportRank, error::Error> {
  let known = (rank != RankArg::APlus).then(|| SupportRank::from(rank));
  options::require(game, "--rank", &rank, known)
}

/// Lists the supports of all characters, with each pair once.
fn every_support(save: &fedit_awakening::Save) -> Vec<Support> {
  let mut supports: Vec<Support> = Vec::new();
  for (_, unit) in save.units() {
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
  save: &fedit_awakening::Save,
  name: &str,
) -> Result<Character, error::Error> {
  save
    .units()
    .map(|(_, unit)| unit)
    .filter(|unit| unit.character().is_unique())
    .find(|unit| {
      unit.name().eq_ignore_ascii_case(name)
        || unit.character().name().eq_ignore_ascii_case(name)
    })
    .map(Unit::character)
    .ok_or_else(|| {
      let missing = format!("character '{name}' not found in roster");
      io::Error::new(io::ErrorKind::NotFound, missing).into()
    })
}
