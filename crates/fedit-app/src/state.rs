//! An open save of any game.
//!
//! Each game's module knows how to show and change its saves. This is the one
//! place that has to tell them apart.

use fedit_core::SaveFile;
use fedit_core::SaveSet;

use crate::awakening;
use crate::catalog::Catalog;
use crate::change::Change;
use crate::echoes;
use crate::error::Error;
use crate::fates;
use crate::view::Unit;
use crate::view::World;

/// Name of the file that all slots share.
const SHARED_FILE: &str = "Global";

/// An open save, and what is needed to take changes back.
#[derive(Clone, Debug)]
pub(crate) enum State {
  /// One from Awakening.
  Awakening(Box<awakening::State>),
  /// One from Fates.
  Fates(Box<fates::State>),
  /// One from Echoes.
  Echoes(Box<echoes::State>),
}

/// Does the same with the save, whichever game it is from.
macro_rules! each_game {
  ($self:expr, $state:ident => $act:expr) => {
    match $self {
      State::Awakening($state) => $act,
      State::Fates($state) => $act,
      State::Echoes($state) => $act,
    }
  };
}

impl State {
  /// Reads a slot, and the file that all slots share if fedit can read it.
  pub(crate) fn load(set: &SaveSet, file: &str) -> Result<Self, Error> {
    Ok(match set.load_slot(file)? {
      SaveFile::Awakening(save) => {
        let shared = set.find_slot(SHARED_FILE);
        let shared = shared.and_then(|_| set.load_global().ok());
        let state = awakening::State::new(*save, shared);
        Self::Awakening(Box::new(state))
      }
      SaveFile::Fates(save) => Self::Fates(Box::new(fates::State::new(*save))),
      SaveFile::Echoes(save) => {
        Self::Echoes(Box::new(echoes::State::new(*save)))
      }
      SaveFile::AwakeningGlobal(_) => {
        return Err(fedit_core::Error::NotSlotSave.into());
      }
    })
  }

  /// Lists the names and numbers of the save's game.
  pub(crate) fn catalog(&self) -> Catalog {
    match self {
      Self::Awakening(_) => awakening::catalog::new(),
      Self::Fates(_) => fates::catalog::new(),
      Self::Echoes(_) => echoes::catalog::new(),
    }
  }

  /// Describes the save.
  pub(crate) fn world(&self) -> World {
    each_game!(self, state => state.world())
  }

  /// Describes one unit.
  pub(crate) fn describe(&self, unit: usize) -> Result<Unit, Error> {
    each_game!(self, state => state.describe(unit))
  }

  /// Makes a change. If it fails, some of it may have been made.
  pub(crate) fn make(&mut self, change: &Change) -> Result<(), Error> {
    each_game!(self, state => state.make(change))
  }

  /// Returns whether writing both would give the same files.
  pub(crate) fn is_same(&self, other: &Self) -> bool {
    self.is_same_slot(other) && self.is_same_shared(other)
  }

  /// Returns whether both hold the same slot.
  ///
  /// Some differences don't get into the file, such as the order in which
  /// skills were learned.
  fn is_same_slot(&self, other: &Self) -> bool {
    match (self, other) {
      (Self::Awakening(a), Self::Awakening(b)) => {
        is_equal(a.save.container(), b.save.container())
      }
      (Self::Fates(a), Self::Fates(b)) => {
        is_equal(a.save.container(), b.save.container())
      }
      (Self::Echoes(a), Self::Echoes(b)) => {
        is_equal(a.save.container(), b.save.container())
      }
      _ => false,
    }
  }

  /// Returns whether both hold the same of what all slots share.
  fn is_same_shared(&self, other: &Self) -> bool {
    match (self, other) {
      (Self::Awakening(a), Self::Awakening(b)) => a.shared == b.shared,
      _ => true,
    }
  }

  /// Writes what differs from `saved`, after backing up the old files.
  pub(crate) fn write(
    &self,
    saved: &Self,
    set: &SaveSet,
    file: &str,
  ) -> Result<(), Error> {
    if !self.is_same_slot(saved) {
      each_game!(self, state => set.save_slot(file, &state.save))?;
    }
    if let Self::Awakening(state) = self
      && let Some(shared) = &state.shared
      && !self.is_same_shared(saved)
    {
      set.save_global(shared)?;
    }
    Ok(())
  }
}

/// Returns whether both worked out and gave the same.
fn is_equal<T: PartialEq, E>(a: Result<T, E>, b: Result<T, E>) -> bool {
  matches!((a, b), (Ok(a), Ok(b)) if a == b)
}
