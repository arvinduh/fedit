//! Save campaign structures, unit roster, convoy storage, and support tracking.
//!
//! Provides root abstractions for deserializing, modifying, and serializing
//! save campaign archives and nested subsystems.

use fedit_compress;
use fedit_save;
use thiserror;

pub mod avatar;
mod blocks;
mod bookmark;
mod campaign;
pub mod check;
pub mod convoy;
pub mod draft;
pub mod edit;
mod forge;
mod guard;
pub mod header;
pub mod roster;
pub mod social;
mod supports;
#[cfg(test)]
mod tests;
pub(crate) mod utils;

pub use avatar::AvatarCustomization;
pub use check::Rejected;
pub use draft::Draft;
pub use edit::Applied;
pub use edit::BattleEdit;
pub use edit::Edit;
pub use edit::ForgeEdit;
pub use edit::Forging;
pub use edit::UnitEdit;
pub use header::Difficulty;
pub use header::GameMode;
pub use roster::Roster;
pub use social::ParalogueState;
pub use social::SupportRank;
pub use supports::Support;
pub use utils::time::PlayTime;

/// Errors that can occur when parsing or mutating FE13 saves.
#[derive(Debug, thiserror::Error)]
pub enum Error {
  /// Preview buffer length was not 192 bytes.
  #[error("invalid preview length: expected {expected}, got {actual}")]
  InvalidPreviewLength {
    /// Expected byte length (192).
    expected: usize,
    /// Actual byte length.
    actual: usize,
  },
  /// Campaign gold amount exceeded maximum allowable limit.
  #[error("gold amount {gold} exceeds maximum {max}")]
  GoldOutOfBounds {
    /// Provided gold amount.
    gold: u32,
    /// Maximum allowed gold amount.
    max: u32,
  },
  /// Campaign renown exceeded the maximum allowable limit.
  #[error("renown {renown} exceeds maximum {max}")]
  RenownOutOfBounds {
    /// Provided renown.
    renown: u32,
    /// Maximum allowed renown.
    max: u32,
  },
  /// Play time exceeded the longest one a save can be given.
  #[error("play time {time} exceeds maximum {}", PlayTime::MAX)]
  PlayTimeOutOfBounds {
    /// Provided play time.
    time: PlayTime,
  },
  /// Permanent death is not permitted in Casual game mode.
  #[error("cannot kill or mark unit dead in casual mode")]
  CasualModePermadeathForbidden,
  /// Story chapter identifier was outside valid bounds [0..=26].
  #[error("chapter {chapter} is out of bounds [0..=26]")]
  ChapterOutOfBounds {
    /// Provided chapter index.
    chapter: u16,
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
    target_chapter: u16,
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
  /// None of the player's units is the character that was looked for.
  #[error("{character} is not in the army")]
  NotInSave {
    /// Character looked for.
    character: roster::Character,
  },
  /// More than one of the player's units is the character that was looked for.
  #[error("{count} units in the army are {character}")]
  SeveralUnits {
    /// Character looked for.
    character: roster::Character,
    /// Number of units that are.
    count: usize,
  },
  /// The edit breaks a rule, or can't be stored.
  #[error(transparent)]
  Rejected(#[from] Rejected),
  /// Unit group / battle map operation error.
  #[error(transparent)]
  Group(#[from] roster::groups::Error),
  /// The block index, or a block in it, could not be read or changed.
  #[error(transparent)]
  Blocks(#[from] fedit_save::Error),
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
  /// Container decompression or packing error.
  #[error(transparent)]
  Compress(#[from] fedit_compress::Error),
}

/// An uncompressed Fire Emblem Awakening save.
///
/// A `Save` is never worse than the file it was opened from: [`Save::edit`] and
/// its variants are the only way to change one, and they refuse an edit that
/// breaks a rule or can't be stored.
#[derive(Clone, Debug, PartialEq)]
pub struct Save {
  /// Raw 192-byte preview header buffer.
  preview: [u8; header::preview::PREVIEW_LEN],
  /// Every block, including those not understood yet.
  ///
  /// Those in [`blocks::REBUILT`] are as they were when the save was opened. The
  /// fields below hold their values instead.
  blocks: fedit_save::BlockIndex,
  /// Preview header as loaded, which edits are compared against.
  loaded_preview: [u8; header::preview::PREVIEW_LEN],
  /// Payload as loaded, which edits are compared against.
  loaded_payload: Vec<u8>,
  /// Encapsulated unit roster.
  roster: Roster,
  /// Refined and forged weapons table (IFER).
  forges: convoy::ForgeTable,
  /// Owned convoy storage items.
  convoy: convoy::Convoy,
}

impl Save {
  /// Parses a save slot from raw compressed container bytes.
  ///
  /// # Errors
  ///
  /// Fails on invalid container, corrupt stream, or bad block index.
  pub fn from_bytes(raw: &[u8]) -> Result<Self, Error> {
    let container = fedit_compress::unpack(raw)?;
    let preview: [u8; header::preview::PREVIEW_LEN] =
      container.preview.as_slice().try_into().map_err(|_| {
        Error::InvalidPreviewLength {
          expected: header::preview::PREVIEW_LEN,
          actual: container.preview.len(),
        }
      })?;
    Self::from_parts(preview, container.payload)
  }

  /// Parses a save slot from its preview header and decompressed payload.
  fn from_parts(
    preview: [u8; header::preview::PREVIEW_LEN],
    payload: Vec<u8>,
  ) -> Result<Self, Error> {
    let blocks = blocks::parse(payload.clone())?;
    let mode = header::preview::PreviewRef::from_bytes(&preview).mode();
    let is_west = preview.len() >= 0xC0;
    let units = blocks.require(blocks::UNITS)?;
    let roster = Roster::from_bytes(units.bytes(), is_west, mode)?;
    let forges = blocks.require(blocks::FORGES)?;
    let forges = convoy::ForgeTable::from_bytes(forges.bytes(), is_west)?;
    let convoy = blocks.require(blocks::CONVOY)?;
    let convoy = convoy::Convoy::from_bytes(convoy.bytes());
    Ok(Self {
      preview,
      loaded_preview: preview,
      loaded_payload: payload,
      blocks,
      roster,
      forges,
      convoy,
    })
  }

  /// Packs the save into the contents of a save file.
  ///
  /// Every edit was already checked when it was made. The check runs once more
  /// here, so that a mistake in fedit stops the write instead of reaching the
  /// file.
  ///
  /// # Errors
  ///
  /// Returns [`Error::Rejected`] if the check fails, or [`Error::Compress`] if
  /// the save can't be packed.
  pub fn to_bytes(&self) -> Result<Vec<u8>, Error> {
    fedit_save::edit::check(self)?;
    let payload = self.payload_bytes()?;
    Ok(fedit_compress::repack(&self.preview, &payload)?)
  }

  /// Serializes the payload, without checking it.
  ///
  /// The unit and forge blocks change size when units, supports or forged
  /// weapons were added or removed, which moves every later block.
  fn payload_bytes(&self) -> Result<Vec<u8>, fedit_save::Error> {
    let mut convoy = self.block(blocks::CONVOY).to_vec();
    self.convoy.write_back(&mut convoy);
    self.blocks.payload_with(&[
      (blocks::UNITS, self.roster.to_bytes()),
      (blocks::FORGES, self.forges.to_bytes()),
      (blocks::CONVOY, convoy),
    ])
  }

  /// Returns a block, or nothing if the save doesn't have it.
  ///
  /// Opening a save makes sure that it has every block but the battle map.
  fn block(&self, tag: fedit_save::Tag) -> &[u8] {
    self.blocks.get(tag).map_or(&[], |block| block.bytes())
  }

  /// Returns a borrowed view over the preview header.
  #[must_use]
  pub fn preview(&self) -> header::preview::PreviewRef<'_> {
    header::preview::PreviewRef::from_bytes(&self.preview)
  }

  /// Returns a mutable view over the preview header.
  pub(crate) fn preview_mut(&mut self) -> header::preview::PreviewMut<'_> {
    header::preview::PreviewMut::from_bytes(&mut self.preview)
  }

  /// Returns a borrowed view over the RESU campaign user block.
  #[must_use]
  pub fn user(&self) -> header::user::UserRef<'_> {
    header::user::UserRef::new(self.block(blocks::CAMPAIGN))
  }

  /// Changes the RESU campaign user block.
  fn change_user(
    &mut self,
    change: impl FnOnce(&mut header::user::UserMut<'_>),
  ) -> Result<(), Error> {
    let mut raw = self.block(blocks::CAMPAIGN).to_vec();
    change(&mut header::user::UserMut::new(&mut raw));
    let data = raw.split_off(blocks::CAMPAIGN.0.len());
    let offset = raw.len();
    Ok(self.blocks.write(blocks::CAMPAIGN, offset, &data)?)
  }

  /// Returns the units in the camp.
  #[must_use]
  pub fn roster(&self) -> &Roster {
    &self.roster
  }

  /// Returns a reference to the forged weapons table.
  #[must_use]
  pub fn forges(&self) -> &convoy::ForgeTable {
    &self.forges
  }

  /// Returns a reference to the convoy storage subsystem.
  #[must_use]
  pub fn convoy(&self) -> &convoy::Convoy {
    &self.convoy
  }

  /// Returns a reference to all unit groups across the save file.
  #[must_use]
  pub fn groups(&self) -> &roster::UnitGroups {
    self.roster.groups()
  }

  /// Returns deployed player combatants on battle maps, or after a chapter.
  #[must_use]
  pub fn deployed_units(&self) -> &[roster::Unit] {
    self.roster.groups().blue()
  }

  /// Returns enemy combatants on battle maps.
  #[must_use]
  pub fn enemy_units(&self) -> &[roster::Unit] {
    self.roster.groups().red()
  }

  /// Returns allied/partner combatants on battle maps.
  #[must_use]
  pub fn ally_units(&self) -> &[roster::Unit] {
    self.roster.groups().green()
  }

  /// Returns fallen units, which only retreated in Casual mode.
  #[must_use]
  pub fn dead_units(&self) -> &[roster::Unit] {
    self.roster.groups().dead()
  }

  /// Returns the player's own units: those in the camp, then those deployed.
  ///
  /// A save made between chapters can still list units as deployed that fought in
  /// the last one, and those can be edited like the others.
  pub fn player_units(
    &self,
  ) -> impl Iterator<Item = (check::UnitId, &roster::Unit)> {
    [roster::Group::Camp, roster::Group::Deployed]
      .into_iter()
      .flat_map(|group| {
        let units = self.groups().group(group).iter().enumerate();
        units.map(move |(index, unit)| (check::UnitId { group, index }, unit))
      })
  }

  /// Returns one unit, or `None` if there is none at `id`.
  #[must_use]
  pub fn unit(&self, id: check::UnitId) -> Option<&roster::Unit> {
    self.groups().group(id.group).get(id.index)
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
  ) -> Result<check::UnitId, Error> {
    let units = self.player_units();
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

  /// Finds one of the player's units by name (case-insensitive).
  #[must_use]
  pub fn find_unit_by_name(&self, name: &str) -> Option<&roster::Unit> {
    self
      .player_units()
      .map(|(_, unit)| unit)
      .find(|unit| unit.display_name().eq_ignore_ascii_case(name))
  }
}
