//! Reads and changes supports, which each unit's record stores for itself.
//!
//! Both units of a pair hold the same points, so a change always goes to both.
//! Family members have a support of their own kind in the child's record, which
//! is not decoded and stays as it is.

use crate::save::Error;
use crate::save::Save;
use crate::save::roster;
use crate::save::roster::Character;
use crate::save::roster::Unit;
use crate::save::roster::UnitId;
use crate::save::social::support;
use crate::save::social::support::Error as SupportError;
use crate::save::social::support::Pace;
use crate::save::social::support::SupportRank;

/// The support between two characters.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Support {
  /// The character whose record it was read from.
  pub character: Character,
  /// The other character.
  pub partner: Character,
  /// The rank they have reached.
  pub rank: SupportRank,
}

/// Lists the supports in a unit's record that have a rank.
fn supports_in(unit: &Unit) -> impl Iterator<Item = Support> {
  let character = unit.character();
  support::partners(character).iter().enumerate().filter_map(
    move |(place, partner)| {
      let partner = (*partner)?;
      let rank = Pace::of(character, partner).rank(unit.support_points(place));
      let support = Support {
        character,
        partner,
        rank,
      };
      (rank > SupportRank::None).then_some(support)
    },
  )
}

/// Returns the rank that a unit's record gives it with `partner`, or `None` if
/// the place isn't settled.
fn rank_in(unit: &Unit, partner: Character) -> Option<SupportRank> {
  let character = unit.character();
  let place = support::place(character, partner)?;
  let points = unit.support_points(place);
  Some(Pace::of(character, partner).rank(points))
}

impl Save {
  /// Returns the support rank between two characters.
  ///
  /// Both need to be able to support each other, and one of them needs to be one
  /// of the player's units.
  ///
  /// # Errors
  ///
  /// Returns [`SupportError`] if that isn't so, or if fedit doesn't know where
  /// the save keeps their support.
  pub fn support(
    &self,
    a: Character,
    b: Character,
  ) -> Result<SupportRank, SupportError> {
    let (in_a, in_b) = support::places(a, b)?;
    let points = self
      .player_unit(a)
      .map(|(_, unit)| unit.support_points(in_a))
      .or_else(|| Some(self.player_unit(b)?.1.support_points(in_b)))
      .ok_or(SupportError::NotInArmy { character: a })?;
    Ok(Pace::of(a, b).rank(points))
  }

  /// Lists the supports of one of the player's units that have a rank.
  ///
  /// Partners whose place in the record isn't settled are left out.
  #[must_use]
  pub fn supports_of(&self, character: Character) -> Vec<Support> {
    let unit = self.player_unit(character).map(|(_, unit)| unit);
    unit.into_iter().flat_map(supports_in).collect()
  }

  /// Returns everyone that a character has an S rank with, as far as is known.
  ///
  /// There is at most one in a save that the game made.
  #[must_use]
  pub fn spouses_of(&self, character: Character) -> Vec<Character> {
    let own = self.player_unit(character).map(|(_, unit)| unit);
    let mut spouses: Vec<Character> = own
      .into_iter()
      .flat_map(supports_in)
      .filter(|support| support.rank == SupportRank::S)
      .map(|support| support.partner)
      .collect();
    // A partner's record tells what the character's own doesn't settle.
    for (_, unit) in self.units() {
      let other = unit.character();
      let is_spouse =
        other.is_unique() && rank_in(unit, character) == Some(SupportRank::S);
      if is_spouse && !spouses.contains(&other) {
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

  /// Returns the father and mother that the save records with a child, wherever
  /// the child is.
  #[must_use]
  pub fn recorded_parents(&self, child: Character) -> Option<[Character; 2]> {
    let mut units = self.all_units();
    let unit = units.find(|u| u.character() == child)?;
    unit.parents().map(roster::Parents::characters)
  }

  /// Finds one of the player's living units by character.
  pub(crate) fn player_unit(
    &self,
    character: Character,
  ) -> Option<(UnitId, &Unit)> {
    self
      .units()
      .find(|(id, unit)| id.group.is_army() && unit.character() == character)
  }

  /// Sets the support rank between two characters, in both of their records.
  ///
  /// Points towards the next rank are kept if the pair already has the rank.
  /// Rules that depend on other characters, such as having one spouse, are in
  /// [`crate::check`].
  ///
  /// # Errors
  ///
  /// - Returns [`Error::Support`] if the characters can't have the rank, one of
  ///   them isn't in the army, or their place in a record isn't settled.
  /// - Returns [`Error::UnsupportedEdit`] if one of them is on the battle map.
  pub(crate) fn set_support(
    &mut self,
    a: Character,
    b: Character,
    rank: SupportRank,
  ) -> Result<(), Error> {
    let (in_a, in_b) = support::places(a, b)?;
    let pace = Pace::of(a, b);
    let points = pace
      .points_for(rank)
      .ok_or(SupportError::CannotMarry { a, b })?;
    let find = |character| {
      let missing = SupportError::NotInArmy { character };
      self.player_unit(character).map(|(id, _)| id).ok_or(missing)
    };
    let (unit_a, unit_b) = (find(a)?, find(b)?);
    if rank == SupportRank::S {
      for character in [a, b] {
        if self.may_have_unknown_spouse(character) {
          return Err(SupportError::UnknownSpouse { character }.into());
        }
      }
    }
    for (id, place) in [(unit_a, in_a), (unit_b, in_b)] {
      let unit = self.unit_mut(id)?;
      if pace.rank(unit.support_points(place)) != rank {
        unit.set_support_points(place, points);
      }
    }
    Ok(())
  }

  /// Returns whether a character has points for an S rank with a partner that
  /// neither record settles.
  pub(crate) fn may_have_unknown_spouse(&self, character: Character) -> bool {
    let Some((_, unit)) = self.player_unit(character) else {
      return false;
    };
    let slots = support::partners(character);
    let unsettled = (0..unit.supports().len())
      .filter(|&place| slots.get(place).copied().flatten().is_none())
      .filter(|&place| unit.support_points(place) >= support::FEWEST_S_POINTS)
      .count();
    // Those partners can be known from their own record.
    let known_from_partner = self
      .spouses_of(character)
      .iter()
      .filter(|spouse| !slots.contains(&Some(**spouse)))
      .count();
    unsettled > known_from_partner
  }
}
