//! Integration tests for the enums of named values.

use std::collections;

use encoding_rs;

use fedit_echoes;
use fedit_echoes::art;
use fedit_echoes::character;
use fedit_echoes::class;
use fedit_echoes::item;

/// Hashes a label the way the game does.
///
/// An ID is two 32-bit hashes of the label's Shift-JIS bytes, which count as
/// signed numbers. The hashes only differ in what they multiply by.
fn hash(label: &str) -> u64 {
  let (bytes, _, has_errors) = encoding_rs::SHIFT_JIS.encode(label);
  assert!(!has_errors, "{label} is Shift-JIS text");
  let hash_by = |factor: u32| {
    bytes.iter().fold(0, |hash: u32, &byte| {
      let signed = i32::from(byte.cast_signed()).cast_unsigned();
      hash.wrapping_mul(factor).wrapping_add(signed)
    })
  };
  u64::from(hash_by(0x1F)) << 32 | u64::from(hash_by(0x25))
}

/// Checks that an enum and its IDs match one to one, and that every label
/// really hashes to its ID.
macro_rules! check_ids {
  ($name:ty, $id:path, $prefix:literal, $unlabeled:literal) => {
    let mut ids = collections::HashSet::new();
    let mut unlabeled = 0;
    for &value in <$name>::ALL {
      let id = value.id();
      assert_eq!(id.known(), Some(value), "{value} keeps its ID");
      assert_eq!(id.to_string(), value.name(), "{value} has a name");
      assert!(ids.insert(id), "{value} shares its ID");
      match value.label() {
        Some(label) => {
          assert!(label.starts_with($prefix), "{label} is the right kind");
          assert_eq!($id(hash(label)), id, "{label} hashes to the ID");
        }
        None => unlabeled += 1,
      }
    }
    assert_eq!(unlabeled, $unlabeled, "values without a label");
    assert_eq!($id(0).known(), None, "nothing has the ID 0");
    assert_eq!($id(0xAB).to_string(), "#00000000000000AB", "no name");
  };
}

#[test]
fn every_label_hashes_to_its_id() {
  check_ids!(fedit_echoes::Character, character::CharacterId, "PID_", 0);
  check_ids!(fedit_echoes::Class, class::ClassId, "JID_", 0);
  check_ids!(fedit_echoes::Item, item::ItemId, "IID_", 5);
  check_ids!(fedit_echoes::Art, art::ArtId, "SID_", 14);
}

/// IDs as they appear in real saves, byte for byte.
#[test]
fn ids_match_real_saves() {
  use fedit_echoes::Art;
  use fedit_echoes::Character;
  use fedit_echoes::Class;
  use fedit_echoes::Item;
  let seen = u64::from_le_bytes;
  let alm = seen([0xCD, 0xE7, 0xC2, 0x25, 0x37, 0x82, 0xC2, 0x05]);
  assert_eq!(Character::Alm.id().0, alm, "Alm");
  let conqueror = seen([0xD9, 0x64, 0x00, 0x5D, 0xA9, 0x3A, 0xA3, 0xA3]);
  assert_eq!(Class::Conqueror.id().0, conqueror, "his last class");
  let falchion = seen([0xFC, 0x98, 0x2A, 0xDF, 0x9A, 0x9F, 0xDF, 0x3B]);
  assert_eq!(Item::Falchion.id().0, falchion, "his sword");
  let scendscale = seen([0x94, 0x7C, 0x2A, 0x23, 0x3C, 0x4E, 0x1A, 0x25]);
  assert_eq!(Art::Scendscale.id().0, scendscale, "the art it teaches");
}
