//! Campaign story progression, inventory economics, and social states.
//!
//! Owns the setters behind [`crate::Edit`] for story progression, gold and renown economics, play time tracking,
//! chapter rollback validation, paralogue lifecycles, and child parentage resolution.

use fedit_save;

use crate::save::Error;
use crate::save::Save;
use crate::save::blocks;
use crate::save::header;
use crate::save::header::config::GameMode;
use crate::save::roster;
use crate::save::social;
use crate::save::social::paralogue::ParalogueNeed;
use crate::save::social::paralogue::ParalogueState;
use crate::save::social::support::SupportRank;
use crate::save::utils::time::PlayTime;

/// Distance from a story chapter number to the ID the save stores for it.
const CHAPTER_ID_BASE: u16 = 2;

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

/// Name of the refused Lunatic+ edit.
const LUNATIC_PLUS_EDIT: &str = "changing to or from Lunatic+";

/// Returns the offset of a map's progress in the PAMG block.
fn map_state_offset(map: u8) -> usize {
  MAP_TABLE + usize::from(map) * MAP_LEN + MAP_STATE
}

/// Returns the number of a paralogue's map.
const fn paralogue_map(paralogue: u8) -> Result<u8, Error> {
  if paralogue == 0 || paralogue > PARALOGUE_COUNT {
    return Err(Error::ParalogueOutOfBounds { paralogue });
  }
  Ok(ENDGAME_MAP + paralogue)
}

impl Save {
  /// Returns campaign gold.
  #[must_use]
  pub fn gold(&self) -> u32 {
    self.user().gold()
  }

  /// Sets campaign gold amount.
  ///
  /// # Errors
  ///
  /// Returns [`Error::GoldOutOfBounds`] if `amount > MAX_GOLD`.
  pub(crate) fn set_gold(&mut self, amount: u32) -> Result<(), Error> {
    if amount > header::user::MAX_GOLD {
      return Err(Error::GoldOutOfBounds {
        gold: amount,
        max: header::user::MAX_GOLD,
      });
    }
    self.change_user(|user| user.set_gold(amount))
  }

  /// Returns campaign renown points.
  #[must_use]
  pub fn renown(&self) -> u32 {
    self.user().renown()
  }

  /// Sets campaign renown points.
  ///
  /// # Errors
  ///
  /// Returns [`Error::RenownOutOfBounds`] if `amount > MAX_RENOWN`.
  pub(crate) fn set_renown(&mut self, amount: u32) -> Result<(), Error> {
    if amount > header::user::MAX_RENOWN {
      return Err(Error::RenownOutOfBounds {
        renown: amount,
        max: header::user::MAX_RENOWN,
      });
    }
    self.change_user(|user| user.set_renown(amount))
  }

  /// Returns total play time duration.
  #[must_use]
  pub fn play_time(&self) -> PlayTime {
    self.preview().play_time()
  }

  /// Updates total play time across preview header and campaign user block.
  ///
  /// # Errors
  ///
  /// Returns [`Error::PlayTimeOutOfBounds`] if `time > PlayTime::MAX`.
  pub(crate) fn set_play_time(&mut self, time: PlayTime) -> Result<(), Error> {
    if time > PlayTime::MAX {
      return Err(Error::PlayTimeOutOfBounds { time });
    }
    self.preview_mut().set_play_time(time);
    self.change_user(|user| user.set_play_time(time))
  }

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
    if self.preview().mode() == GameMode::Casual
      && status == roster::UnitStatus::Dead
    {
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

  /// Sets the game mode in both places the save stores it.
  ///
  /// The status of fallen units depends on the mode, so [`crate::Save::apply`]
  /// refuses this while there are any.
  ///
  /// # Errors
  ///
  /// Returns [`Error::Blocks`] if the campaign block can't be written.
  pub(crate) fn set_mode(&mut self, mode: GameMode) -> Result<(), Error> {
    self.preview_mut().set_mode(mode);
    self.change_user(|user| user.set_mode(mode))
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
    let is_casual = self.preview().mode() == GameMode::Casual;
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

  /// Returns the current story chapter number, where 0 is the Prologue.
  #[must_use]
  pub fn chapter(&self) -> u16 {
    u16::from(self.user().current_chapter()).saturating_sub(CHAPTER_ID_BASE)
  }

  /// Sets the difficulty in both places the save stores it.
  ///
  /// # Errors
  ///
  /// Returns [`Error::UnsupportedEdit`] if `difficulty` is Lunatic+ or the save
  /// is already Lunatic+, because its unlock flags are not decoded.
  pub(crate) fn set_difficulty(
    &mut self,
    difficulty: header::Difficulty,
  ) -> Result<(), Error> {
    let raw = match difficulty {
      header::Difficulty::Normal => 0,
      header::Difficulty::Hard => 1,
      header::Difficulty::Lunatic => 2,
      header::Difficulty::LunaticPlus => {
        return Err(Error::UnsupportedEdit {
          edit: LUNATIC_PLUS_EDIT,
        });
      }
    };
    if self.preview().difficulty() == Some(header::Difficulty::LunaticPlus)
      || self.user().is_lunatic_plus()
    {
      return Err(Error::UnsupportedEdit {
        edit: LUNATIC_PLUS_EDIT,
      });
    }
    self.preview_mut().set_difficulty(raw);
    self.change_user(|user| user.set_difficulty(raw))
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
    target_chapter: u16,
  ) -> Result<(), Error> {
    if target_chapter > 26 {
      return Err(Error::ChapterOutOfBounds {
        chapter: target_chapter,
      });
    }
    for u in &self.roster {
      if u.status() == roster::UnitStatus::Dead
        && let Some(rec) = u.character().recruitment_chapter()
        && target_chapter <= u16::from(rec)
      {
        return Err(Error::DeadUnitRecruitmentConflict {
          character: u.character(),
          recruitment_chapter: rec,
          target_chapter,
        });
      }
    }
    let ch_byte = u8::try_from(target_chapter + CHAPTER_ID_BASE).unwrap_or(0);
    self.change_user(|user| user.set_current_chapter(ch_byte))
  }

  /// Returns the progress of a map.
  ///
  /// Map 0 is the Prologue, 1 to 25 are chapters, 26 is the Endgame, and the
  /// paralogues follow.
  fn map_state(&self, map: u8) -> Result<ParalogueState, Error> {
    let offset = map_state_offset(map);
    let state = self.block(blocks::MAPS).get(offset);
    let outside = fedit_save::Error::OutsideBlock {
      tag: blocks::MAPS,
      offset,
      count: 1,
    };
    Ok(ParalogueState::from_raw(*state.ok_or(outside)?))
  }

  /// Returns whether a story chapter has been won, where 0 is the Prologue.
  #[must_use]
  pub fn is_chapter_done(&self, chapter: u8) -> bool {
    chapter <= ENDGAME_MAP
      && self
        .map_state(chapter)
        .is_ok_and(|state| state == ParalogueState::Completed)
  }

  /// Returns the current progression state of the specified paralogue (1..=23).
  ///
  /// # Errors
  ///
  /// Returns [`Error::ParalogueOutOfBounds`] if there is no such paralogue.
  pub fn paralogue_state(
    &self,
    paralogue: u8,
  ) -> Result<ParalogueState, Error> {
    self.map_state(paralogue_map(paralogue)?)
  }

  /// Lists every paralogue's number and state.
  pub fn paralogues(&self) -> impl Iterator<Item = (u8, ParalogueState)> {
    (1..=PARALOGUE_COUNT)
      .filter_map(|number| Some((number, self.paralogue_state(number).ok()?)))
  }

  /// Sets the progression state of the specified paralogue (1..=23).
  ///
  /// Whether the story allows the state is up to [`crate::check`].
  ///
  /// # Errors
  ///
  /// Returns [`Error::ParalogueOutOfBounds`] if there is no such paralogue.
  pub(crate) fn set_paralogue_state(
    &mut self,
    paralogue: u8,
    state: ParalogueState,
  ) -> Result<(), Error> {
    let offset = map_state_offset(paralogue_map(paralogue)?);
    Ok(self.blocks.write(blocks::MAPS, offset, &[state.raw_id()])?)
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
  pub(crate) fn paralogue_need(&self, paralogue: u8) -> ParalogueNeed {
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
