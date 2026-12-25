//! End-to-end integration tests for `fedit supports`.

use std::env;
use std::fs;
use std::path;

use serde_json;

mod common;

use common::fedit;

const FIXTURE: &str =
  "../fedit-awakening/tests/fixtures/20200831-225628/Chapter0";

/// Runs `fedit supports` on `save`, and returns whether it worked and what it
/// printed.
fn supports(save: &path::Path, args: &[&str]) -> (bool, String) {
  let data = save.parent().expect("save is in a directory");
  let out = fedit(data)
    .arg("supports")
    .arg(save)
    .args(args)
    .output()
    .expect("run supports");
  let text = [out.stdout, out.stderr].concat();
  (
    out.status.success(),
    String::from_utf8_lossy(&text).into_owned(),
  )
}

#[test]
fn test_supports_are_listed_and_changed() {
  let tmp = env::temp_dir().join("fedit_supports_test");
  let _ = fs::remove_dir_all(&tmp);
  fs::create_dir_all(&tmp).expect("create temp dir");
  let save = tmp.join("Chapter0");
  fs::copy(FIXTURE, &save).expect("copy save");

  let (ok, all) = supports(&save, &["--json"]);
  assert!(ok, "{all}");
  let rows: Vec<serde_json::Value> =
    serde_json::from_str(&all).expect("valid JSON");
  let married = |row: &&serde_json::Value| row["rank"] == "S";
  let couples: Vec<_> = rows.iter().filter(married).collect();
  assert_eq!(couples.len(), 1, "each pair is listed once");
  assert_eq!(couples[0]["character"], "Chrom");
  assert_eq!(couples[0]["partner"], "Robin");

  let marry = ["--name", "lissa", "--with", "VAIKE", "--rank", "s"];
  let (ok, text) = supports(&save, &marry);
  assert!(ok, "{text}");
  assert!(
    text.contains("[WARN]"),
    "a paralogue can be unlocked: {text}"
  );
  let (_, lissa) = supports(&save, &["--name", "Lissa"]);
  assert!(lissa.contains("S     Lissa and Vaike"), "{lissa}");

  let before = fs::read(&save).expect("read save");
  for (args, reason) in [
    (
      ["--name", "Lissa", "--with", "Stahl", "--rank", "S"],
      "is married to",
    ),
    (
      ["--name", "Chrom", "--with", "Cordelia", "--rank", "C"],
      "cannot support each other",
    ),
    (
      ["--name", "Chrom", "--with", "Nobody", "--rank", "C"],
      "not found",
    ),
  ] {
    let (ok, text) = supports(&save, &args);
    assert!(!ok, "{args:?} refused");
    assert!(text.contains(reason), "{args:?} explains why: {text}");
  }
  assert_eq!(fs::read(&save).expect("read save"), before);

  // The fix unlocks the paralogue of the couple's child.
  let marry = ["--name", "Maribelle", "--with", "Gaius", "--rank", "s"];
  let (ok, text) = supports(&save, &[&marry[..], &["--fix"]].concat());
  assert!(ok, "{text}");
  assert!(text.contains("Fixed paralogue 7"), "{text}");
  let _ = fs::remove_dir_all(&tmp);
}
