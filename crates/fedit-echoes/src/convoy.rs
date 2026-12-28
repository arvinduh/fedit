//! Items in storage: the `NART` block.
//!
//! Each army has its own convoy.

use fedit_save;

use crate::army;
use crate::error;
use crate::held;

/// Tag of the convoy block.
pub(crate) const TAG: fedit_save::Tag = fedit_save::Tag(*b"NART");

/// Layout this module reads.
const LAYOUT: u8 = 1;

/// What both armies have in storage.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Convoys {
  /// Slots of the convoy Alm leads.
  alm: Vec<Option<held::HeldItem>>,
  /// Slots of the convoy Celica leads.
  celica: Vec<Option<held::HeldItem>>,
}

impl Convoys {
  /// Reads the convoy block.
  pub(crate) fn parse(
    index: &fedit_save::BlockIndex,
  ) -> Result<Self, error::Error> {
    let damaged = |source| error::Error::Block { tag: TAG, source };
    let mut cursor = index.open(TAG, LAYOUT)?;
    let convoys = Self {
      alm: parse_slots(&mut cursor)?,
      celica: parse_slots(&mut cursor)?,
    };
    cursor.finish().map_err(damaged)?;
    Ok(convoys)
  }

  /// Writes the convoy block.
  pub(crate) fn write(&self) -> Vec<u8> {
    let mut bytes = TAG.with_layout(LAYOUT);
    for slots in [&self.alm, &self.celica] {
      // Slots can't be added, so the count still fits in the two bytes it came
      // from.
      let [low, high, ..] = slots.len().to_le_bytes();
      bytes.extend([low, high]);
      for &slot in slots {
        held::HeldItem::write(slot, &mut bytes);
      }
    }
    bytes
  }

  /// Returns one army's slots to change what is in them.
  pub(crate) fn slots_mut(
    &mut self,
    army: army::Army,
  ) -> &mut [Option<held::HeldItem>] {
    match army {
      army::Army::Alm => &mut self.alm,
      army::Army::Celica => &mut self.celica,
    }
  }

  /// Returns one army's slots.
  pub(crate) fn slots(&self, army: army::Army) -> &[Option<held::HeldItem>] {
    match army {
      army::Army::Alm => &self.alm,
      army::Army::Celica => &self.celica,
    }
  }
}

/// Reads one convoy.
fn parse_slots(
  cursor: &mut fedit_save::Cursor<'_>,
) -> Result<Vec<Option<held::HeldItem>>, error::Error> {
  let damaged = |source| error::Error::Block { tag: TAG, source };
  let count = cursor.u16().map_err(damaged)?;
  (0..count)
    .map(|_| held::HeldItem::parse(cursor, TAG))
    .collect()
}
