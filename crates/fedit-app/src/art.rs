//! Pictures that the person has put in fedit's folder.
//!
//! fedit comes with none of the game's art. It looks for pictures named after
//! what they show, such as `portraits/chrom.png` or `sprites/lord_chrom.gif`,
//! and a screen draws a stand-in for those it doesn't find. The other games have
//! a folder of their own for the same kinds, such as `fates/portraits`.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::io::Read;
use std::path;

use fedit_core::paths;

/// Kinds of picture, which are also the names of their folders.
pub const KINDS: [&str; 5] =
  ["portraits", "faces", "sprites", "items", "skills"];

/// Folders of the games, where Awakening's pictures aren't in one.
const GAMES: [&str; 3] = ["", "fates/", "echoes/"];

/// Bytes at the start of a picture that tell its format and size.
const HEADER_LEN: usize = 24;

/// The pictures that were found.
#[derive(Clone, Debug, Default, serde::Serialize)]
#[serde(transparent)]
pub struct Art {
  /// Pictures by game and kind, then by name without the ending.
  kinds: BTreeMap<String, BTreeMap<String, Picture>>,
}

/// A picture.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Picture {
  /// Where it is.
  #[serde(skip)]
  path: path::PathBuf,
  /// Width in pixels.
  width: u32,
  /// Height in pixels.
  height: u32,
}

impl Art {
  /// Looks for pictures in fedit's folder, and in an `assets` folder next to
  /// where it was started, which comes first.
  #[must_use]
  pub fn find() -> Self {
    let folders = [folder(), path::PathBuf::from("assets")];
    Self::find_in(&folders)
  }

  /// Looks for pictures in some folders. Those in later folders come first.
  fn find_in(folders: &[path::PathBuf]) -> Self {
    let mut art = Self::default();
    for folder in folders {
      for kind in kinds() {
        let found = pictures_in(&folder.join(&kind));
        art.kinds.entry(kind).or_default().extend(found);
      }
    }
    art
  }

  /// Returns whether there are no pictures at all.
  #[must_use]
  pub fn is_empty(&self) -> bool {
    self.kinds.values().all(BTreeMap::is_empty)
  }

  /// Reads a picture, and names its format.
  ///
  /// `kind` starts with the game's folder if it has one. Only pictures that were
  /// found can be read, whatever `name` says.
  #[must_use]
  pub fn read(
    &self,
    kind: &str,
    name: &str,
  ) -> Option<(Vec<u8>, &'static str)> {
    let picture = self.kinds.get(kind)?.get(name)?;
    let bytes = fs::read(&picture.path).ok()?;
    let format = if bytes.starts_with(b"GIF") {
      "image/gif"
    } else {
      "image/png"
    };
    Some((bytes, format))
  }

  /// Copies the pictures in a folder to fedit's own, and returns how many.
  ///
  /// # Errors
  ///
  /// Fails if a picture can't be copied.
  pub fn add(from: &path::Path) -> io::Result<usize> {
    Self::add_to(from, &folder())
  }

  /// Copies the pictures in a folder to another one.
  fn add_to(from: &path::Path, to: &path::Path) -> io::Result<usize> {
    let mut count = 0;
    for kind in kinds() {
      let found = pictures_in(&from.join(&kind));
      if found.is_empty() {
        continue;
      }
      let to = to.join(kind);
      fs::create_dir_all(&to)?;
      for (_, picture) in found {
        let Some(name) = picture.path.file_name() else {
          continue;
        };
        fs::copy(&picture.path, to.join(name))?;
        count += 1;
      }
    }
    Ok(count)
  }
}

/// Returns the folder that fedit keeps pictures in.
#[must_use]
pub fn folder() -> path::PathBuf {
  paths::data_dir().join("assets")
}

/// Lists the folders of every kind of picture in every game.
fn kinds() -> impl Iterator<Item = String> {
  let of = |game| KINDS.iter().map(move |kind| format!("{game}{kind}"));
  GAMES.into_iter().flat_map(of)
}

/// Lists the pictures in a folder by name. There are none if it can't be read.
fn pictures_in(folder: &path::Path) -> BTreeMap<String, Picture> {
  let entries = fs::read_dir(folder).into_iter().flatten().flatten();
  entries
    .filter_map(|entry| {
      let path = entry.path();
      let name = path.file_stem()?.to_str()?.to_lowercase();
      let (width, height) = size_of(&path)?;
      let picture = Picture {
        path,
        width,
        height,
      };
      Some((name, picture))
    })
    .collect()
}

/// Reads the size of a PNG or GIF picture, or `None` if it is neither.
fn size_of(path: &path::Path) -> Option<(u32, u32)> {
  let mut header = [0; HEADER_LEN];
  fs::File::open(path).ok()?.read_exact(&mut header).ok()?;
  let (width, height) = if header.starts_with(b"\x89PNG\r\n\x1a\n") {
    let number = |at: usize| {
      let bytes = header.get(at..at + 4)?.try_into().ok()?;
      Some(u32::from_be_bytes(bytes))
    };
    (number(16)?, number(20)?)
  } else if header.starts_with(b"GIF8") {
    let number =
      |at| u32::from(u16::from_le_bytes([header[at], header[at + 1]]));
    (number(6), number(8))
  } else {
    return None;
  };
  (width > 0 && height > 0).then_some((width, height))
}

#[cfg(test)]
mod tests {
  use super::*;

  /// Creates an empty folder for one test.
  fn folder_for(test: &str) -> path::PathBuf {
    let folder = std::env::temp_dir().join(format!("fedit_app_art_{test}"));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("create folder");
    folder
  }

  /// Creates the start of a GIF, which is all that is looked at.
  fn gif(width: u8, height: u8) -> Vec<u8> {
    let mut bytes = b"GIF89a".to_vec();
    bytes.extend([width, 0, height, 0]);
    bytes.resize(HEADER_LEN, 0);
    bytes
  }

  #[test]
  fn finds_pictures_by_name() {
    let folder = folder_for("finds");
    fs::create_dir(folder.join("sprites")).expect("create folder");
    fs::write(folder.join("sprites/lord_chrom.gif"), gif(44, 40))
      .expect("write");
    fs::write(
      folder.join("sprites/notes.txt"),
      b"not a picture at all......",
    )
    .expect("write");
    let art = Art::find_in(std::slice::from_ref(&folder));
    let sprites = &art.kinds["sprites"];
    assert_eq!(sprites.len(), 1, "other files are left out");
    let picture = &sprites["lord_chrom"];
    assert_eq!((picture.width, picture.height), (44, 40));
    let (_, format) = art.read("sprites", "lord_chrom").expect("read");
    assert_eq!(format, "image/gif");
    assert!(art.read("sprites", "../sprites/lord_chrom").is_none());
  }

  #[test]
  fn adds_pictures_from_another_folder() {
    let (from, to) = (folder_for("adds_from"), folder_for("adds_to"));
    fs::create_dir(from.join("items")).expect("create folder");
    fs::write(from.join("items/iron_sword.gif"), gif(16, 16)).expect("write");
    fs::create_dir_all(from.join("fates/items")).expect("create folder");
    fs::write(from.join("fates/items/iron_sword.gif"), gif(20, 20))
      .expect("write");
    assert_eq!(Art::add_to(&from, &to).expect("add"), 2);
    let art = Art::find_in(&[to]);
    let width = |kind: &str| art.kinds[kind]["iron_sword"].width;
    assert_eq!((width("items"), width("fates/items")), (16, 20));
  }
}
