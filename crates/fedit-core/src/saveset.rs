//! 3DS save set directory discovery and lifecycle management.
//!
//! Scans a folder containing Nintendo 3DS Fire Emblem save files (`Global`,
//! `Chapter0..2`, `Map0..1`), reads preview metadata for immediate slot
//! switching, and provides verified loading and saving with automated backups.

use std::fs;
use std::path;

use fedit_awakening::Preview;
use fedit_save::Game;
use fedit_save::PlayTime;

use crate::error;
use crate::save_file::SaveFile;
use crate::write;

/// Canonical classification of a save slot file within a save set.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SlotKind {
  /// Global archive containing system settings, renown, and extras.
  Global,
  /// Story campaign chapter save slot with 0-based index (e.g. `Chapter0`).
  Chapter(u8),
  /// In-progress battle or bookmark save slot with 0-based index (e.g. `Map0`).
  Map(u8),
  /// Other or unclassified save file.
  Other,
}

impl SlotKind {
  /// Resolves the slot kind from a filename string.
  #[must_use]
  pub fn from_filename(name: &str) -> Self {
    if name.eq_ignore_ascii_case("global") {
      Self::Global
    } else if let Some(suffix) = name.strip_prefix("Chapter") {
      suffix.parse::<u8>().map_or(Self::Other, Self::Chapter)
    } else if let Some(suffix) = name.strip_prefix("Map") {
      suffix.parse::<u8>().map_or(Self::Other, Self::Map)
    } else {
      Self::Other
    }
  }

  /// Returns a sort priority key for ordering slots in UI switcher bars.
  #[must_use]
  pub const fn sort_order(&self) -> u16 {
    match *self {
      Self::Global => 0,
      Self::Chapter(idx) => 100 + idx as u16,
      Self::Map(idx) => 200 + idx as u16,
      Self::Other => 999,
    }
  }
}

/// Metadata summary of an individual save slot discovered on disk.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SlotSummary {
  /// Structural category of the save slot.
  pub kind: SlotKind,
  /// Filename within the directory (e.g. "Chapter0").
  pub filename: String,
  /// Absolute or relative path to the file on disk.
  pub path: path::PathBuf,
  /// Human-readable title suitable for buttons and tabs.
  pub display_title: String,
  /// Game that wrote the file, or `None` if fedit can't open it.
  pub game: Option<Game>,
  /// Name the player goes by, if the file can be opened.
  pub avatar_name: Option<String>,
  /// How far the story is (e.g. "Chapter 19: The Conqueror" or "Act 3").
  pub chapter_title: Option<String>,
  /// Recorded campaign playtime duration.
  pub play_time: Option<PlayTime>,
}

/// Writes a chapter's label and title together, such as "Chapter 19: The
/// Conqueror".
#[must_use]
pub fn chapter_name(preview: &Preview) -> String {
  let mut parts = vec![preview.chapter_label(), preview.chapter_title()];
  parts.retain(|part| !part.is_empty());
  parts.join(": ")
}

/// Multi-slot save directory container.
#[derive(Clone, Debug)]
pub struct SaveSet {
  /// Base directory containing the save files.
  dir: path::PathBuf,
  /// Discovered save slots sorted in canonical order.
  slots: Vec<SlotSummary>,
}

impl SaveSet {
  /// Opens a directory or specific save slot file path.
  ///
  /// If `path` is a file (e.g. `.../Chapter1`), scans its parent directory and
  /// returns the filename for immediate selection. If `path` is a directory,
  /// scans all slots within it.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::PathNotFound`] if the path does not exist,
  /// [`error::Error::NoSavesFound`] if no valid saves exist in the folder, or
  /// [`error::Error::Io`] on read failure.
  pub fn open_path(
    path: impl AsRef<path::Path>,
  ) -> Result<(Self, Option<String>), error::Error> {
    let p = path.as_ref().to_path_buf();
    if !p.exists() {
      return Err(error::Error::PathNotFound { path: p });
    }

    if p.is_file() {
      let filename = p
        .file_name()
        .and_then(|n| n.to_str())
        .map(ToString::to_string);
      let parent = p.parent().unwrap_or(&p);
      let set = Self::open_dir(parent)?;
      Ok((set, filename))
    } else {
      let set = Self::open_dir(&p)?;
      Ok((set, None))
    }
  }

  /// Scans a directory and discovers all available Fire Emblem save files.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::PathNotFound`] if `dir` does not exist,
  /// [`error::Error::NotADirectory`] if `dir` is not a directory,
  /// [`error::Error::NoSavesFound`] if the directory contains no save files,
  /// or [`error::Error::Io`] on filesystem read failure.
  pub fn open_dir(dir: impl AsRef<path::Path>) -> Result<Self, error::Error> {
    let dir = dir.as_ref().to_path_buf();
    if !dir.exists() {
      return Err(error::Error::PathNotFound { path: dir });
    }
    if !dir.is_dir() {
      return Err(error::Error::NotADirectory { path: dir });
    }

    let entries = fs::read_dir(&dir).map_err(|source| error::Error::Io {
      path: dir.clone(),
      source,
    })?;

    let mut slots = Vec::new();

    for entry in entries {
      let entry = entry.map_err(|source| error::Error::Io {
        path: dir.clone(),
        source,
      })?;
      let path = entry.path();
      if !path.is_file() {
        continue;
      }

      let filename = match path.file_name().and_then(|n| n.to_str()) {
        Some(name) => name.to_string(),
        None => continue,
      };

      let kind = SlotKind::from_filename(&filename);
      if kind == SlotKind::Other {
        // Skip non-save files (e.g. backups, logs, temp files)
        continue;
      }

      let summary = Self::read_slot_summary(&path, kind, filename)?;
      slots.push(summary);
    }

    if slots.is_empty() {
      return Err(error::Error::NoSavesFound { path: dir });
    }

    slots.sort_by_key(|s| s.kind.sort_order());

    Ok(Self { dir, slots })
  }

  /// Returns a human-readable validation summary of discovered saves.
  #[must_use]
  pub fn summary_reason(&self) -> String {
    let count = self.slots.len();
    let names: Vec<&str> =
      self.slots.iter().map(|s| s.filename.as_str()).collect();
    format!(
      "Valid save set ({} file{} found: {})",
      count,
      if count == 1 { "" } else { "s" },
      names.join(", ")
    )
  }

  /// Returns the base directory path of the save set.
  #[must_use]
  pub fn dir(&self) -> &path::Path {
    &self.dir
  }

  /// Returns the slice of all discovered save slots.
  #[must_use]
  pub fn slots(&self) -> &[SlotSummary] {
    &self.slots
  }

  /// Finds a slot summary by filename.
  #[must_use]
  pub fn find_slot(&self, filename: &str) -> Option<&SlotSummary> {
    self.slots.iter().find(|s| s.filename == filename)
  }

  /// Loads a campaign or battle save slot by filename, whichever game it is
  /// from.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::SlotNotFound`] if the file does not exist in this
  /// save set, [`error::Error::Io`] on read failure, or any error from
  /// [`SaveFile::from_bytes`].
  pub fn load_slot(&self, filename: &str) -> Result<SaveFile, error::Error> {
    let path = self.slot_path(filename)?;
    let bytes =
      fs::read(&path).map_err(|source| error::Error::Io { path, source })?;
    SaveFile::from_bytes(&bytes)
  }

  /// Loads and parses Awakening's `Global` save file from this save set.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::SlotNotFound`] if `Global` is not in this save set,
  /// [`error::Error::Io`] on read failure, or [`error::Error::Awakening`] if
  /// parsing fails.
  pub fn load_global(
    &self,
  ) -> Result<fedit_awakening::GlobalSave, error::Error> {
    let path = self.slot_path("Global")?;
    let bytes =
      fs::read(&path).map_err(|source| error::Error::Io { path, source })?;
    let global = fedit_awakening::GlobalSave::from_bytes(&bytes)?;
    Ok(global)
  }

  /// Writes a save slot to disk, after backing up the file it replaces.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::SlotNotFound`] if the filename is not in this save
  /// set, or any error from [`write::write_save`].
  pub fn save_slot<S: write::Packable>(
    &self,
    filename: &str,
    slot: &S,
  ) -> Result<(), error::Error> {
    write::write_save(slot, &self.slot_path(filename)?)?;
    Ok(())
  }

  /// Writes Awakening's `Global` save file to disk, after backing up the file it
  /// replaces.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::SlotNotFound`] if `Global` is not in this save set,
  /// or any error from [`write::write_save`].
  pub fn save_global(
    &self,
    global: &fedit_awakening::GlobalSave,
  ) -> Result<(), error::Error> {
    write::write_save(global, &self.slot_path("Global")?)?;
    Ok(())
  }

  /// Returns the path of a slot in this save set.
  fn slot_path(&self, filename: &str) -> Result<path::PathBuf, error::Error> {
    self
      .find_slot(filename)
      .map(|summary| summary.path.clone())
      .ok_or_else(|| error::Error::SlotNotFound {
        dir: self.dir.clone(),
        filename: filename.to_string(),
      })
  }

  /// Reads what a list of slots shows about one of them.
  ///
  /// A file that fedit can't open is listed by its name alone.
  fn read_slot_summary(
    path: &path::Path,
    kind: SlotKind,
    filename: String,
  ) -> Result<SlotSummary, error::Error> {
    let mut summary = SlotSummary {
      kind,
      display_title: filename.clone(),
      filename,
      path: path.to_path_buf(),
      game: None,
      avatar_name: None,
      chapter_title: None,
      play_time: None,
    };
    if kind == SlotKind::Global {
      summary.display_title = "Global Archive".to_string();
      return Ok(summary);
    }
    let bytes = fs::read(path).map_err(|source| error::Error::Io {
      path: path.to_path_buf(),
      source,
    })?;
    let Ok(file) = SaveFile::from_bytes(&bytes) else {
      return Ok(summary);
    };
    let (name, story, time) = match &file {
      SaveFile::Awakening(save) => {
        let preview = save.preview();
        let name = preview.avatar_name();
        (name, chapter_name(preview), save.play_time())
      }
      SaveFile::Fates(save) => {
        let name = save.preview().avatar_name();
        (name, save.chapter().to_string(), save.play_time())
      }
      SaveFile::Echoes(save) => {
        let story = format!("Act {}, {}", save.act(), save.current_army());
        (save.player_name(), story, save.play_time())
      }
      SaveFile::AwakeningGlobal(_) => return Ok(summary),
    };
    let label = match kind {
      SlotKind::Chapter(idx) => format!("Slot {}", idx + 1),
      SlotKind::Map(idx) => format!("Battle Save {}", idx + 1),
      SlotKind::Global | SlotKind::Other => summary.filename.clone(),
    };
    summary.display_title = if name.is_empty() {
      format!("{label}: {story}")
    } else {
      format!("{label}: {name} ({story})")
    };
    summary.game = Some(file.game());
    summary.avatar_name = Some(name);
    summary.chapter_title = Some(story);
    summary.play_time = Some(time);
    Ok(summary)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_open_saveset_fixtures() {
    let fixture_dir = path::Path::new(env!("CARGO_MANIFEST_DIR"))
      .join("../fedit-awakening/tests/fixtures/20200831-225628");
    let set =
      SaveSet::open_dir(&fixture_dir).expect("failed to open fixtures saveset");

    assert_eq!(set.slots().len(), 6);
    assert!(set.summary_reason().contains("6 files found"));

    let global = set.find_slot("Global").expect("missing Global");
    assert_eq!(global.kind, SlotKind::Global);

    let ch0 = set.find_slot("Chapter0").expect("missing Chapter0");
    assert_eq!(ch0.kind, SlotKind::Chapter(0));
    assert_eq!(ch0.game, Some(Game::Awakening));
    assert!(ch0.avatar_name.is_some());
    assert!(ch0.chapter_title.is_some());

    let ch1 = set.find_slot("Chapter1").expect("missing Chapter1");
    assert_eq!(ch1.kind, SlotKind::Chapter(1));

    let map0 = set.find_slot("Map0").expect("missing Map0");
    assert_eq!(map0.kind, SlotKind::Map(0));

    // Verify verified loading works
    let loaded_slot =
      set.load_slot("Chapter0").expect("failed to load Chapter0");
    let save = loaded_slot.into_awakening().expect("an Awakening save");
    assert!(save.units().next().is_some());

    let loaded_global = set.load_global().expect("failed to load Global");
    assert!(loaded_global.payload_len() > 0);
  }

  #[test]
  fn test_open_path_with_individual_file() {
    let file = path::Path::new(env!("CARGO_MANIFEST_DIR"))
      .join("../fedit-awakening/tests/fixtures/20200831-225628/Chapter1");
    let (set, selected_file) =
      SaveSet::open_path(&file).expect("open Chapter1 path");
    assert_eq!(selected_file.as_deref(), Some("Chapter1"));
    assert_eq!(set.slots().len(), 6);
  }

  #[test]
  fn test_open_non_directory_fails() {
    let file = path::Path::new(env!("CARGO_MANIFEST_DIR"))
      .join("../fedit-awakening/tests/fixtures/20200831-225628/Chapter0");
    let res = SaveSet::open_dir(&file);
    assert!(matches!(res, Err(error::Error::NotADirectory { .. })));
  }
}
