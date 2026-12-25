//! The blocks of an Awakening save.
//!
//! Owns their tags, and which of them every save has.

use fedit_save;
use fedit_save::Tag;

use crate::save::header::preview;

/// Campaign progress: gold, renown, difficulty, chapter and play time.
pub(super) const CAMPAIGN: Tag = Tag(*b"RESU");

/// Which chapters and paralogues are open or won.
pub(super) const MAPS: Tag = Tag(*b"PAMG");

/// Units, in groups by where they are.
pub(super) const UNITS: Tag = Tag(*b"TINU");

/// Forged weapons.
pub(super) const FORGES: Tag = Tag(*b"IFER");

/// Items in the convoy.
pub(super) const CONVOY: Tag = Tag(*b"NART");

/// The battle map, which only a save made during a battle has.
pub(super) const BATTLE_MAP: Tag = Tag(*b" PAM");

/// Wireless team data.
const WIRELESS: Tag = Tag(*b"62UD");

/// Event data that isn't understood yet.
const EVENTS: Tag = Tag(*b"TSVE");

/// Blocks that hold values this crate reads apart from the block itself, and
/// writes back to it.
pub(super) const REBUILT: [Tag; 3] = [UNITS, FORGES, CONVOY];

/// Splits a payload into its blocks, and checks that none is missing.
pub(super) fn parse(
  payload: Vec<u8>,
) -> Result<fedit_save::BlockIndex, fedit_save::Error> {
  let blocks = fedit_save::BlockIndex::parse(payload, preview::PREVIEW_LEN)?;
  for tag in [CAMPAIGN, MAPS, UNITS, FORGES, CONVOY, WIRELESS, EVENTS] {
    blocks.require(tag)?;
  }
  Ok(blocks)
}
