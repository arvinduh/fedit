//! Edits that fedit can't store correctly yet.
//!
//! [`Save::edit`] compares each edited copy with the state the save was opened
//! in, so one list here covers every kind of edit. An entry stays until the
//! matching writer is corrected.

use crate::save::Difficulty;
use crate::save::ParalogueState;
use crate::save::Save;
use crate::save::roster;

/// Chapter in which Chrom marries if he hasn't yet.
///
/// What the save keeps about his wife besides their support is not decoded.
const CHROM_MARRIES: u8 = 11;

/// First of the paralogues that open with `SpotPass` data.
const FIRST_SPOTPASS_PARALOGUE: u8 = 18;

impl Save {
  /// Names every change since `loaded` that would damage the save.
  pub(crate) fn disabled_edits(&self, loaded: &Self) -> Vec<&'static str> {
    [
      (
        self.difficulty() != loaded.difficulty()
          && [self, loaded]
            .iter()
            .any(|save| save.difficulty() == Difficulty::LunaticPlus),
        "changing to or from Lunatic+",
      ),
      (
        self.mode() != loaded.mode() && self.is_bookmark(),
        "changing the game mode during a battle",
      ),
      (
        self.mode() != loaded.mode()
          && !self.group(roster::Group::Fallen).is_empty(),
        "changing the game mode while units have fallen",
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
        self.is_chapter_done(CHROM_MARRIES)
          && self.spouses_of(roster::Character::Chrom)
            != loaded.spouses_of(roster::Character::Chrom),
        "changing Chrom's marriage after chapter 11",
      ),
      (
        self.paralogue_changed(loaded, |number, old, new| {
          number < FIRST_SPOTPASS_PARALOGUE
            && [old, new].contains(&ParalogueState::Completed)
        }),
        "completing a paralogue, or reopening a completed one",
      ),
      (
        self.paralogue_changed(loaded, |number, _, _| {
          number >= FIRST_SPOTPASS_PARALOGUE
        }),
        "changing SpotPass paralogues",
      ),
      (
        self.is_bookmark() && self.paralogue_changed(loaded, |_, _, _| true),
        "changing paralogues during a battle",
      ),
    ]
    .into_iter()
    .filter_map(|(changed, edit)| changed.then_some(edit))
    .collect()
  }

  /// Gender also depends on the class, Morgan and supports.
  fn avatar_gender_changed(&self, loaded: &Self) -> bool {
    let gender = |s: &Self| s.avatar().ok().map(|a| a.gender);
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
    let mode = self.mode();
    roster::Group::ALL.into_iter().any(|group| {
      let mut units = self.group(group).iter();
      units.any(|u| u.status() != group.status(mode, u.character()))
    })
  }

  /// The rest of a new unit's record is not decoded.
  fn unit_ids(&self) -> [Vec<u16>; 6] {
    roster::Group::ALL.map(|group| {
      let units = self.group(group);
      units.iter().map(roster::Unit::raw_id).collect()
    })
  }

  /// The size and terrain of the battle map are not decoded, nor is what marks
  /// two units on one tile as a pair.
  fn unit_positions(&self) -> Vec<[Option<(u8, u8)>; 2]> {
    let positions = |u: &roster::Unit| [u.position(), u.partner_position()];
    self.all_units().map(positions).collect()
  }

  /// Returns whether `test` holds for a paralogue whose state changed, given its
  /// number and the old and new state.
  ///
  /// A completed paralogue also has a record of its battle, which fedit can't
  /// create. `SpotPass` data is stored outside the save.
  fn paralogue_changed(
    &self,
    loaded: &Self,
    test: impl Fn(u8, ParalogueState, ParalogueState) -> bool,
  ) -> bool {
    let mut pairs = loaded.paralogues().zip(self.paralogues());
    pairs.any(|((number, old), (_, new))| old != new && test(number, old, new))
  }

  /// Returns the units of all six groups, in file order.
  pub(crate) fn all_units(&self) -> impl Iterator<Item = &roster::Unit> {
    roster::Group::ALL
      .into_iter()
      .flat_map(|group| self.group(group))
  }
}
