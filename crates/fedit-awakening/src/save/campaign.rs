//! Campaign progress: the `RESU` block.
//!
//! Owns play time, difficulty, mode, gold and renown.

use std::fmt;

use fedit_save;

use crate::save::Error;
use crate::save::PlayTime;
use crate::save::Save;

/// Tag of the campaign block.
pub(crate) const TAG: fedit_save::Tag = fedit_save::Tag(*b"RESU");

/// Length of what comes after the battle records.
///
/// Japanese saves have one more byte in front of the records, so this part has
/// to be found from the end.
const SETTINGS_LEN: usize = 0xD8;

/// Flag that turns Lunatic into Lunatic+.
const LUNATIC_PLUS: u8 = 0x01;

/// Most gold the game lets the player hold.
pub const MAX_GOLD: u32 = 999_999;

/// Most renown the game counts.
pub const MAX_RENOWN: u32 = 999_999;

/// Difficulty setting.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Difficulty {
  /// Normal.
  Normal,
  /// Hard.
  Hard,
  /// Lunatic.
  Lunatic,
  /// Lunatic+.
  LunaticPlus,
}

impl fmt::Display for Difficulty {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.pad(match self {
      Self::Normal => "Normal",
      Self::Hard => "Hard",
      Self::Lunatic => "Lunatic",
      Self::LunaticPlus => "Lunatic+",
    })
  }
}

impl Difficulty {
  /// Every difficulty, easiest first.
  pub const ALL: [Self; 4] =
    [Self::Normal, Self::Hard, Self::Lunatic, Self::LunaticPlus];

  /// Reads a difficulty from its number and the flag that marks Lunatic+.
  pub(crate) const fn parse(number: u8, is_plus: bool) -> Option<Self> {
    match (number, is_plus) {
      (0, _) => Some(Self::Normal),
      (1, _) => Some(Self::Hard),
      (2, false) => Some(Self::Lunatic),
      (2, true) => Some(Self::LunaticPlus),
      _ => None,
    }
  }

  /// Returns the number and the Lunatic+ flag that the save uses.
  pub(crate) const fn stored(self) -> (u8, bool) {
    match self {
      Self::Normal => (0, false),
      Self::Hard => (1, false),
      Self::Lunatic => (2, false),
      Self::LunaticPlus => (2, true),
    }
  }
}

/// What happens to units that fall in battle.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Mode {
  /// Fallen units are gone for good.
  Classic,
  /// Fallen units return after the chapter.
  Casual,
}

impl fmt::Display for Mode {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.pad(match self {
      Self::Classic => "Classic",
      Self::Casual => "Casual",
    })
  }
}

impl Mode {
  /// Every mode, hardest first.
  pub const ALL: [Self; 2] = [Self::Classic, Self::Casual];

  /// Flag that is set in Casual mode. The others in the byte have nothing to do
  /// with the mode.
  const CASUAL: u8 = 0x04;

  /// Reads the mode from the campaign flags.
  pub(crate) const fn from_flags(flags: u8) -> Self {
    if flags & Self::CASUAL == 0 {
      Self::Classic
    } else {
      Self::Casual
    }
  }

  /// Returns the campaign flags with this mode set.
  pub(crate) const fn write_to(self, flags: u8) -> u8 {
    match self {
      Self::Classic => flags & !Self::CASUAL,
      Self::Casual => flags | Self::CASUAL,
    }
  }
}

/// The campaign block.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Campaign {
  /// The tag and layout.
  start: [u8; 5],
  /// Play time in frames.
  frames: u32,
  /// Bytes after the play time.
  after_frames: [u8; 6],
  /// Story chapter as the save counts them.
  chapter: u8,
  /// Records of the battles won, and the bytes around them.
  battles: Vec<u8>,
  /// Bytes in front of the flags.
  before_flags: [u8; 0x63],
  /// Flags, one of which holds the mode.
  flags: u8,
  /// More flags, without the one for Lunatic+ if that is the difficulty.
  more_flags: u8,
  /// Bytes after the flags.
  after_flags: [u8; 3],
  /// Difficulty setting.
  difficulty: Difficulty,
  /// Gold held.
  gold: u32,
  /// Renown.
  renown: u32,
  /// Bytes after the renown.
  after_renown: [u8; 0x67],
}

impl Campaign {
  /// Reads the campaign block.
  pub(crate) fn parse(index: &fedit_save::BlockIndex) -> Result<Self, Error> {
    let bytes = index.require(TAG)?.bytes();
    let mut cursor = fedit_save::Cursor::new(bytes);
    let start = cursor.array()?;
    let frames = cursor.u32()?;
    let after_frames = cursor.array()?;
    let chapter = cursor.u8()?;
    let left = bytes.len() - cursor.offset();
    let battles = cursor.take(left.saturating_sub(SETTINGS_LEN))?.to_vec();
    let before_flags = cursor.array()?;
    let flags = cursor.u8()?;
    let more_flags = cursor.u8()?;
    let after_flags = cursor.array()?;
    let value = cursor.u8()?;
    let difficulty = Difficulty::parse(value, more_flags & LUNATIC_PLUS != 0);
    let field = "difficulty";
    let difficulty = difficulty.ok_or(Error::UnknownValue { field, value })?;
    let campaign = Self {
      start,
      frames,
      after_frames,
      chapter,
      battles,
      before_flags,
      flags,
      more_flags: match difficulty {
        Difficulty::LunaticPlus => more_flags & !LUNATIC_PLUS,
        _ => more_flags,
      },
      after_flags,
      difficulty,
      gold: cursor.u32()?,
      renown: cursor.u32()?,
      after_renown: cursor.array()?,
    };
    cursor.finish()?;
    Ok(campaign)
  }

  /// Writes the campaign block.
  pub(crate) fn write(&self) -> Vec<u8> {
    let (difficulty, is_plus) = self.difficulty.stored();
    let mut bytes = self.start.to_vec();
    bytes.extend(self.frames.to_le_bytes());
    bytes.extend(self.after_frames);
    bytes.push(self.chapter);
    bytes.extend(&self.battles);
    bytes.extend(self.before_flags);
    bytes.push(self.flags);
    bytes.push(self.more_flags | if is_plus { LUNATIC_PLUS } else { 0 });
    bytes.extend(self.after_flags);
    bytes.push(difficulty);
    bytes.extend(self.gold.to_le_bytes());
    bytes.extend(self.renown.to_le_bytes());
    bytes.extend(self.after_renown);
    bytes
  }

  /// Returns the story chapter as the save counts them.
  pub(crate) const fn chapter(&self) -> u8 {
    self.chapter
  }

  /// Sets the story chapter as the save counts them.
  pub(crate) const fn set_chapter(&mut self, chapter: u8) {
    self.chapter = chapter;
  }

  /// Returns what happens to units that fall in battle.
  pub(crate) const fn mode(&self) -> Mode {
    Mode::from_flags(self.flags)
  }

  /// Sets the total play time.
  pub(crate) const fn set_play_time(&mut self, time: PlayTime) {
    self.frames = time.frames();
  }

  /// Sets the gold held.
  pub(crate) const fn set_gold(&mut self, gold: u32) {
    self.gold = gold;
  }

  /// Sets the renown.
  pub(crate) const fn set_renown(&mut self, renown: u32) {
    self.renown = renown;
  }

  /// Sets the difficulty.
  pub(crate) const fn set_difficulty(&mut self, difficulty: Difficulty) {
    self.more_flags &= !LUNATIC_PLUS;
    self.difficulty = difficulty;
  }

  /// Sets what happens to units that fall in battle.
  pub(crate) const fn set_mode(&mut self, mode: Mode) {
    self.flags = mode.write_to(self.flags);
  }
}

impl Save {
  /// Returns how long the playthrough has taken.
  #[must_use]
  pub const fn play_time(&self) -> PlayTime {
    PlayTime::from_frames(self.campaign.frames)
  }

  /// Returns the difficulty setting.
  #[must_use]
  pub const fn difficulty(&self) -> Difficulty {
    self.campaign.difficulty
  }

  /// Returns what happens to units that fall in battle.
  #[must_use]
  pub const fn mode(&self) -> Mode {
    self.campaign.mode()
  }

  /// Returns the gold held.
  #[must_use]
  pub const fn gold(&self) -> u32 {
    self.campaign.gold
  }

  /// Returns the renown.
  #[must_use]
  pub const fn renown(&self) -> u32 {
    self.campaign.renown
  }
}
