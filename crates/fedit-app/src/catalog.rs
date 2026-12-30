//! Names and numbers that are the same for every save.
//!
//! A screen gets these once. Everything else refers to them by number.

use fedit_awakening::convoy;
use fedit_awakening::roster;
use fedit_core::assets;

/// Titles of the paralogues that a playthrough opens by itself, from 1.
///
/// The ones after these come with `SpotPass` data.
pub const PARALOGUES: [&str; 17] = [
  "Sickle to Sword",
  "The Secret Seller",
  "A Strangled Peace",
  "Anna the Merchant",
  "Scion of Legend",
  "A Man for Flowers",
  "Noble Lineage",
  "A Duel Disgraced",
  "Wings of Justice",
  "Ambivalence",
  "Twin Wyverns",
  "Disowned by Time",
  "Rival Bands",
  "Shadow in the Sands",
  "A Shot from the Dark",
  "Daughter to Dragons",
  "The Threat of Silence",
];

/// Weapon experience at which each rank from E to A begins.
pub const RANKS: [u8; 5] = [0, 15, 35, 60, 90];

/// The kinds of weapon that have a rank, in the order a save keeps them.
pub const RANKED: [convoy::ItemKind; 6] = [
  convoy::ItemKind::Sword,
  convoy::ItemKind::Lance,
  convoy::ItemKind::Axe,
  convoy::ItemKind::Bow,
  convoy::ItemKind::Tome,
  convoy::ItemKind::Staff,
];

/// Everything a screen needs to name what a save holds.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
  /// Classes. Nobody can change to one that neither men nor women can have.
  pub classes: Vec<Class>,
  /// Items, weapons included.
  pub items: Vec<Item>,
  /// Skills.
  pub skills: Vec<Skill>,
}

/// A class.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Class {
  /// Number that stands for it.
  pub id: u8,
  /// Name.
  pub name: &'static str,
  /// Name of its picture files.
  pub slug: String,
  /// Whether men can have it.
  pub male: bool,
  /// Whether women can have it.
  pub female: bool,
  /// Kinds of weapon it can use.
  pub uses: Vec<&'static str>,
}

/// An item.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
  /// Number that stands for it.
  pub id: u16,
  /// Name.
  pub name: &'static str,
  /// Name of its picture file.
  pub slug: String,
  /// Kind.
  pub kind: &'static str,
  /// Uses of a new one, or 0 if it never breaks.
  pub uses: u8,
  /// Might.
  pub might: u8,
  /// Hit rate.
  pub hit: u8,
  /// Critical rate.
  pub crit: u8,
  /// Whether it can be equipped.
  pub weapon: bool,
  /// Whether it can be forged.
  pub forgeable: bool,
}

/// A skill.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Skill {
  /// Number that stands for it.
  pub id: u16,
  /// Name.
  pub name: &'static str,
  /// Name of its picture file.
  pub slug: String,
}

impl Catalog {
  /// Collects the names and numbers.
  #[must_use]
  pub fn new() -> Self {
    let kinds = RANKED.into_iter().chain([convoy::ItemKind::Stone]);
    let class = |class: roster::Class| Class {
      id: class_id(class),
      name: class.name(),
      slug: assets::class_slug(class),
      male: can_have(class, roster::Gender::Male),
      female: can_have(class, roster::Gender::Female),
      uses: kinds
        .clone()
        .filter(|kind| class.can_use(*kind))
        .map(assets::item_kind_slug)
        .collect(),
    };
    let item = |item: &convoy::Item| Item {
      id: item.id(),
      name: item.name(),
      slug: assets::item_slug(*item),
      kind: assets::item_kind_slug(item.kind()),
      uses: item.full_uses().unwrap_or(0),
      might: item.might(),
      hit: item.hit(),
      crit: item.crit(),
      weapon: item.is_equippable(),
      forgeable: item.is_forgeable(),
    };
    let skill = |skill: roster::Skill| Skill {
      id: skill.id(),
      name: skill.name(),
      slug: assets::skill_slug(skill),
    };
    Self {
      classes: classes().into_iter().map(class).collect(),
      items: convoy::Item::all().iter().map(item).collect(),
      skills: skills().map(skill).collect(),
    }
  }
}

impl Default for Catalog {
  fn default() -> Self {
    Self::new()
  }
}

/// Returns whether a unit of the player's can change to a class.
pub(crate) const fn can_have(
  class: roster::Class,
  gender: roster::Gender,
) -> bool {
  class.is_eligible(gender) && !class.is_enemy_only()
}

/// Lists the classes, each once.
pub(crate) fn classes() -> Vec<roster::Class> {
  let mut classes = Vec::new();
  for class in (0..=u8::MAX).map(roster::Class::from_id) {
    let is_known = !matches!(class, roster::Class::Unknown(_));
    if is_known && !classes.contains(&class) {
      classes.push(class);
    }
  }
  classes
}

/// Lists the skills that fedit knows.
fn skills() -> impl Iterator<Item = roster::Skill> {
  (0..=u8::MAX)
    .map(|id| roster::Skill::from_id(u16::from(id)))
    .filter(|skill| !matches!(skill, roster::Skill::Unknown(_)))
}

/// Returns the number that stands for a class, whoever has it.
///
/// A save has another number for women in most classes.
#[must_use]
pub const fn class_id(class: roster::Class) -> u8 {
  let gender = if class.is_eligible(roster::Gender::Male) {
    roster::Gender::Male
  } else {
    roster::Gender::Female
  };
  class.id(gender)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn numbers_stand_for_one_thing_each() {
    let catalog = Catalog::new();
    let mut classes: Vec<u8> = catalog.classes.iter().map(|c| c.id).collect();
    let mut items: Vec<u16> = catalog.items.iter().map(|i| i.id).collect();
    let mut skills: Vec<u16> = catalog.skills.iter().map(|s| s.id).collect();
    let counts = [classes.len(), items.len(), skills.len()];
    classes.sort_unstable();
    classes.dedup();
    items.sort_unstable();
    items.dedup();
    skills.sort_unstable();
    skills.dedup();
    assert_eq!([classes.len(), items.len(), skills.len()], counts);
  }

  #[test]
  fn a_class_can_be_found_by_its_number() {
    for class in classes() {
      assert_eq!(roster::Class::from_id(class_id(class)), class);
    }
  }
}
