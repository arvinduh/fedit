//! Edits that fedit can't store correctly yet.
//!
//! [`Save::apply`] compares each edited copy with the state the save was opened
//! in, so one list here covers every kind of edit. An entry stays until the
//! matching writer is corrected.

use crate::save::ParalogueState;
use crate::save::Save;
use crate::save::campaign::PARALOGUE_COUNT;
use crate::save::roster;

impl Save {
  /// Names every change since `loaded` that would damage the save.
  pub(crate) fn disabled_edits(&self, loaded: &Self) -> Vec<&'static str> {
    [
      (
        self.preview().mode() != loaded.preview().mode(),
        "changing the game mode",
      ),
      (self.chapter() != loaded.chapter(), "changing the chapter"),
      (
        self.avatar_gender_changed(loaded),
        "changing the avatar's gender",
      ),
      (
        self.unit_status_lost(),
        "killing, retreating or reviving a unit",
      ),
      (
        self.unit_ids() != loaded.unit_ids(),
        "adding, removing or replacing units",
      ),
      (
        self.unit_ids() == loaded.unit_ids()
          && self.unit_positions() != loaded.unit_positions(),
        "moving units on the battle map",
      ),
      (
        self.supports != loaded.supports,
        "changing supports or marriages",
      ),
      (
        self.paralogues() != loaded.paralogues(),
        "changing paralogues",
      ),
    ]
    .into_iter()
    .filter_map(|(changed, edit)| changed.then_some(edit))
    .collect()
  }

  /// Gender also depends on the class, Morgan and supports.
  fn avatar_gender_changed(&self, loaded: &Self) -> bool {
    let gender = |s: &Self| s.avatar_customization().ok().map(|a| a.gender);
    let avatars = |s: &Self| -> Vec<u16> {
      s.all_units()
        .filter(|u| u.character().is_robin())
        .map(roster::Unit::raw_id)
        .collect()
    };
    gender(self) != gender(loaded) || avatars(self) != avatars(loaded)
  }

  /// A unit's group stands for its status, and moving it to another group is
  /// not decoded.
  fn unit_status_lost(&self) -> bool {
    let mode = self.preview().mode();
    roster::Group::ALL.into_iter().any(|group| {
      let mut units = self.groups().group(group).iter();
      units.any(|u| u.status() != group.status(mode, u.character()))
    })
  }

  /// The rest of a new unit's record is not decoded.
  fn unit_ids(&self) -> [Vec<u16>; 6] {
    roster::Group::ALL.map(|group| {
      let units = self.groups().group(group);
      units.iter().map(roster::Unit::raw_id).collect()
    })
  }

  /// The size and terrain of the battle map are not decoded, nor is what marks
  /// two units on one tile as a pair.
  fn unit_positions(&self) -> Vec<Option<[[u8; 2]; 2]>> {
    self
      .all_units()
      .map(|u| {
        let state = u.battle_state()?;
        Some([state.coordinates(), state.pair_up_coordinates()])
      })
      .collect()
  }

  /// What each state means is not confirmed: no sample save has a completed
  /// paralogue, however far the story is.
  fn paralogues(&self) -> Vec<Option<ParalogueState>> {
    (1..=PARALOGUE_COUNT)
      .map(|number| self.paralogue_state(number).ok())
      .collect()
  }

  /// Returns the units of all six groups, in file order.
  pub(crate) fn all_units(&self) -> impl Iterator<Item = &roster::Unit> {
    roster::Group::ALL
      .into_iter()
      .flat_map(|group| self.groups().group(group))
  }
}
