//! End-to-end integration tests for `fedit edit`.

use std::env;
use std::fs;
use std::process;

const FIXTURE: &str =
  "../fedit-awakening/tests/fixtures/20200831-225628/Chapter0";

#[test]
fn test_edit_save_slot() {
  let tmp = env::temp_dir().join("fedit_edit_test");
  let _ = fs::remove_dir_all(&tmp);
  fs::create_dir_all(&tmp).expect("create temp dir");

  let save = tmp.join("Chapter0");
  fs::copy(FIXTURE, &save).expect("copy save");
  let bin = env!("CARGO_BIN_EXE_fedit");

  let e = process::Command::new(bin)
    .args(["edit"])
    .arg(&save)
    .args(["--gold", "999999", "--play-time", "150:00:00", "--backup"])
    .status()
    .expect("edit");
  assert!(e.success(), "edit ok");
  assert!(tmp.join("Chapter0.bak").is_file(), "backup created");

  let out = process::Command::new(bin)
    .args(["inspect"])
    .arg(&save)
    .output()
    .expect("inspect");
  assert!(out.status.success(), "inspect ok");
  let s = String::from_utf8_lossy(&out.stdout);
  assert!(s.contains("999999"), "gold mutated");
  assert!(s.contains("150:00:00"), "play time mutated");
  let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_disabled_edits_leave_file_untouched() {
  let tmp = env::temp_dir().join("fedit_disabled_edit_test");
  let _ = fs::remove_dir_all(&tmp);
  fs::create_dir_all(&tmp).expect("create temp dir");
  let save = tmp.join("Chapter0");
  fs::copy(FIXTURE, &save).expect("copy save");
  let original = fs::read(&save).expect("read save");

  let cases: [(&str, &[&str]); 3] = [
    ("edit", &["--gold", "5", "--avatar-name", "Morgan"]),
    ("edit", &["--difficulty", "normal"]),
    ("convoy", &["--slot", "1", "--uses", "0"]),
  ];
  for (command, flags) in cases {
    let out = process::Command::new(env!("CARGO_BIN_EXE_fedit"))
      .arg(command)
      .arg(&save)
      .args(flags)
      .output()
      .expect("run edit");
    assert!(!out.status.success(), "{flags:?} refused");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("is disabled"), "{flags:?} explains why: {err}");
    let after = fs::read(&save).expect("read save");
    assert_eq!(after, original, "{flags:?} left the file alone");
  }
  let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_edit_archive_directory_rejected() {
  let tmp = env::temp_dir().join("fedit_edit_dir_test");
  let _ = fs::remove_dir_all(&tmp);
  fs::create_dir_all(&tmp).expect("create temp dir");

  let bin = env!("CARGO_BIN_EXE_fedit");
  let edit_status = process::Command::new(bin)
    .args(["edit"])
    .arg(&tmp)
    .args(["--gold", "888888"])
    .status()
    .expect("edit directory");
  assert!(!edit_status.success(), "directory editing rejected");

  let _ = fs::remove_dir_all(&tmp);
}
