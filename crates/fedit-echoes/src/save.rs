//! A whole chapter save.
//!
//! Owns checking that a file is an Echoes chapter save, then reading its blocks.
//! A save is either read in full or refused, so a value never comes from a
//! block that was misread.

use fedit_compress;
use fedit_save;

use crate::army;
use crate::campaign;
use crate::convoy;
use crate::error;
use crate::held;
use crate::roster;
use crate::unit;

/// An Echoes chapter save.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChapterSave {
  /// File select header. The campaign block repeats what is known in it.
  preview: Vec<u8>,
  /// Campaign progress.
  campaign: campaign::Campaign,
  /// Units by where they are.
  groups: Vec<roster::Group>,
  /// Items in storage.
  convoys: convoy::Convoys,
  /// Every block, including those not understood yet.
  index: fedit_save::BlockIndex,
}

impl ChapterSave {
  /// Reads a save file.
  ///
  /// # Errors
  ///
  /// Fails if the file is damaged, isn't an Echoes chapter save, or holds
  /// something this crate can't account for.
  pub fn from_file(file: &[u8]) -> Result<Self, error::Error> {
    Self::from_container(fedit_compress::unpack(file)?)
  }

  /// Reads a save that has already been unpacked.
  ///
  /// # Errors
  ///
  /// Fails if the save is damaged, isn't an Echoes chapter save, or holds
  /// something this crate can't account for.
  pub fn from_container(
    container: fedit_compress::Container,
  ) -> Result<Self, error::Error> {
    let preview_len = container.preview.len();
    let index = fedit_save::BlockIndex::parse(container.payload, preview_len)?;
    match fedit_save::Game::detect(&index) {
      Some(fedit_save::Game::Echoes) => {}
      Some(found) => return Err(error::Error::WrongGame { found }),
      None => return Err(error::Error::UnknownGame),
    }
    if container.kind != fedit_compress::ContainerKind::Slot {
      return Err(error::Error::NotChapterSave);
    }
    Ok(Self {
      preview: container.preview,
      campaign: campaign::Campaign::parse(&index)?,
      groups: roster::parse(&index)?,
      convoys: convoy::Convoys::parse(&index)?,
      index,
    })
  }

  /// Returns the header the game shows on its file select screen.
  #[must_use]
  pub fn preview(&self) -> &[u8] {
    &self.preview
  }

  /// Returns campaign progress.
  #[must_use]
  pub const fn campaign(&self) -> &campaign::Campaign {
    &self.campaign
  }

  /// Returns the units of both armies, sorted into groups by where they are.
  #[must_use]
  pub fn groups(&self) -> &[roster::Group] {
    &self.groups
  }

  /// Returns every unit, whichever group it is in.
  pub fn units(&self) -> impl Iterator<Item = &unit::Unit> {
    self.groups.iter().flat_map(roster::Group::units)
  }

  /// Returns the slots of an army's convoy, with `None` for an empty one.
  #[must_use]
  pub fn convoy(&self, army: army::Army) -> &[Option<held::HeldItem>] {
    self.convoys.slots(army)
  }

  /// Returns every block, including those not understood yet.
  #[must_use]
  pub const fn index(&self) -> &fedit_save::BlockIndex {
    &self.index
  }
}

/// Finds a block and checks its layout, ready to read what comes after.
pub(crate) fn open_block(
  index: &fedit_save::BlockIndex,
  tag: fedit_save::Tag,
  known: u8,
) -> Result<fedit_save::Cursor<'_>, error::Error> {
  let block = index.get(tag).ok_or(error::Error::MissingBlock { tag })?;
  let damaged = |source| error::Error::Block { tag, source };
  let mut cursor = fedit_save::Cursor::new(block.bytes());
  cursor.take(tag.0.len()).map_err(damaged)?;
  let found = cursor.u8().map_err(damaged)?;
  if found == known {
    Ok(cursor)
  } else {
    Err(error::Error::UnknownLayout { tag, found, known })
  }
}
