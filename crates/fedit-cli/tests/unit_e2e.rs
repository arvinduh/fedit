//! End-to-end integration tests for `fedit unit`.

use std::fs;

mod common;

use common::fedit;

const FIXTURE: &str =
  "../fedit-awakening/tests/fixtures/20200831-225628/Chapter0";

#[test]
fn test_unit_cli_inspect_and_mutate() {
  let tmp = std::env::temp_dir().join("fedit_unit_test");
  let out = fedit(&tmp)
    .args(["unit", FIXTURE, "--name", "frederick"])
    .output()
    .expect("fedit unit inspect");
  assert!(out.status.success(), "inspect status ok");
  assert!(String::from_utf8_lossy(&out.stdout).contains("Frederick"));

  let _ = fs::remove_dir_all(&tmp);
  fs::create_dir_all(&tmp).expect("create tempdir");
  let file = tmp.join("Chapter0");
  fs::copy(FIXTURE, &file).expect("copy fixture");

  let m_out = fedit(&tmp)
    .args([
      "unit",
      file.to_str().unwrap(),
      "--name",
      "frederick",
      "--hp",
      "80",
      "--strength",
      "40",
      "--boots",
      "2",
      "--backup",
    ])
    .output()
    .expect("fedit unit mutate");
  assert!(m_out.status.success(), "mutate status ok");
  assert!(file.with_extension("bak").exists(), "backup exists");

  let verify_out = fedit(&tmp)
    .args(["unit", file.to_str().unwrap(), "--name", "frederick"])
    .output()
    .expect("fedit unit inspect after");
  let shown = String::from_utf8_lossy(&verify_out.stdout);
  assert!(shown.contains("80"), "{shown}");
  assert!(shown.contains("2 from Boots"), "{shown}");

  let dir_res = fedit(&tmp)
    .args(["unit", tmp.to_str().unwrap(), "--name", "frederick"])
    .status()
    .expect("unit dir");
  assert!(!dir_res.success(), "directory rejected");

  let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_class_change() {
  let tmp = std::env::temp_dir().join("fedit_unit_class_test");
  let _ = fs::remove_dir_all(&tmp);
  fs::create_dir_all(&tmp).expect("create tempdir");
  let file = tmp.join("Chapter0");
  fs::copy(FIXTURE, &file).expect("copy fixture");
  let unit = |options: &[&str]| {
    let mut command = fedit(&tmp);
    let command = command.arg("unit").arg(&file);
    let command = command.args(["--name", "frederick"]).args(options);
    command.output().expect("run unit")
  };
  let changed = unit(&["--class", "paladin", "--fix"]);
  let err = String::from_utf8_lossy(&changed.stderr);
  assert!(changed.status.success(), "{err}");
  let shown = unit(&[]);
  let shown = String::from_utf8_lossy(&shown.stdout);
  assert!(shown.contains("Class: Paladin"), "{shown}");
  for (options, reason) in [
    (["--class", "falcon knight"], "does not match gender"),
    (["--class", "wizard"], "no class called 'wizard'"),
    (["--promote", "hero"], "'--promote'"),
  ] {
    let refused = unit(&options);
    assert!(!refused.status.success(), "{options:?} is refused");
    let err = String::from_utf8_lossy(&refused.stderr);
    assert!(err.contains(reason), "{options:?}: {err}");
  }
  let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_invalid_edit_needs_fix() {
  let tmp = std::env::temp_dir().join("fedit_unit_fix_test");
  let _ = fs::remove_dir_all(&tmp);
  fs::create_dir_all(&tmp).expect("create tempdir");
  let file = tmp.join("Chapter0");
  fs::copy(FIXTURE, &file).expect("copy fixture");
  let original = fs::read(&file).expect("read save");
  let edit = ["--name", "chrom", "--hp", "40"];

  // Chrom has 60 HP left, which is more than the new maximum.
  let refused = fedit(&tmp)
    .arg("unit")
    .arg(&file)
    .args(edit)
    .output()
    .expect("run unit");
  assert!(!refused.status.success(), "edit is refused");
  let err = String::from_utf8_lossy(&refused.stderr);
  assert!(err.contains("current HP 60 is outside 1 to 40"), "{err}");
  assert!(err.contains("Add --fix"), "{err}");
  assert_eq!(fs::read(&file).expect("read save"), original);

  let fixed = fedit(&tmp)
    .arg("unit")
    .arg(&file)
    .args(edit)
    .arg("--fix")
    .output()
    .expect("run unit");
  assert!(fixed.status.success(), "edit is written with the fix");
  let out = String::from_utf8_lossy(&fixed.stdout);
  assert!(out.contains("set it to 40"), "{out}");
  assert_ne!(fs::read(&file).expect("read save"), original);

  // Every write backs up the original, even without --backup.
  let restored = fedit(&tmp)
    .arg("restore")
    .arg(&file)
    .status()
    .expect("run restore");
  assert!(restored.success(), "restore finds the backup");
  assert_eq!(fs::read(&file).expect("read save"), original);
  let _ = fs::remove_dir_all(&tmp);
}
