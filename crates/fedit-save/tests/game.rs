//! Integration tests for telling the games apart.

use fedit_save;
use fedit_save::Game;

/// Builds an index of empty blocks with these tags.
fn index(tags: &[&[u8; 4]]) -> fedit_save::BlockIndex {
  let index_len = 4 * (tags.len() + 2);
  let mut payload = b"EDNI".to_vec();
  for position in 0..tags.len() {
    let offset = u32::try_from(index_len + 4 * position).expect("few blocks");
    payload.extend(offset.to_le_bytes());
  }
  payload.extend([0; 4]);
  payload.extend(tags.iter().copied().flatten());
  fedit_save::BlockIndex::parse(payload, 0).expect("valid index")
}

/// Each file's blocks, in the order real saves have them.
#[test]
fn each_game_is_told_apart_by_its_blocks() {
  let files: [(&str, &[&[u8; 4]], Game); 5] = [
    ("Awakening Global", &[b"81GD"], Game::Awakening),
    (
      "Fates chapter",
      &[
        b"RESU", b"80KL", b"TOPS", b"POHS", b"TINU", b"IFER", b"NART", b"43AC",
      ],
      Game::Fates,
    ),
    ("Fates Global", &[b"1ULG", b"41GL"], Game::Fates),
    (
      "Echoes chapter",
      &[b"2RSU", b"TOPS", b"TINU", b"NART", b"IFER", b"ILER"],
      Game::Echoes,
    ),
    ("only an Echoes marker", &[b"ILER"], Game::Echoes),
  ];
  for (name, tags, game) in files {
    assert_eq!(Game::detect(&index(tags)), Some(game), "{name}");
  }
}

#[test]
fn a_save_that_fits_no_single_game_is_not_guessed() {
  let shared = index(&[b"RESU", b"TINU", b"NART", b"IFER"]);
  assert_eq!(Game::detect(&shared), None, "blocks several games have");
  let mixed = index(&[b"PAMG", b"80KL"]);
  assert_eq!(Game::detect(&mixed), None, "Awakening and Fates");
  let mixed = index(&[b"43AC", b"2RSU"]);
  assert_eq!(Game::detect(&mixed), None, "Fates and Echoes");
}
