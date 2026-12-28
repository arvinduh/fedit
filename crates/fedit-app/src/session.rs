//! An open save folder, with one slot to edit.
//!
//! Owns what can be undone and what isn't saved yet. A change goes to a copy
//! that replaces the open save only if all of it worked.

use std::fs;
use std::path;
use std::time;

use fedit_awakening::GlobalSave;
use fedit_core::SaveFile;
use fedit_core::SaveSet;
use fedit_core::SlotKind;
use fedit_core::SlotSummary;

use crate::change::Change;
use crate::change::State;
use crate::error::Error;
use crate::view;

/// Most changes that can be undone.
const MOST_STEPS: usize = 500;

/// Name of the file that all slots share.
const SHARED_FILE: &str = "Global";

/// A slot in the open folder.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Slot {
  /// Name of its file.
  pub file: String,
  /// What the game calls it, such as "Slot 1".
  pub label: String,
  /// The player's name.
  pub name: String,
  /// The chapter and its title.
  pub chapter: String,
  /// Hours and minutes played.
  pub time: String,
}

/// Everything a screen shows of an open folder.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
  /// The folder.
  pub folder: String,
  /// Name of the open slot's file.
  pub file: String,
  /// The slots in the folder.
  pub slots: Vec<Slot>,
  /// The save with its changes.
  pub now: view::World,
  /// The save as it is in the files, if that is new since the last view.
  pub saved: Option<view::World>,
  /// Whether there are changes to save.
  pub changed: bool,
  /// Whether there is a change to undo.
  pub undo: bool,
  /// Whether there is a change to make again.
  pub redo: bool,
}

/// An open save folder.
#[derive(Debug)]
pub struct Session {
  /// The folder.
  set: SaveSet,
  /// Name of the open slot's file.
  file: String,
  /// What the files hold.
  saved: State,
  /// What the screen shows.
  now: State,
  /// States that undoing goes back to, latest last.
  past: Vec<State>,
  /// States that were undone, latest last.
  future: Vec<State>,
}

impl Session {
  /// Opens a folder of saves, or one save and the folder it is in.
  ///
  /// A folder opens at the slot that was written last.
  ///
  /// # Errors
  ///
  /// Fails if there is nothing to open, or if it isn't an Awakening save.
  pub fn open(path: impl AsRef<path::Path>) -> Result<Self, Error> {
    let (set, file) = SaveSet::open_path(path)?;
    // By the minute, since a copied folder has its files moments apart.
    let written = |slot: &&SlotSummary| {
      let changed = fs::metadata(&slot.path).and_then(|data| data.modified());
      let age = changed.ok()?.duration_since(time::UNIX_EPOCH).ok()?;
      Some(age.as_secs() / 60)
    };
    let slots = || set.slots().iter().filter(|slot| is_slot(slot));
    let chosen =
      file.and_then(|file| slots().find(|slot| slot.filename == file));
    // Of slots from the same minute, the first in the list is chosen.
    let latest = || slots().rev().max_by_key(written);
    let slot = chosen.or_else(latest).ok_or(Error::NoSlots)?;
    let file = slot.filename.clone();
    let state = load(&set, &file)?;
    Ok(Self {
      set,
      file,
      saved: state.clone(),
      now: state,
      past: Vec::new(),
      future: Vec::new(),
    })
  }

  /// Opens another slot in the same folder.
  ///
  /// # Errors
  ///
  /// Fails if there are changes that would be lost, or if the slot can't be
  /// opened.
  pub fn switch(&mut self, file: &str) -> Result<(), Error> {
    if self.has_changes() {
      return Err(Error::Unsaved);
    }
    let path = self.set.dir().join(file);
    *self = Self::open(path)?;
    Ok(())
  }

  /// Describes everything a screen shows, after opening or saving.
  #[must_use]
  pub fn view(&self) -> View {
    View {
      saved: Some(self.saved()),
      ..self.view_of_change()
    }
  }

  /// Describes what a screen shows after a change, which leaves the files as
  /// they are.
  #[must_use]
  pub fn view_of_change(&self) -> View {
    let (undo, redo) = self.steps();
    View {
      folder: self.folder().display().to_string(),
      file: self.file.clone(),
      slots: self.slots(),
      now: self.now(),
      saved: None,
      changed: self.has_changes(),
      undo,
      redo,
    }
  }

  /// Returns the folder.
  #[must_use]
  pub fn folder(&self) -> &path::Path {
    self.set.dir()
  }

  /// Returns the name of the open slot's file.
  #[must_use]
  pub fn file(&self) -> &str {
    &self.file
  }

  /// Lists the slots in the folder.
  #[must_use]
  pub fn slots(&self) -> Vec<Slot> {
    let slots = self.set.slots().iter().filter(|slot| is_slot(slot));
    slots.map(Slot::new).collect()
  }

  /// Describes the save as it is now.
  #[must_use]
  pub fn now(&self) -> view::World {
    view::World::new(&self.now.save, self.now.shared.as_ref())
  }

  /// Describes the save as it is in the files.
  #[must_use]
  pub fn saved(&self) -> view::World {
    view::World::new(&self.saved.save, self.saved.shared.as_ref())
  }

  /// Returns whether the files hold something else.
  #[must_use]
  pub fn has_changes(&self) -> bool {
    self.now.shared != self.saved.shared || !is_same(&self.now, &self.saved)
  }

  /// Returns whether there is something to undo, and to redo.
  #[must_use]
  pub const fn steps(&self) -> (bool, bool) {
    (!self.past.is_empty(), !self.future.is_empty())
  }

  /// Makes a change, which can be undone.
  ///
  /// # Errors
  ///
  /// Fails if the game's rules don't allow it. Then nothing has changed.
  pub fn change(&mut self, change: &Change) -> Result<(), Error> {
    let mut next = self.now.clone();
    next.make(change)?;
    if next.shared == self.now.shared && is_same(&next, &self.now) {
      self.now = next;
      return Ok(());
    }
    self.past.push(std::mem::replace(&mut self.now, next));
    if self.past.len() > MOST_STEPS {
      self.past.remove(0);
    }
    self.future.clear();
    Ok(())
  }

  /// Describes a unit as it would be in another class, without changing it.
  ///
  /// # Errors
  ///
  /// Fails if the unit can't have the class.
  pub fn preview(&self, unit: usize, class: u8) -> Result<view::Unit, Error> {
    let mut next = self.now.clone();
    next.make(&Change::Class { unit, to: class })?;
    let (id, unit) = next.unit(unit)?;
    Ok(view::Unit::new(&next.save, id, unit))
  }

  /// Takes back the last change.
  pub fn undo(&mut self) {
    if let Some(state) = self.past.pop() {
      self.future.push(std::mem::replace(&mut self.now, state));
    }
  }

  /// Makes the last change again that was taken back.
  pub fn redo(&mut self) {
    if let Some(state) = self.future.pop() {
      self.past.push(std::mem::replace(&mut self.now, state));
    }
  }

  /// Writes the changes to the files, after backing up the old ones.
  ///
  /// # Errors
  ///
  /// Fails if a file can't be written. The old file is still there then.
  pub fn save(&mut self) -> Result<(), Error> {
    if !is_same(&self.now, &self.saved) {
      self.set.save_slot(&self.file, &self.now.save)?;
      self.saved.save = self.now.save.clone();
    }
    if let Some(shared) = &self.now.shared
      && self.now.shared != self.saved.shared
    {
      self.set.save_global(shared)?;
      self.saved.shared.clone_from(&self.now.shared);
    }
    // The list of slots tells the play time and the chapter.
    self.set = SaveSet::open_dir(self.set.dir())?;
    Ok(())
  }
}

impl Slot {
  /// Describes a slot from its header.
  fn new(slot: &SlotSummary) -> Self {
    let label = match slot.kind {
      SlotKind::Chapter(number) => format!("Slot {}", number + 1),
      SlotKind::Map(number) => format!("Battle save {}", number + 1),
      SlotKind::Global | SlotKind::Other => slot.filename.clone(),
    };
    let time = slot
      .play_time
      .map(|time| format!("{}:{:02}", time.hours(), time.minutes()));
    Self {
      file: slot.filename.clone(),
      label,
      name: slot.avatar_name.clone().unwrap_or_default(),
      chapter: slot.chapter_title.clone().unwrap_or_default(),
      time: time.unwrap_or_default(),
    }
  }
}

/// Returns whether a file holds a playthrough.
fn is_slot(slot: &SlotSummary) -> bool {
  matches!(slot.kind, SlotKind::Chapter(_) | SlotKind::Map(_))
}

/// Returns whether two states hold the same slot.
///
/// The order in which skills were learned doesn't get into the file.
fn is_same(a: &State, b: &State) -> bool {
  a.save == b.save
    || matches!((a.save.to_bytes(), b.save.to_bytes()), (Ok(a), Ok(b)) if a == b)
}

/// Reads a slot, and the file that all slots share if it can be read.
fn load(set: &SaveSet, file: &str) -> Result<State, Error> {
  let path = set.dir().join(file);
  let bytes =
    fs::read(&path).map_err(|source| fedit_core::Error::Io { path, source })?;
  let save = SaveFile::from_bytes(&bytes)?.into_awakening()?;
  let shared: Option<GlobalSave> = set
    .find_slot(SHARED_FILE)
    .and_then(|_| set.load_global().ok());
  Ok(State::new(save, shared))
}
