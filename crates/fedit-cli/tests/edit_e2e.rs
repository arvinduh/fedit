//! End-to-end integration tests for `fedit edit`.

use std::env;
use std::fs;

mod common;

use common::fedit;

const FIXTURE: &str =
  "../fedit-awakening/tests/fixtures/20200831-225628/Chapter0";

#[test]
fn test_edit_save_slot() {
  let tmp = env::temp_dir().join("fedit_edit_test");
  let _ = fs::remove_dir_all(&tmp);
  fs::create_dir_all(&tmp).expect("create temp dir");

  let save = tmp.join("Chapter0");
  fs::copy(FIXTURE, &save).expect("copy save");
  let e = fedit(&tmp)
    .args(["edit"])
    .arg(&save)
    .args([
      "--gold",
      "999999",
      "--avatar-name",
      "Morgan",
      "--difficulty",
      "hard",
      "--mode",
      "classic",
      "--lock-paralogue",
      "1",
      "--play-time",
      "150:00:00",
      "--backup",
    ])
    .status()
    .expect("edit");
  assert!(e.success(), "edit ok");
  assert!(tmp.join("Chapter0.bak").is_file(), "backup created");

  let out = fedit(&tmp)
    .args(["inspect"])
    .arg(&save)
    .output()
    .expect("inspect");
  assert!(out.status.success(), "inspect ok");
  let s = String::from_utf8_lossy(&out.stdout);
  assert!(s.contains("Morgan"), "avatar mutated");
  assert!(s.contains("Hard"), "difficulty mutated");
  assert!(s.contains("999999"), "gold mutated");
  assert!(s.contains("Classic"), "mode mutated");
  assert!(s.contains("2, 3, 4, 12 unlocked"), "paralogue mutated: {s}");
  assert!(s.contains("150:00:00"), "play time mutated");
  let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_refused_edits_leave_file_untouched() {
  let tmp = env::temp_dir().join("fedit_refused_edit_test");
  let _ = fs::remove_dir_all(&tmp);
  fs::create_dir_all(&tmp).expect("create temp dir");
  let save = tmp.join("Chapter0");
  fs::copy(FIXTURE, &save).expect("copy save");
  let original = fs::read(&save).expect("read save");

  let cases: [(&[&str], &str); 4] = [
    (&["--gold", "5", "--play-time", "soon"], "invalid play time"),
    (
      &["--gold", "5", "--difficulty", "lunatic-plus"],
      "is disabled",
    ),
    (
      &["--gold", "5", "--unlock-paralogue", "5"],
      "Lissa isn't married",
    ),
    (
      &["--gold", "5", "--avatar-name", "ThirteenChars"],
      "1 to 12 characters",
    ),
  ];
  for (flags, reason) in cases {
    let out = fedit(&tmp)
      .arg("edit")
      .arg(&save)
      .args(flags)
      .output()
      .expect("run edit");
    assert!(!out.status.success(), "{flags:?} refused");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains(reason), "{flags:?} explains why: {err}");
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

  let edit_status = fedit(&tmp)
    .args(["edit"])
    .arg(&tmp)
    .args(["--gold", "888888"])
    .status()
    .expect("edit directory");
  assert!(!edit_status.success(), "directory editing rejected");

  let _ = fs::remove_dir_all(&tmp);
}
