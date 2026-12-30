//! Supports, which each unit's record stores for itself.
//!
//! Both units of a pair hold the same points, so a change always goes to both.
//! Family members have a support of their own kind in the child's record, which
//! isn't read yet and stays as it is.
//!
//! Which place in a record is for whom is up to [`partners`].

mod partners;

use fedit_save::SupportRank;

use crate::character;
use crate::character::Character;
use crate::error;
use crate::roster::UnitId;
use crate::save::Save;
use crate::unit::Unit;

/// How many points a pair needs for each rank.
///
/// The points stop one short of the next rank until its conversation was seen.
/// So in public saves, they gather there and at the highest number a pair can
/// have.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Pace {
  /// Friends and siblings, who can't marry.
  Friends,
  /// The friends and siblings who grow close faster.
  FastFriends,
  /// Pairs that can marry.
  Couple,
  /// The pairs that can marry sooner.
  FastCouple,
}

/// Pairs of men and women who can't marry, except for the siblings among
/// [`FAST_FRIENDS`].
const FRIENDS: &[(Character, Character)] =
  &[(Character::Takumi, Character::Hinoka)];

/// Friends and siblings who grow close faster than others.
const FAST_FRIENDS: &[(Character, Character)] = {
  use Character as C;
  &[
    (C::CorrinMale, C::Gunter),
    (C::CorrinMale, C::Jakob),
    (C::CorrinMale, C::Takumi),
    (C::CorrinMale, C::Ryoma),
    (C::CorrinMale, C::Leo),
    (C::CorrinMale, C::Xander),
    (C::CorrinFemale, C::Felicia),
    (C::CorrinFemale, C::Sakura),
    (C::CorrinFemale, C::Azura),
    (C::CorrinFemale, C::Hinoka),
    (C::CorrinFemale, C::Elise),
    (C::CorrinFemale, C::Camilla),
    (C::Gunter, C::Jakob),
    (C::Felicia, C::Flora),
    (C::Kaze, C::Saizo),
    (C::Sakura, C::Hana),
    (C::Sakura, C::Takumi),
    (C::Sakura, C::Ryoma),
    (C::Saizo, C::Ryoma),
    (C::Hinoka, C::Setsuna),
    (C::Hinoka, C::Ryoma),
    (C::Takumi, C::Ryoma),
    (C::Elise, C::Effie),
    (C::Elise, C::Camilla),
    (C::Elise, C::Leo),
    (C::Elise, C::Xander),
    (C::Odin, C::Niles),
    (C::Odin, C::Leo),
    (C::Niles, C::Leo),
    (C::Camilla, C::Selena),
    (C::Camilla, C::Beruka),
    (C::Camilla, C::Leo),
    (C::Camilla, C::Xander),
    (C::Selena, C::Beruka),
    (C::Leo, C::Xander),
  ]
};

/// Pairs of the same gender who can marry.
const SAME_GENDER_COUPLES: &[(Character, Character)] = &[
  (Character::CorrinMale, Character::Niles),
  (Character::CorrinFemale, Character::Rhajat),
];

/// Pairs who can marry sooner than others.
const FAST_COUPLES: &[(Character, Character)] = {
  use Character as C;
  &[
    (C::CorrinMale, C::Felicia),
    (C::CorrinMale, C::Sakura),
    (C::CorrinMale, C::Azura),
    (C::CorrinMale, C::Hinoka),
    (C::CorrinMale, C::Elise),
    (C::CorrinMale, C::Camilla),
    (C::CorrinFemale, C::Gunter),
    (C::CorrinFemale, C::Jakob),
    (C::CorrinFemale, C::Takumi),
    (C::CorrinFemale, C::Ryoma),
    (C::CorrinFemale, C::Leo),
    (C::CorrinFemale, C::Xander),
    (C::Felicia, C::Jakob),
    (C::Sakura, C::Subaki),
    (C::Hana, C::Subaki),
    (C::Saizo, C::Kagero),
    (C::Hinoka, C::Azama),
    (C::Azama, C::Setsuna),
    (C::Oboro, C::Hinata),
    (C::Oboro, C::Takumi),
    (C::Kagero, C::Ryoma),
    (C::Elise, C::Arthur),
    (C::Arthur, C::Effie),
    (C::Laslow, C::Peri),
    (C::Peri, C::Xander),
  ]
};

/// Fewest points that can stand for an S rank in a place that isn't settled.
///
/// None of the pairs there is one that can marry sooner.
const UNSETTLED_S_POINTS: u8 = 20;

impl Pace {
  /// Returns the pace of a pair that can support each other.
  fn of(a: Character, b: Character) -> Self {
    let is_in = |pairs: &[(Character, Character)]| {
      pairs.contains(&(a, b)) || pairs.contains(&(b, a))
    };
    if is_in(FAST_FRIENDS) {
      Self::FastFriends
    } else if is_in(FAST_COUPLES) {
      Self::FastCouple
    } else if is_in(SAME_GENDER_COUPLES) {
      Self::Couple
    } else if a.gender() == b.gender() || is_in(FRIENDS) {
      Self::Friends
    } else {
      Self::Couple
    }
  }

  /// Returns the points stored when a pair has just reached C, B, A and S.
  const fn points(self) -> &'static [u8] {
    match self {
      Self::Friends => &[5, 10, 14],
      Self::FastFriends => &[4, 8, 12],
      Self::Couple => &[5, 10, 15, 20],
      Self::FastCouple => &[4, 8, 13, 18],
    }
  }

  /// Returns the highest rank a pair can have.
  fn highest(self) -> SupportRank {
    SupportRank::ALL[self.points().len()]
  }

  /// Returns the rank that stored points stand for.
  fn rank(self, points: u8) -> SupportRank {
    let reached = self.points().iter().filter(|&&p| p <= points).count();
    SupportRank::ALL[reached]
  }

  /// Returns the points to store for a rank, or `None` if the pair can't have
  /// it.
  fn points_for(self, rank: SupportRank) -> Option<u8> {
    match rank {
      SupportRank::None => Some(0),
      rank => self.points().get(rank as usize - 1).copied(),
    }
  }
}

impl Character {
  /// Returns whether this is the player's avatar.
  #[must_use]
  pub const fn is_corrin(self) -> bool {
    matches!(self, Self::CorrinMale | Self::CorrinFemale)
  }

  /// Returns whether this character can support anyone.
  pub(crate) const fn has_supports(self) -> bool {
    !partners::of(self).is_empty()
  }

  /// Returns the highest support rank this character can reach with another.
  ///
  /// That is `None` for characters who don't support each other, and for pairs
  /// whose support fedit can't find in a save.
  #[must_use]
  pub fn highest_support_with(self, other: Self) -> SupportRank {
    if partners::places(self, other).is_err() {
      return SupportRank::None;
    }
    Pace::of(self, other).highest()
  }

  /// Returns whether this character can have rank A+ with another.
  ///
  /// Those are friends of the same gender. Corrin has no rank A+ with anyone,
  /// because rank A is enough to use a Friendship Seal with them.
  #[must_use]
  pub fn can_reach_a_plus_with(self, other: Self) -> bool {
    let is_pair = partners::is_unsettled(self, other)
      || partners::places(self, other).is_ok();
    is_pair
      && self.gender() == other.gender()
      && !self.is_corrin()
      && !other.is_corrin()
  }
}

/// The support between two characters.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Support {
  /// The character whose record it was read from.
  pub character: Character,
  /// The other character.
  pub partner: Character,
  /// The rank they have reached.
  pub rank: SupportRank,
  /// Whether the character has rank A+ with the partner.
  ///
  /// The partner can have it with someone else.
  pub is_a_plus: bool,
}

/// Lists the supports in a character's record that have a rank.
fn supports_in(
  character: Character,
  unit: &Unit,
) -> impl Iterator<Item = Support> {
  let slots = partners::of(character).iter().zip(unit.support_points());
  slots.filter_map(move |(partner, points)| {
    let partner = (*partner)?;
    let rank = Pace::of(character, partner).rank(*points);
    let support = Support {
      character,
      partner,
      rank,
      is_a_plus: unit.a_plus_partner() == Some(partner.id()),
    };
    (rank > SupportRank::None).then_some(support)
  })
}

/// Returns whether a unit has a number for everyone its character supports.
///
/// Those from elsewhere, such as the avatars of other players, have none.
pub(crate) fn has_supports(character: Character, unit: &Unit) -> bool {
  let len = partners::of(character).len();
  len > 0 && unit.support_points().len() == len
}

/// Returns the points that a unit's own record gives it with another character,
/// and the rank they stand for.
///
/// # Errors
///
/// Fails if the unit has no supports, if the two can't support each other, or
/// if fedit doesn't know where the save keeps their support.
pub(crate) fn read(
  unit: &Unit,
  partner: Character,
) -> Result<(u8, SupportRank), error::Error> {
  let character = unit.character().known();
  let character = character.filter(|&own| has_supports(own, unit));
  let Some(character) = character else {
    let unit = unit.name();
    return Err(error::Error::NoSupports { unit });
  };
  let (place, _) = partners::places(character, partner)?;
  let points = unit.support_points()[place];
  Ok((points, Pace::of(character, partner).rank(points)))
}

/// Checks that a unit can have rank A+ with another character, and that the save
/// says which rank they have.
///
/// # Errors
///
/// Fails if that isn't so.
pub(crate) fn check_a_plus(
  unit: &Unit,
  friend: Character,
) -> Result<(), error::Error> {
  read(unit, friend)?;
  match unit.character().known() {
    Some(own) if !own.can_reach_a_plus_with(friend) => {
      Err(error::Error::CannotReachAPlus { a: own, b: friend })
    }
    _ => Ok(()),
  }
}

impl Save {
  /// Finds the one unit that has a character's supports.
  ///
  /// # Errors
  ///
  /// Fails if there is none, or if there are several.
  pub(crate) fn supporter(
    &self,
    character: Character,
  ) -> Result<(UnitId, &Unit), error::Error> {
    let units = self.units();
    let units: Vec<_> = units
      .filter(|(_, unit)| unit.character() == character.id())
      .collect();
    let able = units.iter().copied();
    let able: Vec<_> = able
      .filter(|(_, unit)| has_supports(character, unit))
      .collect();
    match able[..] {
      [found] => Ok(found),
      [] if units.is_empty() => Err(error::Error::NotInSave { character }),
      [] => {
        let unit = character.name().to_string();
        Err(error::Error::NoSupports { unit })
      }
      _ => {
        let count = able.len();
        Err(error::Error::SeveralUnits { character, count })
      }
    }
  }

  /// Lists the characters whose supports can be told, with their units.
  ///
  /// Those that several units could be are left out.
  pub(crate) fn supporters(&self) -> Vec<(Character, UnitId, &Unit)> {
    let characters = Character::ALL.iter();
    let units = characters.filter_map(|&character| {
      let (id, unit) = self.supporter(character).ok()?;
      Some((character, id, unit))
    });
    units.collect()
  }

  /// Returns the support rank between two characters.
  ///
  /// Both need to be able to support each other, and one of them needs to be in
  /// the save.
  ///
  /// # Errors
  ///
  /// Fails if that isn't so, or if fedit doesn't know where the save keeps
  /// their support.
  pub fn support(
    &self,
    a: Character,
    b: Character,
  ) -> Result<SupportRank, error::Error> {
    partners::places(a, b)?;
    let (_, rank) = match (self.supporter(a), self.supporter(b)) {
      (Ok((_, unit)), _) => read(unit, b)?,
      (_, Ok((_, unit))) => read(unit, a)?,
      (Err(err), Err(_)) => return Err(err),
    };
    Ok(rank)
  }

  /// Lists the supports of a character that have a rank.
  ///
  /// Partners whose place in the record isn't settled are left out. The list is
  /// empty if the character isn't in the save, or if several units are them.
  #[must_use]
  pub fn supports_of(&self, character: Character) -> Vec<Support> {
    let unit = self.supporter(character).map(|(_, unit)| unit);
    let supports = unit.into_iter();
    supports
      .flat_map(|unit| supports_in(character, unit))
      .collect()
  }

  /// Returns everyone that a character has an S rank with, as far as is known.
  ///
  /// There is at most one in a save that the game made.
  #[must_use]
  pub fn spouses_of(&self, character: Character) -> Vec<Character> {
    let supports = self.supports_of(character).into_iter();
    let mut spouses: Vec<Character> = supports
      .filter(|support| support.rank == SupportRank::S)
      .map(|support| support.partner)
      .collect();
    // A partner's record tells what the character's own doesn't settle.
    for (_, unit) in self.units() {
      if let Some(other) = unit.character().known()
        && has_supports(other, unit)
        && let Some(place) = partners::place(other, character)
        && Pace::of(other, character).rank(unit.support_points()[place])
          == SupportRank::S
        && !spouses.contains(&other)
      {
        spouses.push(other);
      }
    }
    spouses
  }

  /// Returns who a character is married to, if that is known.
  #[must_use]
  pub fn spouse_of(&self, character: Character) -> Option<Character> {
    self.spouses_of(character).first().copied()
  }

  /// Returns how many partners a character has an S rank with, but whose place
  /// isn't settled in either record.
  pub(crate) fn unnamed_spouses(&self, character: Character) -> usize {
    let Ok((_, unit)) = self.supporter(character) else {
      return 0;
    };
    let slots = partners::of(character);
    let unsettled = slots.iter().zip(unit.support_points());
    let unsettled = unsettled
      .filter(|(slot, points)| slot.is_none() && **points >= UNSETTLED_S_POINTS)
      .count();
    let spouses = self.spouses_of(character).into_iter();
    let known = spouses.filter(|spouse| !slots.contains(&Some(*spouse)));
    unsettled.saturating_sub(known.count())
  }

  /// Returns the father and mother that the save records with a child.
  ///
  /// A parent that has no name comes from another save, like the child.
  #[must_use]
  pub fn recorded_parents(
    &self,
    child: Character,
  ) -> Option<[character::CharacterId; 2]> {
    self.supporter(child).ok()?.1.parents()
  }

  /// Sets the support rank between two characters, in both of their records.
  ///
  /// Points towards the next rank are kept if the pair already has the rank.
  /// Rules that depend on other characters, such as having one spouse, are in
  /// [`crate::check`].
  ///
  /// # Errors
  ///
  /// Fails if the characters can't have the rank, if one of them isn't in the
  /// save, or if their place in a record isn't settled.
  pub(crate) fn set_support(
    &mut self,
    a: Character,
    b: Character,
    rank: SupportRank,
  ) -> Result<(), error::Error> {
    let (in_a, in_b) = partners::places(a, b)?;
    let pace = Pace::of(a, b);
    let points = pace.points_for(rank);
    let points = points.ok_or(error::Error::CannotMarry { a, b })?;
    let one = self.supporter(a)?;
    let other = self.supporter(b)?;
    let places = [(one, in_a), (other, in_b)];
    let places = places
      .map(|((id, unit), place)| (id, place, unit.support_points()[place]));
    let kept = places.iter().map(|&(_, _, points)| points);
    let kept = kept.filter(|&points| pace.rank(points) == rank).max();
    for (id, place, _) in places {
      let mut groups = self.groups.iter_mut();
      let group = groups.find(|of| of.group == id.group);
      if let Some(unit) = group.and_then(|of| of.units.get_mut(id.index)) {
        unit.set_support_points(place, kept.unwrap_or(points));
      }
    }
    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn points_stand_for_ranks() {
    let paces = [
      Pace::Friends,
      Pace::FastFriends,
      Pace::Couple,
      Pace::FastCouple,
    ];
    for pace in paces {
      for rank in SupportRank::ALL {
        let Some(points) = pace.points_for(rank) else {
          assert_eq!(rank, SupportRank::S, "only S is out of reach");
          assert_eq!(pace.highest(), SupportRank::A, "{pace:?}");
          continue;
        };
        assert_eq!(pace.rank(points), rank, "{pace:?} has {rank}");
        let below = pace.rank(points.saturating_sub(1));
        assert!(points == 0 || below < rank, "{pace:?} needs all");
      }
    }
  }

  #[test]
  fn who_can_marry() {
    use Character as C;
    for (a, b, pace) in [
      (C::Xander, C::Camilla, Pace::FastFriends),
      (C::Hinoka, C::Takumi, Pace::Friends),
      (C::Azura, C::CorrinFemale, Pace::FastFriends),
      (C::Azura, C::CorrinMale, Pace::FastCouple),
      (C::Niles, C::CorrinMale, Pace::Couple),
      (C::Niles, C::Setsuna, Pace::Couple),
      (C::Niles, C::Arthur, Pace::Friends),
    ] {
      assert_eq!(Pace::of(a, b), pace, "{a} and {b}");
      assert_eq!(Pace::of(b, a), pace, "{b} and {a}");
    }
  }

  #[test]
  fn listed_pairs_can_support_and_are_listed_once() {
    let lists = [FRIENDS, FAST_FRIENDS, SAME_GENDER_COUPLES, FAST_COUPLES];
    let pairs: Vec<_> = lists.concat();
    for (index, &(a, b)) in pairs.iter().enumerate() {
      assert!(partners::places(a, b).is_ok(), "{a} and {b}");
      let mut before = pairs[..index].iter();
      let is_again = before.any(|&pair| pair == (a, b) || pair == (b, a));
      assert!(!is_again, "{a} and {b} are there twice");
    }
    let differ = |(a, b): &(Character, Character)| a.gender() != b.gender();
    assert!(FAST_COUPLES.iter().all(differ), "for men and women");
    assert!(FRIENDS.iter().all(differ), "others are friends anyway");
  }

  #[test]
  fn who_can_reach_a_plus() {
    use Character as C;
    let can = |a: C, b: C| a.can_reach_a_plus_with(b);
    assert!(can(C::Takumi, C::Hinata), "friends");
    assert!(can(C::Shiro, C::Asugi), "even if their place isn't settled");
    assert!(!can(C::Xander, C::Camilla), "not the same gender");
    assert!(!can(C::CorrinMale, C::Xander), "Corrin");
    assert!(!can(C::Xander, C::CorrinMale), "Corrin");
    assert!(!can(C::Takumi, C::Xander), "no supports");
  }
}
