//! A whole chapter save.
//!
//! Owns checking that a file is an Echoes chapter save, then reading its blocks.
//! A save is either read in full or refused, so a value never comes from a
//! block that was misread. Changing one is up to [`crate::edit`].

use std::sync;

use fedit_compress;
use fedit_save;

use crate::army;
use crate::campaign;
use crate::character;
use crate::convoy;
use crate::error;
use crate::held;
use crate::item;
use crate::preview;
use crate::roster;
use crate::support;
use crate::unit;

/// Blocks that are read into types of this crate, and written from them.
const WRITTEN: [fedit_save::Tag; 4] =
  [campaign::TAG, roster::TAG, convoy::TAG, support::TAG];

/// An Echoes chapter save.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Save {
  /// File select header.
  pub(crate) preview: preview::Preview,
  /// Campaign progress.
  pub(crate) campaign: campaign::Campaign,
  /// Units by where they are.
  pub(crate) groups: Vec<roster::UnitGroup>,
  /// Items in storage.
  pub(crate) convoys: convoy::Convoys,
  /// Supports between characters.
  pub(crate) supports: support::Supports,
  /// The index, and every block that isn't understood yet.
  frame: fedit_save::Frame,
  /// The save as it was opened, unless this is that save.
  pub(crate) opened: Option<sync::Arc<Self>>,
}

impl Save {
  /// Reads a save file.
  ///
  /// # Errors
  ///
  /// Fails if the file is damaged, isn't an Echoes chapter save, or holds
  /// something this crate can't account for.
  pub fn from_bytes(file: &[u8]) -> Result<Self, error::Error> {
    Self::from_container(&fedit_compress::unpack(file)?)
  }

  /// Reads a save that has already been unpacked.
  ///
  /// # Errors
  ///
  /// Fails if the save is damaged, isn't an Echoes chapter save, or holds
  /// something this crate can't account for.
  pub fn from_container(
    container: &fedit_compress::Container,
  ) -> Result<Self, error::Error> {
    let opened = Self::read(container)?;
    if opened.container()? != *container {
      return Err(error::Error::Unaccounted);
    }
    let mut save = opened.clone();
    save.opened = Some(sync::Arc::new(opened));
    Ok(save)
  }

  /// Reads an unpacked save, without keeping how it was opened.
  pub(crate) fn read(
    container: &fedit_compress::Container,
  ) -> Result<Self, error::Error> {
    let preview_len = container.preview.len();
    let payload = container.payload.clone();
    let index = fedit_save::BlockIndex::parse(payload, preview_len)?;
    match fedit_save::Game::detect(&index) {
      Some(fedit_save::Game::Echoes) => {}
      Some(found) => return Err(error::Error::WrongGame { found }),
      None => return Err(error::Error::UnknownGame),
    }
    if container.kind != fedit_compress::ContainerKind::Slot {
      return Err(error::Error::NotChapterSave);
    }
    Ok(Self {
      preview: preview::Preview::parse(&container.preview)?,
      campaign: campaign::Campaign::parse(&index)?,
      groups: roster::parse(&index)?,
      convoys: convoy::Convoys::parse(&index)?,
      supports: support::Supports::parse(&index)?,
      frame: fedit_save::Frame::new(&index, &WRITTEN)?,
      opened: None,
    })
  }

  /// Builds the unpacked file that stores the save as it is now.
  ///
  /// Everything in it comes from this value, because the file that was opened
  /// isn't kept.
  ///
  /// # Errors
  ///
  /// Fails if a block that stores its own position would have to move.
  pub fn container(&self) -> Result<fedit_compress::Container, error::Error> {
    let payload = self.frame.build(&[
      (campaign::TAG, self.campaign.write()),
      (roster::TAG, roster::write(&self.groups)),
      (convoy::TAG, self.convoys.write()),
      (support::TAG, self.supports.write()),
    ])?;
    Ok(fedit_compress::Container {
      kind: fedit_compress::ContainerKind::Slot,
      preview: self.preview.bytes().to_vec(),
      payload,
    })
  }

  /// Returns the save as it was opened.
  pub(crate) fn opened(&self) -> &Self {
    self.opened.as_deref().unwrap_or(self)
  }

  /// Returns every item that units hold or a convoy stores.
  pub(crate) fn items(&self) -> impl Iterator<Item = &held::HeldItem> {
    let carried = self.units().flat_map(|(_, unit)| unit.inventory());
    let stored = army::Army::ALL.into_iter();
    let stored = stored.flat_map(|army| self.convoys.slots(army));
    carried.chain(stored).flatten()
  }

  /// Returns how many of an item units hold and the convoys store.
  #[must_use]
  pub fn count(&self, item: item::Item) -> usize {
    self.items().filter(|held| held.item() == item.id()).count()
  }

  /// Returns the header the game shows on its file select screen.
  #[must_use]
  pub const fn preview(&self) -> &preview::Preview {
    &self.preview
  }

  /// Returns every unit with its ID, whichever group it is in.
  pub fn units(&self) -> impl Iterator<Item = (roster::UnitId, &unit::Unit)> {
    self.groups.iter().flat_map(|of| {
      let units = of.units.iter().enumerate();
      units.map(|(index, unit)| {
        let group = of.group;
        (roster::UnitId { group, index }, unit)
      })
    })
  }

  /// Returns the units of one group.
  #[must_use]
  pub fn group(&self, group: roster::Group) -> &[unit::Unit] {
    let found = self.groups.iter().find(|of| of.group == group);
    found.map_or(&[], |of| &of.units)
  }

  /// Returns one unit, or `None` if there is none at `id`.
  #[must_use]
  pub fn unit(&self, id: roster::UnitId) -> Option<&unit::Unit> {
    self.group(id.group).get(id.index)
  }

  /// Finds the one unit that is this character.
  ///
  /// # Errors
  ///
  /// Fails if there is none, or if there are several, such as copies from other
  /// players.
  pub fn find(
    &self,
    character: character::Character,
  ) -> Result<roster::UnitId, error::Error> {
    let units = self.units();
    let mut units =
      units.filter(|(_, unit)| unit.character() == character.id());
    let (first, _) =
      units.next().ok_or(error::Error::NotInSave { character })?;
    match units.count() {
      0 => Ok(first),
      others => Err(error::Error::SeveralUnits {
        character,
        count: others + 1,
      }),
    }
  }

  /// Returns the slots of an army's convoy, with `None` for an empty one.
  #[must_use]
  pub fn convoy(&self, army: army::Army) -> &[Option<held::HeldItem>] {
    self.convoys.slots(army)
  }

  /// Returns the blocks that aren't understood yet, with their tags.
  pub fn other_blocks(&self) -> impl Iterator<Item = (fedit_save::Tag, &[u8])> {
    self.frame.blocks()
  }
}
