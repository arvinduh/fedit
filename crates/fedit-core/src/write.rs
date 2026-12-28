//! Safe replacement of save files on disk.
//!
//! The original is backed up, the new contents are written next to it, read
//! back and verified, and only then swapped in. A failure at any step leaves
//! the original file as it was.

use std::fs;
use std::io;
use std::io::Write;
use std::path;
use std::time;

use fedit_awakening;
use fedit_echoes;
use fedit_fates;

use crate::backup;
use crate::error;
use crate::manifest;

/// A save, of any game, that can be written to a file.
pub trait Packable {
  /// Checks the save and packs it into the contents of a file.
  ///
  /// # Errors
  ///
  /// Fails if the save breaks a rule of its game, or can't be packed.
  fn pack(&self) -> Result<Vec<u8>, error::Error>;

  /// Checks that the contents of a file open as a save of this kind.
  ///
  /// # Errors
  ///
  /// Fails with the reason if they don't.
  fn verify(file: &[u8]) -> Result<(), error::Error>;
}

impl Packable for fedit_awakening::Save {
  fn pack(&self) -> Result<Vec<u8>, error::Error> {
    Ok(self.to_bytes()?)
  }

  fn verify(file: &[u8]) -> Result<(), error::Error> {
    Self::from_bytes(file)?;
    Ok(())
  }
}

impl Packable for fedit_awakening::GlobalSave {
  fn pack(&self) -> Result<Vec<u8>, error::Error> {
    Ok(self.to_bytes()?)
  }

  fn verify(file: &[u8]) -> Result<(), error::Error> {
    Self::from_bytes(file)?;
    Ok(())
  }
}

impl Packable for fedit_fates::Save {
  fn pack(&self) -> Result<Vec<u8>, error::Error> {
    Ok(self.to_bytes()?)
  }

  fn verify(file: &[u8]) -> Result<(), error::Error> {
    Self::from_bytes(file)?;
    Ok(())
  }
}

impl Packable for fedit_echoes::Save {
  fn pack(&self) -> Result<Vec<u8>, error::Error> {
    Ok(self.to_bytes()?)
  }

  fn verify(file: &[u8]) -> Result<(), error::Error> {
    Self::from_bytes(file)?;
    Ok(())
  }
}

/// Writes a save to `target`, replacing any file there.
///
/// Returns the backup of the replaced file, or `None` if there was no file.
///
/// # Errors
///
/// Returns [`error::Error`] if packing, the backup or the write fails, or if
/// the written file doesn't read back.
pub fn write_save<S: Packable>(
  save: &S,
  target: &path::Path,
) -> Result<Option<manifest::Snapshot>, error::Error> {
  replace(target, &save.pack()?, S::verify)
}

/// Backs up `target`, then swaps in `bytes` once they pass `verify` on disk.
fn replace(
  target: &path::Path,
  bytes: &[u8],
  verify: impl Fn(&[u8]) -> Result<(), error::Error>,
) -> Result<Option<manifest::Snapshot>, error::Error> {
  let snapshot = if target.exists() {
    Some(backup::create_backup(target)?)
  } else {
    None
  };
  swap_in(target, bytes, verify)?;
  Ok(snapshot)
}

/// Writes `bytes` to a sibling file, verifies it and renames it to `target`.
fn swap_in(
  target: &path::Path,
  bytes: &[u8],
  verify: impl Fn(&[u8]) -> Result<(), error::Error>,
) -> Result<(), error::Error> {
  // Renaming onto a link would replace the link instead of the save.
  let target = target
    .canonicalize()
    .unwrap_or_else(|_| target.to_path_buf());
  let temporary = temporary_path(&target);
  let result = write_new(&temporary, &target, bytes)
    .and_then(|()| fs::read(&temporary))
    .map_err(|source| error::Error::Io {
      path: temporary.clone(),
      source,
    })
    .and_then(|written| {
      if written != bytes {
        return Err(error::Error::WriteNotVerified {
          path: target.clone(),
        });
      }
      verify(&written)
    })
    .and_then(|()| {
      fs::rename(&temporary, &target).map_err(|source| error::Error::Io {
        path: target.clone(),
        source,
      })
    });
  if result.is_err() {
    let _ = fs::remove_file(&temporary);
  }
  result
}

/// Names a hidden file next to `target` that doesn't exist yet.
fn temporary_path(target: &path::Path) -> path::PathBuf {
  let name = target
    .file_name()
    .and_then(|n| n.to_str())
    .unwrap_or("save");
  let nanos = time::SystemTime::now()
    .duration_since(time::UNIX_EPOCH)
    .unwrap_or_default()
    .as_nanos();
  target.with_file_name(format!(".{name}.tmp.{nanos}"))
}

/// Writes a new file through to disk, with the permissions of `target`.
fn write_new(
  path: &path::Path,
  target: &path::Path,
  bytes: &[u8],
) -> io::Result<()> {
  let mut file = fs::File::create_new(path)?;
  file.write_all(bytes)?;
  if let Ok(metadata) = fs::metadata(target) {
    file.set_permissions(metadata.permissions())?;
  }
  file.sync_all()
}

#[cfg(test)]
mod tests {
  use super::*;

  /// Creates an empty directory for one test.
  fn test_dir(name: &str) -> path::PathBuf {
    let dir = std::env::temp_dir().join(format!("fedit_core_write_{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create test directory");
    dir
  }

  #[test]
  fn test_swap_in_replaces_file() {
    let dir = test_dir("replaces");
    let target = dir.join("Chapter0");
    fs::write(&target, b"old").expect("write original");
    swap_in(&target, b"new", |_| Ok(())).expect("swap in");
    assert_eq!(fs::read(&target).expect("read target"), b"new");
    assert_eq!(fs::read_dir(&dir).expect("list directory").count(), 1);
  }

  #[test]
  fn test_failed_verification_keeps_original() {
    let dir = test_dir("keeps_original");
    let target = dir.join("Chapter0");
    fs::write(&target, b"old").expect("write original");
    let result = swap_in(&target, b"not a save", fedit_awakening::Save::verify);
    assert!(result.is_err(), "bad contents are refused");
    assert_eq!(fs::read(&target).expect("read target"), b"old");
    assert_eq!(
      fs::read_dir(&dir).expect("list directory").count(),
      1,
      "no temporary file is left behind"
    );
  }

  #[cfg(unix)]
  #[test]
  fn test_swap_in_follows_links() {
    let dir = test_dir("follows_links");
    let target = dir.join("Chapter0");
    let link = dir.join("link");
    fs::write(&target, b"old").expect("write original");
    std::os::unix::fs::symlink(&target, &link).expect("create link");
    swap_in(&link, b"new", |_| Ok(())).expect("swap in");
    assert!(link.is_symlink(), "the link stays a link");
    assert_eq!(fs::read(&target).expect("read target"), b"new");
  }
}
