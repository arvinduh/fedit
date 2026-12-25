//! Campaign progress: the `RESU` block.
//!
//! Owns play time, route, difficulty, gold and the chapters already cleared.

use std::fmt;
use std::time;

use fedit_save;

use crate::chapter;
use crate::error;

/// Tag of the campaign block.
pub(crate) const TAG: fedit_save::Tag = fedit_save::Tag(*b"RESU");

/// Layout this module reads.
const LAYOUT: u8 = 6;

/// Length of one cleared chapter's record.
const RECORD_LEN: usize = 0x10;

/// Length of the data after the cleared chapters.
const TAIL_LEN: usize = 0x14E;

/// Which version of the story is being played.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Route {
  /// Birthright.
  Birthright,
  /// Conquest.
  Conquest,
  /// Revelation.
  Revelation,
}

impl fmt::Display for Route {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.pad(match self {
      Self::Birthright => "Birthright",
      Self::Conquest => "Conquest",
      Self::Revelation => "Revelation",
    })
  }
}

/// Difficulty setting.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Difficulty {
  /// Normal.
  Normal,
  /// Hard.
  Hard,
  /// Lunatic.
  Lunatic,
}

impl fmt::Display for Difficulty {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.pad(match self {
      Self::Normal => "Normal",
      Self::Hard => "Hard",
      Self::Lunatic => "Lunatic",
    })
  }
}

/// What happens to units that fall in battle.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Mode {
  /// Fallen units are gone for good.
  Classic,
  /// Fallen units return after the chapter.
  Casual,
  /// Fallen units return on the next turn.
  Phoenix,
}

impl fmt::Display for Mode {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.pad(match self {
      Self::Classic => "Classic",
      Self::Casual => "Casual",
      Self::Phoenix => "Phoenix",
    })
  }
}

/// A chapter the player has cleared.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClearedChapter {
  /// Record bytes.
  bytes: [u8; RECORD_LEN],
}

impl ClearedChapter {
  /// Returns which chapter it was.
  #[must_use]
  pub const fn chapter(&self) -> chapter::ChapterId {
    chapter::ChapterId(self.bytes[1])
  }

  /// Returns how many turns it took.
  #[must_use]
  pub const fn turns(&self) -> u8 {
    self.bytes[2]
  }
}

/// Campaign progress.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Campaign {
  /// Play time in frames.
  frames: u32,
  /// Chapter the save is at.
  chapter: chapter::ChapterId,
  /// Cleared chapters, oldest first.
  cleared: Vec<ClearedChapter>,
  /// Which version of the story is being played.
  route: Route,
  /// Difficulty setting.
  difficulty: Difficulty,
  /// What happens to units that fall in battle.
  mode: Mode,
  /// Gold held.
  gold: u32,
}

impl Campaign {
  /// Reads the campaign block, which starts after its tag and layout.
  pub(crate) fn parse(
    index: &fedit_save::BlockIndex,
  ) -> Result<Self, error::Error> {
    let tag = TAG;
    let damaged = |source| error::Error::Block { tag, source };
    let mut cursor = crate::save::open_block(index, TAG, LAYOUT)?;
    let frames = cursor.u32().map_err(damaged)?;
    cursor.take(4).map_err(damaged)?;
    let chapter = chapter::ChapterId(cursor.u8().map_err(damaged)?);
    cursor.take(4).map_err(damaged)?;
    let count = cursor.u8().map_err(damaged)?;
    let cleared = (0..count)
      .map(|_| cursor.array().map(|bytes| ClearedChapter { bytes }))
      .collect::<Result<_, _>>()
      .map_err(damaged)?;
    let tail: [u8; TAIL_LEN] = cursor.array().map_err(damaged)?;
    cursor.finish().map_err(damaged)?;
    let gold = [tail[0xEE], tail[0xEF], tail[0xF0], tail[0xF1]];
    Ok(Self {
      frames,
      chapter,
      cleared,
      route: parse_route(tail[0xEB])?,
      difficulty: parse_difficulty(tail[0xEA])?,
      mode: parse_mode(tail[0xE5]),
      gold: u32::from_le_bytes(gold),
    })
  }

  /// Returns the play time.
  ///
  /// The game counts frames, at 60 a second.
  #[must_use]
  pub const fn play_time(&self) -> time::Duration {
    time::Duration::from_secs(self.frames as u64 / 60)
  }

  /// Returns the chapter the save is at.
  #[must_use]
  pub const fn chapter(&self) -> chapter::ChapterId {
    self.chapter
  }

  /// Returns the chapters already cleared, oldest first.
  #[must_use]
  pub fn cleared(&self) -> &[ClearedChapter] {
    &self.cleared
  }

  /// Returns which version of the story is being played.
  #[must_use]
  pub const fn route(&self) -> Route {
    self.route
  }

  /// Returns the difficulty setting.
  #[must_use]
  pub const fn difficulty(&self) -> Difficulty {
    self.difficulty
  }

  /// Returns what happens to units that fall in battle.
  #[must_use]
  pub const fn mode(&self) -> Mode {
    self.mode
  }

  /// Returns the gold held.
  #[must_use]
  pub const fn gold(&self) -> u32 {
    self.gold
  }
}

/// Reads a route.
const fn parse_route(value: u8) -> Result<Route, error::Error> {
  match value {
    0 => Ok(Route::Birthright),
    1 => Ok(Route::Conquest),
    2 => Ok(Route::Revelation),
    _ => Err(error::Error::UnknownValue {
      field: "route",
      value,
    }),
  }
}

/// Reads a difficulty.
const fn parse_difficulty(value: u8) -> Result<Difficulty, error::Error> {
  match value {
    0 => Ok(Difficulty::Normal),
    1 => Ok(Difficulty::Hard),
    2 => Ok(Difficulty::Lunatic),
    _ => Err(error::Error::UnknownValue {
      field: "difficulty",
      value,
    }),
  }
}

/// Reads the mode from its flags. The other flags in the byte change during
/// play, so they say nothing about the mode.
const fn parse_mode(flags: u8) -> Mode {
  if flags & 0x08 != 0 {
    Mode::Phoenix
  } else if flags & 0x04 != 0 {
    Mode::Casual
  } else {
    Mode::Classic
  }
}
