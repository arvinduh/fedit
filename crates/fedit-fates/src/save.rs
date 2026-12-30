//! A whole chapter save.
//!
//! Owns checking that a file is a Fates chapter save, then reading its blocks.
//! A save is either read in full or refused, so a value never comes from a
//! block that was misread. Changing one is up to [`crate::edit`].

use std::sync;

use fedit_compress;
use fedit_save;
use fedit_save::text;

use crate::campaign;
use crate::character;
use crate::convoy;
use crate::error;
use crate::held;
use crate::item;
use crate::preview;
use crate::roster;
use crate::unit;
use crate::weapon_name;
use crate::world_map;

/// Block that only saves made during a battle have.
const BATTLE: fedit_save::Tag = fedit_save::Tag(*b"SREP");

/// Blocks that are read into types of this crate, and written from them.
const WRITTEN: [fedit_save::Tag; 5] = [
  campaign::TAG,
  world_map::TAG,
  roster::TAG,
  weapon_name::TAG,
  convoy::TAG,
];

/// A Fates chapter save.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Save {
  /// File select header.
  pub(crate) preview: preview::Preview,
  /// Campaign progress.
  pub(crate) campaign: campaign::Campaign,
  /// The world map.
  pub(crate) map: world_map::WorldMap,
  /// Units by where they are.
  pub(crate) groups: Vec<roster::UnitGroup>,
  /// Items in storage.
  pub(crate) convoy: Vec<convoy::ConvoyItem>,
  /// Names the player gave forged weapons.
  weapon_names: Vec<weapon_name::WeaponName>,
  /// Names that this edit took from an item, which may not be needed anymore. It
  /// is empty between edits.
  pub(crate) loose_names: Vec<weapon_name::WeaponNameId>,
  /// The index, and every block that isn't understood yet.
  pub(crate) frame: fedit_save::Frame,
  /// The save as it was opened, unless this is that save.
  pub(crate) opened: Option<sync::Arc<Self>>,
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
      map: world_map::WorldMap::parse(&index)?,
      groups: roster::parse(&index)?,
      convoy: convoy::parse(&index)?,
      weapon_names: weapon_name::parse(&index)?,
      loose_names: Vec::new(),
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
      (world_map::TAG, self.map.write()),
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

  /// Returns the save as it was opened.
  pub(crate) fn opened(&self) -> &Self {
    self.opened.as_deref().unwrap_or(self)
  }

  /// Checks that the custom name of an item is in this save.
  pub(crate) fn check_name(
    &self,
    held: held::HeldItem,
  ) -> Result<(), error::Error> {
    let item = held.item();
    match held.name_id() {
      Some(name) if self.weapon_name(name).is_none() => {
        Err(error::Error::NoSuchName { item, name })
      }
      _ => Ok(()),
    }
  }

  /// Returns an item with another custom name, or without one.
  ///
  /// The name goes into the list of names, unless nothing else has the item's
  /// old one. That one changes instead.
  pub(crate) fn name_item(
    &mut self,
    held: held::HeldItem,
    name: Option<&str>,
  ) -> Result<held::HeldItem, error::Error> {
    let item = held.item();
    let old = held.name_id();
    let Some(name) = name else {
      self.loose_names.extend(old);
      return Ok(held.with_name(None));
    };
    let is_weapon = held.forge_limit().is_some();
    let text = text::Text::new(name).filter(|_| is_weapon);
    let text = text.ok_or(error::Error::CannotName { item })?;
    let used: Vec<_> =
      self.items().filter_map(|(of, _)| of.name_id()).collect();
    let is_shared = used.iter().filter(|id| Some(**id) == old).count() > 1;
    let mut names = self.weapon_names.iter_mut();
    let own = names.find(|name| Some(name.id()) == old && !is_shared);
    if let Some(own) = own {
      own.rename(text);
      return Ok(held);
    }
    // An item can refer to a name that isn't there, so both count as used.
    let listed = self.weapon_names.iter().map(weapon_name::WeaponName::id);
    let used: Vec<_> = used.into_iter().chain(listed).collect();
    let id = weapon_name::WeaponNameId::next_free(&used);
    let id = id.ok_or(error::Error::TooManyNames)?;
    self.loose_names.extend(old);
    let place = self.weapon_names.partition_point(|name| name.id().0 < id.0);
    let name = weapon_name::WeaponName::new(id, text);
    self.weapon_names.insert(place, name);
    Ok(held.with_name(Some(id)))
  }

  /// Returns every item that units carry or the convoy stores, with how many
  /// there are of it.
  pub(crate) fn items(&self) -> impl Iterator<Item = (held::HeldItem, u32)> {
    let carried = self.units().flat_map(|(_, unit)| unit.inventory());
    let carried = carried.flatten().map(|item| (item, 1));
    let stored = self.convoy.iter();
    carried.chain(stored.map(|of| (of.held(), of.quantity().into())))
  }

  /// Returns how many of an item units carry and the convoy stores.
  #[must_use]
  pub fn count(&self, item: item::Item) -> u32 {
    let items = self.items();
    let alike = items.filter(|(held, _)| held.item() == item.id());
    alike.map(|(_, count)| count).sum()
  }

  /// Drops the names that were taken from an item, if nothing has them anymore,
  /// as the game does.
  pub(crate) fn drop_loose_names(&mut self) {
    for id in std::mem::take(&mut self.loose_names) {
      let is_used = self.items().any(|(item, _)| item.name_id() == Some(id));
      if !is_used {
        self.weapon_names.retain(|name| name.id() != id);
      }
    }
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
