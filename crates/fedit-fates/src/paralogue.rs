//! Paralogues, and the children who join in them.
//!
//! In every public save, a child's paralogue is open exactly when the parent who
//! is always the same is married, and completed exactly when the child is in the
//! army. The only thing that differs between an open and a locked one is its
//! state.

use crate::chapter::Chapter;
use crate::chapter::ChapterId;
use crate::character::Character;
use crate::error;
use crate::save::Save;
pub use crate::world_map::ParalogueState;

/// Number of the last paralogue. Which of them exist depends on the story.
pub(crate) const PARALOGUE_COUNT: u8 = 22;

/// The paralogue in which Kana joins.
const KANAS: u8 = 2;

/// The chapters after which the first paralogue opens, one for each story.
///
/// No known save has a child's paralogue open before that either.
const CHAPTERS_BEFORE: [Chapter; 3] = [
  Chapter::Birthright7,
  Chapter::Conquest7,
  Chapter::Revelation7,
];

/// What a paralogue is waiting for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ParalogueNeed {
  /// Nothing: the story has reached it.
  Nothing,
  /// The reason why it can't be open yet.
  Missing(String),
  /// The save doesn't tell.
  Unknown,
}

impl Character {
  /// Returns the parent who is the same in every playthrough, for a child.
  #[must_use]
  pub const fn primary_parent(self) -> Option<Self> {
    Some(match self {
      Self::KanaMale => Self::CorrinFemale,
      Self::KanaFemale => Self::CorrinMale,
      Self::Shigure => Self::Azura,
      Self::Dwyer => Self::Jakob,
      Self::Sophie => Self::Silas,
      Self::Midori => Self::Kaze,
      Self::Shiro => Self::Ryoma,
      Self::Kiragi => Self::Takumi,
      Self::Asugi => Self::Saizo,
      Self::Selkie => Self::Kaden,
      Self::Hisame => Self::Hinata,
      Self::Mitama => Self::Azama,
      Self::Caeldori => Self::Subaki,
      Self::Rhajat => Self::Hayato,
      Self::Siegbert => Self::Xander,
      Self::Forrest => Self::Leo,
      Self::Ignatius => Self::Benny,
      Self::Velouria => Self::Keaton,
      Self::Percy => Self::Arthur,
      Self::Ophelia => Self::Odin,
      Self::Soleil => Self::Laslow,
      Self::Nina => Self::Niles,
      _ => return None,
    })
  }

  /// Returns the number of the paralogue in which this child joins.
  #[must_use]
  pub const fn paralogue(self) -> Option<u8> {
    Some(match self {
      Self::KanaMale | Self::KanaFemale => KANAS,
      Self::Shigure => 3,
      Self::Dwyer => 4,
      Self::Sophie => 5,
      Self::Midori => 6,
      Self::Shiro => 7,
      Self::Kiragi => 8,
      Self::Asugi => 9,
      Self::Selkie => 10,
      Self::Hisame => 11,
      Self::Mitama => 12,
      Self::Caeldori => 13,
      Self::Rhajat => 14,
      Self::Siegbert => 15,
      Self::Forrest => 16,
      Self::Ignatius => 17,
      Self::Velouria => 18,
      Self::Percy => 19,
      Self::Ophelia => 20,
      Self::Soleil => 21,
      Self::Nina => 22,
      _ => return None,
    })
  }
}

/// Returns a paralogue's place among the chapters.
fn chapter(paralogue: u8) -> Option<ChapterId> {
  let ChapterId(first) = Chapter::Paralogue1.id();
  let is_known = (1..=PARALOGUE_COUNT).contains(&paralogue);
  is_known.then(|| ChapterId(first + paralogue - 1))
}

impl Save {
  /// Returns the state of a paralogue.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::NoSuchParalogue`] if this story has none with the
  /// number.
  pub fn paralogue(&self, number: u8) -> Result<ParalogueState, error::Error> {
    let state = chapter(number).and_then(|chapter| self.map.state(chapter));
    state.ok_or(error::Error::NoSuchParalogue { number })
  }

  /// Lists the number and state of every paralogue of this story.
  pub fn paralogues(&self) -> impl Iterator<Item = (u8, ParalogueState)> {
    let numbers = 1..=PARALOGUE_COUNT;
    numbers.filter_map(|number| Some((number, self.paralogue(number).ok()?)))
  }

  /// Sets the state of a paralogue.
  ///
  /// Whether the story allows the state is up to [`crate::check`].
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::NoSuchParalogue`] if this story has none with the
  /// number.
  pub(crate) fn set_paralogue(
    &mut self,
    number: u8,
    state: ParalogueState,
  ) -> Result<(), error::Error> {
    match chapter(number) {
      Some(chapter) if self.map.set_state(chapter, state) => Ok(()),
      _ => Err(error::Error::NoSuchParalogue { number }),
    }
  }

  /// Returns the child that joins in a paralogue, if any.
  ///
  /// Kana's gender is the other one than Corrin's.
  #[must_use]
  pub fn paralogue_child(&self, paralogue: u8) -> Option<Character> {
    if paralogue != KANAS {
      let mut children = Character::ALL.iter().copied();
      return children.find(|child| child.paralogue() == Some(paralogue));
    }
    // There can be another player's Corrin too, who isn't married.
    let has = |corrin| self.supporter(corrin).is_ok();
    let is_married = |corrin| self.spouse_of(corrin).is_some();
    let (man, woman) = (Character::CorrinMale, Character::CorrinFemale);
    let is_man = has(man) && (!has(woman) || !is_married(woman));
    Some(if is_man {
      Character::KanaFemale
    } else {
      Character::KanaMale
    })
  }

  /// Returns what a paralogue is still waiting for.
  #[must_use]
  pub fn paralogue_need(&self, paralogue: u8) -> ParalogueNeed {
    let mut cleared = self.cleared_chapters().iter();
    let is_reached = cleared.any(|cleared| {
      let chapter = cleared.chapter().known();
      chapter.is_some_and(|chapter| CHAPTERS_BEFORE.contains(&chapter))
    });
    if !is_reached {
      return ParalogueNeed::Missing("chapter 7 isn't done".to_string());
    }
    let child = self.paralogue_child(paralogue);
    let Some(parent) = child.and_then(Character::primary_parent) else {
      return ParalogueNeed::Nothing;
    };
    if self.spouse_of(parent).is_some() || self.unnamed_spouses(parent) > 0 {
      return ParalogueNeed::Nothing;
    }
    match self.supporter(parent) {
      Err(error::Error::SeveralUnits { .. }) => ParalogueNeed::Unknown,
      _ => ParalogueNeed::Missing(format!("{parent} isn't married")),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn children_have_a_parent_and_a_paralogue() {
    let children = Character::ALL.iter().copied();
    let children: Vec<Character> = children
      .filter(|child| child.primary_parent().is_some())
      .collect();
    assert_eq!(children.len(), 22, "Kana counts twice");
    let mut numbers: Vec<u8> = children
      .iter()
      .filter_map(|child| child.paralogue())
      .collect();
    assert_eq!(numbers.len(), 22, "each has one");
    numbers.dedup();
    assert!(numbers.is_sorted(), "in the order of the characters");
    assert_eq!(numbers, (2..=22).collect::<Vec<_>>(), "all but the first");
  }

  #[test]
  fn paralogues_are_chapters() {
    let known = |number| chapter(number).and_then(ChapterId::known);
    assert_eq!(known(0), None, "they count from 1");
    assert_eq!(known(1), Some(Chapter::Paralogue1), "the first");
    assert_eq!(known(22), Some(Chapter::Paralogue22), "the last");
    assert_eq!(known(23), None, "an invasion");
  }
}
