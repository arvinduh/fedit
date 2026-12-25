//! End-to-end tests for viewing Fates and Echoes saves.
//!
//! The saves come from the builders that the readers' own tests use.

use std::fs;
use std::path;

use fedit_compress;
use fedit_echoes;
use fedit_fates;
use serde_json;

mod common;
#[path = "../../fedit-echoes/tests/synthetic/mod.rs"]
mod echoes;
#[path = "../../fedit-fates/tests/synthetic/mod.rs"]
mod fates;

/// A save on disk, in a directory of its own.
struct SaveOnDisk {
  /// The directory, which also holds any backups.
  dir: path::PathBuf,
  /// The save.
  file: path::PathBuf,
}

impl SaveOnDisk {
  /// Packs a save and writes it to a new directory.
  fn new(name: &str, save: &fedit_compress::Container) -> Self {
    let dir = std::env::temp_dir().join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create directory");
    let file = dir.join("Chapter0");
    let packed = fedit_compress::repack(&save.preview, &save.payload)
      .expect("pack the save");
    fs::write(&file, packed).expect("write the save");
    Self { dir, file }
  }

  /// Runs a command on the save, and returns what it printed if it worked.
  fn run(&self, command: &str, options: &[&str]) -> Result<String, String> {
    let output = common::fedit(&self.dir)
      .arg(command)
      .arg(&self.file)
      .args(options)
      .output()
      .expect("run fedit");
    let text =
      |bytes: Vec<u8>| String::from_utf8(bytes).expect("output is text");
    if output.status.success() {
      Ok(text(output.stdout))
    } else {
      Err(text(output.stderr))
    }
  }

  /// Runs a command that has to work.
  fn view(&self, command: &str, options: &[&str]) -> String {
    self.run(command, options).expect("command works")
  }

  /// Runs a command that prints JSON.
  fn json(&self, command: &str) -> serde_json::Value {
    let text = self.view(command, &["--json"]);
    serde_json::from_str(&text).expect("output is JSON")
  }

  /// Checks that every edit is refused and leaves nothing behind.
  fn refuses_edits(&self, game: &str) {
    let original = fs::read(&self.file).expect("read the save");
    for (command, options) in [
      ("edit", &["--gold", "5", "--backup"][..]),
      ("unit", &["--index", "0", "--hp", "5", "--backup"]),
      ("convoy", &["--item", "1", "--uses", "5", "--backup"]),
    ] {
      let refused = self.run(command, options).expect_err("edit is refused");
      let reason = format!("can only view {game} saves");
      assert!(refused.contains(&reason), "{command}: {refused}");
    }
    assert_eq!(
      fs::read(&self.file).expect("read the save"),
      original,
      "save is unchanged"
    );
    let files = fs::read_dir(&self.dir).expect("list the directory");
    assert_eq!(files.count(), 1, "no backup of a save that wasn't edited");
  }
}

impl Drop for SaveOnDisk {
  fn drop(&mut self) {
    let _ = fs::remove_dir_all(&self.dir);
  }
}

/// Checks that text holds every part.
fn assert_has(text: &str, parts: &[&str]) {
  for part in parts {
    assert!(text.contains(part), "no '{part}' in:\n{text}");
  }
}

/// Builds a Fates save with an avatar on the map and a child in the army.
fn fates_save(name: &str) -> SaveOnDisk {
  let sword = fedit_fates::Item::BraveSword.id().0;
  let avatar = fates::Unit {
    character: fedit_fates::Character::ALL[0].id().0,
    class: fedit_fates::Class::ALL[0].id().0,
    level: 12,
    exp: 34,
    gained: [5, 4, 3, 2, 1, 0, -1, 7],
    equipped: [fedit_fates::Skill::ALL[0].id().0, 0, 0, 0, 0],
    learned: vec![1],
    items: vec![(sword, 7, 0x43)],
    battles: 9,
    victories: 6,
    ending: fates::Ending::Avatar { name: "Tester" },
    ..Default::default()
  };
  let child = fates::Unit {
    character: 0xFFF0,
    ending: fates::Ending::Child { father: 0xFFF1 },
    ..Default::default()
  };
  let save = fates::Save {
    frames: 60 * (2 * 3600 + 3 * 60 + 4),
    gold: 4321,
    difficulty: 1,
    route: 2,
    groups: vec![(0, vec![avatar]), (3, vec![child])],
    weapon_names: vec![(5, "Poke")],
    convoy: vec![(sword, 0, 2, 40)],
    ..Default::default()
  };
  SaveOnDisk::new(name, &save.container())
}

/// Builds an Echoes save with Alm and Celica.
fn echoes_save(name: &str) -> SaveOnDisk {
  let rapier = echoes::Item {
    id: fedit_echoes::Item::Rapier.id().0,
    number: 19,
    forge_level: 3,
  };
  let alm = echoes::Unit {
    character: fedit_echoes::Character::Alm.id().0,
    class: 0x0123,
    level: 7,
    gained: [5, 4, 3, 2, 1, 0, -1, 0],
    current_hp: 21,
    learned: vec![fedit_echoes::Art::ALL[0].id().0],
    learning: vec![(fedit_echoes::Art::ALL[1].id().0, 8)],
    item: Some(rapier),
    ..Default::default()
  };
  let celica = echoes::Unit {
    character: fedit_echoes::Character::Celica.id().0,
    army: 2,
    ..Default::default()
  };
  let save = echoes::Save {
    frames: 60 * 3661,
    act: 3,
    army: 2,
    turns: 120,
    act_turns: 45,
    marks: [(1, 2), (3, 4), (5, 6)],
    groups: vec![(0, vec![alm]), (3, vec![celica])],
    convoys: [vec![None], vec![Some(rapier), None]],
    ..Default::default()
  };
  SaveOnDisk::new(name, &save.container())
}

#[test]
fn views_a_fates_save() {
  let save = fates_save("fedit_view_fates_test");
  assert_has(
    &save.view("inspect", &[]),
    &[
      "Fire Emblem Fates",
      "Tester",
      "Revelation",
      "Hard",
      "4321",
      "02:03:04",
      "1 Deployed, 1 In the army",
    ],
  );
  assert_has(
    &save.view("roster", &[]),
    &["Tester", "#65520", "Deployed", "points each unit gained"],
  );
  assert_has(
    &save.view("unit", &["--name", "tester"]),
    &["12, 34 EXP", "Def -1", "equipped", "9, 6 won"],
  );
  assert_has(
    &save.view("unit", &["--index", "1"]),
    &["#65520", "Father:", "#65521"],
  );
  assert_has(&save.view("convoy", &[]), &["Brave Sword", "40"]);

  let units = save.json("roster");
  assert_eq!(units[0]["name"], "Tester", "avatar goes by its own name");
  assert_eq!(
    units[0]["gained_stats"]["defense"], -1,
    "stats keep their sign"
  );
  assert_eq!(units[0]["items"][0]["name"], "Brave Sword", "carried item");
  assert_eq!(units[1]["index"], 1, "units are counted across groups");
  assert_eq!(save.json("convoy")[0]["quantity"], 40, "stored item");
}

#[test]
fn views_an_echoes_save() {
  let save = echoes_save("fedit_view_echoes_test");
  assert_has(
    &save.view("inspect", &[]),
    &[
      "Fire Emblem Echoes",
      "Celica",
      "120, 45 this act",
      "1 gold, 2 silver",
      "3 gold, 4 silver; 5 gold, 6 silver",
      "01:01:01",
      "0 items (Alm), 1 items (Celica)",
    ],
  );
  assert_has(
    &save.view("roster", &[]),
    &["Alm", "#0000000000000123", "Not deployed"],
  );
  assert_has(
    &save.view("unit", &["--name", "alm"]),
    &["Rapier +3", "Current HP", "21", "(8)"],
  );
  assert_has(&save.view("convoy", &[]), &["Celica", "Rapier"]);

  let units = save.json("roster");
  assert_eq!(units[0]["army"], "Alm", "army of the first unit");
  assert_eq!(units[0]["learning_arts"][0]["progress"], 8, "art progress");
  let convoy = save.json("convoy");
  assert_eq!(convoy[0]["army"], "Celica", "empty slots are left out");
  assert_eq!(convoy[0]["forge_level"], 3, "stored item");
}

#[test]
fn refuses_to_edit_other_games() {
  fates_save("fedit_edit_fates_test").refuses_edits("Fire Emblem Fates");
  echoes_save("fedit_edit_echoes_test").refuses_edits("Fire Emblem Echoes");
}

#[test]
fn names_a_unit_that_is_not_there() {
  let save = echoes_save("fedit_missing_unit_test");
  for (options, reason) in [
    (["--index", "2"], "unit index 2 out of range"),
    (["--name", "Chrom"], "character 'Chrom' not found"),
  ] {
    let error = save.run("unit", &options).expect_err("no such unit");
    assert!(error.contains(reason), "{error}");
  }
}
