//! Support ranks between characters, and how a save stores them.
//!
//! Each unit's record has one byte of support points for each character it can
//! support, in an order that depends on the unit. Both units of a pair store the
//! same points. This module knows the orders and what the points mean. Reading
//! and changing them is up to [`crate::Save`].
//!
//! The orders were worked out by comparing real saves, and checked against public
//! support lists. Where the saves don't settle a place, it stays unknown and
//! supports that depend on it can't be read or changed.

use std::fmt;

use thiserror;

use crate::save::roster::unit::character::Character;

/// Errors that can occur when reading or changing supports.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Error {
  /// Characters cannot support each other.
  #[error("{a} and {b} cannot support each other")]
  IncompatibleSupportPair {
    /// First character.
    a: Character,
    /// Second character.
    b: Character,
  },
  /// Friends and siblings have no S rank.
  #[error("{a} and {b} cannot marry")]
  CannotMarry {
    /// First character.
    a: Character,
    /// Second character.
    b: Character,
  },
  /// Where the save stores the support between two characters is not known.
  #[error("fedit does not know where a save keeps the support of {a} and {b}")]
  UnknownPlace {
    /// First character.
    a: Character,
    /// Second character.
    b: Character,
  },
  /// The character may be married to someone whose place is not known.
  #[error("fedit can't tell whether {character} is already married")]
  UnknownSpouse {
    /// Target character.
    character: Character,
  },
  /// Character is not one of the player's units.
  #[error("{character} is not in the army")]
  NotInArmy {
    /// Missing character.
    character: Character,
  },
}

/// Support ranks between character pairs, lowest first.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum SupportRank {
  /// No active support rank.
  None = 0,
  /// Rank C support.
  C = 1,
  /// Rank B support.
  B = 2,
  /// Rank A support.
  A = 3,
  /// Rank S support (marriage / romantic union).
  S = 4,
}

impl SupportRank {
  /// All ranks, lowest first.
  pub const ALL: [Self; 5] = [Self::None, Self::C, Self::B, Self::A, Self::S];
}

impl fmt::Display for SupportRank {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::None => write!(f, "None"),
      Self::C => write!(f, "C"),
      Self::B => write!(f, "B"),
      Self::A => write!(f, "A"),
      Self::S => write!(f, "S"),
    }
  }
}

/// How many points a pair needs for each rank.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Pace {
  /// Friends and siblings, who can't marry.
  Friends,
  /// The pairs that grow fastest.
  Fast,
  /// Pairs that grow faster than most.
  Medium,
  /// All other pairs.
  Slow,
}

impl Pace {
  /// Returns the pace of a pair that can support each other.
  pub(crate) fn of(a: Character, b: Character) -> Self {
    use Character as C;
    let is_pair = |x, y| (a, b) == (x, y) || (a, b) == (y, x);
    let is_any = |pairs: &[(C, C)]| pairs.iter().any(|&(x, y)| is_pair(x, y));
    if a.gender() == b.gender()
      || is_any(&[(C::Chrom, C::Lissa), (C::Basilio, C::Flavia)])
    {
      return Self::Friends;
    }
    if is_any(&[
      (C::Chrom, C::Sumia),
      (C::Lissa, C::Vaike),
      (C::Frederick, C::Maribelle),
      (C::Virion, C::Cherche),
      (C::Sully, C::Kellam),
      (C::Stahl, C::Miriel),
      (C::Ricken, C::Panne),
      (C::Gaius, C::Tharja),
      (C::Cordelia, C::Libra),
      (C::Gregor, C::Nowi),
      (C::Olivia, C::Henry),
      (C::Lucina, C::Laurent),
      (C::Owain, C::Kjelle),
      (C::Inigo, C::Cynthia),
      (C::Brady, C::Severa),
      (C::Gerome, C::Nah),
      (C::Yarne, C::Noire),
    ]) {
      return Self::Fast;
    }
    if is_any(&[
      (C::Chrom, C::Sully),
      (C::Chrom, C::Maribelle),
      (C::Lissa, C::Frederick),
      (C::Sully, C::Stahl),
      (C::Vaike, C::Nowi),
      (C::Miriel, C::Kellam),
      (C::Ricken, C::Cherche),
      (C::Panne, C::Libra),
      (C::Gaius, C::Cordelia),
      (C::Gregor, C::Olivia),
      (C::Tharja, C::Henry),
    ]) {
      return Self::Medium;
    }
    Self::Slow
  }

  /// Returns the points stored when a pair has just reached C, B, A and S.
  ///
  /// A rank costs one point more than its conversation needs, because viewing
  /// the conversation adds one.
  const fn points(self) -> &'static [u8] {
    match self {
      Self::Friends => &[4, 10, 18],
      Self::Fast => &[3, 8, 13, 18],
      Self::Medium => &[4, 9, 14, 20],
      Self::Slow => &[5, 10, 16, 22],
    }
  }

  /// Returns the highest rank a pair can have.
  pub(crate) fn highest(self) -> SupportRank {
    SupportRank::ALL[self.points().len()]
  }

  /// Returns the rank that stored points stand for.
  pub(crate) fn rank(self, points: u8) -> SupportRank {
    let reached = self.points().iter().filter(|&&p| p <= points).count();
    SupportRank::ALL[reached]
  }

  /// Returns the points to store for a rank, or `None` if the pair can't have
  /// it.
  pub(crate) fn points_for(self, rank: SupportRank) -> Option<u8> {
    match rank {
      SupportRank::None => Some(0),
      rank => self.points().get(rank as usize - 1).copied(),
    }
  }
}

/// Fewest points that can stand for an S rank, whoever the partner is.
pub(crate) const FEWEST_S_POINTS: u8 = 18;

/// Lists characters by name, with `_` for a place that isn't settled.
macro_rules! slots {
  ($($name:tt),*) => {
    &[$(slots!(@one $name)),*]
  };
  (@one _) => {
    None
  };
  (@one $name:ident) => {
    Some(Character::$name)
  };
}

/// Returns who each of a character's support bytes is for.
///
/// `None` is a place whose partner isn't settled. The list is empty for a
/// character whose supports no save has shown.
#[expect(
  clippy::too_many_lines,
  reason = "one table with a line for each character"
)]
pub(crate) const fn partners(
  character: Character,
) -> &'static [Option<Character>] {
  match character {
    Character::RobinM => slots![
      Chrom, Vaike, Virion, Frederick, Stahl, Kellam, LonQu, Ricken, Libra,
      Gaius, Gregor, Henry, Donnel, Owain, Inigo, Brady, Gerome, Yarne, _, _,
      _, _, _, Basilio, Lissa, Sully, Miriel, Sumia, Maribelle, Panne,
      Cordelia, Nowi, Tharja, Olivia, Cherche, Lucina, SayRi, _, Cynthia, _,
      Noire, Nah, Tiki, Anna, _, _, _
    ],
    Character::RobinF => slots![
      Lissa, _, _, Sully, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _,
      _, Chrom, Frederick, Virion, Vaike, Stahl, _, _, _, _, Gaius, _, _, _, _,
      _, _, _, _, _, _, _, _, _, _
    ],
    Character::Chrom => slots![
      RobinM, RobinF, Lissa, Vaike, Gaius, Sumia, Sully, Maribelle, Olivia,
      Frederick
    ],
    Character::Lissa => slots![
      RobinF, RobinM, Chrom, Maribelle, Frederick, Stahl, Kellam, Ricken,
      Vaike, Libra, LonQu, Gregor, Gaius, Virion, Henry, Donnel
    ],
    Character::Frederick => slots![
      RobinM, RobinF, Henry, Virion, Sumia, Lissa, Sully, Maribelle, Cordelia,
      Panne, Nowi, Olivia, Cherche, Miriel, Tharja, Chrom
    ],
    Character::Virion => slots![
      RobinM, RobinF, Libra, Frederick, Lissa, Sully, Maribelle, Cordelia,
      Panne, Nowi, Olivia, Cherche, Miriel, Tharja
    ],
    Character::Sully => slots![
      RobinF, RobinM, Miriel, Sumia, Chrom, Frederick, Stahl, Kellam, Ricken,
      Vaike, Libra, LonQu, Gregor, Gaius, Virion, Henry, Donnel
    ],
    Character::Vaike => slots![
      RobinM, RobinF, LonQu, Chrom, Lissa, Sully, Maribelle, Cordelia, Panne,
      Nowi, Olivia, Cherche, Miriel, Tharja
    ],
    Character::Stahl => slots![
      RobinM, RobinF, Donnel, Kellam, Lissa, Sully, Maribelle, Cordelia, Panne,
      Nowi, Olivia, Cherche, Miriel, Tharja
    ],
    Character::Miriel => slots![
      RobinF, RobinM, Sully, Cherche, Frederick, Stahl, Kellam, Ricken, Vaike,
      Libra, LonQu, Gregor, Gaius, Virion, Henry, Donnel
    ],
    Character::Kellam => slots![
      RobinM, RobinF, Donnel, Stahl, Lissa, Sully, Maribelle, Cordelia, Panne,
      Nowi, Olivia, Cherche, Miriel, Tharja
    ],
    Character::Sumia => slots![
      RobinF, RobinM, Sully, Cordelia, Chrom, Frederick, Gaius, Henry
    ],
    Character::LonQu => slots![
      RobinM, RobinF, Vaike, Gregor, Lissa, Sully, Maribelle, Cordelia, Panne,
      Nowi, Olivia, Cherche, Miriel, Tharja
    ],
    Character::Ricken => slots![
      RobinM, RobinF, Gregor, Henry, Lissa, Sully, Maribelle, Cordelia, Panne,
      Nowi, Olivia, Cherche, Miriel, Tharja
    ],
    Character::Maribelle => slots![
      RobinF, RobinM, Olivia, Lissa, Chrom, Frederick, Stahl, Kellam, Ricken,
      Vaike, Libra, LonQu, Gregor, Gaius, Virion, Henry, Donnel
    ],
    Character::Panne => slots![
      RobinF, RobinM, Cordelia, Olivia, Frederick, Stahl, Kellam, Ricken,
      Vaike, Libra, LonQu, Gregor, Gaius, Virion, Henry, Donnel
    ],
    Character::Gaius => slots![
      RobinM, RobinF, Libra, Chrom, Sumia, Lissa, Sully, Maribelle, Cordelia,
      Panne, Nowi, Olivia, Cherche, Miriel, Tharja
    ],
    Character::Cordelia => slots![
      RobinF, RobinM, Panne, Sumia, Frederick, Stahl, Kellam, Ricken, Vaike,
      Libra, LonQu, Gregor, Gaius, Virion, Henry, Donnel
    ],
    Character::Gregor => slots![
      RobinM, RobinF, Ricken, LonQu, Lissa, Sully, Maribelle, Cordelia, Panne,
      Nowi, Olivia, Cherche, Miriel, Tharja
    ],
    Character::Nowi => slots![
      RobinF, RobinM, Cherche, Tharja, Frederick, Stahl, Kellam, Ricken, Vaike,
      Libra, LonQu, Gregor, Gaius, Virion, Henry, Donnel
    ],
    Character::Libra => slots![
      RobinM, RobinF, Virion, Gaius, Lissa, Sully, Maribelle, Cordelia, Panne,
      Nowi, Olivia, Cherche, Miriel, Tharja
    ],
    Character::Tharja => slots![
      RobinF, RobinM, Nowi, Frederick, Stahl, Kellam, Ricken, Vaike, Libra,
      LonQu, Gregor, Gaius, Virion, Henry, Donnel
    ],
    Character::Olivia => slots![
      RobinF, RobinM, Maribelle, Panne, Chrom, Frederick, Stahl, Kellam,
      Ricken, Vaike, Libra, LonQu, Gregor, Gaius, Virion, Henry, Donnel
    ],
    Character::Cherche => slots![
      RobinF, RobinM, Nowi, Miriel, Frederick, Stahl, Kellam, Ricken, Vaike,
      Libra, LonQu, Gregor, Gaius, Virion, Henry, Donnel
    ],
    Character::Henry => slots![
      RobinM, RobinF, Frederick, Ricken, Sumia, Lissa, Sully, Maribelle,
      Cordelia, Panne, Nowi, Olivia, Cherche, Miriel, Tharja
    ],
    Character::Lucina => slots![
      RobinF, RobinM, Kjelle, Tiki, _, _, Owain, Inigo, Brady, Yarne, Laurent,
      MorganM
    ],
    Character::SayRi | Character::Anna => slots![RobinF, RobinM, Tiki],
    Character::Basilio => slots![RobinM, RobinF, Flavia],
    Character::Flavia => slots![RobinF, RobinM, Basilio],
    Character::Donnel => slots![
      RobinM, RobinF, Stahl, Kellam, Lissa, Sully, Maribelle, Cordelia, Panne,
      Nowi, Olivia, Cherche, Miriel, Tharja
    ],
    Character::Owain => slots![
      RobinM, RobinF, Inigo, MorganM, Brady, Lucina, Kjelle, Cynthia, Severa,
      Noire, Nah, MorganF
    ],
    Character::Inigo => slots![
      RobinM, RobinF, Gerome, Brady, Owain, Lucina, Kjelle, Cynthia, Severa,
      Noire, Nah, MorganF
    ],
    Character::Brady => slots![
      RobinM, RobinF, Yarne, Inigo, Owain, Lucina, Kjelle, Cynthia, Severa,
      Noire, Nah, MorganF
    ],
    Character::Kjelle => slots![
      RobinF, RobinM, Severa, Lucina, Gerome, Owain, Inigo, Brady, Yarne,
      Laurent, MorganM
    ],
    Character::Cynthia => slots![
      RobinF, RobinM, Nah, Severa, Lucina, Gerome, Owain, Inigo, Brady, Yarne,
      Laurent, MorganM
    ],
    Character::Severa => slots![
      _, _, Kjelle, Cynthia, Noire, Gerome, Owain, Inigo, Brady, Yarne,
      Laurent, MorganM
    ],
    Character::Gerome => slots![
      RobinM, RobinF, Laurent, Inigo, Lucina, Kjelle, Cynthia, Severa, Noire,
      Nah, MorganF
    ],
    Character::MorganF => {
      slots![Noire, Owain, Gerome, Nah, Inigo, Brady, Yarne, Laurent]
    }
    Character::Yarne => slots![
      RobinM, RobinF, Brady, MorganM, Laurent, Lucina, Kjelle, Cynthia, Severa,
      Noire, Nah, MorganF
    ],
    Character::Laurent => slots![
      _, _, Gerome, Yarne, Lucina, Kjelle, Cynthia, Severa, Noire, Nah, MorganF
    ],
    Character::Noire => slots![
      RobinF, RobinM, Severa, MorganF, Gerome, Owain, Inigo, Brady, Yarne,
      Laurent, MorganM
    ],
    Character::Nah => slots![
      RobinF, RobinM, MorganF, Tiki, Cynthia, _, _, Inigo, Brady, Yarne,
      Laurent, MorganM
    ],
    Character::Tiki => slots![RobinF, RobinM, Lucina, Anna, Nah, SayRi],
    _ => &[],
  }
}

/// Returns the place of `partner` among a character's support bytes.
pub(crate) fn place(character: Character, partner: Character) -> Option<usize> {
  partners(character)
    .iter()
    .position(|slot| *slot == Some(partner))
}

/// Returns where each of two characters stores their support: the place in the
/// record of `a`, then the one in the record of `b`.
///
/// # Errors
///
/// Returns [`Error::IncompatibleSupportPair`] if the characters can't support
/// each other, or [`Error::UnknownPlace`] if one of the places isn't settled.
pub(crate) fn places(
  a: Character,
  b: Character,
) -> Result<(usize, usize), Error> {
  if let (Some(in_a), Some(in_b)) = (place(a, b), place(b, a)) {
    return Ok((in_a, in_b));
  }
  let rules_out = |character, partner| {
    let slots = partners(character);
    let is_settled = !slots.is_empty() && slots.iter().all(Option::is_some);
    is_settled && place(character, partner).is_none()
  };
  let is_same_kind = a.is_robin() && b.is_robin();
  if a == b || is_same_kind || rules_out(a, b) || rules_out(b, a) {
    Err(Error::IncompatibleSupportPair { a, b })
  } else {
    Err(Error::UnknownPlace { a, b })
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::save::roster::Gender;

  /// Every character, with those that no save showed.
  fn everyone() -> impl Iterator<Item = Character> {
    (0..=51).map(Character::from_id).filter(|c| c.is_unique())
  }

  #[test]
  fn test_settled_places_agree_with_each_other() {
    let mut pairs = 0;
    for a in everyone() {
      let slots = partners(a);
      for (index, b) in slots.iter().enumerate() {
        let Some(b) = *b else {
          continue;
        };
        assert!(!slots[..index].contains(&Some(b)), "{a} lists {b} twice");
        match places(a, b) {
          Ok((in_a, in_b)) => {
            assert_eq!((in_b, in_a), places(b, a).expect("same pair"));
            pairs += 1;
          }
          Err(err) => assert_eq!(err, Error::UnknownPlace { a, b }),
        }
      }
    }
    assert!(pairs > 400, "{pairs}");
  }

  #[test]
  fn test_pairs_that_cannot_support() {
    use Character as C;
    for (a, b) in [
      (C::Chrom, C::Chrom),
      (C::Chrom, C::Cordelia),
      (C::RobinM, C::RobinF),
      (C::Lissa, C::Walhart),
      (C::MorganF, C::RobinM),
    ] {
      let expected = Err(Error::IncompatibleSupportPair { a, b });
      assert_eq!(places(a, b), expected);
    }
    for (a, b) in [(C::Severa, C::RobinM), (C::RobinF, C::Walhart)] {
      assert_eq!(places(a, b), Err(Error::UnknownPlace { a, b }));
    }
  }

  #[test]
  fn test_points_stand_for_ranks() {
    let pace = Pace::of(Character::Chrom, Character::RobinF);
    assert_eq!(pace, Pace::Slow);
    assert_eq!(pace, Pace::of(Character::RobinF, Character::Chrom));
    let ranks = [0, 4, 5, 9, 10, 16, 21, 22, 255].map(|p| pace.rank(p));
    let expected = [
      SupportRank::None,
      SupportRank::None,
      SupportRank::C,
      SupportRank::C,
      SupportRank::B,
      SupportRank::A,
      SupportRank::A,
      SupportRank::S,
      SupportRank::S,
    ];
    assert_eq!(ranks, expected);

    for pace in [Pace::Friends, Pace::Fast, Pace::Medium, Pace::Slow] {
      for rank in SupportRank::ALL {
        match pace.points_for(rank) {
          Some(points) => assert_eq!(pace.rank(points), rank),
          None => assert_eq!((pace, rank), (Pace::Friends, SupportRank::S)),
        }
      }
      let marriage = pace.points_for(SupportRank::S);
      assert!(marriage.is_none_or(|points| points >= FEWEST_S_POINTS));
    }
  }

  #[test]
  fn test_friends_cannot_marry() {
    use Character as C;
    let pace = |a, b| Pace::of(a, b);
    assert_eq!(pace(C::Chrom, C::Lissa), Pace::Friends);
    assert_eq!(pace(C::Chrom, C::Frederick), Pace::Friends);
    assert_eq!(pace(C::Chrom, C::Sumia), Pace::Fast);
    assert_eq!(pace(C::Lissa, C::Frederick), Pace::Medium);
    assert_eq!(C::Lissa.gender(), Gender::Female);
  }
}
