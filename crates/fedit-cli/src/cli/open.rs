//! Shared first step of every command that reads a save.

use std::fs;
use std::io;
use std::path;

use fedit_core;

use crate::cli::error;

/// Opens a save file, whichever game it is from.
///
/// # Errors
///
/// Fails if the path is a directory, or if the file can't be read.
pub fn open(file: &path::Path) -> Result<fedit_core::SaveFile, error::Error> {
  if file.is_dir() {
    return Err(
      io::Error::new(
        io::ErrorKind::InvalidInput,
        "directories not supported; pass a single save file",
      )
      .into(),
    );
  }
  Ok(fedit_core::SaveFile::from_bytes(&fs::read(file)?)?)
}
