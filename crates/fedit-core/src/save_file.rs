//! Opening a save file from any supported game.
//!
//! Owns telling the games apart and handing the file to the right crate, so
//! callers never have to guess. Files of an unknown game are refused.

use fedit_awakening;
use fedit_compress;
use fedit_echoes;
use fedit_fates;
use fedit_save;

use crate::error;

/// A save file, read by the crate of the game that wrote it.
#[derive(Debug)]
pub enum SaveFile {
  /// Awakening chapter or battle save.
  Awakening(Box<fedit_awakening::Save>),
  /// Awakening `Global` file.
  AwakeningGlobal(Box<fedit_awakening::GlobalSave>),
  /// Fates chapter save.
  Fates(Box<fedit_fates::Save>),
  /// Echoes chapter save.
  Echoes(Box<fedit_echoes::Save>),
}

impl SaveFile {
  /// Reads a save file, whichever game it is from.
  ///
  /// # Errors
  ///
  /// Fails if the file is damaged, isn't from a known game, or is of a kind
  /// that its game's crate can't read.
  pub fn from_bytes(file: &[u8]) -> Result<Self, error::Error> {
    let container = fedit_compress::unpack(file)?;
    let index = fedit_save::BlockIndex::parse(
      container.payload.clone(),
      container.preview.len(),
    )?;
    let game =
      fedit_save::Game::detect(&index).ok_or(error::Error::UnknownGame)?;
    Ok(match (game, container.kind) {
      (fedit_save::Game::Awakening, fedit_compress::ContainerKind::Global) => {
        let global = fedit_awakening::GlobalSave::from_bytes(file)?;
        Self::AwakeningGlobal(Box::new(global))
      }
      (fedit_save::Game::Awakening, fedit_compress::ContainerKind::Slot) => {
        let save = fedit_awakening::Save::from_container(&container)?;
        Self::Awakening(Box::new(save))
      }
      (fedit_save::Game::Fates, _) => {
        let save = fedit_fates::Save::from_container(&container)?;
        Self::Fates(Box::new(save))
      }
      (fedit_save::Game::Echoes, _) => {
        let save = fedit_echoes::Save::from_container(&container)?;
        Self::Echoes(Box::new(save))
      }
    })
  }

  /// Returns the game that wrote the file.
  #[must_use]
  pub const fn game(&self) -> fedit_save::Game {
    match self {
      Self::Awakening(_) | Self::AwakeningGlobal(_) => {
        fedit_save::Game::Awakening
      }
      Self::Fates(_) => fedit_save::Game::Fates,
      Self::Echoes(_) => fedit_save::Game::Echoes,
    }
  }

  /// Returns the Awakening save, for what works on no other game's saves yet.
  ///
  /// # Errors
  ///
  /// Fails if the save is from another game, or if this is a `Global` file.
  pub fn into_awakening(self) -> Result<fedit_awakening::Save, error::Error> {
    match self {
      Self::Awakening(save) => Ok(*save),
      Self::AwakeningGlobal(_) => Err(error::Error::NotSlotSave),
      Self::Fates(_) | Self::Echoes(_) => {
        Err(error::Error::OnlyAwakening { game: self.game() })
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  /// Awakening files, one of each kind.
  const CHAPTER: &[u8] = include_bytes!(
    "../../fedit-awakening/tests/fixtures/20200831-225628/Chapter0"
  );
  const BATTLE: &[u8] =
    include_bytes!("../../fedit-awakening/tests/fixtures/20200831-225628/Map0");
  const GLOBAL: &[u8] = include_bytes!(
    "../../fedit-awakening/tests/fixtures/20200831-225628/Global"
  );

  #[test]
  fn opens_awakening_files() {
    for file in [CHAPTER, BATTLE] {
      let save = SaveFile::from_bytes(file).expect("Awakening save");
      assert_eq!(save.game(), fedit_save::Game::Awakening, "game");
      assert!(save.into_awakening().is_ok(), "can be edited");
    }
    let global = SaveFile::from_bytes(GLOBAL).expect("Global file");
    let refused = global.into_awakening();
    assert!(
      matches!(refused, Err(error::Error::NotSlotSave)),
      "a Global file has no units to edit"
    );
  }

  #[test]
  fn refuses_a_save_from_an_unknown_game() {
    let mut payload = b"EDNI".to_vec();
    payload.extend(8u32.to_le_bytes());
    payload.extend(b"WHAT");
    let file = fedit_compress::repack(&[], &payload).expect("pack the file");
    let refused = SaveFile::from_bytes(&file);
    assert!(
      matches!(refused, Err(error::Error::UnknownGame)),
      "no known game has this block"
    );
  }
}
