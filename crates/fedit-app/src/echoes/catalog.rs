//! Names and numbers that are the same for every Echoes save.
//!
//! The save's own IDs are too long for a screen, so classes, items and arts are
//! numbered by their place in the lists of the game's crate.

use fedit_core::assets;
use fedit_echoes::Art;
use fedit_echoes::Class;
use fedit_echoes::Difficulty;
use fedit_echoes::Item;
use fedit_echoes::WeaponKind;
use fedit_echoes::character::Gender;
use fedit_echoes::item::Restriction;
use fedit_echoes::stat;

use crate::catalog;
use crate::catalog::Ability;
use crate::catalog::Catalog;
use crate::catalog::Stat;
use crate::catalog::Supply;
use crate::catalog::UNKNOWN;
use crate::echoes::view::slug_of;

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
    male: is_for(*class, Gender::Male),
    female: is_for(*class, Gender::Female),
    uses: WeaponKind::ALL
      .into_iter()
      .filter(|kind| class.can_use(*kind))
      .map(name_of)
      .collect(),
  };
  let item = |(id, item): (u16, &Item)| catalog::Item {
    id,
    name: item.name(),
    slug: assets::slugify(item.name()),
    kind: kind_of(*item),
    uses: 0,
    power: None,
    weapon: item.weapon_kind().is_some(),
    portable: is_portable(*item),
    forgeable: item.forge_limit().is_some_and(|limit| limit > 0),
    forge_levels: item.forge_limit().unwrap_or(0),
    supply: supply_of(*item),
    owner: item.owner().map(slug_of),
    lost_art: item.unnamed_art(),
  };
  let art = |(id, art): (u16, &Art)| catalog::Skill {
    id,
    name: art.name(),
    slug: assets::slugify(art.name()),
    free: false,
  };
  Catalog {
    game: "echoes",
    can: vec![
      Ability::Stats,
      Ability::Class,
      Ability::Stow,
      Ability::Battles,
      Ability::Time,
    ],
    stats: Stat::list(&STATS),
    totals: false,
    stat_limit: stat::MAX_GROWTH,
    ranked: Vec::new(),
    ranks: Vec::new(),
    armies: vec!["Alm’s army", "Celica’s army"],
    difficulties: DIFFICULTIES.to_vec(),
    modes: vec!["Classic", "Casual"],
    boots: 0,
    carried: 1,
    equipped: 0,
    stored: SLOTS,
    forge_name_len: 0,
    looks: None,
    classes: (0..).zip(Class::ALL).map(class).collect(),
    on_class: Some("Unlike in the game, low stats don’t go up."),
    items: (0..).zip(Item::ALL).map(item).collect(),
    skills: (0..).zip(Art::ALL).map(art).collect(),
  }
}

/// Returns whether fedit can give a class to units of a gender.
fn is_for(class: Class, gender: Gender) -> bool {
  class.gender() == Some(gender) && class.restriction().is_none()
}

/// Returns the number that stands for a value, by its place in a list.
pub(crate) fn number_of<T: PartialEq>(all: &[T], value: Option<T>) -> u16 {
  let place = value.and_then(|value| all.iter().position(|of| *of == value));
  place
    .and_then(|place| place.try_into().ok())
    .unwrap_or(UNKNOWN)
}

/// Returns whether an item can be given out and taken away.
pub(crate) const fn supply_of(item: Item) -> Supply {
  match item.restriction() {
    None => Supply::Free,
    Some(Restriction::Story) => Supply::Kept,
    Some(Restriction::Extra) => Supply::Limited,
  }
}

/// Returns whether a unit can hold an item, which some for quests are too.
///
/// The others only stay in a convoy, according to "Other equipment" and "Other
/// items" on <https://www.fireemblemwiki.org/wiki/Coral_Fragment>. No unit in the
/// public saves holds one of those.
fn is_portable(item: Item) -> bool {
  match kind_of(item) {
    "keepsake" => !matches!(
      item,
      Item::HandmadeDoll
        | Item::BearCarving
        | Item::BlackPearl
        | Item::GargoyleEar
    ),
    "unknown" => false,
    _ => true,
  }
}

/// Names a kind of weapon.
const fn name_of(kind: WeaponKind) -> &'static str {
  match kind {
    WeaponKind::Sword => "sword",
    WeaponKind::Lance => "lance",
    WeaponKind::Axe => "axe",
    WeaponKind::Bow => "bow",
  }
}

/// Names the kind of an item. The game numbers those of one kind in a row.
const fn kind_of(item: Item) -> &'static str {
  match item.weapon_kind() {
    Some(kind) => name_of(kind),
    None => match item.number() {
      129..=141 | 242 | 248 | 436 => "shield",
      142..=152 => "ring",
      169..=207 => "food",
      400..=412 => "shard",
      214 | 243 => "unknown",
      _ => "keepsake",
    },
  }
}
