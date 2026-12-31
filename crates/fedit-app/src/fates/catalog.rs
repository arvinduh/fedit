//! Names and numbers that are the same for every Fates save.

use fedit_core::assets;
use fedit_fates::Class;
use fedit_fates::Gender;
use fedit_fates::Item;
use fedit_fates::Skill;
use fedit_fates::convoy;
use fedit_fates::item::Restriction;
use fedit_fates::item::WeaponKind;
use fedit_fates::stat;
use fedit_fates::unit;
use fedit_fates::weapon_name;

use crate::catalog;
use crate::catalog::Ability;
use crate::catalog::Catalog;
use crate::catalog::Looks;
use crate::catalog::Stat;
use crate::catalog::Supply;

/// Titles of the paralogues, from 1. Which of them there are depends on the
/// story.
pub(crate) const PARALOGUES: [&str; 22] = [
  "Tragic Start",
  "Dragon Blood",
  "Surprise Duet",
  "Fight or Flight",
  "Bold Approach",
  "Herbal Remedy",
  "Father & Liege",
  "A Great Hunt",
  "Saizo vs. Saizo",
  "Hunter & Prey",
  "A Long Grudge",
  "Sweet Dreams",
  "Truly Talented",
  "After the End",
  "Hidden Bravery",
  "Abducted",
  "Two Defenders",
  "Nutty Family",
  "Great Heroism",
  "Ultimate Power",
  "Bright Smile",
  "Abrupt Clash",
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

/// Weapon experience at which each rank from E to S begins.
pub(crate) const RANKS: [u8; 6] = [1, 21, 51, 96, 161, 251];

/// The rank that both kinds of stone share.
const STONE: &str = "stone";

/// Kinds of weapon that have a rank. One kind of stone stands for both.
pub(crate) const RANKED: [(&str, WeaponKind); 8] = [
  ("sword", WeaponKind::Sword),
  ("lance", WeaponKind::Lance),
  ("axe", WeaponKind::Axe),
  ("shuriken", WeaponKind::Shuriken),
  ("bow", WeaponKind::Bow),
  ("tome", WeaponKind::Tome),
  ("staff", WeaponKind::Staff),
  (STONE, WeaponKind::Dragonstone),
];

/// Collects the names and numbers.
pub(crate) fn new() -> Catalog {
  let class = |class: &Class| catalog::Class {
    id: class.id().0.into(),
    name: class.name(),
    slug: assets::slugify(class.name()),
    male: is_for(*class, Gender::Male),
    female: is_for(*class, Gender::Female),
    uses: uses(*class),
  };
  let item = |item: &Item| catalog::Item {
    id: item.id().0,
    name: item.name(),
    slug: assets::slugify(item.name()),
    kind: kind_of(*item),
    uses: item.full_uses().unwrap_or(0),
    power: None,
    weapon: item
      .weapon_kind()
      .is_some_and(|kind| kind != WeaponKind::Staff),
    portable: true,
    forgeable: item.forge_limit().is_some_and(|limit| limit > 0),
    forge_levels: item.forge_limit().unwrap_or(0),
    supply: match item.restriction() {
      None => Supply::Free,
      Some(Restriction::Story) => Supply::Kept,
      Some(_) => Supply::Limited,
    },
    owner: None,
    lost_art: None,
  };
  let skill = |skill: &Skill| catalog::Skill {
    id: skill.id().0,
    name: skill.name(),
    slug: assets::slugify(skill.name()),
    free: skill.can_be_taught(),
  };
  Catalog {
    game: "fates",
    can: vec![
      Ability::Stats,
      Ability::Ranks,
      Ability::Class,
      Ability::Equip,
      Ability::Uses,
      Ability::ForgeNames,
      Ability::Lessons,
      Ability::Battles,
      Ability::Time,
    ],
    stats: Stat::list(&STATS),
    totals: false,
    stat_limit: stat::MAX_GROWTH,
    ranked: RANKED.iter().map(|(name, _)| *name).collect(),
    ranks: vec!["E", "D", "C", "B", "A", "S"],
    armies: Vec::new(),
    difficulties: vec!["Normal", "Hard", "Lunatic"],
    modes: vec!["Classic", "Casual", "Phoenix"],
    boots: unit::MAX_BOOTS,
    carried: unit::INVENTORY_LEN,
    equipped: unit::EQUIPPED_SKILLS_LEN,
    stored: convoy::MAX_QUANTITY.into(),
    forge_name_len: weapon_name::MAX_NAME_LEN,
    looks: Some(Looks {
      traits: ["Boon", "Bane"],
      builds: 2,
      faces: 7,
      hairs: 12,
      decorations: 6,
      voices: 3,
      on_rename: Some("The castle and its army keep their names."),
    }),
    classes: Class::ALL.iter().map(class).collect(),
    on_class: None,
    items: Item::ALL.iter().map(item).collect(),
    skills: Skill::ALL.iter().map(skill).collect(),
  }
}

/// Returns whether units of a gender can have a class.
///
/// Most classes have a number for each gender.
pub(crate) fn is_for(class: Class, gender: Gender) -> bool {
  class.gender() == Some(gender) && !class.is_enemy_only()
}

/// Lists the kinds of weapon that a class can use, and the rank for stones.
fn uses(class: Class) -> Vec<&'static str> {
  let stones = [WeaponKind::Dragonstone, WeaponKind::Beaststone];
  let has_stone = stones.into_iter().any(|kind| class.can_use(kind));
  let kinds = WeaponKind::ALL
    .into_iter()
    .filter(|kind| class.can_use(*kind));
  kinds
    .map(weapon_slug)
    .chain(has_stone.then_some(STONE))
    .collect()
}

/// Names a kind of weapon.
const fn weapon_slug(kind: WeaponKind) -> &'static str {
  match kind {
    WeaponKind::Sword => "sword",
    WeaponKind::Lance => "lance",
    WeaponKind::Axe => "axe",
    WeaponKind::Shuriken => "shuriken",
    WeaponKind::Bow => "bow",
    WeaponKind::Tome => "tome",
    WeaponKind::Staff => "staff",
    WeaponKind::Dragonstone => "dragonstone",
    WeaponKind::Beaststone => "beaststone",
  }
}

/// Names the kind of an item. Those that aren't weapons are in groups that
/// follow each other.
fn kind_of(item: Item) -> &'static str {
  if let Some(kind) = item.weapon_kind() {
    return weapon_slug(kind);
  }
  let is_from = |first: Item| item.id() >= first.id();
  match item {
    Item::GoldBar => "valuable",
    Item::MasterEmblem => "unknown",
    _ if is_from(Item::Paragon) => "scroll",
    _ if is_from(Item::MasterSeal) => "seal",
    _ if is_from(Item::SeraphRobe) => "stat_booster",
    _ if is_from(Item::Saw) => "unknown",
    _ if is_from(Item::HpTonic) && !is_from(Item::SeedOfTrust) => "tonic",
    _ if is_from(Item::Vulnerary) => "consumable",
    _ => "unknown",
  }
}
