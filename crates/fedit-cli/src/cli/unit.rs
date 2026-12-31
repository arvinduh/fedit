//! Character unit stat inspection and modification command.

use std::collections::BTreeSet;
use std::io;
use std::path;

use clap;
use fedit_awakening;
use fedit_awakening::StatKind;
use fedit_awakening::Unit;
use fedit_core;
use fedit_echoes;
use fedit_fates;
use fedit_fates::skill;
use fedit_save;

use crate::cli::amount;
use crate::cli::error;
use crate::cli::item_name;
use crate::cli::open;
use crate::cli::options;
use crate::cli::view;
use crate::cli::write;

/// Arguments for the `unit` subcommand.
#[derive(Debug, clap::Args)]
#[command(group(clap::ArgGroup::new("slot_change").multiple(true)))]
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
  /// New points gained in a stat, such as "speed=12". The game adds the base
  /// stats to them. Can be repeated.
  #[arg(long, value_name = "STAT=POINTS")]
  pub gained: Vec<amount::Amount>,
  /// New number of battles fought.
  #[arg(long)]
  pub battles: Option<u16>,
  /// New number of battles won.
  #[arg(long)]
  pub victories: Option<u16>,
  /// New experience with a kind of weapon, such as "sword=251" for rank S. Can
  /// be repeated (Fates).
  #[arg(long, value_name = "KIND=EXP")]
  pub weapon_exp: Vec<amount::Amount>,
  /// New extra movement from Boots, up to 91 in Awakening and 2 in Fates
  /// (Awakening and Fates).
  #[arg(long, value_name = "TILES")]
  pub boots: Option<u8>,
  /// New class, like a Heart Seal: the level stays.
  #[arg(long, value_name = "NAME", conflicts_with = "promote")]
  pub class: Option<String>,
  /// Class to promote to, like a Master Seal or one of Mila's statues: the level
  /// starts over at 1 (Fates and Echoes).
  #[arg(long, value_name = "CLASS")]
  pub promote: Option<String>,
  /// Skills to learn, separated by commas (Fates).
  #[arg(long, value_name = "NAMES", value_delimiter = ',')]
  pub learn: Vec<String>,
  /// Skills to forget, separated by commas (Fates).
  #[arg(long, value_name = "NAMES", value_delimiter = ',')]
  pub forget: Vec<String>,
  /// Learned skills to equip in place of the current ones, separated by commas.
  /// Pass "" to equip none (Fates).
  #[arg(long, value_name = "NAMES", value_delimiter = ',')]
  pub equip_skills: Option<Vec<String>>,
  /// Inventory slot of the item to change, from 0. Units in Echoes only have
  /// slot 0 (Fates and Echoes).
  #[arg(long, requires = "slot_change")]
  pub slot: Option<usize>,
  /// New forge level of the weapon in the slot, up to 7 in Fates, and to 1, 3
  /// or 5 for most weapons in Echoes (Fates and Echoes).
  #[arg(long, value_name = "LEVEL", requires = "slot", group = "slot_change")]
  pub forge: Option<u8>,
  /// New uses of the item in the slot, up to those of a new one (Fates).
  #[arg(long, requires = "slot", group = "slot_change")]
  pub uses: Option<u8>,
  /// New custom name of the forged weapon in the slot. Pass "" to take it off
  /// (Fates).
  #[arg(long, value_name = "NAME", requires = "slot", group = "slot_change")]
  pub weapon_name: Option<String>,
  /// Inventory slot of the weapon to equip, from 0. It moves to the first slot
  /// (Fates).
  #[arg(long, value_name = "SLOT", conflicts_with_all = ["take", "unequip"])]
  pub equip: Option<usize>,
  /// Unequip the weapon (Fates).
  #[arg(long)]
  pub unequip: bool,
  /// Item to give the unit, such as "Silver Sword +3". Can be repeated in
  /// Fates. In Echoes, take what the unit holds first (Fates and Echoes).
  #[arg(long, value_name = "NAME")]
  pub give: Vec<item_name::ItemName>,
  /// Inventory slot to empty, from 0. Can be repeated (Fates and Echoes).
  #[arg(long, value_name = "SLOT")]
  pub take: Vec<usize>,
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
    save: fedit_awakening::Save,
  ) -> Result<(), error::Error> {
    let game = fedit_save::Game::Awakening;
    options::refuse(game, &self.only_fates())?;
    options::refuse(game, &[("--promote", self.promote.is_some())])?;
    let mut edits: Vec<fedit_awakening::UnitEdit> = Vec::new();
    // The class comes first, because the highest level depends on it.
    if let Some(ref name) = self.class {
      let all = (0..=u8::MAX).map(fedit_awakening::Class::from_id);
      let is_known =
        |class: &_| !matches!(class, fedit_awakening::Class::Unknown(_));
      let all: Vec<_> = all.filter(is_known).collect();
      let class = find_class(&all, name, fedit_awakening::Class::name)?;
      edits.push(fedit_awakening::UnitEdit::Class(class));
    }
    edits.extend(self.level.map(fedit_awakening::UnitEdit::Level));
    edits.extend(self.exp.map(fedit_awakening::UnitEdit::Exp));
    edits.extend(self.stats().into_iter().filter_map(|(kind, _, total)| {
      Some(fedit_awakening::UnitEdit::Stat(kind, total?))
    }));
    for gained in &self.gained {
      let kind = gained.find(&StatKind::ALL, |kind| match kind {
        StatKind::Resist => "Resistance".to_string(),
        kind => format!("{kind:?}"),
      })?;
      edits.push(fedit_awakening::UnitEdit::Growth(kind, gained.number));
    }
    edits.extend(self.boots.map(fedit_awakening::UnitEdit::Boots));
    edits.extend(self.battles.map(fedit_awakening::UnitEdit::Battles));
    edits.extend(self.victories.map(fedit_awakening::UnitEdit::Victories));
    let units = save.units();
    let (_, (id, unit)) =
      self.find_unit(units, &edits, |(_, unit), name| {
        unit.name().eq_ignore_ascii_case(name)
      })?;
    if edits.is_empty() {
      show(unit);
      return Ok(());
    }
    let name = unit.name();
    let edits: Vec<fedit_awakening::Edit> = edits
      .into_iter()
      .map(|edit| fedit_awakening::Edit::Unit(id, edit))
      .collect();
    self.write.write(&self.file, save, &edits)?;
    println!("Updated {name}");
    Ok(())
  }

  /// Shows or changes a Fates unit.
  fn run_on_fates(&self, save: fedit_fates::Save) -> Result<(), error::Error> {
    options::refuse(fedit_save::Game::Fates, &self.stat_options())?;
    let edits = self.fates_edits()?;
    let units = save.units();
    let (_, (id, unit)) =
      self.find_unit(units, &edits, |(_, unit), name| {
        unit.name().eq_ignore_ascii_case(name)
          || unit.character().to_string().eq_ignore_ascii_case(name)
      })?;
    if edits.is_empty() {
      view::print_fields(&view::fates::unit(&save, unit));
      return Ok(());
    }
    let name = unit.name();
    // Most classes have a version for each gender under the same name.
    let fit = |class: fedit_fates::Class| {
      let version = unit.gender().and_then(|gender| class.for_gender(gender));
      version.unwrap_or(class)
    };
    let edits: Vec<fedit_fates::Edit> = edits
      .into_iter()
      .map(|edit| match edit {
        fedit_fates::UnitEdit::Class(class) => {
          fedit_fates::UnitEdit::Class(fit(class))
        }
        fedit_fates::UnitEdit::Promote(class) => {
          fedit_fates::UnitEdit::Promote(fit(class))
        }
        other => other,
      })
      .map(|edit| fedit_fates::Edit::Unit(id, edit))
      .collect();
    self.write.write(&self.file, save, &edits)?;
    println!("Updated {name}");
    Ok(())
  }

  /// Lists the changes to a Fates unit, in the order they are made.
  fn fates_edits(&self) -> Result<Vec<fedit_fates::UnitEdit>, error::Error> {
    let mut edits: Vec<fedit_fates::UnitEdit> = Vec::new();
    // The class comes first, so that a promoted unit can get a new level too.
    if let Some(ref name) = self.class {
      let class =
        find_class(fedit_fates::Class::ALL, name, fedit_fates::Class::name)?;
      edits.push(fedit_fates::UnitEdit::Class(class));
    }
    if let Some(ref name) = self.promote {
      let class =
        find_class(fedit_fates::Class::ALL, name, fedit_fates::Class::name)?;
      edits.push(fedit_fates::UnitEdit::Promote(class));
    }
    edits.extend(self.level.map(fedit_fates::UnitEdit::Level));
    edits.extend(self.exp.map(fedit_fates::UnitEdit::Exp));
    for gained in &self.gained {
      let kinds = &fedit_fates::StatKind::ALL;
      let kind = gained.find(kinds, |kind| kind.to_string())?;
      edits.push(fedit_fates::UnitEdit::Growth(kind, gained.number));
    }
    for exp in &self.weapon_exp {
      let kinds = &fedit_fates::WeaponKind::ALL;
      let kind = exp.find(kinds, |kind| kind.to_string())?;
      edits.push(fedit_fates::UnitEdit::WeaponExp(kind, exp.number));
    }
    edits.extend(self.boots.map(fedit_fates::UnitEdit::Boots));
    edits.extend(self.battles.map(fedit_fates::UnitEdit::Battles));
    edits.extend(self.victories.map(fedit_fates::UnitEdit::Victories));
    let learned = find_skills(&self.learn)?.into_iter();
    edits.extend(learned.map(fedit_fates::UnitEdit::Learn));
    let forgotten = find_skills(&self.forget)?.into_iter();
    edits.extend(forgotten.map(fedit_fates::UnitEdit::Forget));
    if let Some(ref names) = self.equip_skills {
      edits.push(fedit_fates::UnitEdit::Skills(find_skills(names)?));
    }
    edits.extend(self.slot_edits());
    // The slot is the one that was shown, so nothing may move before this.
    // Taking an item doesn't go together with it.
    if self.equip.is_some() || self.unequip {
      edits.push(fedit_fates::UnitEdit::Equip(self.equip));
    }
    // Items move up when one before them is taken, so the last goes first. Then
    // every slot is still the one that was shown.
    let slots: BTreeSet<usize> = self.take.iter().copied().collect();
    let slots = slots.into_iter().rev();
    edits.extend(slots.map(|slot| fedit_fates::UnitEdit::Take { slot }));
    for name in &self.give {
      edits.push(fedit_fates::UnitEdit::Give(name.in_fates()?));
    }
    Ok(edits)
  }

  /// Lists the changes to the item in one slot of a Fates unit.
  fn slot_edits(&self) -> Vec<fedit_fates::UnitEdit> {
    let Some(slot) = self.slot else {
      return Vec::new();
    };
    let forge = self.forge;
    let forge = forge.map(|level| fedit_fates::UnitEdit::Forge { slot, level });
    let uses = self.uses;
    let uses = uses.map(|uses| fedit_fates::UnitEdit::Uses { slot, uses });
    // A weapon has to be forged before it can have a name.
    let name = self.weapon_name.as_ref().map(|name| {
      let name = (!name.is_empty()).then(|| name.clone());
      fedit_fates::UnitEdit::WeaponName { slot, name }
    });
    [forge, uses, name].into_iter().flatten().collect()
  }

  /// Shows or changes an Echoes unit.
  fn run_on_echoes(
    &self,
    save: fedit_echoes::Save,
  ) -> Result<(), error::Error> {
    let game = fedit_save::Game::Echoes;
    options::refuse(game, &self.stat_options())?;
    options::refuse(game, &self.only_fates())?;
    options::refuse(game, &[("--boots", self.boots.is_some())])?;
    let mut edits: Vec<fedit_echoes::UnitEdit> = Vec::new();
    // The class comes first, so that a promoted unit can get a new level too.
    let all = fedit_echoes::Class::ALL;
    if let Some(ref name) = self.class {
      let class = find_class(all, name, fedit_echoes::Class::name)?;
      edits.push(fedit_echoes::UnitEdit::Class(class));
    }
    if let Some(ref name) = self.promote {
      let class = find_class(all, name, fedit_echoes::Class::name)?;
      edits.push(fedit_echoes::UnitEdit::Promote(class));
    }
    edits.extend(self.level.map(fedit_echoes::UnitEdit::Level));
    edits.extend(self.exp.map(fedit_echoes::UnitEdit::Exp));
    for gained in &self.gained {
      let kinds = &fedit_echoes::StatKind::ALL;
      let kind = gained.find(kinds, |kind| kind.to_string())?;
      edits.push(fedit_echoes::UnitEdit::Growth(kind, gained.number));
    }
    edits.extend(self.battles.map(fedit_echoes::UnitEdit::Battles));
    edits.extend(self.victories.map(fedit_echoes::UnitEdit::Victories));
    if let (Some(slot), Some(level)) = (self.slot, self.forge) {
      edits.push(fedit_echoes::UnitEdit::Forge { slot, level });
    }
    // Hands have to be empty before they can hold something else.
    let slots = self.take.iter();
    edits.extend(slots.map(|&slot| fedit_echoes::UnitEdit::Take { slot }));
    for name in &self.give {
      edits.push(fedit_echoes::UnitEdit::Give(name.in_echoes()?));
    }
    let units = save.units();
    let (_, (id, unit)) =
      self.find_unit(units, &edits, |(_, unit), name| {
        unit.name().eq_ignore_ascii_case(name)
      })?;
    if edits.is_empty() {
      view::print_fields(&view::echoes::unit(unit));
      return Ok(());
    }
    let name = unit.name();
    // Several classes can share a name: one for each gender, and Celica has a
    // Priestess class of her own.
    let fit = |class: fedit_echoes::Class| {
      let gender = unit.gender();
      let named = all.iter().copied().filter(|other| {
        other.name() == class.name() && other.gender() == gender
      });
      let mut usual = named.clone().filter(|&other| unit.is_usual_class(other));
      usual
        .next()
        .or_else(|| named.clone().next())
        .unwrap_or(class)
    };
    let edits: Vec<fedit_echoes::Edit> = edits
      .into_iter()
      .map(|edit| match edit {
        fedit_echoes::UnitEdit::Class(class) => {
          fedit_echoes::UnitEdit::Class(fit(class))
        }
        fedit_echoes::UnitEdit::Promote(class) => {
          fedit_echoes::UnitEdit::Promote(fit(class))
        }
        other => other,
      })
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
  const fn only_fates(&self) -> [(&'static str, bool); 8] {
    [
      ("--weapon-exp", !self.weapon_exp.is_empty()),
      ("--learn", !self.learn.is_empty()),
      ("--forget", !self.forget.is_empty()),
      ("--equip-skills", self.equip_skills.is_some()),
      ("--uses", self.uses.is_some()),
      ("--weapon-name", self.weapon_name.is_some()),
      ("--equip", self.equip.is_some()),
      ("--unequip", self.unequip),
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

/// Finds a class by its name, in the version for either gender.
fn find_class<T: Copy>(
  all: &[T],
  name: &str,
  name_of: impl Fn(T) -> &'static str,
) -> Result<T, error::Error> {
  let mut classes = all.iter().copied();
  let found = classes.find(|&class| name_of(class).eq_ignore_ascii_case(name));
  found.ok_or_else(|| error::Error::NoSuchClass {
    name: name.to_string(),
  })
}

/// Finds Fates skills by their names, and skips empty ones.
fn find_skills(names: &[String]) -> Result<Vec<skill::SkillId>, error::Error> {
  let names = names.iter().map(|name| name.trim());
  let names = names.filter(|name| !name.is_empty());
  names.map(find_skill).collect()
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
  println!("Unit: {}  Class: {}", unit.name(), unit.class());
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
  println!("Mov: {:2}, {} from Boots", unit.movement(), unit.boots());
}
