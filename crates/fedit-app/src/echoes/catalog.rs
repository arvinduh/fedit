//! Names and numbers that are the same for every Echoes save.
//!
//! The save's own IDs are too long for a screen, so classes, items and arts are
//! numbered by their place in the lists of the game's crate.

use fedit_core::assets;
use fedit_echoes::Art;
use fedit_echoes::Class;
use fedit_echoes::Difficulty;
use fedit_echoes::Item;
use fedit_echoes::stat;

use crate::catalog;
use crate::catalog::Ability;
use crate::catalog::Catalog;
use crate::catalog::Stat;
use crate::catalog::UNKNOWN;

/// The stats, in the order a save keeps them.
const STATS: [[&str; 2]; 8] = [
  ["HP", "HP"],
  ["Attack", "Atk"],
  ["Skill", "Skl"],
  ["Speed", "Spd"],
  ["Luck", "Lck"],
  ["Defense", "Def"],
  ["Resistance", "Res"],
  ["Movement", "Mov"],
];

/// Slots in each army's convoy, with one item each.
const SLOTS: u16 = 100;

/// Names of the difficulties, in their order.
pub(crate) const DIFFICULTIES: [&str; Difficulty::ALL.len()] =
  ["Normal", "Hard"];

/// Collects the names and numbers.
pub(crate) fn new() -> Catalog {
  let class = |(id, class): (u16, &Class)| catalog::Class {
    id,
    name: class.name(),
    slug: assets::slugify(class.name()),
    male: false,
    female: false,
    uses: Vec::new(),
  };
  let item = |(id, item): (u16, &Item)| catalog::Item {
    id,
    name: item.name(),
    slug: assets::slugify(item.name()),
    kind: kind_of(*item),
    uses: 0,
    power: None,
    weapon: false,
    forgeable: false,
    free: item.restriction().is_none(),
  };
  let art = |(id, art): (u16, &Art)| catalog::Skill {
    id,
    name: art.name(),
    slug: assets::slugify(art.name()),
    free: false,
  };
  Catalog {
    game: "echoes",
    can: vec![Ability::Stats, Ability::Battles, Ability::Time],
    stats: Stat::list(&STATS),
    totals: false,
    stat_limit: stat::MAX_GROWTH,
    ranked: Vec::new(),
    ranks: Vec::new(),
    armies: vec!["Alm’s army", "Celica’s army"],
    difficulties: DIFFICULTIES.to_vec(),
    modes: vec!["Classic", "Casual"],
    carried: 1,
    equipped: 0,
    stored: SLOTS,
    forge_levels: 0,
    forge_name_len: 0,
    looks: None,
    classes: (0..).zip(Class::ALL).map(class).collect(),
    items: (0..).zip(Item::ALL).map(item).collect(),
    skills: (0..).zip(Art::ALL).map(art).collect(),
  }
}

/// Returns the number that stands for a value, by its place in a list.
pub(crate) fn number_of<T: PartialEq>(all: &[T], value: Option<T>) -> u16 {
  let place = value.and_then(|value| all.iter().position(|of| *of == value));
  place
    .and_then(|place| place.try_into().ok())
    .unwrap_or(UNKNOWN)
}

/// Names the kind of an item. The game numbers those of one kind in a row.
const fn kind_of(item: Item) -> &'static str {
  match item {
    Item::ExaltedFalchion
    | Item::Ragnell
    | Item::BindingBlade
    | Item::Yato
    | Item::VeninEdge => "sword",
    _ => match item.number() {
      3..=20 => "sword",
      21..=35 | 239 | 434 | 435 => "lance",
      36..=37 => "axe",
      38..=47 | 240 | 433 => "bow",
      129..=141 | 242 | 248 | 436 => "shield",
      142..=152 => "ring",
      169..=207 => "food",
      400..=412 => "shard",
      214 | 243 => "unknown",
      _ => "keepsake",
    },
  }
}
