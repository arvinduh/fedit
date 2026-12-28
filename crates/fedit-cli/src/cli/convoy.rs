//! Convoy storage inspection and modification command.

use std::path;

use clap;
use fedit_awakening;
use fedit_core;
use fedit_echoes;
use fedit_fates;
use fedit_save;
use serde_json;

use crate::cli::error;
use crate::cli::item_name;
use crate::cli::open;
use crate::cli::options;
use crate::cli::view;
use crate::cli::write;

/// Arguments for the `convoy` subcommand.
#[derive(Debug, clap::Args)]
pub struct ConvoyArgs {
  /// Path to save slot file.
  pub file: path::PathBuf,
  /// Target convoy item identifier to mutate (Awakening).
  #[arg(
    long,
    visible_alias = "slot",
    alias = "item-id",
    requires = "uses",
    conflicts_with = "change"
  )]
  pub item: Option<u16>,
  /// New uses count for the target convoy item (Awakening).
  #[arg(long, requires = "item")]
  pub uses: Option<u16>,
  /// Item to add, such as "Silver Sword +3" (Fates and Echoes).
  #[arg(long, value_name = "NAME", group = "change")]
  pub add: Option<item_name::ItemName>,
  /// Entry or slot to remove, as the list shows it (Fates and Echoes).
  #[arg(long, value_name = "ENTRY", group = "change")]
  pub remove: Option<usize>,
  /// How many to add, or to remove from an entry (Fates). By default, one is
  /// added and all are removed.
  #[arg(
    long,
    requires = "change",
    value_parser = clap::value_parser!(u8).range(1..)
  )]
  pub count: Option<u8>,
  /// Whose convoy to change (Echoes).
  #[arg(long, requires = "change")]
  pub army: Option<Army>,
  /// Output convoy storage as JSON.
  #[arg(long)]
  pub json: bool,
  /// Where and how to write the save.
  #[command(flatten)]
  pub write: write::WriteArgs,
}

/// One of the two armies in Echoes.
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum Army {
  /// Led by Alm.
  Alm,
  /// Led by Celica.
  Celica,
}

impl ConvoyArgs {
  /// Executes the convoy command.
  ///
  /// # Errors
  ///
  /// Returns an error if the save file cannot be read or parsed, or if an edit
  /// is refused.
  pub fn run(self) -> Result<(), error::Error> {
    match open::open(&self.file)? {
      fedit_core::SaveFile::Fates(save) => self.run_on_fates(*save),
      fedit_core::SaveFile::Echoes(save) => self.run_on_echoes(*save),
      other => self.run_on_awakening(other.into_awakening()?),
    }
  }

  /// Shows or changes an Awakening convoy.
  fn run_on_awakening(
    &self,
    save: fedit_awakening::Save,
  ) -> Result<(), error::Error> {
    let game = fedit_save::Game::Awakening;
    options::refuse(game, &self.only_others())?;
    options::refuse(game, &self.only_echoes())?;
    if let (Some(target), Some(uses)) = (self.item, self.uses) {
      let item = fedit_awakening::Item::from_id(target);
      let edit = fedit_awakening::ConvoyEdit::Uses { item, uses };
      let edit = fedit_awakening::Edit::Convoy(edit);
      self.write.write(&self.file, save, &[edit])?;
      println!("Updated convoy item {target} uses to {uses}");
      return Ok(());
    }
    if self.json {
      let items = save.convoy().iter();
      let rows = items.map(|it| {
        serde_json::json!({
          "item_id": it.id(),
          "name": it.item().name(),
          "uses": it.uses(),
        })
      });
      return view::print_json(&rows.collect::<Vec<_>>());
    }
    println!("Item ID  Uses  Name");
    println!("-----------------------------------");
    for it in save.convoy() {
      println!("{:7}   {:4}  {}", it.id(), it.uses(), it.item().name());
    }
    Ok(())
  }

  /// Shows or changes a Fates convoy.
  fn run_on_fates(&self, save: fedit_fates::Save) -> Result<(), error::Error> {
    let game = fedit_save::Game::Fates;
    options::refuse(game, &self.only_awakening())?;
    options::refuse(game, &self.only_echoes())?;
    if let Some(ref name) = self.add {
      let count = self.count.unwrap_or(1);
      let edit = fedit_fates::ConvoyEdit::Add(name.in_fates()?);
      let edits = vec![fedit_fates::Edit::Convoy(edit); usize::from(count)];
      self.write.write(&self.file, save, &edits)?;
      println!("Added {count} {name}");
      return Ok(());
    }
    if let Some(entry) = self.remove {
      let stack = save.convoy().get(entry);
      let quantity = stack.map_or(0, fedit_fates::ConvoyItem::quantity);
      let name = stack.map(|stack| stack.item().to_string());
      let name = name.unwrap_or_default();
      let count = self.count.unwrap_or(quantity);
      let edit = match quantity.checked_sub(count) {
        // An entry that isn't there is refused along with the edit.
        _ if stack.is_none() => fedit_fates::ConvoyEdit::Remove { entry },
        Some(quantity) => fedit_fates::ConvoyEdit::Quantity { entry, quantity },
        None => return Err(error::Error::NotThatMany { entry, quantity }),
      };
      let edit = fedit_fates::Edit::Convoy(edit);
      self.write.write(&self.file, save, &[edit])?;
      println!("Removed {count} {name}");
      return Ok(());
    }
    view::fates::print_convoy(&save, self.json)
  }

  /// Shows or changes the convoys in an Echoes save.
  fn run_on_echoes(
    &self,
    save: fedit_echoes::Save,
  ) -> Result<(), error::Error> {
    let game = fedit_save::Game::Echoes;
    options::refuse(game, &self.only_awakening())?;
    options::refuse(game, &[("--count", self.count.is_some())])?;
    let army = || {
      let army = self.army.ok_or(error::Error::NoArmy)?;
      Ok::<_, error::Error>(match army {
        Army::Alm => fedit_echoes::Army::Alm,
        Army::Celica => fedit_echoes::Army::Celica,
      })
    };
    if let Some(ref name) = self.add {
      let army = army()?;
      let edit = fedit_echoes::ConvoyEdit::Add(name.in_echoes()?);
      let edit = fedit_echoes::Edit::Convoy(army, edit);
      self.write.write(&self.file, save, &[edit])?;
      println!("Added {name} to {army}'s convoy");
      return Ok(());
    }
    if let Some(slot) = self.remove {
      let army = army()?;
      let item = save.convoy(army).get(slot).copied().flatten();
      let name = item.map(|item| item.item().to_string());
      let edit = fedit_echoes::ConvoyEdit::Remove { slot };
      let edit = fedit_echoes::Edit::Convoy(army, edit);
      self.write.write(&self.file, save, &[edit])?;
      let name = name.unwrap_or_default();
      println!("Removed {name} from {army}'s convoy");
      return Ok(());
    }
    view::echoes::print_convoy(&save, self.json)
  }

  /// Lists the options that only work on Awakening saves, with whether each was
  /// used.
  const fn only_awakening(&self) -> [(&'static str, bool); 2] {
    [
      ("--item", self.item.is_some()),
      ("--uses", self.uses.is_some()),
    ]
  }

  /// Lists the options that don't work on Awakening saves, with whether each was
  /// used.
  const fn only_others(&self) -> [(&'static str, bool); 3] {
    [
      ("--add", self.add.is_some()),
      ("--remove", self.remove.is_some()),
      ("--count", self.count.is_some()),
    ]
  }

  /// Lists the options that only work on Echoes saves, with whether each was
  /// used.
  const fn only_echoes(&self) -> [(&'static str, bool); 1] {
    [("--army", self.army.is_some())]
  }
}
