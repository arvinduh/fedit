//! Campaign progress: the `2RSU` block.
//!
//! Owns play time, act, turns, difficulty, money and the player's name. The
//! block goes on with script variables, shops and map state, which aren't read.

use std::fmt;
use std::time;

use fedit_save;
use fedit_save::text;

use crate::army;
use crate::error;

/// Tag of the campaign block.
pub(crate) const TAG: fedit_save::Tag = fedit_save::Tag(*b"2RSU");

/// Layout this module reads.
const LAYOUT: u8 = 0x16;

/// Layout of the settings and of the owner's details.
const SECTION_LAYOUT: u8 = 5;

/// Length of one script variable's record.
const VARIABLE_LEN: usize = 13;

/// Length of the four random number generators' state.
const RANDOM_LEN: usize = 4 * 24;

/// Number of map labels.
const MAP_LABELS: usize = 6;

/// Offset of the difficulty in the progress section.
const DIFFICULTY: usize = 0x05;

/// First act that both armies start together.
const JOINT_ACT: u8 = 6;

/// Difficulty setting.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Difficulty {
  /// Normal.
  Normal,
  /// Hard.
  Hard,
}

impl fmt::Display for Difficulty {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.pad(match self {
      Self::Normal => "Normal",
      Self::Hard => "Hard",
    })
  }
}

impl Difficulty {
  /// Every difficulty, easiest first.
  pub const ALL: [Self; 2] = [Self::Normal, Self::Hard];

  /// Returns the number the save uses.
  pub(crate) const fn number(self) -> u8 {
    match self {
      Self::Normal => 0,
      Self::Hard => 1,
    }
  }

  /// Reads a difficulty.
  const fn parse(value: u8) -> Result<Self, error::Error> {
    match value {
      0 => Ok(Self::Normal),
      1 => Ok(Self::Hard),
      _ => Err(error::Error::UnknownValue {
        field: "difficulty",
        value,
      }),
    }
  }
}

/// Money.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Marks {
  /// Gold marks.
  pub gold: u16,
  /// Silver marks.
  pub silver: u16,
}

impl Marks {
  /// Most money a purse holds.
  pub const MAX: Self = Self {
    gold: 999,
    silver: 9999,
  };

  /// Reads the money in one purse.
  fn parse(
    cursor: &mut fedit_save::Cursor<'_>,
  ) -> Result<Self, fedit_save::Error> {
    let gold = cursor.u16()?;
    let silver = cursor.u16()?;
    Ok(Self { gold, silver })
  }
}

impl fmt::Display for Marks {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{} gold, {} silver", self.gold, self.silver)
  }
}

/// Campaign progress.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Campaign {
  /// Play time in frames.
  frames: u32,
  /// Difficulty setting.
  difficulty: Difficulty,
  /// Army being played.
  army: army::Army,
  /// Act the story is in.
  act: u8,
  /// Turns taken in the whole campaign.
  turns: u16,
  /// Turns taken in this act.
  act_turns: u16,
  /// Month number.
  month: u8,
  /// Valentian year.
  year: u16,
  /// Money both armies share once they have joined.
  joint_marks: Marks,
  /// Money each army had of its own.
  army_marks: [Marks; 2],
  /// Name the player goes by.
  player_name: String,
  /// Message shown to other players.
  greeting: String,
  /// Offset of the difficulty in the block.
  difficulty_offset: usize,
  /// Offset of the shared purse in the block.
  joint_marks_offset: usize,
}

impl Campaign {
  /// Reads the campaign block, which starts after its tag and layout.
  pub(crate) fn parse(
    index: &fedit_save::BlockIndex,
  ) -> Result<Self, error::Error> {
    let damaged = |source| error::Error::Block { tag: TAG, source };
    let mut cursor = index.open(TAG, LAYOUT)?;
    let frames = cursor.u32().map_err(damaged)?;
    cursor.take(12).map_err(damaged)?;
    let variables = cursor.u16().map_err(damaged)?;
    cursor
      .take(usize::from(variables) * VARIABLE_LEN)
      .map_err(damaged)?;

    let difficulty_offset = cursor.offset() + DIFFICULTY;
    let progress: [u8; 0x13] = cursor.array().map_err(damaged)?;
    let difficulty = Difficulty::parse(progress[DIFFICULTY])?;
    let army = army::Army::from_number(progress[0x09]).ok_or(
      error::Error::UnknownValue {
        field: "army",
        value: progress[0x09],
      },
    )?;
    cursor.take(0x10).map_err(damaged)?;
    let settings_layout = cursor.u8().map_err(damaged)?;
    error::expect("settings layout", settings_layout, SECTION_LAYOUT)?;
    cursor.take(0x13).map_err(damaged)?;
    cursor.take(RANDOM_LEN).map_err(damaged)?;
    for _ in 0..MAP_LABELS {
      skip_label(&mut cursor).map_err(damaged)?;
    }
    cursor.take(1).map_err(damaged)?;
    let listed_items = cursor.u8().map_err(damaged)?;
    cursor
      .take(usize::from(listed_items) * 2)
      .map_err(damaged)?;
    let joint_marks_offset = cursor.offset();
    let joint_marks = Marks::parse(&mut cursor).map_err(damaged)?;
    let army_marks = [
      Marks::parse(&mut cursor).map_err(damaged)?,
      Marks::parse(&mut cursor).map_err(damaged)?,
    ];

    // The owner's ID and the time the campaign began, twice, each after a zero.
    cursor.take(1 + 16).map_err(damaged)?;
    let owner_layout = cursor.u8().map_err(damaged)?;
    error::expect("owner layout", owner_layout, SECTION_LAYOUT)?;
    cursor.take(1 + 16).map_err(damaged)?;
    let player_name = text::take_utf16le(&mut cursor).map_err(damaged)?;
    let greeting = text::take_utf16le(&mut cursor).map_err(damaged)?;
    Ok(Self {
      frames,
      difficulty,
      army,
      act: progress[0x0A],
      turns: u16::from_le_bytes([progress[0x0B], progress[0x0C]]),
      act_turns: u16::from_le_bytes([progress[0x0E], progress[0x0F]]),
      month: progress[0x10],
      year: u16::from_le_bytes([progress[0x11], progress[0x12]]),
      joint_marks,
      army_marks,
      player_name,
      greeting,
      difficulty_offset,
      joint_marks_offset,
    })
  }

  /// Writes the values that can be changed back to the campaign block.
  pub(crate) fn store(
    &self,
    index: &mut fedit_save::BlockIndex,
  ) -> Result<(), fedit_save::Error> {
    index.write(TAG, self.difficulty_offset, &[self.difficulty.number()])?;
    let Marks { gold, silver } = self.joint_marks;
    let marks = [gold.to_le_bytes(), silver.to_le_bytes()];
    index.write(TAG, self.joint_marks_offset, marks.as_flattened())
  }

  /// Sets the difficulty.
  pub(crate) const fn set_difficulty(&mut self, difficulty: Difficulty) {
    self.difficulty = difficulty;
  }

  /// Sets the money both armies share.
  pub(crate) const fn set_joint_marks(&mut self, marks: Marks) {
    self.joint_marks = marks;
  }

  /// Returns the play time.
  ///
  /// The game counts frames, at 60 a second.
  #[must_use]
  pub const fn play_time(&self) -> time::Duration {
    time::Duration::from_secs(self.frames as u64 / 60)
  }

  /// Returns the difficulty setting.
  #[must_use]
  pub const fn difficulty(&self) -> Difficulty {
    self.difficulty
  }

  /// Returns the army being played.
  #[must_use]
  pub const fn army(&self) -> army::Army {
    self.army
  }

  /// Returns the act the story is in, where 6 comes after the main story.
  #[must_use]
  pub const fn act(&self) -> u8 {
    self.act
  }

  /// Returns how many turns the whole campaign has taken.
  #[must_use]
  pub const fn turns(&self) -> u16 {
    self.turns
  }

  /// Returns how many turns this act has taken.
  #[must_use]
  pub const fn act_turns(&self) -> u16 {
    self.act_turns
  }

  /// Returns the month as the save numbers it.
  ///
  /// The first month of a year appears to be 0.
  #[must_use]
  pub const fn month(&self) -> u8 {
    self.month
  }

  /// Returns the year of the Valentian calendar, such as 401.
  #[must_use]
  pub const fn year(&self) -> u16 {
    self.year
  }

  /// Returns the money both armies share once they have joined.
  ///
  /// It is nothing until then.
  #[must_use]
  pub const fn joint_marks(&self) -> Marks {
    self.joint_marks
  }

  /// Returns whether both armies are known to share a purse by now.
  ///
  /// They join near the end of act 5. The save doesn't say so, so an act 5 save
  /// only counts once there is money in the purse.
  #[must_use]
  pub fn has_joint_purse(&self) -> bool {
    self.act >= JOINT_ACT || self.joint_marks != Marks::default()
  }

  /// Returns the money each army had of its own before they joined.
  ///
  /// Public saves don't settle which is Alm's and which is Celica's.
  #[must_use]
  pub const fn army_marks(&self) -> [Marks; 2] {
    self.army_marks
  }

  /// Returns the name the player goes by, which can be empty.
  #[must_use]
  pub fn player_name(&self) -> &str {
    &self.player_name
  }

  /// Returns the message shown to other players, which can be empty.
  #[must_use]
  pub fn greeting(&self) -> &str {
    &self.greeting
  }
}

/// Skips text that ends with a zero byte.
fn skip_label(
  cursor: &mut fedit_save::Cursor<'_>,
) -> Result<(), fedit_save::Error> {
  while cursor.u8()? != 0 {}
  Ok(())
}
