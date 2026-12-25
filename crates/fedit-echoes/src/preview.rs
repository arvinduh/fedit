//! The header the game shows on its file select screen.
//!
//! Owns keeping its difficulty the same as the campaign block's, which is the
//! copy this crate reads. The rest of the header isn't read.

use crate::campaign;
use crate::error;

/// Length of the header.
pub const LEN: usize = 0xC0;

/// Offset of the difficulty.
const DIFFICULTY: usize = 0x0F;

/// The file select header of a save.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Preview {
  /// Header bytes.
  bytes: [u8; LEN],
}

impl Preview {
  /// Reads a header.
  pub(crate) fn parse(bytes: &[u8]) -> Result<Self, error::Error> {
    let len = bytes.len();
    let bytes = bytes
      .try_into()
      .map_err(|_| error::Error::PreviewLength { len })?;
    Ok(Self { bytes })
  }

  /// Returns the header bytes.
  #[must_use]
  pub const fn bytes(&self) -> &[u8; LEN] {
    &self.bytes
  }

  /// Sets the difficulty.
  pub(crate) const fn set_difficulty(
    &mut self,
    difficulty: campaign::Difficulty,
  ) {
    self.bytes[DIFFICULTY] = difficulty.number();
  }

  /// Returns whether the header has the campaign's difficulty.
  pub(crate) const fn matches(&self, campaign: &campaign::Campaign) -> bool {
    self.bytes[DIFFICULTY] == campaign.difficulty().number()
  }
}
