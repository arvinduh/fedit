//! What players choose for their avatar.
//!
//! Owns the section that only avatars have, and changing it wherever the save
//! has it: with the unit, in the castle, and in part with the avatar's children
//! and in the file select header.

use std::ops;

pub use fedit_save::Rgb;
use fedit_save::text;

use crate::castle;
use crate::error;
use crate::roster::UnitId;
use crate::save::Save;
use crate::stat::StatKind;
use crate::support;
use crate::unit::Unit;

/// Length of the section.
pub(crate) const LEN: usize = 0x2C;

/// Place of the name, without the null that always follows it.
const NAME: ops::Range<usize> = 0x00..0x18;

/// Offset of the boon, and of the bane after it.
const BOON: usize = 0x1A;

/// Offset of the build. The class that Heart Seals offer and the gender come
/// before it.
const BUILD: usize = 0x1F;

/// Offset of the face.
const FACE: usize = 0x20;

/// Offset of the hair style.
const HAIR: usize = 0x21;

/// Offset of the hair color.
const HAIR_COLOR: usize = 0x22;

/// Offset of the hair decoration.
const DECORATION: usize = 0x26;

/// Offset of the voice.
const VOICE: usize = 0x28;

/// Offset of the month of birth, and of the day after it.
const BIRTHDAY: usize = 0x29;

/// What a player chose for their avatar.
///
/// The numbers of the looks are places in the game's lists, from 0. Which one is
/// which hasn't been compared with the game itself.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AvatarCustomization {
  /// Name, up to [`Self::MAX_NAME_LEN`] UTF-16 units long.
  pub name: String,
  /// Stat the avatar is good at, or `None` if the number isn't one of a stat.
  pub boon: Option<StatKind>,
  /// Stat the avatar is bad at, or `None` if the number isn't one of a stat.
  pub bane: Option<StatKind>,
  /// Build, 0 or 1.
  pub build: u8,
  /// Face, up to 6.
  pub face: u8,
  /// Hair style, up to 11.
  pub hair: u8,
  /// Hair color.
  pub hair_color: Rgb,
  /// Hair decoration, up to 5. 0 is none, which is all that men can have.
  pub decoration: u8,
  /// Voice, up to 2.
  pub voice: u8,
  /// Month of birth, from 1 to 12.
  pub birthday_month: u8,
  /// Day of birth, from 1.
  pub birthday_day: u8,
}

impl AvatarCustomization {
  /// Longest name there is room for, in UTF-16 units.
  pub const MAX_NAME_LEN: usize = 12;

  /// Checks that there is a place for the name.
  fn check_name(&self) -> Result<(), error::Error> {
    let (len, max) = (self.name.encode_utf16().count(), Self::MAX_NAME_LEN);
    if len == 0 || len > max || self.name.contains('\0') {
      return Err(error::Error::InvalidName { max });
    }
    Ok(())
  }
}

/// The section that only avatars have.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Avatar {
  /// Section bytes.
  bytes: [u8; LEN],
}

impl Avatar {
  /// Reads the section.
  pub(crate) const fn new(bytes: [u8; LEN]) -> Self {
    Self { bytes }
  }

  /// Returns the section bytes.
  pub(crate) const fn bytes(&self) -> &[u8; LEN] {
    &self.bytes
  }

  /// Returns the avatar's name.
  #[must_use]
  pub fn name(&self) -> String {
    text::read_utf16le(&self.bytes[NAME])
  }

  /// Returns what the player chose.
  #[must_use]
  pub fn choices(&self) -> AvatarCustomization {
    let [boon, bane] = self.traits().map(stat_of);
    let color = [0, 1, 2].map(|part| self.bytes[HAIR_COLOR + part]);
    AvatarCustomization {
      name: self.name(),
      boon,
      bane,
      build: self.bytes[BUILD],
      face: self.bytes[FACE],
      hair: self.bytes[HAIR],
      hair_color: Rgb::from_raw(color),
      decoration: self.bytes[DECORATION],
      voice: self.bytes[VOICE],
      birthday_month: self.bytes[BIRTHDAY],
      birthday_day: self.bytes[BIRTHDAY + 1],
    }
  }

  /// Returns the numbers of the boon and bane.
  pub(crate) const fn traits(&self) -> [u8; 2] {
    [self.bytes[BOON], self.bytes[BOON + 1]]
  }

  /// Returns whether this is another copy of the same player's avatar.
  ///
  /// The looks don't count, because the game lets players change some of them.
  pub(crate) fn is_same_player(&self, other: &Self) -> bool {
    let before_looks = ..BUILD;
    let birthday = BIRTHDAY..BIRTHDAY + 2;
    self.bytes[before_looks] == other.bytes[before_looks]
      && self.bytes[birthday.clone()] == other.bytes[birthday]
  }

  /// Writes what differs between two sets of choices, and leaves the rest alone.
  pub(crate) fn change(
    &mut self,
    old: &AvatarCustomization,
    new: &AvatarCustomization,
  ) {
    if new.name != old.name {
      text::write_utf16le(&mut self.bytes[NAME], &new.name);
    }
    for (at, new, old) in
      [(BOON, new.boon, old.boon), (BOON + 1, new.bane, old.bane)]
    {
      if new != old {
        self.bytes[at] = number_of(new);
      }
    }
    if new.hair_color != old.hair_color {
      let place = &mut self.bytes[HAIR_COLOR..HAIR_COLOR + 3];
      place.copy_from_slice(&new.hair_color.to_raw());
    }
    for (at, new, old) in [
      (BUILD, new.build, old.build),
      (FACE, new.face, old.face),
      (HAIR, new.hair, old.hair),
      (DECORATION, new.decoration, old.decoration),
      (VOICE, new.voice, old.voice),
      (BIRTHDAY, new.birthday_month, old.birthday_month),
      (BIRTHDAY + 1, new.birthday_day, old.birthday_day),
    ] {
      if new != old {
        self.bytes[at] = new;
      }
    }
  }
}

/// Returns the stat that a boon or bane is about.
fn stat_of(number: u8) -> Option<StatKind> {
  let mut all = StatKind::ALL.into_iter();
  all.find(|&stat| number_of(Some(stat)) == number)
}

/// Returns the number of a boon or bane, which counts from 1.
fn number_of(stat: Option<StatKind>) -> u8 {
  let place = stat.map_or(0, |stat| stat.place() + 1);
  u8::try_from(place).unwrap_or(0)
}

/// Returns how much a boon and a bane change the maximum HP.
///
/// See <https://fireemblemwiki.org/wiki/Corrin/Stats>. The current HP in public
/// saves agrees about the boon.
fn hp_of(of: &AvatarCustomization) -> i16 {
  let boon = if of.boon == Some(StatKind::Hp) { 3 } else { 0 };
  let bane = if of.bane == Some(StatKind::Hp) { -2 } else { 0 };
  boon + bane
}

impl Save {
  /// Returns where the player's own avatar is, or `None` if that isn't clear.
  ///
  /// Those from the castles of other players have no supports. If there are
  /// several with supports, it is the one named in the file select header.
  #[must_use]
  pub fn avatar_id(&self) -> Option<UnitId> {
    let own = self.units().filter_map(|(id, unit)| {
      let character = unit.character().known()?;
      let avatar = unit.avatar()?;
      let is_own =
        character.is_corrin() && support::has_supports(character, unit);
      is_own.then(|| (id, avatar.name()))
    });
    let own: Vec<_> = own.collect();
    let shown = self.preview().avatar_name();
    let mut named = own.iter().filter(|(_, name)| *name == shown);
    match (named.next(), own.as_slice()) {
      (Some(&(id, _)), _) | (None, &[(id, _)]) => Some(id),
      _ => None,
    }
  }

  /// Returns the player's own avatar.
  fn own_avatar(&self) -> Result<(UnitId, &Unit, &Avatar), error::Error> {
    let found = self.avatar_id().and_then(|id| {
      let unit = self.unit(id)?;
      Some((id, unit, unit.avatar()?))
    });
    found.ok_or(error::Error::AvatarNotFound)
  }

  /// Returns what the player chose for their avatar.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::AvatarNotFound`] if it isn't clear which unit the
  /// player's own avatar is.
  pub fn avatar(&self) -> Result<AvatarCustomization, error::Error> {
    let (_, _, avatar) = self.own_avatar()?;
    Ok(avatar.choices())
  }

  /// Sets what the player chose for their avatar.
  pub(crate) fn set_avatar(
    &mut self,
    new: &AvatarCustomization,
  ) -> Result<(), error::Error> {
    let (id, unit, &avatar) = self.own_avatar()?;
    let character = unit.character();
    let old = avatar.choices();
    if new.name != old.name {
      new.check_name()?;
    }
    if new.name != self.preview.avatar_name() {
      self.preview.set_avatar_name(&new.name);
    }
    let mut changed = avatar;
    changed.change(&old, new);
    if let Some(block) = self.frame.block_mut(castle::TAG) {
      castle::change_avatar(block, character, &avatar, new);
    }
    let hp = hp_of(new) - hp_of(&old);
    for of in &mut self.groups {
      let units = of.units.iter_mut().enumerate();
      for (index, unit) in units {
        if id
          == (UnitId {
            group: of.group,
            index,
          })
        {
          unit.set_avatar(changed);
          unit.shift_hp(hp);
        }
        unit.set_parent_traits(character, avatar.traits(), changed.traits());
      }
    }
    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn boons_and_banes_count_from_one() {
    let numbers = StatKind::ALL.map(|stat| number_of(Some(stat)));
    assert_eq!(numbers, [1, 2, 3, 4, 5, 6, 7, 8], "in the usual order");
    assert_eq!(numbers.map(stat_of), StatKind::ALL.map(Some), "and back");
    assert_eq!((number_of(None), stat_of(0), stat_of(9)), (0, None, None));
  }
}
