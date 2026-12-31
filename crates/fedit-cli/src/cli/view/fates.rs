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
pub fn summary(save: &fedit_fates::Save) -> Vec<view::Field> {
  let preview = save.preview();
  let mut counts: Vec<(roster::Group, usize)> = Vec::new();
  for (id, _) in save.units() {
    match counts.last_mut() {
      Some((group, count)) if *group == id.group => *count += 1,
      _ => counts.push((id.group, 1)),
    }
  }
  let counts = counts
    .iter()
    .map(|(group, count)| format!("{count} {group}"));
  let paralogues = |state| -> Vec<u8> {
    let paralogues = save.paralogues().filter(|&(_, own)| own == state);
    paralogues.map(|(number, _)| number).collect()
  };
  vec![
    ("Game", fedit_save::Game::Fates.to_string()),
    ("Container Kind", "Slot Save".to_string()),
    ("Avatar", preview.avatar_name()),
    ("Route", save.route().to_string()),
    ("Chapter", save.chapter().to_string()),
    (
      "Chapters Cleared",
      save.cleared_chapters().len().to_string(),
    ),
    (
      "Paralogues",
      view::paralogues(
        &paralogues(fedit_fates::ParalogueState::Completed),
        &paralogues(fedit_fates::ParalogueState::Unlocked),
      ),
    ),
    ("Difficulty", save.difficulty().to_string()),
    ("Mode", save.mode().to_string()),
    ("Gold", save.gold().to_string()),
    ("Play Time", save.play_time().to_string()),
    ("Units", view::list(counts)),
    ("Convoy", format!("{} kinds of item", save.convoy().len())),
    ("CRC-32", "Valid".to_string()),
  ]
}

/// Prints every unit.
///
/// # Errors
///
/// Fails if the JSON can't be written.
pub fn print_roster(
  save: &fedit_fates::Save,
  json: bool,
) -> Result<(), error::Error> {
  if json {
    let rows = save.units().enumerate().map(|(index, (id, unit))| {
      let gained = unit.gained_stats();
      let items = unit.inventory().into_iter().enumerate();
      serde_json::json!({
        "index": index,
        "name": unit.name(),
        "character": unit.character().to_string(),
        "class": unit.class().to_string(),
        "group": id.group.to_string(),
        "level": unit.level(),
        "exp": unit.exp(),
        "current_hp": unit.current_hp(),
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
        "weapon_exp": weapon_exp(unit)
          .into_iter()
          .map(|(name, points)| (name.to_string(), points.into()))
          .collect::<serde_json::Map<_, _>>(),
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
          .filter_map(|(slot, item)| Some((slot, item?)))
          .map(|(slot, item)| serde_json::json!({
            "slot": slot,
            "name": item.item().to_string(),
            "custom_name": custom_name(save, item.name_id()),
            "forge_or_uses": item.forge_or_uses(),
            "equipped": item.is_equipped(),
          }))
          .collect::<Vec<_>>(),
        "boots": unit.boots(),
        "battles": unit.battles(),
        "victories": unit.victories(),
      })
    });
    return view::print_json(&rows.collect::<Vec<_>>());
  }
  let rows = save.units().enumerate().map(|(index, (id, unit))| {
    let gained = unit.gained_stats();
    [
      index.to_string(),
      unit.name(),
      unit.class().to_string(),
      id.group.to_string(),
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
pub fn unit(save: &fedit_fates::Save, unit: &unit::Unit) -> Vec<view::Field> {
  let gained = unit.gained_stats();
  let weapons = weapon_exp(unit);
  let items = unit.inventory().into_iter().enumerate();
  let items = items.filter_map(|(slot, item)| Some((slot, item?)));
  let items = items.map(|(slot, item)| {
    let name = custom_name(save, item.name_id())
      .map_or_else(String::new, |name| format!(" \"{name}\""));
    let equipped = if item.is_equipped() { ", equipped" } else { "" };
    format!(
      "{slot}: {}{name} (forge/uses {}{equipped})",
      item.item(),
      item.forge_or_uses()
    )
  });
  let mut fields = vec![
    ("Unit", unit.name()),
    ("Character", unit.character().to_string()),
    ("Class", unit.class().to_string()),
    ("Level", format!("{}, {} EXP", unit.level(), unit.exp())),
    ("Current HP", unit.current_hp().to_string()),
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
    ("Movement From Boots", unit.boots().to_string()),
    (
      "Weapon EXP",
      view::list(
        weapons
          .iter()
          .map(|(name, points)| format!("{name} {points}")),
      ),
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
  if let Some(friend) = unit.a_plus_partner() {
    fields.push(("Rank A+ With", friend.to_string()));
  }
  if let Some([father, mother]) = unit.parents() {
    fields.push(("Father", father.to_string()));
    fields.push(("Mother", mother.to_string()));
  }
  fields
}

/// Lists the experience with each kind of weapon.
const fn weapon_exp(unit: &unit::Unit) -> [(&'static str, u8); 8] {
  let exp = unit.weapon_exp();
  [
    ("sword", exp.sword),
    ("lance", exp.lance),
    ("axe", exp.axe),
    ("shuriken", exp.shuriken),
    ("bow", exp.bow),
    ("tome", exp.tome),
    ("staff", exp.staff),
    ("stone", exp.stone),
  ]
}

/// Prints the items in storage.
///
/// # Errors
///
/// Fails if the JSON can't be written.
pub fn print_convoy(
  save: &fedit_fates::Save,
  json: bool,
) -> Result<(), error::Error> {
  if json {
    let rows = save.convoy().iter().enumerate().map(|(entry, item)| {
      serde_json::json!({
        "entry": entry,
        "item_id": item.item().0,
        "name": item.item().to_string(),
        "custom_name": custom_name(save, item.name_id()),
        "forge_or_uses": item.forge_or_uses(),
        "quantity": item.quantity(),
      })
    });
    return view::print_json(&rows.collect::<Vec<_>>());
  }
  let rows = save.convoy().iter().enumerate().map(|(entry, item)| {
    let custom = custom_name(save, item.name_id()).unwrap_or_default();
    [
      entry.to_string(),
      item.item().0.to_string(),
      item.quantity().to_string(),
      item.forge_or_uses().to_string(),
      item.item().to_string(),
      custom,
    ]
  });
  let names = [
    "Entry",
    "Item ID",
    "Qty",
    "Forge/Uses",
    "Name",
    "Custom Name",
  ];
  view::print_table(names, &rows.collect::<Vec<_>>());
  Ok(())
}

/// Returns the name the player gave a weapon, if any.
fn custom_name(
  save: &fedit_fates::Save,
  id: Option<weapon_name::WeaponNameId>,
) -> Option<String> {
  save.weapon_name(id?)
}
