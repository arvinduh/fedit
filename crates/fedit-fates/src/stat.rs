//! Stats, and the points a unit gained in them.

use std::fmt;

/// Most points a unit can be given in a stat.
///
/// This is the highest HP limit of any class. No other stat goes that high.
pub const MAX_GROWTH: u8 = 80;

/// One of the eight stats.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum StatKind {
  /// Maximum hit points.
  Hp,
  /// Strength.
  Strength,
  /// Magic.
  Magic,
  /// Skill.
  Skill,
  /// Speed.
  Speed,
  /// Luck.
  Luck,
  /// Defense.
  Defense,
  /// Resistance.
  Resist,
}

impl StatKind {
  /// Every stat, in the order that the game lists them.
  pub const ALL: [Self; 8] = [
    Self::Hp,
    Self::Strength,
    Self::Magic,
    Self::Skill,
    Self::Speed,
    Self::Luck,
    Self::Defense,
    Self::Resist,
  ];

  /// Returns its place in a list of all stats.
  pub(crate) const fn place(self) -> usize {
    self as usize
  }
}

impl fmt::Display for StatKind {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.pad(match self {
      Self::Hp => "HP",
      Self::Strength => "Strength",
      Self::Magic => "Magic",
      Self::Skill => "Skill",
      Self::Speed => "Speed",
      Self::Luck => "Luck",
      Self::Defense => "Defense",
      Self::Resist => "Resistance",
    })
  }
}

/// Points gained in each stat.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Stats {
  /// Hit points.
  pub hp: i8,
  /// Strength.
  pub strength: i8,
  /// Magic.
  pub magic: i8,
  /// Skill.
  pub skill: i8,
  /// Speed.
  pub speed: i8,
  /// Luck.
  pub luck: i8,
  /// Defense.
  pub defense: i8,
  /// Resistance.
  pub resistance: i8,
}

impl Stats {
  /// Returns the points in one stat.
  #[must_use]
  pub const fn get(&self, kind: StatKind) -> i8 {
    match kind {
      StatKind::Hp => self.hp,
      StatKind::Strength => self.strength,
      StatKind::Magic => self.magic,
      StatKind::Skill => self.skill,
      StatKind::Speed => self.speed,
      StatKind::Luck => self.luck,
      StatKind::Defense => self.defense,
      StatKind::Resist => self.resistance,
    }
  }
}
