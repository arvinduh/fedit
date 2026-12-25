//! Integration tests for the block index on real Awakening saves.

use fedit_compress;
use fedit_save;

/// Every fixture, by name.
const SAVES: [(&str, &[u8]); 6] = [
  (
    "Chapter0",
    include_bytes!(
      "../../fedit-awakening/tests/fixtures/20200831-225628/Chapter0"
    ),
  ),
  (
    "Chapter1",
    include_bytes!(
      "../../fedit-awakening/tests/fixtures/20200831-225628/Chapter1"
    ),
  ),
  (
    "Chapter2",
    include_bytes!(
      "../../fedit-awakening/tests/fixtures/20200831-225628/Chapter2"
    ),
  ),
  (
    "Map0",
    include_bytes!("../../fedit-awakening/tests/fixtures/20200831-225628/Map0"),
  ),
  (
    "Map1",
    include_bytes!("../../fedit-awakening/tests/fixtures/20200831-225628/Map1"),
  ),
  (
    "Global",
    include_bytes!(
      "../../fedit-awakening/tests/fixtures/20200831-225628/Global"
    ),
  ),
];

#[test]
fn every_byte_of_every_save_belongs_to_a_block() {
  for (name, file) in SAVES {
    let save = fedit_compress::unpack(file).expect("unpack fixture");
    let index =
      fedit_save::BlockIndex::parse(save.payload.clone(), save.preview.len())
        .expect("parse index");
    let mut joined = index.index_bytes().to_vec();
    for block in index.blocks() {
      joined.extend(block.bytes());
    }
    assert_eq!(joined, save.payload, "{name} joins back together");
    assert_eq!(
      fedit_save::Game::detect(&index),
      Some(fedit_save::Game::Awakening),
      "{name} is an Awakening save"
    );
  }
}

#[test]
fn a_cut_index_is_refused_without_a_panic() {
  for (name, file) in SAVES {
    let save = fedit_compress::unpack(file).expect("unpack fixture");
    for len in 0..32 {
      let cut = save.payload[..len].to_vec();
      let index = fedit_save::BlockIndex::parse(cut, save.preview.len());
      assert!(index.is_err(), "{name} cut to {len} bytes");
    }
  }
}
