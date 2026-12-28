//! Story progress: the `PAMG` block, and what depends on it.
//!
//! Owns which chapters are won, which paralogues are open and what they wait
//! for, and who a child's parents are.

use fedit_save;

use crate::save::Error;
use crate::save::Save;
use crate::save::roster;
use crate::save::social;
use crate::save::social::paralogue::ParalogueNeed;
use crate::save::social::paralogue::ParalogueState;
use crate::save::social::support::SupportRank;

/// Tag of the block with the progress of each map.
pub(crate) const TAG: fedit_save::Tag = fedit_save::Tag(*b"PAMG");

/// Distance from a story chapter number to the ID the save stores for it.
const CHAPTER_ID_BASE: u8 = 2;

/// Number of paralogues.
pub(crate) const PARALOGUE_COUNT: u8 = 23;

/// Offset of the table of maps in the PAMG block.
const MAP_TABLE: usize = 62;

/// Length of a map's entry in the table.
const MAP_LEN: usize = 29;

/// Offset of the progress in a map's entry.
const MAP_STATE: usize = 1;

/// Map of the Endgame, which the paralogues follow.
const ENDGAME_MAP: u8 = 26;

/// The progress of each map.
///
/// Map 0 is the Prologue, 1 to 25 are chapters, 26 is the Endgame, and the
/// paralogues follow.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Maps {
  /// The block, which has an entry for every map.
  bytes: Vec<u8>,
}

impl Maps {
  /// Reads the block.
  pub(crate) fn parse(index: &fedit_save::BlockIndex) -> Result<Self, Error> {
    let bytes = index.require(TAG)?.bytes().to_vec();
    let last = Self::offset(ENDGAME_MAP + PARALOGUE_COUNT);
    if last >= bytes.len() {
      let outside = fedit_save::Error::OutsideBlock {
        tag: TAG,
        offset: last,
        count: 1,
      };
      return Err(outside.into());
    }
    Ok(Self { bytes })
  }

  /// Writes the block.
  pub(crate) fn write(&self) -> Vec<u8> {
    self.bytes.clone()
  }

  /// Returns where a map's progress is.
  fn offset(map: u8) -> usize {
    MAP_TABLE + usize::from(map) * MAP_LEN + MAP_STATE
  }

  /// Returns the progress of a map that exists.
  fn state(&self, map: u8) -> ParalogueState {
    ParalogueState::from_raw(self.bytes[Self::offset(map)])
  }

  /// Sets the progress of a map that exists.
  fn set_state(&mut self, map: u8, state: ParalogueState) {
    self.bytes[Self::offset(map)] = state.raw_id();
  }
}

/// Returns the number of a paralogue's map.
const fn paralogue_map(paralogue: u8) -> Result<u8, Error> {
  if paralogue == 0 || paralogue > PARALOGUE_COUNT {
    return Err(Error::ParalogueOutOfBounds { paralogue });
  }
  Ok(ENDGAME_MAP + paralogue)
}

impl Save {
  /// Returns the current story chapter number, where 0 is the Prologue.
  #[must_use]
  pub const fn chapter(&self) -> u8 {
    self.campaign.chapter().saturating_sub(CHAPTER_ID_BASE)
  }

  /// Updates current story chapter with hard-block dead recruitment conflict checks.
  ///
  /// # Errors
  ///
  /// - Returns [`Error::ChapterOutOfBounds`] if `target_chapter > 26`.
  /// - Returns [`Error::DeadUnitRecruitmentConflict`] if reverting to or before
  ///   the recruitment chapter of any unit currently dead in the roster.
  pub(crate) fn set_chapter(
    &mut self,
    target_chapter: u8,
  ) -> Result<(), Error> {
    if target_chapter > ENDGAME_MAP {
      return Err(Error::ChapterOutOfBounds {
        chapter: target_chapter,
      });
    }
    for u in &self.roster {
      if u.status() == roster::UnitStatus::Dead
        && let Some(rec) = u.character().recruitment_chapter()
        && target_chapter <= rec
      {
        return Err(Error::DeadUnitRecruitmentConflict {
          character: u.character(),
          recruitment_chapter: rec,
          target_chapter,
        });
      }
    }
    self.campaign.set_chapter(target_chapter + CHAPTER_ID_BASE);
    Ok(())
  }

  /// Returns whether a story chapter has been won, where 0 is the Prologue.
  #[must_use]
  pub fn is_chapter_done(&self, chapter: u8) -> bool {
    chapter <= ENDGAME_MAP
      && self.maps.state(chapter) == ParalogueState::Completed
  }

  /// Returns the state of a paralogue, which count from 1.
  ///
  /// # Errors
  ///
  /// Returns [`Error::ParalogueOutOfBounds`] if there is no such paralogue.
  pub fn paralogue(&self, number: u8) -> Result<ParalogueState, Error> {
    Ok(self.maps.state(paralogue_map(number)?))
  }

  /// Lists every paralogue's number and state.
  pub fn paralogues(&self) -> impl Iterator<Item = (u8, ParalogueState)> {
    (1..=PARALOGUE_COUNT)
      .map(|number| (number, self.maps.state(ENDGAME_MAP + number)))
  }

  /// Sets the state of a paralogue, which count from 1.
  ///
  /// Whether the story allows the state is up to [`crate::check`].
  ///
  /// # Errors
  ///
  /// Returns [`Error::ParalogueOutOfBounds`] if there is no such paralogue.
  pub(crate) fn set_paralogue(
    &mut self,
    number: u8,
    state: ParalogueState,
  ) -> Result<(), Error> {
    self.maps.set_state(paralogue_map(number)?, state);
    Ok(())
  }

  /// Returns the child that joins in a paralogue, if any.
  ///
  /// Morgan's gender depends on Robin's.
  #[must_use]
  pub fn paralogue_child(&self, paralogue: u8) -> Option<roster::Character> {
    let child = roster::Character::from_paralogue(paralogue)?;
    let has = |robin| self.player_unit(robin).is_some();
    if child.is_morgan()
      && has(roster::Character::RobinM)
      && !has(roster::Character::RobinF)
    {
      return Some(roster::Character::MorganF);
    }
    Some(child)
  }

  /// Returns what a paralogue is still waiting for.
  #[must_use]
  pub fn paralogue_need(&self, paralogue: u8) -> ParalogueNeed {
    let Some(chapter) = social::paralogue::chapter_before(paralogue) else {
      return ParalogueNeed::Unknown;
    };
    if !self.is_chapter_done(chapter) {
      let reason = format!("chapter {chapter} isn't done");
      return ParalogueNeed::Missing(reason);
    }
    let child = self.paralogue_child(paralogue);
    let Some(parent) = child.and_then(roster::Character::primary_parent) else {
      return ParalogueNeed::Nothing;
    };
    if self.spouse_of(parent).is_some() {
      ParalogueNeed::Nothing
    } else if self.may_have_unknown_spouse(parent) {
      ParalogueNeed::Unknown
    } else {
      ParalogueNeed::Missing(format!("{parent} isn't married"))
    }
  }

  /// Returns the parents of a child: the one who is always the same, then the
  /// other one if the first is married.
  ///
  /// A child who is in the save has both recorded. For any other child it is who
  /// the parent is married to now.
  #[must_use]
  pub fn child_parents(
    &self,
    child: roster::Character,
  ) -> (Option<roster::Character>, Option<roster::Character>) {
    let primary = child.primary_parent();
    if let (Some(primary), Some(parents)) =
      (primary, self.recorded_parents(child))
    {
      let other = parents.into_iter().find(|parent| *parent != primary);
      return (Some(primary), other);
    }
    (primary, primary.and_then(|parent| self.spouse_of(parent)))
  }

  /// Marries the fixed parent of a child to another character.
  ///
  /// # Errors
  ///
  /// - Returns [`social::paralogue::Error::NotAChildCharacter`] if the child has no variable parentage.
  /// - Returns the same errors as [`Self::set_support`].
  pub(crate) fn set_child_father(
    &mut self,
    child: roster::Character,
    father: roster::Character,
  ) -> Result<(), Error> {
    let Some(mother) = child.primary_parent() else {
      return Err(
        social::paralogue::Error::NotAChildCharacter { child }.into(),
      );
    };
    self.set_support(mother, father, SupportRank::S)
  }
}
