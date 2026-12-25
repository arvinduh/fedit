//! Write guard that refuses changes fedit cannot yet serialize correctly.
//!
//! Every write goes through [`Save::to_bytes`], so comparing the save with the
//! state it was loaded from here covers each setter and public field at once.
//! Each check stays until the matching writer is corrected.

use crate::save::Error;
use crate::save::Save;
use crate::save::header::user;
use crate::save::roster;

/// Preview bytes holding the avatar name.
const PREVIEW_NAME: std::ops::Range<usize> = 0x10..0x2A;

impl Save {
  /// Checks that the save holds only changes fedit can write correctly.
  ///
  /// # Errors
  ///
  /// Returns [`Error::UnsupportedEdit`] naming the first change that would
  /// damage the save, or a parse error if the loaded state is unreadable.
  pub(crate) fn check_writable(&self) -> Result<(), Error> {
    let loaded =
      Self::from_parts(self.loaded_preview, self.loaded_payload.clone())?;
    let refused = self
      .refused_campaign_edit(&loaded)
      .or_else(|| self.refused_avatar_edit(&loaded))
      .or_else(|| self.refused_unit_edit(&loaded))
      .or_else(|| self.refused_storage_edit(&loaded));
    match refused {
      Some(edit) => Err(Error::UnsupportedEdit { edit }),
      None => Ok(()),
    }
  }

  /// Difficulty, mode and chapter are read from the wrong header bytes.
  fn refused_campaign_edit(&self, loaded: &Self) -> Option<&'static str> {
    let changed = |i: usize| self.preview[i] != loaded.preview[i];
    let chapter = |s: &Self| {
      let block = &s.payload[s.index.user_offset..s.index.pamg_offset];
      user::UserRef::new(block).current_chapter()
    };
    if changed(8) {
      Some("changing the difficulty")
    } else if changed(9) {
      Some("changing the game mode")
    } else if changed(12) || changed(13) || chapter(self) != chapter(loaded) {
      Some("changing the chapter")
    } else {
      None
    }
  }

  /// Avatar changes reach the header or unit ID, but not the avatar record.
  fn refused_avatar_edit(&self, loaded: &Self) -> Option<&'static str> {
    let units = self.index.unit_offset..self.index.ifer_offset;
    let avatars = |s: &Self| -> Vec<u16> {
      s.unit_groups()
        .into_iter()
        .flatten()
        .filter(|u| u.character().is_robin())
        .map(roster::Unit::raw_id)
        .collect()
    };
    if self.preview[PREVIEW_NAME] != loaded.preview[PREVIEW_NAME] {
      Some("changing the avatar name")
    } else if self.payload[units.clone()] != loaded.payload[units]
      || avatars(self) != avatars(loaded)
    {
      Some("changing the avatar")
    } else {
      None
    }
  }

  /// Unit status is not stored, and battle saves cannot be resized.
  fn refused_unit_edit(&self, loaded: &Self) -> Option<&'static str> {
    let mode = self.preview().mode();
    let status_is_lost = |u: &roster::Unit| {
      roster::Unit::from_bytes(&u.to_bytes(), u.offset(), mode)
        .is_ok_and(|written| written.status() != u.status())
    };
    if self.unit_groups().into_iter().flatten().any(status_is_lost) {
      return Some("killing, retreating or reviving a unit");
    }

    if loaded.is_bookmark() || self.is_bookmark() {
      let members = |s: &Self| {
        s.unit_groups()
          .map(|g| g.iter().map(roster::Unit::raw_id).collect::<Vec<_>>())
      };
      if members(self) != members(loaded) {
        return Some("adding, removing or replacing units in a battle save");
      }
      if self.forges.len() != loaded.forges.len() {
        return Some("adding or removing forged weapons in a battle save");
      }
    }
    None
  }

  /// Supports overwrite another block, and emptied convoy slots are not saved.
  fn refused_storage_edit(&self, loaded: &Self) -> Option<&'static str> {
    if self.supports != loaded.supports {
      return Some("changing supports or marriages");
    }
    let removed = |it: &crate::save::convoy::Item| {
      self.convoy.find_by_id(it.id()).is_none()
    };
    if loaded.convoy.iter().any(removed) {
      return Some("removing items from the convoy");
    }
    None
  }

  /// Returns all six unit groups in file order.
  fn unit_groups(&self) -> [&[roster::Unit]; 6] {
    let g = self.roster.groups();
    [g.blue(), g.red(), g.green(), g.main(), g.dead(), g.other()]
  }
}
