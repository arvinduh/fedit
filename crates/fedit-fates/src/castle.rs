//! My Castle: the `43AC` block.
//!
//! The block starts with a header, followed by the player's own castle and
//! another one. The own castle shows its owner and the team that defends it.
//! Both have a copy of the avatar's section, and changing those is all that this
//! module does. Nothing else is read yet.

use std::ops;

use fedit_save;

use crate::avatar;
use crate::avatar::Avatar;
use crate::avatar::AvatarCustomization;
use crate::character;

/// Tag of the castle block.
pub(crate) const TAG: fedit_save::Tag = fedit_save::Tag(*b"43AC");

/// Offset of the length of the player's own castle.
const OWN_LEN: usize = 0x66;

/// Offset of the player's own castle.
const OWN: usize = 0x6C;

/// Length of the short description in front of each avatar's section.
const CARD_LEN: usize = 6;

/// Layout of that description, which it starts with.
const CARD_LAYOUT: u8 = 2;

/// Number at its end that announces an avatar's section, the same as in a
/// unit's record.
const IS_AVATAR: u8 = 4;

/// Returns where the player's own castle is in the block.
///
/// A block that ends before that has none yet.
fn own(block: &[u8]) -> Option<ops::Range<usize>> {
  let len = block.get(OWN_LEN..)?.first_chunk()?;
  let end = OWN + usize::from(u16::from_le_bytes(*len));
  (end <= block.len()).then_some(OWN..end)
}

/// Changes what the player's own castle says about their avatar.
///
/// The avatars of other players can be in it too, so everything that players
/// can't change in the game has to match.
pub(crate) fn change_avatar(
  block: &mut [u8],
  character: character::CharacterId,
  avatar: &Avatar,
  new: &AvatarCustomization,
) {
  let Some(own) = own(block) else {
    return;
  };
  let castle = &mut block[own];
  let [low, high] = character.0.to_le_bytes();
  let old = avatar.choices();
  for at in 0..castle.len() {
    let card = &mut castle[at..];
    let Some((card, rest)) = card.split_first_chunk_mut::<CARD_LEN>() else {
      return;
    };
    // The two bytes in the middle are the class.
    let is_card = matches!(*card, [CARD_LAYOUT, a, b, _, _, IS_AVATAR]
      if [a, b] == [low, high]);
    let section = rest.first_chunk_mut::<{ avatar::LEN }>();
    let Some(section) = section.filter(|_| is_card) else {
      continue;
    };
    let mut copy = Avatar::new(*section);
    if copy.is_same_player(avatar) {
      copy.change(&old, new);
      *section = *copy.bytes();
    }
  }
}
