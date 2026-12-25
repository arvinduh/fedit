//! Save campaign structures, unit roster, convoy storage, and support tracking.
//!
//! Provides root abstractions for deserializing, modifying, and serializing
//! save campaign archives and nested subsystems.

use fedit_compress;
use thiserror;

pub mod avatar;
mod bookmark;
mod campaign;
pub mod check;
pub mod convoy;
pub mod edit;
mod forge;
mod guard;
pub mod header;
pub mod roster;
pub mod social;
#[cfg(test)]
mod tests;
pub(crate) mod utils;

pub use avatar::AvatarCustomization;
pub use check::Rejected;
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
pub use social::SupportTable;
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
  /// The edit breaks a rule, or can't be stored.
  #[error(transparent)]
  Rejected(#[from] Rejected),
  /// Unit group / battle map operation error.
  #[error(transparent)]
  Group(#[from] roster::groups::Error),
  /// EDNI index table parsing error.
  #[error(transparent)]
  Edni(#[from] header::edni::Error),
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
  /// Support table error.
  #[error(transparent)]
  Support(#[from] social::support::Error),
  /// Paralogue lifecycle error.
  #[error(transparent)]
  Paralogue(#[from] social::paralogue::Error),
  /// Packed save didn't open as the same save.
  #[error("the packed save doesn't match the edited save")]
  PackedIncorrectly,
  /// Container decompression or packing error.
  #[error(transparent)]
  Compress(#[from] fedit_compress::Error),
}

/// An uncompressed Fire Emblem Awakening save.
///
/// A `Save` is never worse than the file it was opened from: [`Save::apply`] and
/// its variants are the only way to change one, and they refuse an edit that
/// breaks a rule or can't be stored.
#[derive(Clone, Debug, PartialEq)]
pub struct Save {
  /// Raw 192-byte preview header buffer.
  preview: [u8; header::preview::PREVIEW_LEN],
  /// Decompressed EDNI save payload buffer.
  payload: Vec<u8>,
  /// Preview header as loaded, which edits are compared against.
  loaded_preview: [u8; header::preview::PREVIEW_LEN],
  /// Payload as loaded, which edits are compared against.
  loaded_payload: Vec<u8>,
  /// Resolved subsystem block index table.
  index: header::edni::EdniIndex,
  /// Encapsulated unit roster.
  roster: Roster,
  /// Refined and forged weapons table (IFER).
  forges: convoy::ForgeTable,
  /// Owned convoy storage items.
  convoy: convoy::Convoy,
  /// Army-wide support tracking table.
  supports: SupportTable,
}

impl Save {
  /// Parses a save slot from raw compressed container bytes.
  ///
  /// # Errors
  ///
  /// Fails on invalid container, corrupt stream, or bad EDNI index.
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
    let index = header::edni::EdniIndex::from_bytes(&payload)?;
    let mode = header::preview::PreviewRef::from_bytes(&preview).mode();
    let is_west = preview.len() >= 0xC0;
    let roster = Roster::from_bytes(
      &payload[index.unit_offset..index.ifer_offset],
      is_west,
      mode,
    )?;
    let forges = convoy::ForgeTable::from_bytes(
      &payload[index.ifer_offset..index.convoy_offset],
      is_west,
    )?;
    let convoy = convoy::Convoy::from_bytes(
      &payload[index.convoy_offset..index.convoy_end_offset],
    );
    let supports = SupportTable::from_bytes(&payload[index.d62_offset..]);
    Ok(Self {
      preview,
      loaded_preview: preview,
      loaded_payload: payload.clone(),
      payload,
      index,
      roster,
      forges,
      convoy,
      supports,
    })
  }

  /// Packs the save into the contents of a save file.
  ///
  /// Every edit was already checked when it was made. The check runs once more
  /// here, and the packed file is opened again, so that a mistake in fedit stops
  /// the write instead of reaching the file.
  ///
  /// # Errors
  ///
  /// Returns [`Error::Rejected`] if the check fails, or [`Error::Compress`] if
  /// the save can't be packed.
  pub fn to_bytes(&self) -> Result<Vec<u8>, Error> {
    let payload = self.checked_payload()?;
    let bytes = fedit_compress::repack(&self.preview, &payload)?;
    let packed = fedit_compress::unpack(&bytes)?;
    if packed.preview == self.preview && packed.payload == payload {
      Ok(bytes)
    } else {
      Err(Error::PackedIncorrectly)
    }
  }

  /// Serializes the payload, without checking it.
  ///
  /// Resizes the unit and forge blocks when units or forged weapons were added
  /// or removed, and moves the pointers to every later block.
  fn payload_bytes(&self) -> Vec<u8> {
    let mut head = self.payload[..self.index.unit_offset].to_vec();
    let tinu_bytes = self.roster.to_bytes();
    let ifer_bytes = self.forges.to_bytes();

    let mut nart_bytes =
      self.payload[self.index.convoy_offset..self.index.d62_offset].to_vec();
    self.convoy.write_back(&mut nart_bytes);

    let mut d62_bytes =
      self.payload[self.index.d62_offset..self.index.tsve_offset].to_vec();
    self.supports.write_back(&mut d62_bytes);

    let tsve_bytes = &self.payload[self.index.tsve_offset..];

    // Only the unit and forge blocks change size, so every later block moves
    // by the same distance. That includes blocks fedit does not parse, such as
    // the battle map.
    let new_ifer_offset = self.index.unit_offset + tinu_bytes.len();
    let new_convoy_offset = new_ifer_offset + ifer_bytes.len();
    let delta =
      new_convoy_offset.cast_signed() - self.index.convoy_offset.cast_signed();

    let mut idx = 1;
    while idx * 4 + 4 <= head.len() {
      let b = &head[idx * 4..idx * 4 + 4];
      let raw = u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize;
      if raw == 0 {
        break;
      }
      let old_off = raw.saturating_sub(header::edni::PREVIEW_OFFSET);
      let new_off = if old_off <= self.index.unit_offset {
        old_off
      } else if old_off == self.index.ifer_offset {
        new_ifer_offset
      } else {
        old_off.checked_add_signed(delta).unwrap_or(old_off)
      };
      let new_raw =
        u32::try_from(new_off + header::edni::PREVIEW_OFFSET).unwrap_or(0);
      head[idx * 4..idx * 4 + 4].copy_from_slice(&new_raw.to_le_bytes());
      idx += 1;
    }

    let mut payload = Vec::with_capacity(
      head.len()
        + tinu_bytes.len()
        + ifer_bytes.len()
        + nart_bytes.len()
        + d62_bytes.len()
        + tsve_bytes.len(),
    );
    payload.extend_from_slice(&head);
    payload.extend_from_slice(&tinu_bytes);
    payload.extend_from_slice(&ifer_bytes);
    payload.extend_from_slice(&nart_bytes);
    payload.extend_from_slice(&d62_bytes);
    payload.extend_from_slice(tsve_bytes);
    payload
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
    header::user::UserRef::new(
      &self.payload[self.index.user_offset..self.index.pamg_offset],
    )
  }

  /// Returns a mutable view over the RESU campaign user block.
  pub(crate) fn user_mut(&mut self) -> header::user::UserMut<'_> {
    header::user::UserMut::new(
      &mut self.payload[self.index.user_offset..self.index.pamg_offset],
    )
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

  /// Returns the support ranks.
  #[must_use]
  pub fn supports(&self) -> &SupportTable {
    &self.supports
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

  /// Finds one of the player's units by name (case-insensitive).
  #[must_use]
  pub fn find_unit_by_name(&self, name: &str) -> Option<&roster::Unit> {
    self
      .player_units()
      .map(|(_, unit)| unit)
      .find(|unit| unit.display_name().eq_ignore_ascii_case(name))
  }
}
