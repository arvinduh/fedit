//! What the view commands show of an Echoes save.

use fedit_echoes;
use fedit_echoes::held;
use fedit_echoes::roster;
use fedit_echoes::unit;
use fedit_save;
use serde_json;

use crate::cli::error;
use crate::cli::view;

/// Lists facts about the whole save.
pub fn summary(save: &fedit_echoes::Save) -> Vec<view::Field> {
  let [first, second] = save.army_marks();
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
  let convoys = fedit_echoes::Army::ALL.map(|army| {
    let items = save.convoy(army).iter().flatten();
    format!("{} items ({army})", items.count())
  });
  vec![
    ("Game", fedit_save::Game::Echoes.to_string()),
    ("Container Kind", "Slot Save".to_string()),
    ("Act", save.act().to_string()),
    ("Army", save.current_army().to_string()),
    ("Difficulty", save.difficulty().to_string()),
    ("Mode", save.mode().to_string()),
    (
      "Turns",
      format!("{}, {} this act", save.turns(), save.act_turns()),
    ),
    ("Year", save.year().to_string()),
    ("Joint Marks", save.joint_marks().to_string()),
    ("Each Army's Marks", format!("{first}; {second}")),
    ("Play Time", save.play_time().to_string()),
    ("Units", view::list(counts)),
    ("Convoys", view::list(convoys)),
    ("CRC-32", "Valid".to_string()),
  ]
}

/// Writes which army a unit is in.
fn army(unit: &unit::Unit) -> String {
  unit
    .army()
    .map_or_else(|| "Neither".to_string(), |army| army.to_string())
}

/// Prints every unit.
///
/// # Errors
///
/// Fails if the JSON can't be written.
pub fn print_roster(
  save: &fedit_echoes::Save,
  json: bool,
) -> Result<(), error::Error> {
  if json {
    let rows = save.units().enumerate().map(|(index, (id, unit))| {
      let gained = unit.gained_stats();
      let learning = unit.learning_arts().iter();
      serde_json::json!({
        "index": index,
        "name": unit.name(),
        "class": unit.class().to_string(),
        "army": unit.army().map(|army| army.to_string()),
        "group": id.group.to_string(),
        "level": unit.level(),
        "exp": unit.exp(),
        "current_hp": unit.current_hp(),
        "gained_stats": {
          "hp": gained.hp,
          "attack": gained.attack,
          "skill": gained.skill,
          "speed": gained.speed,
          "luck": gained.luck,
          "defense": gained.defense,
          "resistance": gained.resistance,
          "movement": gained.movement,
        },
        "learned_arts": unit
          .learned_arts()
          .iter()
          .map(ToString::to_string)
          .collect::<Vec<_>>(),
        "learning_arts": learning
          .map(|art| serde_json::json!({
            "name": art.art().to_string(),
            "progress": art.progress(),
          }))
          .collect::<Vec<_>>(),
        "items": unit
          .inventory()
          .iter()
          .flatten()
          .map(item_json)
          .collect::<Vec<_>>(),
        "battles": unit.battles(),
        "victories": unit.victories(),
        "falls": unit.falls(),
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
      army(unit),
      id.group.to_string(),
      unit.level().to_string(),
      gained.hp.to_string(),
      gained.attack.to_string(),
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
    "Army",
    "Group",
    "Lv",
    "HP",
    "Atk",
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
pub fn unit(unit: &unit::Unit) -> Vec<view::Field> {
  let gained = unit.gained_stats();
  let learning = unit.learning_arts().iter();
  let learning =
    learning.map(|art| format!("{} ({})", art.art(), art.progress()));
  let items = unit.inventory().iter().flatten().map(|item| {
    let forge = match item.forge_level() {
      0 => String::new(),
      level => format!(" +{level}"),
    };
    format!("{}{forge}", item.item())
  });
  vec![
    ("Unit", unit.name()),
    ("Class", unit.class().to_string()),
    ("Army", army(unit)),
    ("Level", format!("{}, {} EXP", unit.level(), unit.exp())),
    ("Current HP", unit.current_hp().to_string()),
    (
      "Stats Gained",
      format!(
        "HP {}, Atk {}, Skl {}, Spd {}, Lck {}, Def {}, Res {}, Mov {}",
        gained.hp,
        gained.attack,
        gained.skill,
        gained.speed,
        gained.luck,
        gained.defense,
        gained.resistance,
        gained.movement
      ),
    ),
    ("Learned Arts", view::list(unit.learned_arts())),
    ("Learning (Points)", view::list(learning)),
    ("Item", view::list(items)),
    (
      "Battles",
      format!("{}, {} won", unit.battles(), unit.victories()),
    ),
    ("Falls", unit.falls().to_string()),
  ]
}

/// Prints the items in both armies' storage.
///
/// # Errors
///
/// Fails if the JSON can't be written.
pub fn print_convoy(
  save: &fedit_echoes::Save,
  json: bool,
) -> Result<(), error::Error> {
  let items = fedit_echoes::Army::ALL.into_iter().flat_map(|army| {
    let slots = save.convoy(army).iter().enumerate();
    slots.filter_map(move |(slot, item)| Some((army, slot, item.as_ref()?)))
  });
  if json {
    let rows = items.map(|(army, slot, item)| {
      let mut row = item_json(item);
      row["army"] = army.to_string().into();
      row["slot"] = slot.into();
      row
    });
    return view::print_json(&rows.collect::<Vec<_>>());
  }
  let rows = items.map(|(army, slot, item)| {
    [
      army.to_string(),
      slot.to_string(),
      item.forge_level().to_string(),
      item.item().to_string(),
    ]
  });
  let names = ["Army", "Slot", "Forge", "Name"];
  view::print_table(names, &rows.collect::<Vec<_>>());
  Ok(())
}

/// Describes an item as JSON.
fn item_json(item: &held::HeldItem) -> serde_json::Value {
  serde_json::json!({
    "item_id": format!("{:016X}", item.item().0),
    "name": item.item().to_string(),
    "forge_level": item.forge_level(),
  })
}
