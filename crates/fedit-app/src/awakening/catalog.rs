//! Names and numbers that are the same for every Awakening save.

use fedit_awakening::convoy;
use fedit_awakening::roster;
use fedit_core::assets;

use crate::awakening::change::MOST_BOOTS;
use crate::awakening::change::MOST_POINTS;
use crate::awakening::change::POCKETS;
use crate::catalog::Ability;
use crate::catalog::Catalog;
use crate::catalog::Class;
use crate::catalog::Item;
use crate::catalog::Looks;
use crate::catalog::Power;
use crate::catalog::Skill;
use crate::catalog::Stat;
use crate::catalog::Supply;

/// Titles of the paralogues that a playthrough opens by itself, from 1.
///
/// The ones after these come with `SpotPass` data.
pub(crate) const PARALOGUES: [&str; 17] = [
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

/// Most letters in the name of a weapon, outside Japan.
const FORGE_NAME_LEN: usize = 18;

/// Weapon experience at which each rank from E to A begins.
pub(crate) const RANKS: [u8; 5] = [0, 15, 35, 60, 90];

/// The kinds of weapon that have a rank, in the order a save keeps them.
pub(crate) const RANKED: [convoy::ItemKind; 6] = [
  convoy::ItemKind::Sword,
  convoy::ItemKind::Lance,
  convoy::ItemKind::Axe,
  convoy::ItemKind::Bow,
  convoy::ItemKind::Tome,
  convoy::ItemKind::Staff,
];

/// The stats, in the order a save keeps them.
const STATS: [[&str; 2]; 8] = [
  ["HP", "HP"],
  ["Strength", "Str"],
  ["Magic", "Mag"],
  ["Skill", "Skl"],
  ["Speed", "Spd"],
  ["Luck", "Lck"],
  ["Defense", "Def"],
  ["Resistance", "Res"],
];

/// Collects the names and numbers.
pub(crate) fn new() -> Catalog {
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
    power: Some(Power {
      might: item.might(),
      hit: item.hit(),
      crit: item.crit(),
    }),
    weapon: item.is_equippable(),
    portable: true,
    forgeable: item.is_forgeable(),
    forge_levels: 0,
    supply: Supply::Free,
    owner: None,
    lost_art: None,
  };
  let skill = |skill: roster::Skill| Skill {
    id: skill.id(),
    name: skill.name(),
    slug: assets::skill_slug(skill),
    free: true,
  };
  Catalog {
    game: "awakening",
    can: vec![
      Ability::Stats,
      Ability::Ranks,
      Ability::Class,
      Ability::Equip,
      Ability::Uses,
      Ability::ForgeNames,
      Ability::Lessons,
      Ability::Time,
    ],
    stats: Stat::list(&STATS),
    totals: true,
    stat_limit: MOST_POINTS,
    ranked: RANKED.map(assets::item_kind_slug).to_vec(),
    ranks: vec!["E", "D", "C", "B", "A"],
    armies: Vec::new(),
    difficulties: vec!["Normal", "Hard", "Lunatic"],
    modes: vec!["Classic", "Casual"],
    boots: MOST_BOOTS,
    carried: POCKETS,
    equipped: 5,
    stored: 4095,
    forge_name_len: FORGE_NAME_LEN,
    looks: Some(Looks {
      traits: ["Asset", "Flaw"],
      builds: 3,
      faces: 5,
      hairs: 5,
      decorations: 0,
      voices: 3,
      on_rename: None,
    }),
    classes: classes().into_iter().map(class).collect(),
    on_class: None,
    items: convoy::Item::all().iter().map(item).collect(),
    skills: skills().map(skill).collect(),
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
pub(crate) fn class_id(class: roster::Class) -> u16 {
  let gender = if class.is_eligible(roster::Gender::Male) {
    roster::Gender::Male
  } else {
    roster::Gender::Female
  };
  u16::from(class.id(gender))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn a_class_can_be_found_by_its_number() {
    for class in classes() {
      let id = u8::try_from(class_id(class)).expect("fits in a save");
      assert_eq!(roster::Class::from_id(id), class);
    }
  }
}
