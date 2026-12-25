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

/// Offset of the flags that hold the mode, after the cleared chapters.
const FLAGS: usize = 0xE5;

/// Offset of the difficulty, after the cleared chapters.
const DIFFICULTY: usize = 0xEA;

/// Offset of the route, after the cleared chapters.
const ROUTE: usize = 0xEB;

/// Offset of the gold, after the cleared chapters.
const GOLD: usize = 0xEE;

/// Most gold the game lets the player hold.
pub const MAX_GOLD: u32 = 999_999;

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

impl Difficulty {
  /// Every difficulty, easiest first.
  pub const ALL: [Self; 3] = [Self::Normal, Self::Hard, Self::Lunatic];

  /// Reads a difficulty.
  const fn parse(value: u8) -> Result<Self, error::Error> {
    match value {
      0 => Ok(Self::Normal),
      1 => Ok(Self::Hard),
      2 => Ok(Self::Lunatic),
      _ => Err(error::Error::UnknownValue {
        field: "difficulty",
        value,
      }),
    }
  }

  /// Returns the number the save uses.
  pub(crate) const fn number(self) -> u8 {
    match self {
      Self::Normal => 0,
      Self::Hard => 1,
      Self::Lunatic => 2,
    }
  }
}

impl Mode {
  /// Every mode, hardest first.
  pub const ALL: [Self; 3] = [Self::Classic, Self::Casual, Self::Phoenix];

  /// Flags that hold the mode. The others in the byte change during play, so
  /// they say nothing about it.
  const FLAGS: u8 = 0x0C;

  /// Reads the mode from its flags.
  const fn from_flags(flags: u8) -> Self {
    if flags & 0x08 != 0 {
      Self::Phoenix
    } else if flags & 0x04 != 0 {
      Self::Casual
    } else {
      Self::Classic
    }
  }

  /// Returns the flags that hold the mode.
  pub(crate) const fn flags(self) -> u8 {
    match self {
      Self::Classic => 0,
      Self::Casual => 0x04,
      Self::Phoenix => 0x0C,
    }
  }
}

impl Route {
  /// Reads a route.
  const fn parse(value: u8) -> Result<Self, error::Error> {
    match value {
      0 => Ok(Self::Birthright),
      1 => Ok(Self::Conquest),
      2 => Ok(Self::Revelation),
      _ => Err(error::Error::UnknownValue {
        field: "route",
        value,
      }),
    }
  }

  /// Returns the number the save uses.
  pub(crate) const fn number(self) -> u8 {
    match self {
      Self::Birthright => 0,
      Self::Conquest => 1,
      Self::Revelation => 2,
    }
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
  /// Offset in the block of the data after the cleared chapters.
  tail_offset: usize,
  /// Data after the cleared chapters, with the values above in it.
  tail: [u8; TAIL_LEN],
}

impl Campaign {
  /// Reads the campaign block, which starts after its tag and layout.
  pub(crate) fn parse(
    index: &fedit_save::BlockIndex,
  ) -> Result<Self, error::Error> {
    let tag = TAG;
    let damaged = |source| error::Error::Block { tag, source };
    let mut cursor = index.open(TAG, LAYOUT)?;
    let frames = cursor.u32().map_err(damaged)?;
    cursor.take(4).map_err(damaged)?;
    let chapter = chapter::ChapterId(cursor.u8().map_err(damaged)?);
    cursor.take(4).map_err(damaged)?;
    let count = cursor.u8().map_err(damaged)?;
    let cleared = (0..count)
      .map(|_| cursor.array().map(|bytes| ClearedChapter { bytes }))
      .collect::<Result<_, _>>()
      .map_err(damaged)?;
    let tail_offset = cursor.offset();
    let tail: [u8; TAIL_LEN] = cursor.array().map_err(damaged)?;
    cursor.finish().map_err(damaged)?;
    let gold = std::array::from_fn(|byte| tail[GOLD + byte]);
    Ok(Self {
      frames,
      chapter,
      cleared,
      route: Route::parse(tail[ROUTE])?,
      difficulty: Difficulty::parse(tail[DIFFICULTY])?,
      mode: Mode::from_flags(tail[FLAGS]),
      gold: u32::from_le_bytes(gold),
      tail_offset,
      tail,
    })
  }

  /// Writes the values that can be changed back to the campaign block.
  pub(crate) fn store(
    &self,
    index: &mut fedit_save::BlockIndex,
  ) -> Result<(), fedit_save::Error> {
    index.write(TAG, self.tail_offset, &self.tail)
  }

  /// Sets the gold held.
  pub(crate) fn set_gold(&mut self, gold: u32) {
    self.gold = gold;
    self.tail[GOLD..GOLD + 4].copy_from_slice(&gold.to_le_bytes());
  }

  /// Sets the difficulty.
  pub(crate) const fn set_difficulty(&mut self, difficulty: Difficulty) {
    self.difficulty = difficulty;
    self.tail[DIFFICULTY] = difficulty.number();
  }

  /// Sets what happens to units that fall in battle.
  pub(crate) const fn set_mode(&mut self, mode: Mode) {
    self.mode = mode;
    self.tail[FLAGS] = self.tail[FLAGS] & !Mode::FLAGS | mode.flags();
  }

  /// Returns the play time in frames.
  pub(crate) const fn frames(&self) -> u32 {
    self.frames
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
