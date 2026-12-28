//! A whole chapter save.
//!
//! Owns checking that a file is a Fates chapter save, then reading its blocks.
//! A save is either read in full or refused, so a value never comes from a
//! block that was misread. Changing one is up to [`crate::edit`].

use fedit_compress;
use fedit_save;

use crate::campaign;
use crate::character;
use crate::check;
use crate::convoy;
use crate::error;
use crate::preview;
use crate::roster;
use crate::unit;
use crate::weapon_name;

/// Block that only saves made during a battle have.
const BATTLE: fedit_save::Tag = fedit_save::Tag(*b"SREP");

/// Blocks that are read into types of this crate, and written from them.
const WRITTEN: [fedit_save::Tag; 4] =
  [campaign::TAG, roster::TAG, weapon_name::TAG, convoy::TAG];

/// A Fates chapter save.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Save {
  /// File select header.
  pub(crate) preview: preview::Preview,
  /// Campaign progress.
  pub(crate) campaign: campaign::Campaign,
  /// Units by where they are.
  pub(crate) groups: Vec<roster::UnitGroup>,
  /// Items in storage.
  convoy: Vec<convoy::ConvoyItem>,
  /// Names the player gave forged weapons.
  weapon_names: Vec<weapon_name::WeaponName>,
  /// The index, and every block that isn't understood yet.
  frame: fedit_save::Frame,
  /// What was wrong with the save when it was opened.
  pub(crate) opened_with: Vec<check::Problem>,
}

impl Save {
  /// Reads a save file.
  ///
  /// # Errors
  ///
  /// Fails if the file is damaged, isn't a Fates chapter save, or holds
  /// something this crate can't account for.
  pub fn from_bytes(file: &[u8]) -> Result<Self, error::Error> {
    Self::from_container(&fedit_compress::unpack(file)?)
  }

  /// Reads a save that has already been unpacked.
  ///
  /// # Errors
  ///
  /// Fails if the save is damaged, isn't a Fates chapter save, or holds
  /// something this crate can't account for.
  pub fn from_container(
    container: &fedit_compress::Container,
  ) -> Result<Self, error::Error> {
    let mut save = Self::read(container)?;
    if save.container()? != *container {
      return Err(error::Error::Unaccounted);
    }
    save.opened_with = check::find(&save);
    Ok(save)
  }

  /// Reads an unpacked save, without looking for problems in it.
  pub(crate) fn read(
    container: &fedit_compress::Container,
  ) -> Result<Self, error::Error> {
    let preview_len = container.preview.len();
    let payload = container.payload.clone();
    let index = fedit_save::BlockIndex::parse(payload, preview_len)?;
    match fedit_save::Game::detect(&index) {
      Some(fedit_save::Game::Fates) => {}
      Some(found) => return Err(error::Error::WrongGame { found }),
      None => return Err(error::Error::UnknownGame),
    }
    if container.kind != fedit_compress::ContainerKind::Slot {
      return Err(error::Error::NotChapterSave);
    }
    if index.get(BATTLE).is_some() {
      return Err(error::Error::BattleSave);
    }
    Ok(Self {
      preview: preview::Preview::parse(&container.preview)?,
      campaign: campaign::Campaign::parse(&index)?,
      groups: roster::parse(&index)?,
      convoy: convoy::parse(&index)?,
      weapon_names: weapon_name::parse(&index)?,
      frame: fedit_save::Frame::new(&index, &WRITTEN)?,
      opened_with: Vec::new(),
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
      (weapon_name::TAG, weapon_name::write(&self.weapon_names)),
      (convoy::TAG, convoy::write(&self.convoy)),
    ])?;
    Ok(fedit_compress::Container {
      kind: fedit_compress::ContainerKind::Slot,
      preview: self.preview.bytes().to_vec(),
      payload,
    })
  }

  /// Returns the file select header.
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

  /// Returns the items in storage.
  #[must_use]
  pub fn convoy(&self) -> &[convoy::ConvoyItem] {
    &self.convoy
  }

  /// Returns the names the player gave forged weapons.
  #[must_use]
  pub fn weapon_names(&self) -> &[weapon_name::WeaponName] {
    &self.weapon_names
  }

  /// Finds the name an item refers to.
  #[must_use]
  pub fn weapon_name(&self, id: weapon_name::WeaponNameId) -> Option<String> {
    let found = self.weapon_names.iter().find(|name| name.id() == id);
    found.map(weapon_name::WeaponName::name)
  }

  /// Returns the blocks that aren't understood yet, with their tags.
  pub fn other_blocks(&self) -> impl Iterator<Item = (fedit_save::Tag, &[u8])> {
    self.frame.blocks()
  }
}
