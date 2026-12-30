//! A whole chapter or battle save.
//!
//! Owns checking that a file is such a save, then reading its blocks. A save is
//! either read in full or refused, so a value never comes from a block that was
//! misread. Changing one is up to [`edit`].

use std::sync;

use fedit_compress;
use fedit_save;
use thiserror;

pub mod avatar;
mod bookmark;
pub mod campaign;
pub mod check;
pub mod convoy;
pub mod draft;
pub mod edit;
mod fallen;
mod forge;
mod guard;
pub mod preview;
pub mod roster;
pub mod social;
mod story;
mod supports;
#[cfg(test)]
mod tests;
pub(crate) mod utils;

pub use avatar::AvatarCustomization;
pub use campaign::Difficulty;
pub use campaign::Mode;
pub use check::Rejected;
pub use draft::Draft;
pub use edit::Applied;
pub use edit::BattleEdit;
pub use edit::ConvoyEdit;
pub use edit::Edit;
pub use edit::ForgesEdit;
pub use edit::Forging;
pub use edit::UnitEdit;
pub use fedit_save::PlayTime;
pub use preview::Preview;
pub use social::ParalogueNeed;
pub use social::ParalogueState;
pub use social::SupportRank;
pub use supports::Support;

/// The battle map, which only a save made during a battle has.
const BATTLE_MAP: fedit_save::Tag = fedit_save::Tag(*b" PAM");

/// Blocks that are read into types of this crate, and written from them.
const WRITTEN: [fedit_save::Tag; 5] = [
  campaign::TAG,
  story::TAG,
  roster::TAG,
  convoy::forge::TAG,
  convoy::TAG,
];

/// Whether names have the length that western saves give them.
///
/// Japanese saves have a shorter header, and those are refused.
const IS_WEST: bool = true;

/// Errors raised while reading or editing an Awakening save.
#[derive(Debug, thiserror::Error)]
pub enum Error {
  /// The container could not be unpacked or packed.
  #[error(transparent)]
  Container(#[from] fedit_compress::Error),
  /// The block index, or a block in it, could not be read or built.
  #[error(transparent)]
  Index(#[from] fedit_save::Error),
  /// The save belongs to another game.
  #[error("this is a {found} save, not a Fire Emblem Awakening one")]
  WrongGame {
    /// Game that wrote the save.
    found: fedit_save::Game,
  },
  /// The save doesn't belong to any game that can be recognized.
  #[error("this is not a save from a known game")]
  UnknownGame,
  /// The file is `Global` or another one that isn't a playthrough.
  #[error("this file is not a chapter or battle save")]
  NotChapterSave,
  /// The preview header had the wrong length.
  #[error("preview header is {len} bytes long")]
  PreviewLength {
    /// Length found.
    len: usize,
  },
  /// A field held a value with no known meaning.
  #[error("{field} has the unknown value {value}")]
  UnknownValue {
    /// Name of the field.
    field: &'static str,
    /// Value found.
    value: u8,
  },
  /// Writing the save without a change would give another file.
  #[error("the save holds something fedit doesn't understand")]
  Unaccounted,
  /// The edit breaks a rule, or can't be stored.
  #[error(transparent)]
  Rejected(#[from] Rejected),
  /// None of the player's units is the character that was looked for.
  #[error("{character} is not in this save")]
  NotInSave {
    /// Character looked for.
    character: roster::Character,
  },
  /// More than one of the player's units is the character that was looked for.
  #[error("{count} units in this save are {character}")]
  SeveralUnits {
    /// Character looked for.
    character: roster::Character,
    /// Number of units that are.
    count: usize,
  },
  /// An edit was for a unit that isn't in the save.
  #[error("there is no unit at {id}")]
  NoSuchUnit {
    /// Where the unit was looked for.
    id: roster::UnitId,
  },
  /// Permanent death is not permitted in Casual game mode.
  #[error("cannot kill or mark unit dead in casual mode")]
  CasualModePermadeathForbidden,
  /// Story chapter identifier was outside valid bounds [0..=26].
  #[error("chapter {chapter} is out of bounds [0..=26]")]
  ChapterOutOfBounds {
    /// Provided chapter index.
    chapter: u8,
  },
  /// There is no paralogue with the number.
  #[error("paralogue {paralogue} is out of bounds [1..=23]")]
  ParalogueOutOfBounds {
    /// Provided number.
    paralogue: u8,
  },
  /// Cannot revert to or before recruitment chapter while unit is dead.
  #[error(
    "cannot revert to chapter {target_chapter}: '{character}' recruited in chapter {recruitment_chapter} is dead"
  )]
  DeadUnitRecruitmentConflict {
    /// Dead character.
    character: roster::unit::Character,
    /// Canonical recruitment chapter.
    recruitment_chapter: u8,
    /// Target rollback chapter.
    target_chapter: u8,
  },
  /// Avatar `LogBlock` data was not found in the save payload.
  #[error("avatar customization block not found in save payload")]
  AvatarNotFound,
  /// Operation is only valid for bookmark (in-battle) saves.
  #[error("operation requires a bookmark (mid-battle) save")]
  NotABookmarkSave,
  /// Forged weapon at position cannot be deleted because it is currently equipped or stored.
  #[error("forged weapon at position {position} is currently in use")]
  ForgeInUse {
    /// Forged weapon slot index in IFER table.
    position: usize,
  },
  /// The save holds a change that fedit cannot yet write without damaging it.
  #[error("{edit} is disabled: fedit cannot write it correctly yet")]
  UnsupportedEdit {
    /// Which change was refused.
    edit: &'static str,
  },
  /// Unit group / battle map operation error.
  #[error(transparent)]
  Group(#[from] roster::groups::Error),
  /// Unit roster manipulation error.
  #[error(transparent)]
  Roster(#[from] roster::Error),
  /// Unit manipulation error.
  #[error(transparent)]
  Unit(#[from] roster::unit::Error),
  /// Convoy storage error.
  #[error(transparent)]
  Convoy(#[from] convoy::Error),
  /// Forged weapons table error.
  #[error(transparent)]
  Forge(#[from] convoy::forge::Error),
  /// Avatar customization error.
  #[error(transparent)]
  Avatar(#[from] avatar::Error),
  /// Support error.
  #[error(transparent)]
  Support(#[from] social::support::Error),
  /// Paralogue lifecycle error.
  #[error(transparent)]
  Paralogue(#[from] social::paralogue::Error),
}

/// A chapter or battle save.
///
/// A `Save` is never worse than the file it was opened from: [`Save::edit`] and
/// its variants are the only way to change one, and they refuse an edit that
/// breaks a rule or can't be stored.
#[derive(Clone, Debug, PartialEq)]
pub struct Save {
  /// File select header.
  preview: Preview,
  /// Campaign progress.
  campaign: campaign::Campaign,
  /// Progress of each map.
  maps: story::Maps,
  /// Units by where they are.
  roster: roster::Roster,
  /// Forged weapons.
  forges: convoy::ForgeTable,
  /// Items in storage.
  convoy: convoy::Convoy,
  /// The index, and every block that isn't understood yet.
  frame: fedit_save::Frame,
  /// The save as it was opened, unless this is that save.
  opened: Option<sync::Arc<Self>>,
}

impl Save {
  /// Reads a save file.
  ///
  /// # Errors
  ///
  /// Fails if the file is damaged, isn't an Awakening chapter or battle save, or
  /// holds something this crate can't account for.
  pub fn from_bytes(file: &[u8]) -> Result<Self, Error> {
    Self::from_container(&fedit_compress::unpack(file)?)
  }

  /// Reads a save that has already been unpacked.
  ///
  /// # Errors
  ///
  /// Fails if the save is damaged, isn't an Awakening chapter or battle save, or
  /// holds something this crate can't account for.
  pub fn from_container(
    container: &fedit_compress::Container,
  ) -> Result<Self, Error> {
    let opened = Self::read(container)?;
    if opened.container()? != *container {
      return Err(Error::Unaccounted);
    }
    let mut save = opened.clone();
    save.opened = Some(sync::Arc::new(opened));
    Ok(save)
  }

  /// Reads an unpacked save, without keeping how it was opened.
  fn read(container: &fedit_compress::Container) -> Result<Self, Error> {
    let preview_len = container.preview.len();
    let payload = container.payload.clone();
    let index = fedit_save::BlockIndex::parse(payload, preview_len)?;
    match fedit_save::Game::detect(&index) {
      Some(fedit_save::Game::Awakening) => {}
      Some(found) => return Err(Error::WrongGame { found }),
      None => return Err(Error::UnknownGame),
    }
    if container.kind != fedit_compress::ContainerKind::Slot {
      return Err(Error::NotChapterSave);
    }
    if preview_len != preview::LEN {
      return Err(Error::PreviewLength { len: preview_len });
    }
    let campaign = campaign::Campaign::parse(&index)?;
    let units = index.require(roster::TAG)?.bytes();
    let forges = index.require(convoy::forge::TAG)?.bytes();
    Ok(Self {
      preview: Preview::from_bytes(&container.preview)?,
      maps: story::Maps::parse(&index)?,
      roster: roster::Roster::from_bytes(units, IS_WEST, campaign.mode())?,
      forges: convoy::ForgeTable::from_bytes(forges, IS_WEST)?,
      convoy: convoy::Convoy::parse(&index)?,
      frame: fedit_save::Frame::new(&index, &WRITTEN)?,
      campaign,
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
  pub fn container(&self) -> Result<fedit_compress::Container, Error> {
    let payload = self.frame.build(&[
      (campaign::TAG, self.campaign.write()),
      (story::TAG, self.maps.write()),
      (roster::TAG, self.roster.to_bytes()),
      (convoy::forge::TAG, self.forges.to_bytes()),
      (convoy::TAG, self.convoy.write()),
    ])?;
    Ok(fedit_compress::Container {
      kind: fedit_compress::ContainerKind::Slot,
      preview: self.preview.bytes().to_vec(),
      payload,
    })
  }

  /// Returns the file select header.
  #[must_use]
  pub const fn preview(&self) -> &Preview {
    &self.preview
  }

  /// Returns the forged weapons.
  #[must_use]
  pub const fn forges(&self) -> &convoy::ForgeTable {
    &self.forges
  }

  /// Returns what an item is, or what it was made from if it was forged.
  #[must_use]
  pub fn base_of(&self, item: convoy::HeldItem) -> convoy::Item {
    usize::from(item.id())
      .checked_sub(self.convoy.regular_count())
      .and_then(|position| self.forges.get(position))
      .map_or(item.item(), |weapon| {
        convoy::Item::from_id(weapon.weapon_id())
      })
  }

  /// Returns the items in storage.
  #[must_use]
  pub const fn convoy(&self) -> &convoy::Convoy {
    &self.convoy
  }

  /// Returns the player's units with their IDs: those in the camp, then those
  /// deployed, then those that have fallen.
  ///
  /// A save made between chapters can still list units as deployed that fought
  /// in the last one, and those can be edited like the ones in the camp. Units
  /// of the other groups are in [`Self::group`].
  pub fn units(&self) -> impl Iterator<Item = (roster::UnitId, &roster::Unit)> {
    use roster::Group;
    let groups = [Group::Camp, Group::Deployed, Group::Fallen];
    groups.into_iter().flat_map(|group| {
      let units = self.group(group).iter().enumerate();
      units.map(move |(index, unit)| (roster::UnitId { group, index }, unit))
    })
  }

  /// Returns the units of one group.
  #[must_use]
  pub fn group(&self, group: roster::Group) -> &[roster::Unit] {
    self.roster.groups().group(group)
  }

  /// Returns one unit, or `None` if there is none at `id`.
  #[must_use]
  pub fn unit(&self, id: roster::UnitId) -> Option<&roster::Unit> {
    self.group(id.group).get(id.index)
  }

  /// Finds the player's one unit that is this character.
  ///
  /// # Errors
  ///
  /// Fails if there is none, or if there are several, such as avatars from
  /// other players.
  pub fn find(
    &self,
    character: roster::Character,
  ) -> Result<roster::UnitId, Error> {
    let units = self.units();
    let mut units = units.filter(|(_, unit)| unit.character() == character);
    let (first, _) = units.next().ok_or(Error::NotInSave { character })?;
    match units.count() {
      0 => Ok(first),
      others => Err(Error::SeveralUnits {
        character,
        count: others + 1,
      }),
    }
  }

  /// Returns the blocks that aren't understood yet, with their tags.
  pub fn other_blocks(&self) -> impl Iterator<Item = (fedit_save::Tag, &[u8])> {
    self.frame.blocks()
  }
}
