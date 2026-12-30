//! Campaign progress: the `RESU` block.
//!
//! Owns play time, route, difficulty, gold and the chapters already cleared.

use std::fmt;

use fedit_save;

use crate::chapter;
use crate::error;
use crate::save::Save;

/// Tag of the campaign block.
pub(crate) const TAG: fedit_save::Tag = fedit_save::Tag(*b"RESU");

/// Layout this module reads.
const LAYOUT: u8 = 6;

/// Length of one cleared chapter's record.
const RECORD_LEN: usize = 0x10;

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
///
/// Holds every byte of the block once: values with a known meaning under their
/// names, and the bytes between them as they are.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Campaign {
  /// Play time in frames.
  frames: u32,
  /// Bytes after the play time.
  after_frames: [u8; 4],
  /// Chapter the save is at.
  chapter: chapter::ChapterId,
  /// Bytes after the chapter.
  after_chapter: [u8; 4],
  /// Cleared chapters, oldest first.
  cleared: Vec<ClearedChapter>,
  /// Bytes after the cleared chapters.
  after_cleared: [u8; 0xE5],
  /// Flags, some of which hold the mode.
  flags: u8,
  /// Bytes after the flags.
  after_flags: [u8; 4],
  /// Difficulty setting.
  difficulty: Difficulty,
  /// Which version of the story is being played.
  route: Route,
  /// Bytes after the route.
  after_route: [u8; 2],
  /// Gold held.
  gold: u32,
  /// Bytes after the gold.
  after_gold: [u8; 0x5C],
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
    let after_frames = cursor.array().map_err(damaged)?;
    let chapter = chapter::ChapterId(cursor.u8().map_err(damaged)?);
    let after_chapter = cursor.array().map_err(damaged)?;
    let count = cursor.u8().map_err(damaged)?;
    let cleared = (0..count)
      .map(|_| cursor.array().map(|bytes| ClearedChapter { bytes }))
      .collect::<Result<_, _>>()
      .map_err(damaged)?;
    let campaign = Self {
      frames,
      after_frames,
      chapter,
      after_chapter,
      cleared,
      after_cleared: cursor.array().map_err(damaged)?,
      flags: cursor.u8().map_err(damaged)?,
      after_flags: cursor.array().map_err(damaged)?,
      difficulty: Difficulty::parse(cursor.u8().map_err(damaged)?)?,
      route: Route::parse(cursor.u8().map_err(damaged)?)?,
      after_route: cursor.array().map_err(damaged)?,
      gold: cursor.u32().map_err(damaged)?,
      after_gold: cursor.array().map_err(damaged)?,
    };
    cursor.finish().map_err(damaged)?;
    Ok(campaign)
  }

  /// Writes the campaign block.
  pub(crate) fn write(&self) -> Vec<u8> {
    let mut bytes = TAG.with_layout(LAYOUT);
    bytes.extend(self.frames.to_le_bytes());
    bytes.extend(self.after_frames);
    bytes.push(self.chapter.0);
    bytes.extend(self.after_chapter);
    // No chapter can be added, so the count still fits in the byte it came
    // from.
    let [cleared, ..] = self.cleared.len().to_le_bytes();
    bytes.push(cleared);
    bytes.extend(self.cleared.iter().flat_map(|chapter| chapter.bytes));
    bytes.extend(self.after_cleared);
    bytes.push(self.flags);
    bytes.extend(self.after_flags);
    bytes.extend([self.difficulty.number(), self.route.number()]);
    bytes.extend(self.after_route);
    bytes.extend(self.gold.to_le_bytes());
    bytes.extend(self.after_gold);
    bytes
  }

  /// Sets the play time.
  pub(crate) const fn set_play_time(&mut self, time: fedit_save::PlayTime) {
    self.frames = time.frames();
  }

  /// Sets the gold held.
  pub(crate) const fn set_gold(&mut self, gold: u32) {
    self.gold = gold;
  }

  /// Sets the difficulty.
  pub(crate) const fn set_difficulty(&mut self, difficulty: Difficulty) {
    self.difficulty = difficulty;
  }

  /// Sets what happens to units that fall in battle.
  pub(crate) const fn set_mode(&mut self, mode: Mode) {
    self.flags = self.flags & !Mode::FLAGS | mode.flags();
  }
}

impl Save {
  /// Returns how long the playthrough has taken.
  #[must_use]
  pub const fn play_time(&self) -> fedit_save::PlayTime {
    fedit_save::PlayTime::from_frames(self.campaign.frames)
  }

  /// Returns the chapter the save is at.
  #[must_use]
  pub const fn chapter(&self) -> chapter::ChapterId {
    self.campaign.chapter
  }

  /// Returns the chapters already cleared, oldest first.
  #[must_use]
  pub fn cleared_chapters(&self) -> &[ClearedChapter] {
    &self.campaign.cleared
  }

  /// Returns which version of the story is being played.
  #[must_use]
  pub const fn route(&self) -> Route {
    self.campaign.route
  }

  /// Returns the difficulty setting.
  #[must_use]
  pub const fn difficulty(&self) -> Difficulty {
    self.campaign.difficulty
  }

  /// Returns what happens to units that fall in battle.
  #[must_use]
  pub const fn mode(&self) -> Mode {
    Mode::from_flags(self.campaign.flags)
  }

  /// Returns the gold held.
  #[must_use]
  pub const fn gold(&self) -> u32 {
    self.campaign.gold
  }
}
