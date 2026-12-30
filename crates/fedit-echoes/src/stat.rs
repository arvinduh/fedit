//! Stats, and the points a unit gained in them.

use std::fmt;

/// Most HP a unit can have.
///
/// Many units in the public saves have exactly this many. Only a boss and a unit
/// that somebody edited have more.
pub const MAX_HP: u8 = 52;

/// Most points a unit can be given in a stat.
///
/// Nobody can have more HP than this, and no other stat goes that high.
pub const MAX_GROWTH: u8 = MAX_HP;

/// One of the eight stats.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum StatKind {
  /// Maximum hit points.
  Hp,
  /// Attack.
  Attack,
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
  /// Movement.
  Movement,
}

impl StatKind {
  /// Every stat, in the order that the save stores them.
  pub const ALL: [Self; 8] = [
    Self::Hp,
    Self::Attack,
    Self::Skill,
    Self::Speed,
    Self::Luck,
    Self::Defense,
    Self::Resist,
    Self::Movement,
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
      Self::Attack => "Attack",
      Self::Skill => "Skill",
      Self::Speed => "Speed",
      Self::Luck => "Luck",
      Self::Defense => "Defense",
      Self::Resist => "Resistance",
      Self::Movement => "Movement",
    })
  }
}

/// Points gained in each stat.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Stats {
  /// Hit points.
  pub hp: i8,
  /// Attack.
  pub attack: i8,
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
  /// Movement.
  pub movement: i8,
}

impl Stats {
  /// Returns the points in one stat.
  #[must_use]
  pub const fn get(&self, kind: StatKind) -> i8 {
    match kind {
      StatKind::Hp => self.hp,
      StatKind::Attack => self.attack,
      StatKind::Skill => self.skill,
      StatKind::Speed => self.speed,
      StatKind::Luck => self.luck,
      StatKind::Defense => self.defense,
      StatKind::Resist => self.resistance,
      StatKind::Movement => self.movement,
    }
  }
}
