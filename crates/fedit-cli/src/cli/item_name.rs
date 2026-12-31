//! Items as they are typed on the command line.

use std::convert;
use std::fmt;
use std::str;

use fedit_core;
use fedit_echoes;
use fedit_fates;

use crate::cli::error;

/// An item to give out, such as `Silver Sword +3`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ItemName {
  /// The whole argument.
  typed: String,
  /// Name of the item.
  name: String,
  /// Forge level, if one was typed.
  forge_level: Option<u8>,
}

impl str::FromStr for ItemName {
  type Err = convert::Infallible;

  fn from_str(typed: &str) -> Result<Self, Self::Err> {
    let typed = typed.trim().to_string();
    let forged = typed.rsplit_once('+').and_then(|(name, level)| {
      // Some names end in a plus, such as "Dragonstone+".
      Some((name.trim_end().to_string(), level.parse().ok()?))
    });
    let (name, forge_level) = match forged {
      Some((name, level)) => (name, Some(level)),
      None => (typed.clone(), None),
    };
    Ok(Self {
      typed,
      name,
      forge_level,
    })
  }
}

impl fmt::Display for ItemName {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.pad(&self.typed)
  }
}

impl ItemName {
  /// Finds the item in Fates.
  ///
  /// # Errors
  ///
  /// Fails if there is none with this name, or if it can't be forged.
  pub fn in_fates(&self) -> Result<fedit_fates::HeldItem, error::Error> {
    let items = fedit_fates::Item::ALL.iter().copied();
    let item = self.find(items, fedit_fates::Item::name, |item| {
      item.restriction().is_some()
    })?;
    Ok(match self.forge_level {
      Some(level) => {
        let forged = fedit_fates::HeldItem::forged(item, level);
        forged.map_err(fedit_core::Error::from)?
      }
      None => item.into(),
    })
  }

  /// Finds the item in Echoes.
  ///
  /// # Errors
  ///
  /// Fails if there is none with this name, or if it can't be forged.
  pub fn in_echoes(&self) -> Result<fedit_echoes::HeldItem, error::Error> {
    let items = fedit_echoes::Item::ALL.iter().copied();
    let item = self.find(items, fedit_echoes::Item::name, |item| {
      item.restriction().is_some()
    })?;
    Ok(match self.forge_level {
      Some(level) => {
        let forged = fedit_echoes::HeldItem::forged(item, level);
        forged.map_err(fedit_core::Error::from)?
      }
      None => item.into(),
    })
  }

  /// Finds the item with this name. If several share it, the first that can be
  /// given out is the right one.
  fn find<T: Copy>(
    &self,
    items: impl Iterator<Item = T>,
    name: impl Fn(T) -> &'static str,
    is_restricted: impl Fn(T) -> bool,
  ) -> Result<T, error::Error> {
    let is_named = |item: &T| name(*item).eq_ignore_ascii_case(&self.name);
    let items = items.filter(is_named);
    let item = items.min_by_key(|item| is_restricted(*item));
    item.ok_or_else(|| error::Error::NoSuchItem {
      name: self.name.clone(),
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  /// Reads an argument.
  fn typed(text: &str) -> ItemName {
    text.parse().expect("any text is accepted")
  }

  #[test]
  fn a_forge_level_comes_after_the_name() {
    let sword = typed("silver sword +3").in_fates().expect("an item");
    assert_eq!(sword.item(), fedit_fates::Item::SilverSword.id(), "item");
    assert_eq!(sword.forge_or_uses(), 3, "forge level");
    let plain = typed("Silver Sword").in_fates().expect("an item");
    assert_eq!(plain.forge_or_uses(), 0, "not forged");
    let stone = typed("Beaststone+").in_fates().expect("an item");
    assert_eq!(stone.item(), fedit_fates::Item::BeaststonePlus.id(), "plus");
    let staff = typed("Heal +3").in_fates();
    assert!(staff.is_err(), "a staff can't be forged: {staff:?}");
  }

  #[test]
  fn of_two_items_with_a_name_the_usable_one_is_meant() {
    let ganglari = typed("Ganglari").in_fates().expect("an item");
    assert_eq!(ganglari.item(), fedit_fates::Item::Ganglari2.id(), "item");
  }

  #[test]
  fn each_game_has_its_own_items() {
    let soup = typed("soup").in_echoes().expect("an item");
    assert_eq!(soup.item(), fedit_echoes::Item::Soup.id(), "item");
    let soup = typed("soup").in_fates();
    assert!(
      matches!(&soup, Err(error::Error::NoSuchItem { name }) if name == "soup"),
      "{soup:?}"
    );
    let forged = typed("Iron Sword +5").in_echoes().expect("an item");
    assert_eq!(forged.forge_level(), 5, "forge level");
    let shield = typed("Iron Shield +1").in_echoes();
    assert!(shield.is_err(), "a shield can't be forged: {shield:?}");
  }
}
