//! Campaign progress: the `2RSU` block.
//!
//! Owns play time, act, turns, difficulty, money and the player's name. The
//! block goes on with script variables, shops and map state, which are kept as
//! they are.

use std::fmt;

use fedit_save;
use fedit_save::text;

use crate::army;
use crate::error;
use crate::save::Save;

/// Tag of the campaign block.
pub(crate) const TAG: fedit_save::Tag = fedit_save::Tag(*b"2RSU");

/// Layout this module reads.
const LAYOUT: u8 = 0x16;

/// Layout of the settings and of the owner's details.
const SECTION_LAYOUT: u8 = 5;

/// Length of one script variable's record.
const VARIABLE_LEN: usize = 13;

/// Length of one listed item's record.
const LISTED_ITEM_LEN: usize = 2;

/// Length of the four random number generators' state.
const RANDOM_LEN: usize = 4 * 24;

/// Number of map labels.
const MAP_LABELS: usize = 6;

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

/// What happens to units that fall in battle.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Mode {
  /// Fallen units are gone, unless a shrine revives them.
  Classic,
  /// Fallen units return after the battle.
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

  /// Flag that is on in Casual mode.
  ///
  /// Units count how often they fell. In public saves, that is never for those
  /// without this flag. With it, it is for everyone but Alm and Celica, whose
  /// fall ends the game.
  const CASUAL: u8 = 0x80;

  /// Reads the mode from a byte of flags.
  const fn from_flags(flags: u8) -> Self {
    if flags & Self::CASUAL == 0 {
      Self::Classic
    } else {
      Self::Casual
    }
  }

  /// Changes the mode in a byte of flags, and leaves the others alone.
  pub(crate) const fn put_in_flags(self, flags: u8) -> u8 {
    match self {
      Self::Classic => flags & !Self::CASUAL,
      Self::Casual => flags | Self::CASUAL,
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

  /// Writes the money in one purse.
  fn write(self, bytes: &mut Vec<u8>) {
    bytes.extend(self.gold.to_le_bytes());
    bytes.extend(self.silver.to_le_bytes());
  }
}

impl fmt::Display for Marks {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{} gold, {} silver", self.gold, self.silver)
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
  after_frames: [u8; 12],
  /// Script variables.
  variables: Vec<[u8; VARIABLE_LEN]>,
  /// Flags, one of which is the mode.
  flags: u8,
  /// Bytes after the flags.
  after_flags: [u8; 4],
  /// Difficulty setting.
  difficulty: Difficulty,
  /// Bytes after the difficulty.
  after_difficulty: [u8; 3],
  /// Army being played.
  army: army::Army,
  /// Act the story is in.
  act: u8,
  /// Turns taken in the whole campaign.
  turns: u16,
  /// Byte between the two numbers of turns.
  between_turns: u8,
  /// Turns taken in this act.
  act_turns: u16,
  /// Month number.
  month: u8,
  /// Valentian year.
  year: u16,
  /// Bytes after the year.
  after_year: [u8; 0x10],
  /// The player's settings.
  settings: [u8; 0x13],
  /// State of the random number generators.
  random: [u8; RANDOM_LEN],
  /// Labels of maps, without the zero that ends each.
  labels: [Vec<u8>; MAP_LABELS],
  /// Byte after the labels.
  after_labels: u8,
  /// Items in a list whose purpose isn't known.
  listed_items: Vec<[u8; LISTED_ITEM_LEN]>,
  /// Money both armies share once they have joined.
  joint_marks: Marks,
  /// Money each army had of its own.
  army_marks: [Marks; 2],
  /// The owner's ID and the time the campaign began, after a zero.
  owner: [u8; 1 + 16],
  /// The same once more.
  owner_again: [u8; 1 + 16],
  /// Name the player goes by.
  player_name: text::Text,
  /// Message shown to other players.
  greeting: text::Text,
  /// Everything after the greeting.
  after_greeting: Vec<u8>,
}

impl Campaign {
  /// Reads the campaign block, which starts after its tag and layout.
  pub(crate) fn parse(
    index: &fedit_save::BlockIndex,
  ) -> Result<Self, error::Error> {
    let damaged = |source| error::Error::Block { tag: TAG, source };
    let mut cursor = index.open(TAG, LAYOUT)?;
    let frames = cursor.u32().map_err(damaged)?;
    let after_frames = cursor.array().map_err(damaged)?;
    let variables = cursor.u16().map_err(damaged)?;
    let variables = (0..variables)
      .map(|_| cursor.array())
      .collect::<Result<_, _>>()
      .map_err(damaged)?;
    let flags = cursor.u8().map_err(damaged)?;
    let after_flags = cursor.array().map_err(damaged)?;
    let difficulty = Difficulty::parse(cursor.u8().map_err(damaged)?)?;
    let after_difficulty = cursor.array().map_err(damaged)?;
    let army = cursor.u8().map_err(damaged)?;
    let unknown_army = error::Error::UnknownValue {
      field: "army",
      value: army,
    };
    let army = army::Army::from_number(army).ok_or(unknown_army)?;
    let act = cursor.u8().map_err(damaged)?;
    let turns = cursor.u16().map_err(damaged)?;
    let between_turns = cursor.u8().map_err(damaged)?;
    let act_turns = cursor.u16().map_err(damaged)?;
    let month = cursor.u8().map_err(damaged)?;
    let year = cursor.u16().map_err(damaged)?;
    let after_year = cursor.array().map_err(damaged)?;
    let settings_layout = cursor.u8().map_err(damaged)?;
    error::expect("settings layout", settings_layout, SECTION_LAYOUT)?;
    let settings = cursor.array().map_err(damaged)?;
    let random = cursor.array().map_err(damaged)?;
    let mut labels = [const { Vec::new() }; MAP_LABELS];
    for label in &mut labels {
      *label = parse_label(&mut cursor).map_err(damaged)?;
    }
    let after_labels = cursor.u8().map_err(damaged)?;
    let listed_items = cursor.u8().map_err(damaged)?;
    let listed_items = (0..listed_items)
      .map(|_| cursor.array())
      .collect::<Result<_, _>>()
      .map_err(damaged)?;
    let joint_marks = Marks::parse(&mut cursor).map_err(damaged)?;
    let army_marks = [
      Marks::parse(&mut cursor).map_err(damaged)?,
      Marks::parse(&mut cursor).map_err(damaged)?,
    ];
    let owner = cursor.array().map_err(damaged)?;
    let owner_layout = cursor.u8().map_err(damaged)?;
    error::expect("owner layout", owner_layout, SECTION_LAYOUT)?;
    Ok(Self {
      frames,
      after_frames,
      variables,
      flags,
      after_flags,
      difficulty,
      after_difficulty,
      army,
      act,
      turns,
      between_turns,
      act_turns,
      month,
      year,
      after_year,
      settings,
      random,
      labels,
      after_labels,
      listed_items,
      joint_marks,
      army_marks,
      owner,
      owner_again: cursor.array().map_err(damaged)?,
      player_name: text::Text::parse(&mut cursor).map_err(damaged)?,
      greeting: text::Text::parse(&mut cursor).map_err(damaged)?,
      after_greeting: cursor.rest().to_vec(),
    })
  }

  /// Writes the campaign block.
  pub(crate) fn write(&self) -> Vec<u8> {
    // No list can grow, so each length still fits in the bytes it came from.
    let [low, high, ..] = self.variables.len().to_le_bytes();
    let [listed_items, ..] = self.listed_items.len().to_le_bytes();
    let mut bytes = TAG.with_layout(LAYOUT);
    bytes.extend(self.frames.to_le_bytes());
    bytes.extend(self.after_frames);
    bytes.extend([low, high]);
    bytes.extend(self.variables.as_flattened());
    bytes.push(self.flags);
    bytes.extend(self.after_flags);
    bytes.push(self.difficulty.number());
    bytes.extend(self.after_difficulty);
    bytes.extend([self.army.number(), self.act]);
    bytes.extend(self.turns.to_le_bytes());
    bytes.push(self.between_turns);
    bytes.extend(self.act_turns.to_le_bytes());
    bytes.push(self.month);
    bytes.extend(self.year.to_le_bytes());
    bytes.extend(self.after_year);
    bytes.push(SECTION_LAYOUT);
    bytes.extend(self.settings);
    bytes.extend(self.random);
    for label in &self.labels {
      bytes.extend(label);
      bytes.push(0);
    }
    bytes.extend([self.after_labels, listed_items]);
    bytes.extend(self.listed_items.as_flattened());
    self.joint_marks.write(&mut bytes);
    for marks in self.army_marks {
      marks.write(&mut bytes);
    }
    bytes.extend(self.owner);
    bytes.push(SECTION_LAYOUT);
    bytes.extend(self.owner_again);
    self.player_name.write(&mut bytes);
    self.greeting.write(&mut bytes);
    bytes.extend(&self.after_greeting);
    bytes
  }

  /// Sets the play time.
  pub(crate) const fn set_play_time(&mut self, time: fedit_save::PlayTime) {
    self.frames = time.frames();
  }

  /// Sets the difficulty.
  pub(crate) const fn set_difficulty(&mut self, difficulty: Difficulty) {
    self.difficulty = difficulty;
  }

  /// Sets the mode.
  pub(crate) const fn set_mode(&mut self, mode: Mode) {
    self.flags = mode.put_in_flags(self.flags);
  }

  /// Sets the money both armies share.
  pub(crate) const fn set_joint_marks(&mut self, marks: Marks) {
    self.joint_marks = marks;
  }
}

impl Save {
  /// Returns how long the playthrough has taken.
  #[must_use]
  pub const fn play_time(&self) -> fedit_save::PlayTime {
    fedit_save::PlayTime::from_frames(self.campaign.frames)
  }

  /// Returns the difficulty setting.
  #[must_use]
  pub const fn difficulty(&self) -> Difficulty {
    self.campaign.difficulty
  }

  /// Returns what happens to units that fall.
  #[must_use]
  pub const fn mode(&self) -> Mode {
    Mode::from_flags(self.campaign.flags)
  }

  /// Returns the army being played.
  #[must_use]
  pub const fn current_army(&self) -> army::Army {
    self.campaign.army
  }

  /// Returns the act the story is in, where 6 comes after the main story.
  #[must_use]
  pub const fn act(&self) -> u8 {
    self.campaign.act
  }

  /// Returns how many turns the whole campaign has taken.
  #[must_use]
  pub const fn turns(&self) -> u16 {
    self.campaign.turns
  }

  /// Returns how many turns this act has taken.
  #[must_use]
  pub const fn act_turns(&self) -> u16 {
    self.campaign.act_turns
  }

  /// Returns the month as the save numbers it.
  ///
  /// The first month of a year appears to be 0.
  #[must_use]
  pub const fn month(&self) -> u8 {
    self.campaign.month
  }

  /// Returns the year of the Valentian calendar, such as 401.
  #[must_use]
  pub const fn year(&self) -> u16 {
    self.campaign.year
  }

  /// Returns the money both armies share once they have joined.
  ///
  /// It is nothing until then.
  #[must_use]
  pub const fn joint_marks(&self) -> Marks {
    self.campaign.joint_marks
  }

  /// Returns whether both armies are known to share a purse by now.
  ///
  /// They join near the end of act 5. The save doesn't say so, so an act 5 save
  /// only counts once there is money in the purse.
  #[must_use]
  pub fn has_joint_purse(&self) -> bool {
    self.campaign.act >= JOINT_ACT
      || self.campaign.joint_marks != Marks::default()
  }

  /// Returns the money each army had of its own before they joined.
  ///
  /// Public saves don't settle which is Alm's and which is Celica's.
  #[must_use]
  pub const fn army_marks(&self) -> [Marks; 2] {
    self.campaign.army_marks
  }

  /// Returns the name the player goes by, which can be empty.
  #[must_use]
  pub fn player_name(&self) -> String {
    self.campaign.player_name.to_string()
  }

  /// Returns the message shown to other players, which can be empty.
  #[must_use]
  pub fn greeting(&self) -> String {
    self.campaign.greeting.to_string()
  }
}

/// Reads text that ends with a zero byte, which is left out.
fn parse_label(
  cursor: &mut fedit_save::Cursor<'_>,
) -> Result<Vec<u8>, fedit_save::Error> {
  let mut label = Vec::new();
  loop {
    match cursor.u8()? {
      0 => return Ok(label),
      byte => label.push(byte),
    }
  }
}
