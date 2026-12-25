//! What the view commands show of a Fates save.

use fedit_fates;
use fedit_fates::roster;
use fedit_fates::unit;
use fedit_fates::weapon_name;
use fedit_save;
use serde_json;

use crate::cli::error;
use crate::cli::view;

/// Lists facts about the whole save.
pub fn summary(save: &fedit_fates::ChapterSave) -> Vec<view::Field> {
  let preview = save.preview();
  let campaign = save.campaign();
  let counts = save.groups().iter();
  let counts =
    counts.map(|group| format!("{} {}", group.units().len(), group.kind()));
  vec![
    ("Game", fedit_save::Game::Fates.to_string()),
    ("Container Kind", "Slot Save".to_string()),
    ("Avatar", preview.avatar_name()),
    ("Route", campaign.route().to_string()),
    ("Chapter", campaign.chapter().to_string()),
    ("Chapters Cleared", campaign.cleared().len().to_string()),
    ("Difficulty", campaign.difficulty().to_string()),
    ("Mode", campaign.mode().to_string()),
    ("Gold", campaign.gold().to_string()),
    ("Play Time", view::hms(campaign.play_time())),
    ("Units", view::list(counts)),
    ("Convoy", format!("{} kinds of item", save.convoy().len())),
    ("CRC-32", "Valid".to_string()),
  ]
}

/// Returns the name the player knows a unit by.
pub fn unit_name(unit: &unit::Unit) -> String {
  if let unit::Origin::Avatar(avatar) = unit.origin() {
    avatar.name()
  } else {
    unit.character().to_string()
  }
}

/// Pairs each unit with where it is.
fn units(
  save: &fedit_fates::ChapterSave,
) -> impl Iterator<Item = (roster::GroupKind, &unit::Unit)> {
  let groups = save.groups().iter();
  groups.flat_map(|group| group.units().iter().map(|unit| (group.kind(), unit)))
}

/// Prints every unit.
///
/// # Errors
///
/// Fails if the JSON can't be written.
pub fn print_roster(
  save: &fedit_fates::ChapterSave,
  json: bool,
) -> Result<(), error::Error> {
  if json {
    let rows = units(save).enumerate().map(|(index, (group, unit))| {
      let gained = unit.gained_stats();
      let items = unit.inventory().into_iter().flatten();
      serde_json::json!({
        "index": index,
        "name": unit_name(unit),
        "character": unit.character().to_string(),
        "class": unit.class().to_string(),
        "group": group.to_string(),
        "level": unit.level(),
        "exp": unit.exp(),
        "gained_stats": {
          "hp": gained.hp,
          "strength": gained.strength,
          "magic": gained.magic,
          "skill": gained.skill,
          "speed": gained.speed,
          "luck": gained.luck,
          "defense": gained.defense,
          "resistance": gained.resistance,
        },
        "equipped_skills": unit
          .equipped_skills()
          .iter()
          .flatten()
          .map(ToString::to_string)
          .collect::<Vec<_>>(),
        "learned_skills": unit
          .learned_skills()
          .map(|skill| skill.to_string())
          .collect::<Vec<_>>(),
        "items": items
          .map(|item| serde_json::json!({
            "name": item.item().to_string(),
            "custom_name": custom_name(save, item.name_id()),
            "forge_or_uses": item.forge_or_uses(),
            "equipped": item.is_equipped(),
          }))
          .collect::<Vec<_>>(),
        "battles": unit.battles(),
        "victories": unit.victories(),
      })
    });
    return view::print_json(&rows.collect::<Vec<_>>());
  }
  let rows = units(save).enumerate().map(|(index, (group, unit))| {
    let gained = unit.gained_stats();
    [
      index.to_string(),
      unit_name(unit),
      unit.class().to_string(),
      group.to_string(),
      unit.level().to_string(),
      gained.hp.to_string(),
      gained.strength.to_string(),
      gained.magic.to_string(),
      gained.skill.to_string(),
      gained.speed.to_string(),
      gained.luck.to_string(),
      gained.defense.to_string(),
      gained.resistance.to_string(),
    ]
  });
  let names = [
    "Idx",
    "Unit Name",
    "Class",
    "Group",
    "Lv",
    "HP",
    "Str",
    "Mag",
    "Skl",
    "Spd",
    "Lck",
    "Def",
    "Res",
  ];
  view::print_table(names, &rows.collect::<Vec<_>>());
  println!("{}", view::GAINED_NOTE);
  Ok(())
}

/// Lists facts about one unit.
pub fn unit(
  save: &fedit_fates::ChapterSave,
  unit: &unit::Unit,
) -> Vec<view::Field> {
  let gained = unit.gained_stats();
  let exp = unit.weapon_exp();
  let weapons = [
    ("sword", exp.sword),
    ("lance", exp.lance),
    ("axe", exp.axe),
    ("shuriken", exp.shuriken),
    ("bow", exp.bow),
    ("tome", exp.tome),
    ("staff", exp.staff),
    ("stone", exp.stone),
  ];
  let weapons = weapons.iter().filter(|(_, points)| *points > 0);
  let items = unit.inventory().into_iter().flatten().map(|item| {
    let name = custom_name(save, item.name_id())
      .map_or_else(String::new, |name| format!(" \"{name}\""));
    let equipped = if item.is_equipped() { ", equipped" } else { "" };
    format!(
      "{}{name} (forge/uses {}{equipped})",
      item.item(),
      item.forge_or_uses()
    )
  });
  let mut fields = vec![
    ("Unit", unit_name(unit)),
    ("Character", unit.character().to_string()),
    ("Class", unit.class().to_string()),
    ("Level", format!("{}, {} EXP", unit.level(), unit.exp())),
    (
      "Stats Gained",
      format!(
        "HP {}, Str {}, Mag {}, Skl {}, Spd {}, Lck {}, Def {}, Res {}",
        gained.hp,
        gained.strength,
        gained.magic,
        gained.skill,
        gained.speed,
        gained.luck,
        gained.defense,
        gained.resistance
      ),
    ),
    (
      "Weapon EXP",
      view::list(weapons.map(|(name, points)| format!("{name} {points}"))),
    ),
    (
      "Equipped Skills",
      view::list(unit.equipped_skills().iter().flatten()),
    ),
    ("Learned Skills", view::list(unit.learned_skills())),
    ("Items", view::list(items)),
    (
      "Battles",
      format!("{}, {} won", unit.battles(), unit.victories()),
    ),
  ];
  if let unit::Origin::Child(child) = unit.origin() {
    fields.push(("Father", child.father().to_string()));
  }
  fields
}

/// Prints the items in storage.
///
/// # Errors
///
/// Fails if the JSON can't be written.
pub fn print_convoy(
  save: &fedit_fates::ChapterSave,
  json: bool,
) -> Result<(), error::Error> {
  if json {
    let rows = save.convoy().iter().map(|item| {
      serde_json::json!({
        "item_id": item.item().0,
        "name": item.item().to_string(),
        "custom_name": custom_name(save, item.name_id()),
        "forge_or_uses": item.forge_or_uses(),
        "quantity": item.quantity(),
      })
    });
    return view::print_json(&rows.collect::<Vec<_>>());
  }
  let rows = save.convoy().iter().map(|item| {
    let custom = custom_name(save, item.name_id()).unwrap_or_default();
    [
      item.item().0.to_string(),
      item.quantity().to_string(),
      item.forge_or_uses().to_string(),
      item.item().to_string(),
      custom.to_string(),
    ]
  });
  let names = ["Item ID", "Qty", "Forge/Uses", "Name", "Custom Name"];
  view::print_table(names, &rows.collect::<Vec<_>>());
  Ok(())
}

/// Returns the name the player gave a weapon, if any.
fn custom_name(
  save: &fedit_fates::ChapterSave,
  id: Option<weapon_name::WeaponNameId>,
) -> Option<&str> {
  save.weapon_name(id?)
}
