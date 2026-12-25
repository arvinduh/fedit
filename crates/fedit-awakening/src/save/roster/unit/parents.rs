//! The parents that a save records with each child.
//!
//! The record follows the child's own and stays the same whatever happens to the
//! parents' support later.

use crate::save::avatar::StatFocus;
use crate::save::roster::unit::character::Character;

/// Length of the record.
pub(crate) const RECORD_LEN: usize = 0x25;

/// Offset of the father in the record.
const FATHER: usize = 3;

/// Offset of the mother in the record.
const MOTHER: usize = 20;

/// One parent of a child.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Parent {
  /// Who the parent is.
  pub character: Character,
  /// Copy of Robin's asset, or `Unknown(0)` for any other parent.
  pub asset: StatFocus,
  /// Copy of Robin's flaw, or `Unknown(0)` for any other parent.
  pub flaw: StatFocus,
}

impl Parent {
  /// Reads the parent at `offset` in a record.
  fn from_record(record: &[u8; RECORD_LEN], offset: usize) -> Self {
    let id = u16::from_le_bytes([record[offset], record[offset + 1]]);
    Self {
      character: Character::from_raw(id),
      asset: StatFocus::from_raw(record[offset + 2]),
      flaw: StatFocus::from_raw(record[offset + 3]),
    }
  }

  /// Writes the asset and flaw to the parent at `offset` in a record.
  fn write_stats(self, record: &mut [u8], offset: usize) {
    record[offset + 2] = self.asset.raw_id();
    record[offset + 3] = self.flaw.raw_id();
  }
}

/// Both parents of a child.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Parents {
  /// The father.
  pub father: Parent,
  /// The mother.
  pub mother: Parent,
}

impl Parents {
  /// Reads the parents from a child's record.
  pub(crate) fn from_record(record: &[u8; RECORD_LEN]) -> Self {
    Self {
      father: Parent::from_record(record, FATHER),
      mother: Parent::from_record(record, MOTHER),
    }
  }

  /// Writes the parents' assets and flaws, the only part that edits change.
  pub(crate) fn write_stats(&self, record: &mut [u8]) {
    self.father.write_stats(record, FATHER);
    self.mother.write_stats(record, MOTHER);
  }

  /// Returns who the parents are, father first.
  #[must_use]
  pub const fn characters(&self) -> [Character; 2] {
    [self.father.character, self.mother.character]
  }

  /// Returns whether two children have a parent in common.
  #[must_use]
  pub fn are_shared_with(&self, other: &Self) -> bool {
    let theirs = other.characters();
    self.characters().iter().any(|c| theirs.contains(c))
  }

  /// Copies Robin's asset and flaw to the parent that is Robin, if any.
  pub(crate) fn set_robin_stats(&mut self, asset: StatFocus, flaw: StatFocus) {
    for parent in [&mut self.father, &mut self.mother] {
      if parent.character.is_robin() {
        parent.asset = asset;
        parent.flaw = flaw;
      }
    }
  }
}
