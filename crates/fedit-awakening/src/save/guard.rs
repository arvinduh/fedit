//! Write guard that refuses changes fedit cannot yet serialize correctly.
//!
//! Every write goes through [`Save::to_bytes`], so comparing the save with the
//! state it was loaded from here covers each setter and public field at once.
//! Each check stays until the matching writer is corrected.

use crate::save::Error;
use crate::save::Save;
use crate::save::roster;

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
      .or_else(|| self.refused_support_edit(&loaded));
    match refused {
      Some(edit) => Err(Error::UnsupportedEdit { edit }),
      None => Ok(()),
    }
  }

  /// Mode and chapter changes need data fedit has not decoded.
  fn refused_campaign_edit(&self, loaded: &Self) -> Option<&'static str> {
    if self.preview().mode() != loaded.preview().mode() {
      Some("changing the game mode")
    } else if self.chapter() != loaded.chapter() {
      Some("changing the chapter")
    } else {
      None
    }
  }

  /// Gender also depends on the class, Morgan and supports.
  fn refused_avatar_edit(&self, loaded: &Self) -> Option<&'static str> {
    let gender = |s: &Self| s.avatar_customization().ok().map(|a| a.gender);
    let avatars = |s: &Self| -> Vec<u16> {
      s.unit_groups()
        .into_iter()
        .flatten()
        .filter(|u| u.character().is_robin())
        .map(roster::Unit::raw_id)
        .collect()
    };
    (gender(self) != gender(loaded) || avatars(self) != avatars(loaded))
      .then_some("changing the avatar's gender")
  }

  /// Status flags and the contents of a new unit record are not decoded.
  fn refused_unit_edit(&self, loaded: &Self) -> Option<&'static str> {
    let mode = self.preview().mode();
    let status_is_lost = |u: &roster::Unit| {
      roster::Unit::from_bytes(&u.to_bytes(), u.offset(), mode)
        .is_ok_and(|written| written.status() != u.status())
    };
    if self.unit_groups().into_iter().flatten().any(status_is_lost) {
      return Some("killing, retreating or reviving a unit");
    }
    let members = |s: &Self| {
      s.unit_groups()
        .map(|g| g.iter().map(roster::Unit::raw_id).collect::<Vec<_>>())
    };
    (members(self) != members(loaded))
      .then_some("adding, removing or replacing units")
  }

  /// Supports are stored with each unit, not in the block fedit reads.
  fn refused_support_edit(&self, loaded: &Self) -> Option<&'static str> {
    (self.supports != loaded.supports)
      .then_some("changing supports or marriages")
  }

  /// Returns all six unit groups in file order.
  fn unit_groups(&self) -> [&[roster::Unit]; 6] {
    let g = self.roster.groups();
    [g.blue(), g.red(), g.green(), g.main(), g.dead(), g.other()]
  }
}
