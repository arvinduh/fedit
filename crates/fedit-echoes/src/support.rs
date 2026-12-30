//! Supports: the `ILER` block.
//!
//! The block has one record for each pair, wherever its two characters are.
//! Pairs from downloadable content are only in the block once it was installed.
//! Characters without conversations also help each other in battle, but the save
//! says nothing about that.

use fedit_save;
use fedit_save::SupportRank;

use crate::character::Character;
use crate::error;
use crate::save::Save;

/// Tag of the support block.
pub(crate) const TAG: fedit_save::Tag = fedit_save::Tag(*b"ILER");

/// How many points a pair needs for each rank.
///
/// The points stop one short of the next rank until its conversation was seen,
/// and go on to 98 after rank A.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Pace {
  /// Pairs that need the most.
  Slow,
  /// Pairs that need a normal number.
  Normal,
  /// Pairs that need the fewest, and that meet late in the story.
  Fast,
}

impl Pace {
  /// Returns the points for ranks C, B and A, and the number after them that is
  /// never reached.
  const fn points(self) -> [u8; 4] {
    match self {
      Self::Slow => [20, 45, 90, 99],
      Self::Normal => [15, 35, 60, 99],
      Self::Fast => [10, 25, 45, 99],
    }
  }

  /// Returns the points that a rank starts at and those where the next one
  /// does.
  fn limits(self, rank: SupportRank) -> (u8, u8) {
    let [c, b, a, end] = self.points();
    match rank {
      SupportRank::None => (0, c),
      SupportRank::C => (c, b),
      SupportRank::B => (b, a),
      SupportRank::A | SupportRank::S => (a, end),
    }
  }
}

/// Two characters who can support each other.
struct Pair {
  /// Hash of both characters' labels, one after the other.
  id: u64,
  /// The two characters, in the order of the labels.
  characters: [Character; 2],
  /// How many points they need.
  pace: Pace,
  /// Act in which each of ranks C, B and A can be reached first.
  ///
  /// Those from downloadable content don't depend on the act.
  acts: [u8; 3],
}

/// Lists pairs with their ID, pace and acts.
macro_rules! pairs {
  ($($id:literal: $a:ident, $b:ident, $pace:ident, $acts:expr;)*) => {
    &[$(Pair {
      id: $id,
      characters: [Character::$a, Character::$b],
      pace: Pace::$pace,
      acts: $acts,
    },)*]
  };
}

/// Every pair, in the order of the block.
///
/// The IDs and points are from public saves, and the acts from the Fire Emblem
/// Wiki's support pages. Those give the same points, and the ones for rank B of
/// fast pairs, which no public save shows.
const PAIRS: &[Pair] = pairs! {
  0x99BE_C746_D0F9_ECDA: Gray, Tobin, Slow, [1, 3, 4];
  0x7891_8774_6676_B148: Tobin, Kliff, Slow, [1, 3, 4];
  0x61A4_21BD_4ABA_7FC9: Alm, Clair, Slow, [1, 3, 4];
  0xA45B_20CF_E684_6D43: Gray, Clair, Slow, [1, 3, 4];
  0xEFF2_025A_4DB0_3FF2: Lukas, Clive, Slow, [1, 1, 4];
  0xFA75_5111_C53F_4369: Forsyth, Python, Slow, [1, 1, 3];
  0xF735_CB06_B88B_DF32: Clive, Mathilda, Normal, [3, 3, 4];
  0xC198_91BB_B6C8_F7CD: Clair, Delthea, Normal, [3, 3, 4];
  0xA8AF_2890_4542_8D48: Luthier, Delthea, Normal, [3, 3, 4];
  0x0583_A117_FA33_0ABD: Tatiana, Zeke, Fast, [4, 4, 4];
  0x497A_A2EC_C773_6642: Alm, Mycen, Fast, [4, 4, 4];
  0x6144_E41F_49F7_29DB: Alm, Faye, Slow, [1, 3, 4];
  0x904C_72C2_7C10_2596: Silque, Faye, Slow, [1, 1, 3];
  0x77C9_522B_3AED_F86D: Celica, Mae, Slow, [2, 2, 3];
  0x53F9_AC18_F8BC_E896: Mae, Boey, Slow, [2, 3, 4];
  0xFE86_F603_C316_77B5: Valbar, Leon, Slow, [2, 3, 4];
  0xB0CB_0EDB_FFBF_3DD5: Kamui, Leon, Slow, [2, 3, 4];
  0xA3D6_38A5_C4AD_CF5B: Palla, Catria, Normal, [3, 3, 4];
  0x9F9B_63AA_A77E_8440: Celica, Atlas, Normal, [3, 4, 4];
  0x6F85_A2A3_FC9C_6F8F: Saber, Jesse, Normal, [3, 3, 4];
  0xF346_4E5E_010A_C0F0: Genny, Sonya, Normal, [3, 3, 4];
  0x4491_EF78_A499_9D40: Jesse, Deen, Normal, [3, 3, 4];
  0x21D6_199E_8D2D_A16A: Palla, Est, Normal, [3, 3, 4];
  0x8EBA_F3A9_ED52_AA27: Catria, Est, Normal, [3, 3, 4];
  0xB7BA_810B_3CF1_601B: Celica, Nomah, Normal, [3, 3, 4];
  0x3032_8230_E019_C764: Celica, Conrad, Fast, [3, 3, 3];
  0xD9C5_CCFC_E054_7298: Yuzu, Shade, Normal, [0, 0, 0];
  0xAF9D_1FEC_E908_597C: Fernand, Clair, Normal, [0, 0, 0];
  0xD475_EC8A_15FD_220E: Lukas, Forsyth, Normal, [0, 0, 0];
  0x0099_99CD_B1BA_FF19: Lukas, Python, Normal, [0, 0, 0];
  0x8E53_DBD5_8C9C_336B: Clair, Mathilda, Normal, [0, 0, 0];
  0x4505_5575_4DC1_0CB7: Mathilda, Fernand, Normal, [0, 0, 0];
  0x19CB_819E_5580_A182: Clive, Forsyth, Normal, [0, 0, 0];
  0x45EF_2EE1_F13E_7E8D: Clive, Python, Normal, [0, 0, 0];
  0x7BCC_F5C1_135B_D1AB: Emma, Randal, Normal, [0, 0, 0];
};

/// Finds the pair that two characters are, in either order.
fn pair(a: Character, b: Character) -> Result<&'static Pair, error::Error> {
  let is_same =
    |pair: &&Pair| pair.characters == [a, b] || pair.characters == [b, a];
  let found = PAIRS.iter().find(is_same);
  found.ok_or(error::Error::CannotSupport { a, b })
}

impl Character {
  /// Returns the highest support rank this character can reach with another.
  ///
  /// That is `None` for characters who have no conversations together.
  #[must_use]
  pub fn highest_support_with(self, other: Self) -> SupportRank {
    match pair(self, other) {
      Ok(_) => SupportRank::A,
      Err(_) => SupportRank::None,
    }
  }
}

/// The support between two characters.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Support {
  /// The character that was asked for.
  pub character: Character,
  /// The other character.
  pub partner: Character,
  /// The rank they have reached.
  pub rank: SupportRank,
}

/// What the save says about one pair.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Record {
  /// Hash of both characters' labels.
  id: u64,
  /// Four bytes that are the same for every pair in a save. They aren't
  /// understood.
  shared: [u8; 4],
  /// The rank they have reached.
  rank: SupportRank,
  /// Points gained so far.
  points: u8,
  /// Points they had earlier. These are the same, or a few less for the army
  /// being played.
  earlier_points: u8,
  /// Points that the next rank needs.
  next: u8,
}

impl Record {
  /// Reads the next record.
  fn parse(cursor: &mut fedit_save::Cursor<'_>) -> Result<Self, error::Error> {
    let damaged = |source| error::Error::Block { tag: TAG, source };
    let id = u64::from_le_bytes(cursor.array().map_err(damaged)?);
    let shared = cursor.array().map_err(damaged)?;
    let [value, points, earlier_points, next] =
      cursor.array().map_err(damaged)?;
    let rank = SupportRank::ALL.get(usize::from(value)).copied();
    let rank = rank.filter(|&rank| rank < SupportRank::S);
    let rank = rank.ok_or(error::Error::UnknownValue {
      field: "support rank",
      value,
    })?;
    Ok(Self {
      id,
      shared,
      rank,
      points,
      earlier_points,
      next,
    })
  }

  /// Writes the record.
  fn write(self, bytes: &mut Vec<u8>) {
    let rank = self.rank as u8;
    bytes.extend(self.id.to_le_bytes());
    bytes.extend(self.shared);
    bytes.extend([rank, self.points, self.earlier_points, self.next]);
  }

  /// Returns whether the points are ones a pair can have at its rank.
  fn fits(self, pace: Pace) -> bool {
    let (first, next) = pace.limits(self.rank);
    (first..next).contains(&self.points)
      && self.earlier_points <= self.points
      && self.next == next
  }
}

/// The records of every pair.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Supports {
  /// Records in the order of the block.
  records: Vec<Record>,
}

impl Supports {
  /// Reads the support block.
  pub(crate) fn parse(
    index: &fedit_save::BlockIndex,
  ) -> Result<Self, error::Error> {
    let damaged = |source| error::Error::Block { tag: TAG, source };
    let mut cursor = fedit_save::Cursor::new(index.require(TAG)?.bytes());
    cursor.take(TAG.0.len()).map_err(damaged)?;
    let count = cursor.u32().map_err(damaged)?;
    let records = (0..count).map(|_| Record::parse(&mut cursor));
    let records = records.collect::<Result<_, _>>()?;
    cursor.finish().map_err(damaged)?;
    Ok(Self { records })
  }

  /// Writes the support block.
  pub(crate) fn write(&self) -> Vec<u8> {
    let mut bytes = TAG.0.to_vec();
    // Records can't be added, so the count still fits in the four bytes it came
    // from.
    let count = self.records.len().to_le_bytes();
    bytes.extend(&count[..4]);
    for record in &self.records {
      record.write(&mut bytes);
    }
    bytes
  }

  /// Returns what the save says about a pair, if it has a record.
  fn get(&self, pair: &Pair) -> Option<&Record> {
    self.records.iter().find(|record| record.id == pair.id)
  }
}

/// What the rules need to know about a pair.
pub(crate) struct Status {
  /// The two characters.
  pub(crate) characters: [Character; 2],
  /// The rank they have reached.
  pub(crate) rank: SupportRank,
  /// Points gained so far.
  pub(crate) points: u8,
  /// Whether the points are ones they can have at that rank.
  pub(crate) fits: bool,
  /// First act in which they can have that rank, or 0 if any will do.
  pub(crate) act: u8,
}

impl Save {
  /// Lists what the save says about each pair that has a record.
  pub(crate) fn supports(&self) -> impl Iterator<Item = Status> {
    PAIRS.iter().filter_map(|pair| {
      let record = self.supports.get(pair)?;
      let act = match record.rank {
        SupportRank::None => 0,
        rank => pair.acts.get(rank as usize - 1).copied().unwrap_or(0),
      };
      Some(Status {
        characters: pair.characters,
        rank: record.rank,
        points: record.points,
        fits: record.fits(pair.pace),
        act,
      })
    })
  }

  /// Returns the support rank between two characters.
  ///
  /// # Errors
  ///
  /// Fails if the two can't support each other, or only with downloadable
  /// content that the save knows nothing about.
  pub fn support(
    &self,
    a: Character,
    b: Character,
  ) -> Result<SupportRank, error::Error> {
    let record = self.supports.get(pair(a, b)?);
    let record = record.ok_or(error::Error::NoSupportRecord { a, b })?;
    Ok(record.rank)
  }

  /// Returns the highest support rank that two characters can have in the act
  /// that the story is in.
  ///
  /// # Errors
  ///
  /// Fails if the two can't support each other.
  pub fn highest_support_now(
    &self,
    a: Character,
    b: Character,
  ) -> Result<SupportRank, error::Error> {
    let acts = pair(a, b)?.acts;
    let reached = acts.iter().filter(|&&act| act <= self.act()).count();
    Ok(SupportRank::ALL[reached])
  }

  /// Lists the supports of a character that have a rank.
  #[must_use]
  pub fn supports_of(&self, character: Character) -> Vec<Support> {
    let supports = self.supports().filter_map(|status| {
      let rank = status.rank;
      let [a, b] = status.characters;
      let partner = if a == character { b } else { a };
      let is_theirs = a == character || b == character;
      (is_theirs && rank > SupportRank::None).then_some(Support {
        character,
        partner,
        rank,
      })
    });
    supports.collect()
  }

  /// Sets the support rank between two characters.
  ///
  /// Points towards the next rank are kept if the pair already has the rank.
  ///
  /// # Errors
  ///
  /// Fails if the save has no place for the rank.
  pub(crate) fn set_support(
    &mut self,
    a: Character,
    b: Character,
    rank: SupportRank,
  ) -> Result<(), error::Error> {
    let pair = pair(a, b)?;
    if rank > SupportRank::A {
      return Err(error::Error::CannotMarry { a, b });
    }
    let mut records = self.supports.records.iter_mut();
    let record = records.find(|record| record.id == pair.id);
    let record = record.ok_or(error::Error::NoSupportRecord { a, b })?;
    if record.rank != rank || !record.fits(pair.pace) {
      let (points, next) = pair.pace.limits(rank);
      record.rank = rank;
      record.points = points;
      record.earlier_points = points;
      record.next = next;
    }
    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use encoding_rs;

  use super::*;

  /// Hashes a label the way the game does.
  fn hash(label: &str) -> u64 {
    let (bytes, _, _) = encoding_rs::SHIFT_JIS.encode(label);
    let hash_by = |factor: u32| {
      bytes.iter().fold(0, |hash: u32, &byte| {
        let signed = i32::from(byte.cast_signed()).cast_unsigned();
        hash.wrapping_mul(factor).wrapping_add(signed)
      })
    };
    u64::from(hash_by(0x1F)) << 32 | u64::from(hash_by(0x25))
  }

  #[test]
  fn every_pair_hashes_to_its_id() {
    for pair in PAIRS {
      let [a, b] = pair.characters;
      let labels = [a, b].map(|of| of.label().expect("it is known"));
      assert_eq!(hash(&labels.concat()), pair.id, "{a} and {b}");
    }
  }

  #[test]
  fn every_pair_is_listed_once() {
    for pair in PAIRS {
      let [a, b] = pair.characters;
      let same = PAIRS.iter().filter(|other| {
        other.characters.contains(&a) && other.characters.contains(&b)
      });
      assert_eq!(same.count(), 1, "{a} and {b}");
      assert_eq!(a.highest_support_with(b), SupportRank::A, "{a} and {b}");
      assert_eq!(b.highest_support_with(a), SupportRank::A, "{b} and {a}");
      assert!(pair.acts.is_sorted(), "{a} and {b} get closer over time");
    }
    let none = Character::Alm.highest_support_with(Character::Celica);
    assert_eq!(none, SupportRank::None, "they have no conversations");
  }
}
