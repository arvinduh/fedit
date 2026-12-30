//! Supports in an Echoes save.

use std::io;

use fedit_echoes;
use fedit_echoes::Character;
use fedit_echoes::Support;

use crate::cli::error;
use crate::cli::supports;

/// Lists the supports of one character, or of everyone with each pair once.
pub fn rows(
  save: &fedit_echoes::Save,
  character: Option<Character>,
) -> Vec<supports::Row> {
  let mut supports: Vec<Support> = Vec::new();
  let characters = character.map_or(Character::ALL.to_vec(), |one| vec![one]);
  for support in characters.iter().flat_map(|one| save.supports_of(*one)) {
    let is_listed = supports.iter().any(|other| {
      (other.character, other.partner) == (support.partner, support.character)
    });
    if !is_listed {
      supports.push(support);
    }
  }
  let rows = supports.into_iter().map(|support| supports::Row {
    character: support.character.name(),
    partner: support.partner.name(),
    rank: support.rank.to_string(),
  });
  rows.collect()
}

/// Finds a character by name.
///
/// They don't have to be in the save, because supports stay when someone falls.
///
/// # Errors
///
/// Fails if nobody goes by that name.
pub fn find_character(name: &str) -> Result<Character, error::Error> {
  let mut characters = Character::ALL.iter().copied();
  let found = characters.find(|own| own.name().eq_ignore_ascii_case(name));
  found.ok_or_else(|| {
    let missing = format!("there is no character '{name}'");
    io::Error::new(io::ErrorKind::NotFound, missing).into()
  })
}
