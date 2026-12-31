//! End-to-end tests for viewing and editing Fates and Echoes saves.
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

  /// Runs a command on the save, and returns whether it worked and what it
  /// printed as output and as errors.
  fn output(&self, command: &str, options: &[&str]) -> (bool, String, String) {
    let output = common::fedit(&self.dir)
      .arg(command)
      .arg(&self.file)
      .args(options)
      .output()
      .expect("run fedit");
    let text =
      |bytes: Vec<u8>| String::from_utf8(bytes).expect("output is text");
    let is_success = output.status.success();
    (is_success, text(output.stdout), text(output.stderr))
  }

  /// Runs a command on the save, and returns what it printed if it worked.
  fn run(&self, command: &str, options: &[&str]) -> Result<String, String> {
    let (is_success, output, errors) = self.output(command, options);
    if is_success { Ok(output) } else { Err(errors) }
  }

  /// Runs a command that has to work, and returns its warnings.
  fn warnings(&self, command: &str, options: &[&str]) -> String {
    let (is_success, _, warnings) = self.output(command, options);
    assert!(is_success, "{command} {options:?}: {warnings}");
    warnings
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

  /// Checks that a command is refused for a reason, and leaves nothing behind.
  fn refuses(&self, command: &str, options: &[&str], reason: &str) {
    let original = fs::read(&self.file).expect("read the save");
    let files = || {
      let files = fs::read_dir(&self.dir).expect("list the directory");
      files.count()
    };
    let before = files();
    let refused = self.run(command, options).expect_err("edit is refused");
    assert!(refused.contains(reason), "{command} {options:?}: {refused}");
    assert_eq!(
      fs::read(&self.file).expect("read the save"),
      original,
      "{command} {options:?}: the save is unchanged"
    );
    assert_eq!(files(), before, "no backup of a save that wasn't edited");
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
    class: fedit_fates::Class::NohrPrince.id().0,
    level: 12,
    exp: 34,
    // 8 of its own, 17 from the class and 5 from the skill.
    hp: 30,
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
    ending: fates::Ending::Child {
      father: 0xFFF1,
      mother: 0xFFF2,
    },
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

/// Builds a Fates save with Hinata, Subaki, Takumi and Oboro.
///
/// Hinata has rank A+ with Subaki, and rank B with Takumi. The first paralogue
/// is unlocked, and those of Kiragi and Hisame are locked.
fn fates_supports_save(name: &str) -> SaveOnDisk {
  use fedit_fates::Character as C;
  let unit = |character: C, class: fedit_fates::Class, points: &[_]| {
    let mut supports = vec![0; 19];
    for &(place, points) in points {
      supports[place] = points;
    }
    fates::Unit {
      character: character.id().0,
      class: class.id().0,
      supports,
      ..Default::default()
    }
  };
  let samurai = fedit_fates::Class::SamuraiMale;
  let camp = vec![
    fates::Unit {
      a_plus: C::Subaki.id().0,
      ..unit(C::Hinata, samurai, &[(2, 10), (4, 14)])
    },
    unit(C::Subaki, samurai, &[(4, 14)]),
    unit(C::Takumi, samurai, &[(3, 10)]),
    unit(C::Oboro, fedit_fates::Class::SamuraiFemale, &[]),
  ];
  let save = fates::Save {
    cleared: vec![(9, 5)],
    places: vec![(9, 2), (77, 1), (84, 0), (87, 0)],
    groups: vec![(3, camp)],
    ..Default::default()
  };
  SaveOnDisk::new(name, &save.container())
}

/// Builds an Echoes save with Alm and Celica.
fn echoes_save(name: &str) -> SaveOnDisk {
  let rapier = echoes::Item {
    id: fedit_echoes::Item::Rapier.id().0,
    number: 19,
    name: 0,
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
    // Alm with Faye and Clair, and Celica with Mae.
    supports: vec![
      (0x6144_E41F_49F7_29DB, [2, 50, 50, 90]),
      (0x61A4_21BD_4ABA_7FC9, [0, 9, 9, 20]),
      (0x77C9_522B_3AED_F86D, [1, 20, 20, 45]),
    ],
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
      "1 Deployed, 1 Camp",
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
    &["Alm", "#0000000000000123", "Camp"],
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
fn changes_fates_supports() {
  let save = fates_supports_save("fedit_fates_supports_test");
  let original = fs::read(&save.file).expect("read the save");
  assert_eq!(
    save.json("supports"),
    serde_json::json!([
      {"character": "Hinata", "partner": "Subaki", "rank": "A+"},
      {"character": "Hinata", "partner": "Takumi", "rank": "B"},
    ]),
    "each pair once, and the one with rank A+ first"
  );
  let subakis = save.view("supports", &["--name", "subaki"]);
  assert_has(&subakis, &["A     Subaki and Hinata"]);
  let hinata = save.view("unit", &["--name", "hinata"]);
  assert_has(&hinata, &["Rank A+ With:", "Subaki"]);

  let set = |name, with, rank| ["--name", name, "--with", with, "--rank", rank];
  let subaki = set("Subaki", "Hinata", "a+");
  let printed = save.view("supports", &subaki);
  assert_has(&printed, &["Gave Subaki rank A+ with Hinata"]);
  save.view("supports", &set("Hinata", "Subaki", "a"));
  let hinatas = save.view("supports", &["--name", "Hinata"]);
  assert_has(&hinatas, &["A     Hinata and Subaki"]);
  save.refuses("supports", &set("Hinata", "Subaki", "c"), "Add --fix");
  save.refuses("supports", &set("Takumi", "Hinata", "a+"), "needs rank A");
  save.refuses("supports", &set("Takumi", "Hinata", "s"), "can't marry");
  save.refuses("supports", &set("Takumi", "Leo", "c"), "'Leo' not found");

  // The fixes unlock what the marriage opens, up to the last paralogue.
  let marry = [&set("Oboro", "Hinata", "s")[..], &["--fix"]].concat();
  let printed = save.view("supports", &marry);
  assert_has(&printed, &["Fixed paralogue 11", "Oboro and Hinata to S"]);
  let described = save.view("inspect", &[]);
  assert_has(&described, &["Paralogues:", "1, 11 unlocked"]);
  let lock = ["--lock-paralogue", "11"];
  save.view("edit", &lock);
  assert_has(&save.view("inspect", &[]), &["1 unlocked"]);
  let unlock = ["--unlock-paralogue", "8"];
  save.refuses("edit", &unlock, "Takumi isn't married");
  save.refuses("edit", &["--unlock-paralogue", "20"], "no paralogue 20");
  assert_ne!(fs::read(&save.file).expect("read the save"), original);
}

#[test]
fn changes_echoes_supports() {
  let save = echoes_save("fedit_echoes_supports_test");
  assert_eq!(
    save.json("supports"),
    serde_json::json!([
      {"character": "Alm", "partner": "Faye", "rank": "B"},
      {"character": "Celica", "partner": "Mae", "rank": "C"},
    ]),
    "each pair once"
  );
  let set = |name, with, rank| ["--name", name, "--with", with, "--rank", rank];
  let printed = save.view("supports", &set("faye", "alm", "c"));
  assert_has(&printed, &["support of Faye and Alm to C"]);
  let faye = save.view("supports", &["--name", "Faye"]);
  assert_has(&faye, &["C     Faye and Alm"]);
  save.refuses("supports", &set("Alm", "Faye", "a"), "needs act 4");
  save.refuses(
    "supports",
    &set("Alm", "Clair", "c"),
    "Clair isn't in the save",
  );
  save.refuses("supports", &set("Alm", "Faye", "s"), "can't marry");
  save.refuses("supports", &set("Alm", "Celica", "c"), "can't support");
  save.refuses("supports", &set("Clive", "Python", "c"), "downloadable");
  save.refuses("supports", &set("Alm", "Leo", "c"), "no character 'Leo'");
}

#[test]
fn edits_a_fates_save() {
  let save = fates_save("fedit_edit_fates_test");
  let original = fs::read(&save.file).expect("read the save");
  let options = ["--gold", "777", "--difficulty", "normal"];
  save.view("edit", &[&options[..], &["--mode", "phoenix"]].concat());
  assert_has(&save.view("inspect", &[]), &["777", "Normal", "Phoenix"]);

  let brave_sword = ["--slot", "0", "--forge", "7"];
  let skills = ["--equip-skills", ""];
  let options = [&["--name", "tester", "--level", "20", "--exp", "0"][..]];
  let options = [&options.concat()[..], &brave_sword, &skills].concat();
  let printed = save.view("unit", &options);
  assert_has(&printed, &["Updated Tester"]);
  let unit = &save.json("roster")[0];
  assert_eq!(unit["level"], 20, "level");
  assert_eq!(unit["exp"], 0, "EXP");
  assert_eq!(unit["items"][0]["slot"], 0, "slot of the weapon");
  assert_eq!(unit["items"][0]["forge_or_uses"], 7, "forge level");
  assert_eq!(unit["items"][0]["equipped"], true, "it stays equipped");
  let none = serde_json::json!([]);
  assert_eq!(unit["equipped_skills"], none, "no skills are equipped");

  let skill = fedit_fates::Skill::ALL[0].name();
  let typed = skill.to_lowercase();
  save.view("unit", &["--index", "0", "--equip-skills", &typed]);
  let equipped = &save.json("roster")[0]["equipped_skills"];
  assert_eq!(*equipped, serde_json::json!([skill]), "skill by its name");

  for _ in 0..3 {
    save.view("restore", &[]);
  }
  assert_eq!(
    fs::read(&save.file).expect("read the save"),
    original,
    "every edit can be taken back"
  );
}

#[test]
fn changes_the_class_of_a_fates_unit() {
  let save = fates_save("fedit_class_fates_test");
  let unit = || {
    let unit = &save.json("roster")[0];
    let numbers = ["level", "exp", "current_hp"];
    let numbers = numbers.map(|name| unit[name].as_u64().expect("a number"));
    let class = unit["class"].as_str().expect("a name").to_string();
    (class, numbers)
  };
  let named = |class: &str, numbers| (class.to_string(), numbers);
  let tester = |options: &[&str]| {
    save.view("unit", &[&["--name", "tester"], options].concat())
  };
  // Either name stands for the version that fits the unit.
  tester(&["--class", "nohr princess"]);
  assert_eq!(unit(), named("Nohr Prince", [12, 34, 30]), "as before");
  tester(&["--promote", "nohr noble"]);
  assert_eq!(unit(), named("Nohr Noble", [1, 0, 31]), "promoted");
  tester(&["--class", "Great Knight", "--level", "9"]);
  assert_eq!(unit(), named("Great Knight", [9, 0, 34]), "both at once");
  let printed = tester(&["--class", "archer", "--fix"]);
  assert_has(&printed, &["Fixed Tester", "unequip it", "Updated Tester"]);
  assert_eq!(unit(), named("Archer", [9, 0, 30]), "a base class again");
  assert_eq!(
    save.json("roster")[0]["items"][0]["equipped"],
    false,
    "sword"
  );
  tester(&["--promote", "sniper", "--level", "3", "--exp", "4"]);
  assert_eq!(unit(), named("Sniper", [3, 4, 32]), "the level comes last");
  let shown = save.view("unit", &["--index", "0"]);
  assert_has(&shown, &["Sniper", "Current HP", "32"]);
}

#[test]
fn refuses_classes_that_a_unit_cannot_have() {
  let save = fates_save("fedit_refuse_class_test");
  let index = ["--index", "0"];
  for (options, reason) in [
    (&["--class", "archer"][..], "Add --fix"),
    (&["--class", "songstress"], "doesn't match their gender"),
    (&["--class", "faceless"], "not a class for playable units"),
    (&["--class", "wizard"], "no class called 'wizard'"),
    (
      &["--promote", "songstress"],
      "can't promote from Nohr Prince",
    ),
    (
      &["--promote", "hero", "--class", "hero"],
      "cannot be used with",
    ),
  ] {
    save.refuses("unit", &[&index[..], options].concat(), reason);
  }
}

#[test]
fn edits_an_echoes_save() {
  let save = echoes_save("fedit_edit_echoes_test");
  assert_has(&save.view("inspect", &[]), &["Classic"]);
  let options = ["--difficulty", "normal", "--silver", "9999", "--backup"];
  let printed = save.view("edit", &options);
  assert_has(&printed, &["Backup created"]);
  assert!(save.file.with_extension("bak").exists(), "backup is there");
  assert_has(
    &save.view("inspect", &[]),
    &["Normal", "1 gold, 9999 silver"],
  );
  save.view("edit", &["--gold", "999"]);
  assert_has(&save.view("inspect", &[]), &["999 gold, 9999 silver"]);

  let options = ["--name", "celica", "--level", "20", "--exp", "99"];
  assert_has(&save.view("unit", &options), &["Updated Celica"]);
  let unit = &save.json("roster")[1];
  assert_eq!((&unit["level"], &unit["exp"]), (&20.into(), &99.into()));
}

#[test]
fn renames_the_avatar_of_a_fates_save() {
  let avatar = fates::Unit {
    character: fedit_fates::Character::CorrinFemale.id().0,
    class: fedit_fates::Class::NohrPrincess.id().0,
    supports: vec![0; 67],
    ending: fates::Ending::Avatar { name: "Tester" },
    ..Default::default()
  };
  let save = fates::Save {
    groups: vec![(3, vec![avatar])],
    ..Default::default()
  };
  let save = SaveOnDisk::new("fedit_rename_fates_test", &save.container());
  save.view("edit", &["--avatar-name", "Kamui"]);
  assert_has(&save.view("inspect", &[]), &["Kamui"]);
  assert_eq!(save.json("roster")[0]["name"], "Kamui", "the unit too");
  let long = ["--avatar-name", "ThirteenChars"];
  save.refuses("edit", &long, "1 to 12 characters");

  let guest = fates_save("fedit_rename_guest_test");
  let name = ["--avatar-name", "Kamui"];
  guest.refuses("edit", &name, "avatar is not in this save");
}

#[test]
fn changes_the_mode_of_an_echoes_save() {
  let save = echoes::Save {
    groups: vec![(3, vec![echoes::Unit::default()])],
    ..Default::default()
  };
  let save = SaveOnDisk::new("fedit_mode_echoes_test", &save.container());
  assert_has(&save.view("inspect", &[]), &["Classic"]);
  save.view("edit", &["--mode", "casual"]);
  assert_has(&save.view("inspect", &[]), &["Casual"]);
}

#[test]
fn refuses_edits_that_break_a_rule() {
  let save = fates_save("fedit_break_fates_test");
  save.refuses("edit", &["--gold", "1000000"], "more than the limit");
  save.refuses("edit", &["--mode", "phoenix", "--backup"], "Phoenix");
  let highest = ["--index", "0", "--level", "20"];
  save.refuses("unit", &highest, "Add --fix");
  save.refuses("unit", &["--index", "0", "--exp", "100"], "Add --fix");
  save.refuses(
    "unit",
    &["--index", "0", "--equip-skills", "Aptitude, Aptitude"],
    "Aptitude",
  );
  let forge = |level| ["--index", "0", "--slot", "0", "--forge", level];
  save.refuses("unit", &forge("8"), "Brave Sword");
  let printed = save.view("unit", &[&highest[..], &["--fix"]].concat());
  assert_has(&printed, &["Fixed Tester", "Updated Tester"]);

  let save = echoes_save("fedit_break_echoes_test");
  save.refuses("edit", &["--gold", "70000", "--backup"], "Add --fix");
  save.refuses("edit", &["--mode", "casual"], "units are in Deployed");
  save.refuses("unit", &["--index", "0", "--level", "21"], "Add --fix");
}

#[test]
fn refuses_options_that_a_game_does_not_have() {
  let index = ["--index", "0"];
  let save = fates_save("fedit_option_fates_test");
  let game = "work for Fire Emblem Fates saves";
  for options in [&["--silver", "5"][..], &["--difficulty", "lunatic-plus"]] {
    save.refuses("edit", options, game);
  }
  save.refuses("unit", &[&index[..], &["--hp", "5"]].concat(), "'--hp'");
  save.refuses("convoy", &["--item", "1", "--uses", "5", "--backup"], game);

  let save = echoes_save("fedit_option_echoes_test");
  let boots = [&index[..], &["--boots", "1"]].concat();
  save.refuses("unit", &boots, "'--boots'");
  let a_plus = ["--name", "Alm", "--with", "Clair", "--rank", "a+"];
  save.refuses("supports", &a_plus, "'--rank a+'");
  let unlock = ["--unlock-paralogue", "1"];
  save.refuses("edit", &unlock, "'--unlock-paralogue'");
  save.refuses("edit", &["--mode", "phoenix"], "'--mode phoenix'");
  let name = ["--gold", "5", "--avatar-name", "Bob"];
  save.refuses("edit", &name, "'--avatar-name'");
  let lunatic = ["--difficulty", "lunatic"];
  save.refuses("edit", &lunatic, "'--difficulty lunatic'");
  let uses = ["--slot", "0", "--uses", "1"];
  save.refuses("unit", &[&index[..], &uses].concat(), "'--uses'");
  save.refuses("convoy", &["--item", "1", "--uses", "5"], "'--item'");
  let learn = [&index[..], &["--learn", "Astra"]].concat();
  save.refuses("unit", &learn, "'--learn'");
  let unequip = [&index[..], &["--unequip"]].concat();
  save.refuses("unit", &unequip, "'--unequip'");
  save.refuses("convoy", &["--entry", "0", "--uses", "1"], "'--uses'");
  let several = ["--add", "Soup", "--army", "alm", "--count", "2"];
  save.refuses("convoy", &several, "'--count'");
}

#[test]
fn changes_records_in_both_games() {
  let fates = fates_save("fedit_records_fates_test");
  let echoes = echoes_save("fedit_records_echoes_test");
  for save in [&fates, &echoes] {
    save.view("edit", &["--play-time", "12:34:56"]);
    assert_has(&save.view("inspect", &[]), &["12:34:56"]);
    let too_long = ["--play-time", "1000:00:00"];
    save.refuses("edit", &too_long, "Add --fix");
    save.refuses("edit", &["--play-time", "soon"], "use hh:mm:ss");

    let index = ["--index", "0"];
    let gained = ["--gained", "speed=12", "--gained", "HP=20"];
    let record = ["--battles", "300", "--victories", "200"];
    let options = [&index[..], &gained, &record].concat();
    let warnings = save.warnings("unit", &options);
    assert_has(&warnings, &["HP, Speed may now be above the cap"]);
    let unit = &save.json("roster")[0];
    assert_eq!(unit["gained_stats"]["speed"], 12, "points in speed");
    assert_eq!(unit["gained_stats"]["hp"], 20, "points in HP");
    assert_eq!(
      (&unit["battles"], &unit["victories"]),
      (&300.into(), &200.into())
    );
    let unknown = [&index[..], &["--gained", "charm=1"]].concat();
    save.refuses("unit", &unknown, "no 'charm'. Use one of: HP, ");
    let bad = [&index[..], &["--gained", "speed"]].concat();
    save.refuses("unit", &bad, "NAME=NUMBER");
    let too_high = [&index[..], &["--gained", "luck=99"]].concat();
    save.refuses("unit", &too_high, "Add --fix");
  }
}

#[test]
fn changes_echoes_classes() {
  let save = echoes_save("fedit_class_echoes_test");
  let class = |index: usize| save.json("roster")[index]["class"].clone();
  // Two classes are called Priestess, and Celica has one for herself.
  let celica = ["--name", "Celica"];
  let options = [&celica[..], &["--class", "priestess"]].concat();
  let warnings = save.warnings("unit", &options);
  assert_has(&warnings, &["stats below the Priestess class's own"]);
  let promoted = ["--promote", "princess", "--level", "3"];
  save.warnings("unit", &[&celica[..], &promoted].concat());
  let index = usize::from(save.json("roster")[1]["name"] == "Celica");
  assert_eq!(class(index), "Princess", "only hers leads to that");
  assert_eq!(
    save.json("roster")[index]["level"],
    3,
    "after starting over"
  );

  for (options, reason) in [
    (["--class", "hero"], "doesn't match their gender"),
    (["--class", "rigain"], "isn't part of the base game"),
    (["--class", "balrog"], "only enemies have it"),
    (["--class", "wizard"], "no class called 'wizard'"),
    (
      ["--promote", "saint"],
      "can't promote from Princess to Saint",
    ),
  ] {
    save.refuses("unit", &[&celica[..], &options].concat(), reason);
  }
}

#[test]
fn trains_a_fates_unit() {
  let save = fates_save("fedit_train_fates_test");
  let index = ["--index", "0"];
  let options = ["--weapon-exp", "sword=251", "--weapon-exp", "Tome=21"];
  save.view("unit", &[&index[..], &options, &["--boots", "2"]].concat());
  let options = ["--learn", "Astra, sol", "--forget", "hp +5"];
  let equip = ["--equip-skills", "Sol"];
  save.view("unit", &[&index[..], &options, &equip].concat());
  let unit = &save.json("roster")[0];
  assert_eq!(unit["weapon_exp"]["sword"], 251, "rank S");
  assert_eq!(unit["weapon_exp"]["tome"], 21, "rank D");
  assert_eq!(unit["boots"], 2, "movement from Boots");
  let learned = serde_json::json!(["Astra", "Sol"]);
  assert_eq!(unit["learned_skills"], learned, "learned");
  assert_eq!(
    unit["equipped_skills"],
    serde_json::json!(["Sol"]),
    "equipped"
  );
  for (options, reason) in [
    (
      ["--weapon-exp", "stick=5"],
      "no 'stick'. Use one of: Sword, ",
    ),
    (["--weapon-exp", "sword=0"], "Add --fix"),
    (["--boots", "3"], "Add --fix"),
    (["--learn", "Dragonskin"], "not a skill for playable units"),
    (["--learn", "Haiku"], "belongs to one character"),
    (["--learn", "Juggling"], "no skill called 'Juggling'"),
  ] {
    save.refuses("unit", &[&index[..], &options].concat(), reason);
  }
}

#[test]
fn equips_and_names_items_in_a_fates_save() {
  let save = fates_save("fedit_equip_fates_test");
  let unit = |options: &[&str]| {
    save.view("unit", &[&["--index", "0"][..], options].concat())
  };
  let items = || save.json("roster")[0]["items"].clone();
  unit(&["--give", "Silver Sword", "--give", "Vulnerary"]);
  let warnings = save.warnings("unit", &["--index", "0", "--equip", "1"]);
  assert_has(&warnings, &["rank is high enough"]);
  assert_eq!(items()[0]["name"], "Silver Sword", "it moves to the front");
  assert_eq!(items()[0]["equipped"], true, "and is in hand");
  assert_eq!(items()[1]["equipped"], false, "instead of the other one");
  unit(&["--slot", "0", "--forge", "2", "--weapon-name", "Fang"]);
  assert_eq!(items()[0]["custom_name"], "Fang", "its name");
  unit(&["--slot", "2", "--uses", "1", "--unequip"]);
  assert_eq!(items()[2]["forge_or_uses"], 1, "uses");
  assert_eq!(items()[0]["equipped"], false, "nothing is in hand");
  unit(&["--slot", "0", "--weapon-name", ""]);
  let nothing = serde_json::Value::Null;
  assert_eq!(items()[0]["custom_name"], nothing, "no name");

  let named = ["--entry", "0", "--forge", "7", "--weapon-name", "Mine"];
  let printed = save.view("convoy", &named);
  assert_has(&printed, &["Updated convoy entry 0"]);
  assert_eq!(save.json("convoy")[0]["custom_name"], "Mine", "all of them");
  assert_eq!(save.json("convoy")[0]["forge_or_uses"], 7, "forged");

  let index = ["--index", "0"];
  for (options, reason) in [
    (&["--slot", "0"][..], "--forge"),
    (&["--forge", "1"], "--slot"),
    (&["--slot", "0", "--uses", "1"], "doesn't count its uses"),
    (&["--slot", "2", "--uses", "4"], "Add --fix"),
    (
      &["--slot", "2", "--weapon-name", "Juice"],
      "given that name",
    ),
    (&["--equip", "2"], "Add --fix"),
    (&["--equip", "4"], "nothing in slot 4"),
    (&["--equip", "0", "--take", "1"], "cannot be used with"),
    (&["--equip", "0", "--unequip"], "cannot be used with"),
  ] {
    let options = [&index[..], options].concat();
    let refused = save.run("unit", &options).expect_err("it is refused");
    assert!(refused.contains(reason), "{options:?}: {refused}");
  }
  for (options, reason) in [
    (&["--entry", "0"][..], "Use --forge, or in Fates also"),
    (&["--entry", "9", "--forge", "1"], "no entry 9"),
    (&["--entry", "0", "--uses", "1"], "doesn't count its uses"),
    (
      &["--entry", "0", "--item", "1", "--uses", "1"],
      "cannot be used",
    ),
    (&["--entry", "0", "--add", "Heal"], "cannot be used with"),
    (&["--forge", "1"], "--entry"),
  ] {
    let refused = save.run("convoy", options).expect_err("it is refused");
    assert!(refused.contains(reason), "{options:?}: {refused}");
  }
}

#[test]
fn gives_and_takes_items_in_a_fates_save() {
  let save = fates_save("fedit_items_fates_test");
  let items = |unit: usize| {
    let items = save.json("roster")[unit]["items"].clone();
    let items = items.as_array().expect("a list").clone();
    let name = |item: &serde_json::Value| {
      format!("{} {}", item["name"], item["forge_or_uses"]).replace('"', "")
    };
    items.iter().map(name).collect::<Vec<_>>()
  };
  let give = ["--give", "vulnerary", "--give", "Silver Sword +3"];
  let options = [&["--index", "1"][..], &give].concat();
  assert_has(&save.view("unit", &options), &["Updated #65520"]);
  assert_eq!(items(1), ["Vulnerary 3", "Silver Sword 3"], "in that order");
  // Slots are the ones shown before the command, whatever their order.
  let take = ["--index", "1", "--take", "0", "--take", "1"];
  let options = [&take[..], &["--give", "Heal"]].concat();
  save.view("unit", &options);
  assert_eq!(items(1), ["Heal 20"], "the old items are gone");

  let printed = save.view("convoy", &["--add", "Elixir", "--count", "7"]);
  assert_has(&printed, &["Added 7 Elixir"]);
  let printed = save.view("convoy", &["--remove", "0", "--count", "39"]);
  assert_has(&printed, &["Removed 39 Brave Sword"]);
  let convoy = save.json("convoy");
  assert_eq!(convoy[0]["quantity"], 1, "one is left");
  assert_eq!(convoy[1]["entry"], 1, "place in the convoy");
  assert_eq!(convoy[1]["name"], "Elixir", "a new entry");
  assert_eq!(convoy[1]["quantity"], 7, "all in one entry");
  assert_has(
    &save.view("convoy", &["--remove", "1"]),
    &["Removed 7 Elixir"],
  );
  assert_eq!(
    save.json("convoy")[1],
    serde_json::Value::Null,
    "it is gone"
  );
}

#[test]
fn adds_and_removes_items_in_an_echoes_save() {
  let save = echoes_save("fedit_items_echoes_test");
  let printed = save.view("convoy", &["--add", "soup", "--army", "celica"]);
  assert_has(&printed, &["Added soup to Celica's convoy"]);
  let printed = save.view("convoy", &["--remove", "0", "--army", "celica"]);
  assert_has(&printed, &["Removed Rapier from Celica's convoy"]);
  let convoy = save.json("convoy");
  assert_eq!(convoy[0]["name"], "Soup", "the one that was added");
  assert_eq!(convoy[0]["slot"], 1, "it stays where it is");
  assert_eq!(convoy[1], serde_json::Value::Null, "nothing else is stored");
  save.view("convoy", &["--add", "Brave Sword +3", "--army", "alm"]);
  assert_eq!(save.json("convoy")[0]["forge_level"], 3, "a forged one");
}

#[test]
fn gives_and_forges_items_in_an_echoes_save() {
  let save = echoes_save("fedit_hold_echoes_test");
  let alm = |change: &[&str]| {
    let options = [&["--name", "Alm"], change].concat();
    save.view("unit", &options);
    save.json("roster")[0].clone()
  };
  let held = |unit: &serde_json::Value| {
    let item = &unit["items"][0];
    format!("{} {}", item["name"], item["forge_level"]).replace('"', "")
  };
  assert_eq!(held(&alm(&["--slot", "0", "--forge", "1"])), "Rapier 1");
  let shield = alm(&["--take", "0", "--give", "Iron Shield"]);
  assert_eq!(held(&shield), "Iron Shield 0", "in place of the sword");
  let arts = shield["learning_arts"].as_array().expect("a list");
  let shove = arts.last().expect("two are there");
  assert_eq!(shove["name"], "Shove", "the shield teaches it");
  assert_eq!(shove["progress"], 0, "it is new");

  let forge = ["--entry", "0", "--forge", "2", "--army", "celica"];
  let printed = save.view("convoy", &forge);
  assert_has(&printed, &["Updated slot 0 of Celica's convoy"]);
  assert_eq!(save.json("convoy")[0]["forge_level"], 2, "one level less");

  let give = |item| ["--name", "Celica", "--give", item];
  save.refuses("unit", &give("Royal Sword"), "only Alm can");
  save.refuses("unit", &give("Iron Lance"), "isn't a class for that weapon");
  let full = ["--name", "Alm", "--give", "Soup"];
  save.refuses("unit", &full, "already holds an item");
  let forge = ["--entry", "0", "--forge", "4", "--army", "celica"];
  save.refuses("convoy", &forge, "Add --fix");
  save.refuses("convoy", &forge[..4], "--army");
  save.refuses("convoy", &["--entry", "0", "--army", "alm"], "Use --forge");
}

#[test]
fn refuses_items_that_cannot_be_given_or_taken() {
  let save = fates_save("fedit_refuse_items_fates_test");
  let unit = |option, value| ["--index", "1", option, value];
  save.refuses("unit", &unit("--give", "Eckesachs +9"), "'Eckesachs'");
  save.refuses("unit", &unit("--give", "Raijinto"), "belongs to the story");
  save.refuses("unit", &unit("--give", "Iron Sword +9"), "Add --fix");
  save.refuses("unit", &unit("--give", "Heal +1"), "can't be forged");
  save.refuses("unit", &unit("--take", "0"), "nothing in slot 0");
  let too_many = ["--add", "Heal", "--count", "120"];
  save.refuses("convoy", &too_many, "Add --fix");
  save.refuses("convoy", &["--remove", "1"], "no entry 1");
  let too_many = ["--remove", "0", "--count", "41"];
  save.refuses("convoy", &too_many, "only has 40");
  save.refuses("convoy", &["--add", "Heal", "--remove", "0"], "--remove");
  save.refuses("convoy", &["--count", "3"], "--add");

  let save = echoes_save("fedit_refuse_items_echoes_test");
  save.refuses("convoy", &["--add", "Soup"], "--army");
  let add = |name| ["--add", name, "--army", "alm"];
  save.refuses("convoy", &add("Falchion"), "belongs to the story");
  save.refuses("convoy", &add("Ragnell"), "base game");
  let remove = ["--remove", "1", "--army", "celica"];
  save.refuses("convoy", &remove, "nothing in slot 1");
}

#[test]
fn asks_which_unit_to_edit() {
  let unit = echoes::Unit::default();
  let save = echoes::Save {
    groups: vec![(0, vec![unit.clone()]), (3, vec![unit])],
    ..Default::default()
  };
  let save = SaveOnDisk::new("fedit_same_name_test", &save.container());
  let name = save.json("roster")[1]["name"].clone();
  let named = ["--name", name.as_str().expect("name is text")];
  save.view("unit", &named);
  let edit = [&named[..], &["--level", "2"]].concat();
  save.refuses("unit", &edit, "Pick one with --index: 0, 1");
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
