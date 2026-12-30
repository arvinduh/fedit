//! Supports in a Fates save.

use std::io;

use fedit_fates;
use fedit_fates::Character;
use fedit_fates::Edit;
use fedit_fates::Support;
use fedit_fates::UnitEdit;
use fedit_fates::UnitId;

use crate::cli::error;
use crate::cli::supports;

/// Lists the edits that give the first of two characters a rank with the other.
///
/// Rank A+ is stored for one of the two, on top of their support. So any other
/// rank also takes it away, if the first one has it with the other.
pub fn edits(
  save: &fedit_fates::Save,
  (id, a): (UnitId, Character),
  b: Character,
  rank: supports::RankArg,
) -> Vec<Edit> {
  let a_plus = |friend| Edit::Unit(id, UnitEdit::APlusPartner(friend));
  if rank == supports::RankArg::APlus {
    return vec![a_plus(Some(b))];
  }
  let rank = rank.into();
  let mut edits = vec![Edit::Support { a, b, rank }];
  let has_a_plus =
    |support: &Support| support.partner == b && support.is_a_plus;
  if save.supports_of(a).iter().any(has_a_plus) {
    edits.push(a_plus(None));
  }
  edits
}

/// Lists the supports of one character, or of everyone with each pair once.
pub fn rows(
  save: &fedit_fates::Save,
  character: Option<Character>,
) -> Vec<supports::Row> {
  let mut supports: Vec<Support> = Vec::new();
  let everyone = || Character::ALL.iter().copied();
  let characters: Vec<Character> =
    character.map_or_else(|| everyone().collect(), |one| vec![one]);
  for support in characters.iter().flat_map(|one| save.supports_of(*one)) {
    let mut listed = supports.iter_mut();
    let twin = listed.find(|other| {
      (other.character, other.partner) == (support.partner, support.character)
    });
    match twin {
      // Rank A+ belongs to the one who is named first.
      Some(twin) if support.is_a_plus => *twin = support,
      Some(_) => {}
      None => supports.push(support),
    }
  }
  let rows = supports.into_iter().map(|support| supports::Row {
    character: support.character.name(),
    partner: support.partner.name(),
    rank: if support.is_a_plus {
      "A+".to_string()
    } else {
      support.rank.to_string()
    },
  });
  rows.collect()
}

/// Finds a character in the save by the name that the unit shows, or by the
/// character's usual name. Returns that unit too.
///
/// Corrin and Kana can be a man or a woman. If both are there, the name needs
/// the gender after it, such as "Kana (female)".
///
/// # Errors
///
/// Fails if nobody or several go by that name.
pub fn find_character(
  save: &fedit_fates::Save,
  name: &str,
) -> Result<(UnitId, Character), error::Error> {
  let is_named = |unit: &fedit_fates::Unit, character: Character| {
    let with_gender = format!("{character} ({})", character.gender());
    [&unit.name(), character.name(), &with_gender]
      .iter()
      .any(|own| own.eq_ignore_ascii_case(name))
  };
  let units = save.units();
  let units = units.filter(|(_, unit)| !unit.support_points().is_empty());
  let mut found: Vec<(UnitId, Character)> = Vec::new();
  for (id, unit) in units {
    if let Some(character) = unit.character().known()
      && is_named(unit, character)
      && !found.iter().any(|(_, other)| *other == character)
    {
      found.push((id, character));
    }
  }
  match found[..] {
    [found] => Ok(found),
    [] => {
      let missing = format!("character '{name}' not found in roster");
      Err(io::Error::new(io::ErrorKind::NotFound, missing).into())
    }
    _ => {
      let name = name.to_string();
      Err(error::Error::SeveralCharacters { name })
    }
  }
}
