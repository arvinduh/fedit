//! Whose support each number in a unit's record is.
//!
//! A unit has one byte for each character it can support, in an order that
//! depends on the unit. The orders were worked out by comparing public saves:
//! both units of a pair store the same number. Who can support whom was checked
//! against the support lists of the Fire Emblem Wiki. Where no save settles a
//! place, it stays unknown.

use crate::character::Character;
use crate::error;

/// Lists characters by name, with `_` for a place that isn't settled.
///
/// `Corrin` at the start stands for two places: the man, then the woman.
macro_rules! slots {
  (Corrin $(, $name:tt)*) => {
    &[
      Some(Character::CorrinMale),
      Some(Character::CorrinFemale),
      $(slots!(@one $name)),*
    ]
  };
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
/// character who supports nobody.
#[expect(
  clippy::too_many_lines,
  reason = "one table with a line for each character"
)]
pub(super) const fn of(character: Character) -> &'static [Option<Character>] {
  use Character as C;
  match character {
    C::CorrinMale | C::CorrinFemale => slots![
      Ryoma, Takumi, Saizo, Kaden, Hinata, Azama, Subaki, Hayato, Jakob, Silas,
      Kaze, Xander, Leo, Benny, Keaton, Arthur, Odin, Laslow, Niles, Hinoka,
      Sakura, Rinkah, Orochi, Kagero, Hana, Setsuna, Oboro, Felicia, Azura,
      Mozu, Camilla, Elise, Charlotte, Effie, Peri, Beruka, Selena, Nyx, Shiro,
      Kiragi, Asugi, Hisame, Shigure, Dwyer, Siegbert, Forrest, Ignatius,
      Percy, Selkie, Mitama, Caeldori, Rhajat, Sophie, Midori, Velouria,
      Ophelia, Soleil, Nina, _, Izana, _, Shura, Gunter, Reina, Scarlet, Flora,
      Anna
    ],
    C::Gunter => slots![Corrin, Jakob],
    C::Felicia => slots![
      Corrin, Xander, Leo, Benny, Keaton, Arthur, Odin, Laslow, Niles, Jakob,
      Silas, Kaze, Ryoma, Takumi, Saizo, Kaden, Hinata, Azama, Subaki, Hayato,
      Hana, Peri, Flora
    ],
    C::Jakob => slots![
      Corrin, Takumi, Silas, Hinoka, Sakura, Rinkah, Orochi, Kagero, Hana,
      Setsuna, Oboro, Felicia, Azura, Mozu, Camilla, Elise, Charlotte, Effie,
      Peri, Beruka, Selena, Nyx, Gunter
    ],
    C::Rinkah => slots![
      Corrin, Ryoma, Takumi, Saizo, Kaden, Hinata, Azama, Subaki, Hayato,
      Jakob, Silas, Kaze, Benny, Keaton, Orochi, Kagero, Oboro, Charlotte
    ],
    C::Kaze => slots![
      Corrin, Saizo, Silas, Xander, Hinoka, Sakura, Rinkah, Orochi, Kagero,
      Hana, Setsuna, Oboro, Felicia, Azura, Mozu, Camilla, Elise, Charlotte,
      Effie, Peri, Beruka, Selena, Nyx
    ],
    C::Sakura => slots![
      Corrin, Ryoma, Takumi, Saizo, Kaden, Hinata, Azama, Subaki, Hayato,
      Jakob, Silas, Kaze, Xander, Leo, Hinoka, Hana, Azura, Elise
    ],
    C::Azura => slots![
      Corrin, Xander, Leo, Benny, Keaton, Arthur, Odin, Laslow, Niles, Jakob,
      Silas, Kaze, Ryoma, Takumi, Saizo, Kaden, Hinata, Azama, Subaki, Hayato,
      Hinoka, Sakura, Elise
    ],
    C::Hana => slots![
      Corrin, Ryoma, Takumi, Saizo, Kaden, Hinata, Azama, Subaki, Hayato,
      Jakob, Silas, Kaze, Laslow, Keaton, Sakura, Setsuna, Felicia, Effie
    ],
    C::Subaki => slots![
      Corrin, Azama, Saizo, Hinata, Niles, Hinoka, Sakura, Rinkah, Orochi,
      Kagero, Hana, Setsuna, Oboro, Felicia, Azura, Mozu, Selena, Nyx
    ],
    C::Silas => slots![
      Corrin, Ryoma, Jakob, Kaze, Hinoka, Sakura, Rinkah, Orochi, Kagero, Hana,
      Setsuna, Oboro, Felicia, Azura, Mozu, Camilla, Elise, Charlotte, Effie,
      Peri, Beruka, Selena, Nyx
    ],
    C::Saizo => slots![
      Corrin, Ryoma, Subaki, Kaze, Laslow, Hinoka, Sakura, Rinkah, Orochi,
      Kagero, Hana, Setsuna, Oboro, Felicia, Azura, Mozu, Charlotte, Beruka
    ],
    C::Orochi => slots![
      Corrin, Ryoma, Takumi, Saizo, Kaden, Hinata, Azama, Subaki, Hayato,
      Jakob, Silas, Kaze, Laslow, Odin, Rinkah, Kagero, Oboro, Nyx
    ],
    C::Hinoka => slots![
      Corrin, Ryoma, Takumi, Saizo, Kaden, Hinata, Azama, Subaki, Hayato,
      Jakob, Silas, Kaze, Xander, Leo, Sakura, Setsuna, Azura, Camilla
    ],
    C::Azama => slots![
      Corrin, Kaden, Subaki, Hayato, Arthur, Hinoka, Sakura, Rinkah, Orochi,
      Kagero, Hana, Setsuna, Oboro, Felicia, Azura, Mozu, Effie, Beruka
    ],
    C::Setsuna => slots![
      Corrin, Ryoma, Takumi, Saizo, Kaden, Hinata, Azama, Subaki, Hayato,
      Jakob, Silas, Kaze, Niles, Arthur, Hinoka, Kagero, Hana, Selena
    ],
    C::Hayato => slots![
      Corrin, Kaden, Azama, Benny, Hinoka, Sakura, Rinkah, Orochi, Kagero,
      Hana, Setsuna, Oboro, Felicia, Azura, Mozu, Effie, Nyx, Fuga
    ],
    C::Oboro => slots![
      Corrin, Ryoma, Takumi, Saizo, Kaden, Hinata, Azama, Subaki, Hayato,
      Jakob, Silas, Kaze, Benny, Niles, Orochi, Rinkah, Mozu, Beruka
    ],
    C::Hinata => slots![
      Corrin, Takumi, Kaden, Subaki, Odin, Hinoka, Sakura, Rinkah, Orochi,
      Kagero, Hana, Setsuna, Oboro, Felicia, Azura, Mozu, Peri, Selena
    ],
    C::Takumi => slots![
      Corrin, Ryoma, Hinata, Jakob, Leo, Hinoka, Sakura, Rinkah, Orochi,
      Kagero, Hana, Setsuna, Oboro, Felicia, Azura, Mozu, Camilla, Elise
    ],
    C::Kagero => slots![
      Corrin, Ryoma, Takumi, Saizo, Kaden, Hinata, Azama, Subaki, Hayato,
      Jakob, Silas, Kaze, Odin, Arthur, Orochi, Rinkah, Setsuna, Peri
    ],
    C::Reina | C::Scarlet | C::Shura | C::Izana | C::Yukimura | C::Anna => {
      slots![Corrin]
    }
    C::Kaden => slots![
      Corrin, Hinata, Azama, Hayato, Keaton, Hinoka, Sakura, Rinkah, Orochi,
      Kagero, Hana, Setsuna, Oboro, Felicia, Azura, Mozu, Charlotte, Peri
    ],
    C::Ryoma => slots![
      Corrin, Takumi, Saizo, Silas, Xander, Hinoka, Sakura, Rinkah, Orochi,
      Kagero, Hana, Setsuna, Oboro, Felicia, Azura, Mozu, Camilla, Elise
    ],
    C::Elise => slots![
      Corrin, Xander, Leo, Benny, Keaton, Arthur, Odin, Laslow, Niles, Jakob,
      Silas, Kaze, Ryoma, Takumi, Camilla, Azura, Sakura, Effie
    ],
    C::Arthur => slots![
      Corrin, Benny, _, Azama, Niles, Kagero, Setsuna, Felicia, Azura, Mozu,
      Camilla, Elise, Charlotte, Effie, Peri, Beruka, Selena, Nyx
    ],
    C::Effie => slots![
      Corrin, Xander, Leo, Benny, Keaton, Arthur, Odin, Laslow, Niles, Jakob,
      Silas, Kaze, Hayato, Azama, Elise, Mozu, Hana, Nyx
    ],
    C::Odin => slots![
      Corrin, Leo, Hinata, Laslow, Niles, Orochi, Kagero, Felicia, Azura, Mozu,
      Camilla, Elise, Charlotte, Effie, Peri, Beruka, Selena, Nyx
    ],
    C::Niles => slots![
      Corrin, Leo, Odin, Arthur, Subaki, Setsuna, Oboro, Felicia, Azura, Mozu,
      Camilla, Elise, Charlotte, Effie, Peri, Beruka, Selena, Nyx
    ],
    C::Nyx => slots![
      Corrin, Xander, Leo, Benny, Keaton, Arthur, Odin, Laslow, Niles, Jakob,
      Silas, Kaze, Hayato, Subaki, Mozu, _, Effie, Orochi
    ],
    C::Camilla => slots![
      Corrin, Xander, Leo, Benny, Keaton, Arthur, Odin, Laslow, Niles, Jakob,
      Silas, Kaze, Ryoma, Takumi, Hinoka, Elise, Beruka, Selena
    ],
    C::Selena => slots![
      Corrin, Xander, Leo, Benny, Keaton, Arthur, Odin, Laslow, Niles, Jakob,
      Silas, Kaze, Subaki, Hinata, Camilla, Beruka, Peri, Setsuna
    ],
    C::Beruka => slots![
      Corrin, Xander, Leo, Benny, Keaton, Arthur, Odin, Laslow, Niles, Jakob,
      Silas, Kaze, Azama, Saizo, Camilla, _, Oboro, Selena
    ],
    C::Laslow => slots![
      Corrin, Xander, Odin, _, Saizo, Orochi, Hana, Felicia, Azura, Mozu,
      Camilla, Elise, Charlotte, Effie, Peri, Beruka, Selena, Nyx
    ],
    C::Peri => slots![
      Corrin, Xander, Leo, Benny, Keaton, Arthur, Odin, Laslow, Niles, Jakob,
      Silas, Kaze, Hinata, Kaden, Felicia, Charlotte, Kagero, Selena
    ],
    C::Benny => slots![
      Corrin, Hayato, _, Arthur, Rinkah, Oboro, Felicia, Azura, Mozu, Camilla,
      Elise, Charlotte, Effie, Peri, Beruka, Selena, Nyx
    ],
    C::Charlotte => slots![
      Corrin, Xander, Leo, Benny, Keaton, Arthur, Odin, Laslow, Niles, Jakob,
      Silas, Kaze, Saizo, Kaden, Rinkah, Peri, _, _
    ],
    C::Leo => slots![
      Corrin, Xander, Takumi, Odin, Niles, Hinoka, Sakura, Felicia, Azura,
      Mozu, Camilla, Elise, Charlotte, Effie, Peri, Beruka, Selena, Nyx
    ],
    C::Keaton => slots![
      Corrin, _, Kaden, _, _, Rinkah, Hana, Felicia, Azura, Mozu, Camilla,
      Elise, Charlotte, Effie, Peri, Beruka, Selena, Nyx
    ],
    C::Xander => slots![
      Corrin, Kaze, Ryoma, Leo, Laslow, Hinoka, Sakura, Felicia, Azura, Mozu,
      Camilla, Elise, Charlotte, Effie, Peri, Beruka, Selena, Nyx
    ],
    C::Fuga => slots![Corrin, Hayato],
    C::Flora => slots![Corrin, Felicia],
    C::Mozu => slots![
      Corrin, Xander, Leo, Benny, Keaton, Arthur, Odin, Laslow, Niles, Jakob,
      Silas, Kaze, Ryoma, Takumi, Saizo, Kaden, Hinata, Azama, Subaki, Hayato,
      Oboro, Effie, Nyx
    ],
    C::KanaMale => slots![
      _, _, _, Selkie, Mitama, Caeldori, Rhajat, Sophie, Midori, Velouria,
      Ophelia, Soleil, Nina
    ],
    C::KanaFemale => slots![
      Shiro, Kiragi, Asugi, Hisame, Shigure, Dwyer, Siegbert, Forrest,
      Ignatius, Percy, Midori, _, _, _
    ],
    C::Shigure => slots![
      Corrin, _, _, Selkie, Mitama, Caeldori, Rhajat, Sophie, Midori,
      KanaFemale, Velouria, Ophelia, Soleil, Nina
    ],
    C::Dwyer => slots![
      Corrin, Asugi, _, _, Selkie, Mitama, Caeldori, Rhajat, Sophie, Midori,
      KanaFemale, Velouria, Ophelia, Soleil, Nina
    ],
    C::Sophie => slots![
      Corrin, Shiro, Kiragi, Asugi, Hisame, Shigure, Dwyer, KanaMale, Siegbert,
      Forrest, Ignatius, Percy, _, _, Soleil
    ],
    C::Midori => slots![
      Corrin, Shiro, Kiragi, Asugi, Hisame, Shigure, Dwyer, KanaMale, Siegbert,
      Forrest, Ignatius, Percy, _, KanaFemale, Ophelia
    ],
    C::Shiro => slots![
      Corrin, Kiragi, _, _, _, Selkie, Mitama, Caeldori, Rhajat, Sophie,
      Midori, KanaFemale, _, _
    ],
    C::Kiragi => slots![
      Corrin, Shiro, _, _, _, Selkie, Mitama, Caeldori, Rhajat, Sophie, Midori,
      KanaFemale, _, _
    ],
    C::Asugi => slots![
      Corrin, _, _, Dwyer, Ignatius, Selkie, Mitama, Caeldori, Rhajat, Sophie,
      Midori, KanaFemale, _, _
    ],
    C::Selkie => slots![
      Corrin, Shiro, Kiragi, Asugi, Hisame, Shigure, Dwyer, KanaMale, _, _, _,
      _, _, Velouria
    ],
    C::Hisame => slots![
      Corrin, _, _, _, _, Selkie, Mitama, Caeldori, Rhajat, Sophie, Midori,
      KanaFemale, _, _
    ],
    C::Mitama => slots![
      Corrin, Shiro, Kiragi, Asugi, Hisame, Shigure, Dwyer, KanaMale, _, _, _,
      _, _, Soleil
    ],
    C::Caeldori => slots![
      Corrin, Shiro, Kiragi, Asugi, Hisame, Shigure, Dwyer, KanaMale, _, _, _,
      _, _, Nina
    ],
    C::Rhajat => slots![
      Corrin, Shiro, Kiragi, Asugi, Hisame, Shigure, Dwyer, KanaMale, _, _, _,
      _, _, Ophelia
    ],
    C::Siegbert | C::Forrest | C::Percy => slots![
      Corrin, _, _, _, _, _, _, Sophie, Midori, KanaFemale, Velouria, Ophelia,
      Soleil, Nina
    ],
    C::Ignatius => slots![
      Corrin, _, _, Asugi, _, _, _, Sophie, Midori, KanaFemale, Velouria,
      Ophelia, Soleil, Nina
    ],
    C::Velouria => slots![
      Corrin, Siegbert, Forrest, Ignatius, Percy, Shigure, Dwyer, KanaMale, _,
      _, _, _, Selkie, _
    ],
    C::Ophelia => slots![
      Corrin, Siegbert, Forrest, Ignatius, Percy, Shigure, Dwyer, KanaMale, _,
      _, Midori, Rhajat, Soleil
    ],
    C::Soleil => slots![
      Corrin, Siegbert, Forrest, Ignatius, Percy, Shigure, Dwyer, KanaMale, _,
      _, Ophelia, Sophie, Mitama, _
    ],
    C::Nina => slots![
      Corrin, Siegbert, Forrest, Ignatius, Percy, Shigure, Dwyer, KanaMale, _,
      _, _, _, Caeldori
    ],
    C::CastleLilith | C::Marth | C::Ike | C::Lucina | C::Robin => &[],
  }
}

/// Pairs who can support each other, but whose places aren't settled.
///
/// In every known save, they have as many points as another pair that could be
/// in the same place.
const UNSETTLED: &[(Character, Character)] = {
  use Character as C;
  &[
    (C::CorrinMale, C::Fuga),
    (C::CorrinMale, C::Yukimura),
    (C::CorrinFemale, C::Fuga),
    (C::CorrinFemale, C::Yukimura),
    (C::Arthur, C::Keaton),
    (C::Benny, C::Keaton),
    (C::Laslow, C::Keaton),
    (C::Beruka, C::Charlotte),
    (C::Nyx, C::Charlotte),
    (C::KanaMale, C::Shiro),
    (C::KanaMale, C::Siegbert),
    (C::KanaMale, C::Percy),
    (C::KanaFemale, C::Selkie),
    (C::KanaFemale, C::Mitama),
    (C::KanaFemale, C::Velouria),
    (C::Shigure, C::Hisame),
    (C::Shigure, C::Forrest),
    (C::Dwyer, C::Kiragi),
    (C::Dwyer, C::Percy),
    (C::Sophie, C::Caeldori),
    (C::Sophie, C::Velouria),
    (C::Midori, C::Selkie),
    (C::Shiro, C::Asugi),
    (C::Shiro, C::Siegbert),
    (C::Shiro, C::Ophelia),
    (C::Shiro, C::Nina),
    (C::Kiragi, C::Hisame),
    (C::Kiragi, C::Forrest),
    (C::Kiragi, C::Velouria),
    (C::Kiragi, C::Soleil),
    (C::Asugi, C::Hisame),
    (C::Asugi, C::Soleil),
    (C::Asugi, C::Nina),
    (C::Selkie, C::Rhajat),
    (C::Selkie, C::Forrest),
    (C::Selkie, C::Ignatius),
    (C::Hisame, C::Velouria),
    (C::Hisame, C::Percy),
    (C::Hisame, C::Ophelia),
    (C::Mitama, C::Caeldori),
    (C::Mitama, C::Rhajat),
    (C::Mitama, C::Siegbert),
    (C::Mitama, C::Percy),
    (C::Caeldori, C::Rhajat),
    (C::Caeldori, C::Siegbert),
    (C::Caeldori, C::Ignatius),
    (C::Rhajat, C::Forrest),
    (C::Rhajat, C::Percy),
    (C::Siegbert, C::Forrest),
    (C::Siegbert, C::Ignatius),
    (C::Forrest, C::Ignatius),
    (C::Ignatius, C::Percy),
    (C::Velouria, C::Nina),
    (C::Soleil, C::Nina),
  ]
};

/// Returns the place of `partner` among a character's support bytes, if it is
/// settled.
pub(super) fn place(character: Character, partner: Character) -> Option<usize> {
  let slots = of(character).iter();
  let mut slots = slots.enumerate();
  slots.find_map(|(place, slot)| (*slot == Some(partner)).then_some(place))
}

/// Returns whether two characters can support each other, but the saves don't
/// settle where.
pub(super) fn is_unsettled(a: Character, b: Character) -> bool {
  UNSETTLED.contains(&(a, b)) || UNSETTLED.contains(&(b, a))
}

/// Returns where each of two characters stores their support: the place in the
/// record of `a`, then the one in the record of `b`.
///
/// # Errors
///
/// Returns [`error::Error::UnknownSupport`] if one of the places isn't settled,
/// or [`error::Error::CannotSupport`] if the two don't support each other.
pub(super) fn places(
  a: Character,
  b: Character,
) -> Result<(usize, usize), error::Error> {
  match (place(a, b), place(b, a)) {
    (Some(in_a), Some(in_b)) => Ok((in_a, in_b)),
    _ if is_unsettled(a, b) => Err(error::Error::UnknownSupport { a, b }),
    _ => Err(error::Error::CannotSupport { a, b }),
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn settled_places_agree_with_each_other() {
    let mut pairs = 0;
    for &a in Character::ALL {
      let slots = of(a);
      for (index, slot) in slots.iter().enumerate() {
        let Some(b) = *slot else {
          continue;
        };
        assert_ne!(a, b, "{a} can't support themselves");
        assert!(!slots[..index].contains(slot), "{a} lists {b} twice");
        if is_unsettled(a, b) {
          // Only one of the two has a settled place for the other.
          assert_eq!(place(b, a), None, "{a} and {b} are settled");
        } else {
          let (in_a, in_b) = places(a, b).expect("both list each other");
          assert_eq!((in_a, of(b)[in_b]), (index, Some(a)), "{a} and {b}");
          pairs += 1;
        }
      }
    }
    assert_eq!(pairs, 2 * 563, "each pair counts twice");
  }

  #[test]
  fn every_unsettled_place_is_accounted_for() {
    for &character in Character::ALL {
      let places = of(character).iter().filter(|slot| slot.is_none());
      let missing = Character::ALL.iter().filter(|&&other| {
        is_unsettled(character, other) && place(character, other).is_none()
      });
      assert_eq!(places.count(), missing.count(), "{character:?}");
    }
  }

  #[test]
  fn pairs_without_a_place() {
    use Character as C;
    for (a, b) in [
      (C::Xander, C::Xander),
      (C::CorrinMale, C::CorrinFemale),
      (C::CorrinMale, C::KanaFemale),
      (C::Ryoma, C::Shiro),
      (C::Leo, C::Marth),
    ] {
      let refused = places(a, b);
      assert!(
        matches!(refused, Err(error::Error::CannotSupport { .. })),
        "{a} and {b}: {refused:?}"
      );
    }
    for (a, b) in [(C::Shiro, C::Asugi), (C::Fuga, C::CorrinMale)] {
      let refused = places(a, b);
      assert!(
        matches!(refused, Err(error::Error::UnknownSupport { .. })),
        "{a} and {b}: {refused:?}"
      );
    }
  }
}
