//! Character unit stat inspection and modification command.

use std::io;
use std::path;

use awakening;
use awakening::roster::StatKind;
use awakening::roster::Unit;
use clap;
use fedit_core;
use fedit_echoes;
use fedit_fates;
use fedit_fates::skill;
use fedit_save;

use crate::cli::error;
use crate::cli::open;
use crate::cli::options;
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
  /// New level.
  #[arg(long)]
  pub level: Option<u8>,
  /// New experience towards the next level.
  #[arg(long)]
  pub exp: Option<u8>,
  /// New max hit points stat (Awakening, as are the other stats).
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
  /// Learned skills to equip in place of the current ones, separated by commas.
  /// Pass "" to equip none (Fates).
  #[arg(long, value_name = "NAMES", value_delimiter = ',')]
  pub equip_skills: Option<Vec<String>>,
  /// Inventory slot of the weapon to forge, from 0 (Fates).
  #[arg(long, requires = "forge")]
  pub slot: Option<usize>,
  /// New forge level of the weapon in the slot, up to 7 (Fates).
  #[arg(long, value_name = "LEVEL", requires = "slot")]
  pub forge: Option<u8>,
  /// Where and how to write the save.
  #[command(flatten)]
  pub write: write::WriteArgs,
}

impl UnitArgs {
  /// Executes the unit command.
  ///
  /// # Errors
  ///
  /// Returns an error if the save file cannot be read, the unit isn't in it, or
  /// an edit is refused.
  pub fn run(self) -> Result<(), error::Error> {
    match open::open(&self.file)? {
      fedit_core::SaveFile::Fates(save) => self.run_on_fates(*save),
      fedit_core::SaveFile::Echoes(save) => self.run_on_echoes(*save),
      other => self.run_on_awakening(other.into_awakening()?),
    }
  }

  /// Shows or changes an Awakening unit.
  fn run_on_awakening(
    &self,
    save: awakening::Save,
  ) -> Result<(), error::Error> {
    options::refuse(fedit_save::Game::Awakening, &self.only_fates())?;
    let mut edits: Vec<awakening::UnitEdit> = Vec::new();
    edits.extend(self.level.map(awakening::UnitEdit::Level));
    edits.extend(self.exp.map(awakening::UnitEdit::Exp));
    edits.extend(self.stats().into_iter().filter_map(|(kind, _, total)| {
      Some(awakening::UnitEdit::Stat(kind, total?))
    }));
    let units = save.player_units();
    let (_, (id, unit)) =
      self.find_unit(units, &edits, |(_, unit), name| {
        unit.display_name().eq_ignore_ascii_case(name)
      })?;
    if edits.is_empty() {
      show(unit);
      return Ok(());
    }
    let name = unit.display_name();
    let edits: Vec<awakening::Edit> = edits
      .into_iter()
      .map(|edit| awakening::Edit::Unit(id, edit))
      .collect();
    self.write.write(&self.file, save, &edits)?;
    println!("Updated {name}");
    Ok(())
  }

  /// Shows or changes a Fates unit.
  fn run_on_fates(
    &self,
    save: fedit_fates::ChapterSave,
  ) -> Result<(), error::Error> {
    options::refuse(fedit_save::Game::Fates, &self.stat_options())?;
    let mut edits: Vec<fedit_fates::UnitEdit> = Vec::new();
    edits.extend(self.level.map(fedit_fates::UnitEdit::Level));
    edits.extend(self.exp.map(fedit_fates::UnitEdit::Exp));
    if let Some(ref names) = self.equip_skills {
      let names = names.iter().map(|name| name.trim());
      let skills = names
        .filter(|name| !name.is_empty())
        .map(find_skill)
        .collect::<Result<_, _>>()?;
      edits.push(fedit_fates::UnitEdit::Skills(skills));
    }
    if let (Some(slot), Some(level)) = (self.slot, self.forge) {
      edits.push(fedit_fates::UnitEdit::Forge { slot, level });
    }
    let units = save.units();
    let (index, unit) = self.find_unit(units, &edits, |unit, name| {
      unit.name().eq_ignore_ascii_case(name)
        || unit.character().to_string().eq_ignore_ascii_case(name)
    })?;
    if edits.is_empty() {
      view::print_fields(&view::fates::unit(&save, unit));
      return Ok(());
    }
    let name = unit.name();
    let id = fedit_fates::roster::UnitId(index);
    let edits: Vec<fedit_fates::Edit> = edits
      .into_iter()
      .map(|edit| fedit_fates::Edit::Unit(id, edit))
      .collect();
    self.write.write(&self.file, save, &edits)?;
    println!("Updated {name}");
    Ok(())
  }

  /// Shows or changes an Echoes unit.
  fn run_on_echoes(
    &self,
    save: fedit_echoes::ChapterSave,
  ) -> Result<(), error::Error> {
    let game = fedit_save::Game::Echoes;
    options::refuse(game, &self.stat_options())?;
    options::refuse(game, &self.only_fates())?;
    let mut edits: Vec<fedit_echoes::UnitEdit> = Vec::new();
    edits.extend(self.level.map(fedit_echoes::UnitEdit::Level));
    edits.extend(self.exp.map(fedit_echoes::UnitEdit::Exp));
    let units = save.units();
    let (index, unit) = self.find_unit(units, &edits, |unit, name| {
      unit.character().to_string().eq_ignore_ascii_case(name)
    })?;
    if edits.is_empty() {
      view::print_fields(&view::echoes::unit(unit));
      return Ok(());
    }
    let name = unit.character();
    let id = fedit_echoes::roster::UnitId(index);
    let edits: Vec<fedit_echoes::Edit> = edits
      .into_iter()
      .map(|edit| fedit_echoes::Edit::Unit(id, edit))
      .collect();
    self.write.write(&self.file, save, &edits)?;
    println!("Updated {name}");
    Ok(())
  }

  /// Lists the stats with their options, and the new totals of those to change.
  const fn stats(&self) -> [(StatKind, &'static str, Option<u8>); 8] {
    [
      (StatKind::Hp, "--hp", self.hp),
      (StatKind::Strength, "--strength", self.strength),
      (StatKind::Magic, "--magic", self.magic),
      (StatKind::Skill, "--skill", self.skill),
      (StatKind::Speed, "--speed", self.speed),
      (StatKind::Luck, "--luck", self.luck),
      (StatKind::Defense, "--defense", self.defense),
      (StatKind::Resist, "--resistance", self.resistance),
    ]
  }

  /// Lists the options for stats, with whether each was used.
  ///
  /// Fates and Echoes saves lack the base stats, so totals can't be set there.
  fn stat_options(&self) -> [(&'static str, bool); 8] {
    self
      .stats()
      .map(|(_, option, total)| (option, total.is_some()))
  }

  /// Lists the options that only work on Fates saves, with whether each was
  /// used.
  const fn only_fates(&self) -> [(&'static str, bool); 2] {
    [
      ("--equip-skills", self.equip_skills.is_some()),
      ("--forge", self.forge.is_some()),
    ]
  }

  /// Finds the unit that the arguments name, by its place in the list that
  /// `roster` prints or by its name. Returns that place too.
  ///
  /// Several units can share a name. The first is good enough to look at, but
  /// not to edit.
  fn find_unit<T, E>(
    &self,
    units: impl Iterator<Item = T>,
    edits: &[E],
    is_named: impl Fn(&T, &str) -> bool,
  ) -> Result<(usize, T), error::Error> {
    let mut units = units.enumerate();
    let (found, missing) = if let Some(index) = self.index {
      (units.nth(index), format!("unit index {index} out of range"))
    } else if let Some(ref name) = self.name {
      let mut named = units.filter(|(_, unit)| is_named(unit, name));
      let found = named.next();
      let others: Vec<usize> = named.map(|(index, _)| index).collect();
      if let Some((first, _)) = found
        && !edits.is_empty()
        && !others.is_empty()
      {
        return Err(error::Error::SeveralUnits {
          name: name.clone(),
          indexes: [&[first], &others[..]].concat(),
        });
      }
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
    Ok(found.ok_or_else(error)?)
  }
}

/// Finds a Fates skill by its name.
fn find_skill(name: &str) -> Result<skill::SkillId, error::Error> {
  let mut skills = fedit_fates::Skill::ALL.iter();
  let found = skills.find(|skill| skill.name().eq_ignore_ascii_case(name));
  found
    .map(|skill| skill.id())
    .ok_or_else(|| error::Error::NoSuchSkill {
      name: name.to_string(),
    })
}

/// Prints an Awakening unit.
fn show(unit: &Unit) {
  println!("Unit: {}  Class: {}", unit.display_name(), unit.class());
  println!(
    "HP:  {:2}  Str: {:2}  Mag: {:2}  Skl: {:2}",
    unit.hp.total(),
    unit.strength.total(),
    unit.magic.total(),
    unit.skill.total()
  );
  println!(
    "Spd: {:2}  Lck: {:2}  Def: {:2}  Res: {:2}",
    unit.speed.total(),
    unit.luck.total(),
    unit.defense.total(),
    unit.resistance.total()
  );
}
