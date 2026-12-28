//! Units that have fallen, died or retreated.
//!
//! Owns the setters behind edits that are still disabled, because moving a unit
//! to the group of fallen units isn't worked out yet.

use crate::save::Error;
use crate::save::Mode;
use crate::save::Save;
use crate::save::roster;

impl Save {
  /// Updates unit status at `index` with Casual mode permadeath protection.
  ///
  /// # Errors
  ///
  /// Returns [`Error::CasualModePermadeathForbidden`] if trying to mark
  /// a unit as [`roster::UnitStatus::Dead`] in Casual mode,
  /// or [`Error::SlotOutOfBounds`] if `index >= self.roster.len()`.
  pub(crate) fn set_unit_status(
    &mut self,
    index: usize,
    status: roster::UnitStatus,
  ) -> Result<(), Error> {
    if index >= self.roster.len() {
      return Err(roster::unit::Error::SlotOutOfBounds { slot: index }.into());
    }
    if self.mode() == Mode::Casual && status == roster::UnitStatus::Dead {
      return Err(Error::CasualModePermadeathForbidden);
    }
    if self.roster[index].is_story_anchor()
      && status == roster::UnitStatus::Dead
    {
      return Err(
        roster::unit::Error::AnchorUnitProtected {
          character: self.roster[index].character(),
        }
        .into(),
      );
    }
    self.roster.set_unit_status(index, status)?;
    Ok(())
  }

  /// Sets whether the unit at `index` is actively deployed or inactive.
  ///
  /// Automatically resolves whether to mark the unit as [`roster::UnitStatus::Retreated`]
  /// or [`roster::UnitStatus::Dead`] based on game mode and story anchor invariants:
  /// - Mandatory story force-deploys (Chrom, Robin) cannot be made inactive.
  /// - On Casual mode or for story anchors (Lucina), inactive units become `Retreated`.
  /// - On Classic mode for regular units, inactive units become `Dead`.
  /// - Activating an inactive unit automatically revives them, restoring HP and base stats.
  ///
  /// # Errors
  ///
  /// - Returns [`Error::AnchorUnitProtected`] if attempting to deactivate Chrom or Robin.
  /// - Returns [`Error::SlotOutOfBounds`] if `index >= self.roster.len()`.
  pub(crate) fn set_unit_active(
    &mut self,
    index: usize,
    active: bool,
  ) -> Result<(), Error> {
    let is_casual = self.mode() == Mode::Casual;
    let Some(unit) = self.roster.get_mut(index) else {
      return Err(roster::unit::Error::SlotOutOfBounds { slot: index }.into());
    };
    if active {
      unit.revive();
      Ok(())
    } else {
      if unit.character().is_force_deployed() {
        return Err(
          roster::unit::Error::AnchorUnitProtected {
            character: unit.character(),
          }
          .into(),
        );
      }
      if is_casual || unit.character().is_story_anchor() {
        unit.set_status(roster::UnitStatus::Retreated)?;
      } else {
        unit.set_status(roster::UnitStatus::Dead)?;
      }
      Ok(())
    }
  }
}
