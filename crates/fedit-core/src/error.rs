//! Error types for application-level operations and manifest management.
//!
//! Defines errors encountered during backup, restoration, and file resolution.

use std::io;
use std::path;

use awakening;
use fedit_compress;
use fedit_echoes;
use fedit_fates;
use fedit_save;
use serde_json;
use thiserror;

/// Application core subsystem errors.
#[derive(Debug, thiserror::Error)]
pub enum Error {
  /// File system input/output error.
  #[error("I/O error at {path}: {source}")]
  Io {
    /// Context file path where I/O failed.
    path: path::PathBuf,
    /// Underlying standard I/O error.
    #[source]
    source: io::Error,
  },

  /// JSON serialization or deserialization failure.
  #[error("Manifest format error: {0}")]
  Json(#[from] serde_json::Error),

  /// Fire Emblem save domain or format error.
  #[error(transparent)]
  Awakening(#[from] awakening::Error),

  /// Fire Emblem save campaign error.
  #[error(transparent)]
  AwakeningSave(#[from] awakening::save::Error),

  /// Fates chapter save could not be read or edited.
  #[error(transparent)]
  Fates(#[from] fedit_fates::Error),

  /// Echoes chapter save could not be read or edited.
  #[error(transparent)]
  Echoes(#[from] fedit_echoes::Error),

  /// File could not be unpacked.
  #[error(transparent)]
  Container(#[from] fedit_compress::Error),

  /// Unpacked file has no readable block index.
  #[error(transparent)]
  Layout(#[from] fedit_save::Error),

  /// File doesn't belong to a game that can be recognized.
  #[error("this is not a save from a known game")]
  UnknownGame,

  /// Save belongs to a game that this doesn't work for yet.
  #[error("this doesn't work for {game} saves yet, only for Awakening")]
  OnlyAwakening {
    /// Game the save belongs to.
    game: fedit_save::Game,
  },

  /// File holds data shared by all playthroughs, and no units or items.
  #[error("this is a Global file, not a chapter or battle save")]
  NotSlotSave,

  /// File read back differently from what was written.
  #[error("'{path}' was not changed: the new save did not read back correctly")]
  WriteNotVerified {
    /// Save file that was to be replaced.
    path: path::PathBuf,
  },

  /// Fire Emblem global save error.
  #[error(transparent)]
  AwakeningGlobal(#[from] awakening::global::Error),

  /// Save set directory not found or not a directory.
  #[error("Path '{path}' is not a valid directory")]
  NotADirectory {
    /// Given path.
    path: path::PathBuf,
  },

  /// Path does not exist on disk.
  #[error("Path '{path}' does not exist on disk")]
  PathNotFound {
    /// Non-existent path.
    path: path::PathBuf,
  },

  /// Directory contains no valid Fire Emblem: Awakening save files.
  #[error(
    "No valid Fire Emblem save files found in '{path}'. Expected at least one of Global, Chapter*, or Map*."
  )]
  NoSavesFound {
    /// Scanned directory path.
    path: path::PathBuf,
  },

  /// Requested save slot not found in save set directory.
  #[error("Slot '{filename}' not found in save set at {dir}")]
  SlotNotFound {
    /// Save set directory path.
    dir: path::PathBuf,
    /// Slot filename.
    filename: String,
  },

  /// File has no tracked backup lineage.
  #[error("No backup lineage found for {path}")]
  NoLineageFound {
    /// Save file path lacking history.
    path: path::PathBuf,
  },

  /// Requested snapshot hash does not exist in manifest.
  #[error("Target snapshot {hash} not found in manifest")]
  SnapshotNotFound {
    /// Unrecognized snapshot SHA-256 hash.
    hash: String,
  },
}
