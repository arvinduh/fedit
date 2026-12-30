//! The world map: the `TOPS` block.
//!
//! The map has a place for every chapter of the story and for its paralogues.
//! Each one says whether the chapter can be played. The rest of a place belongs
//! to the encounters there and isn't read yet.

use fedit_save;

use crate::chapter;
use crate::error;

/// Tag of the world map block.
pub(crate) const TAG: fedit_save::Tag = fedit_save::Tag(*b"TOPS");

/// Layout this module reads.
const LAYOUT: u8 = 0;

/// Whether a chapter on the map can be played.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParalogueState {
  /// It isn't on the map yet.
  Locked,
  /// It can be played.
  Unlocked,
  /// It was won.
  Completed,
}

impl ParalogueState {
  /// Reads a state.
  const fn parse(value: u8) -> Result<Self, error::Error> {
    match value {
      0 => Ok(Self::Locked),
      1 => Ok(Self::Unlocked),
      2 => Ok(Self::Completed),
      _ => Err(error::Error::UnknownValue {
        field: "chapter state",
        value,
      }),
    }
  }

  /// Returns the number the save uses.
  const fn number(self) -> u8 {
    match self {
      Self::Locked => 0,
      Self::Unlocked => 1,
      Self::Completed => 2,
    }
  }
}

/// A place on the map.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Place {
  /// Bytes before the chapter.
  before: [u8; 2],
  /// The chapter there.
  chapter: chapter::ChapterId,
  /// State of the chapter.
  state: ParalogueState,
  /// Bytes after the state.
  after: [u8; 0x1D],
}

impl Place {
  /// Reads the next place.
  fn parse(cursor: &mut fedit_save::Cursor<'_>) -> Result<Self, error::Error> {
    let damaged = |source| error::Error::Block { tag: TAG, source };
    Ok(Self {
      before: cursor.array().map_err(damaged)?,
      chapter: chapter::ChapterId(cursor.u8().map_err(damaged)?),
      state: ParalogueState::parse(cursor.u8().map_err(damaged)?)?,
      after: cursor.array().map_err(damaged)?,
    })
  }
}

/// Every place on the map.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct WorldMap {
  /// Bytes before the number of places.
  before: [u8; 0x1B],
  /// The places.
  places: Vec<Place>,
}

impl WorldMap {
  /// Reads the world map block.
  pub(crate) fn parse(
    index: &fedit_save::BlockIndex,
  ) -> Result<Self, error::Error> {
    let damaged = |source| error::Error::Block { tag: TAG, source };
    let mut cursor = index.open(TAG, LAYOUT)?;
    let before = cursor.array().map_err(damaged)?;
    let count = cursor.u8().map_err(damaged)?;
    let places = (0..count)
      .map(|_| Place::parse(&mut cursor))
      .collect::<Result<_, _>>()?;
    cursor.finish().map_err(damaged)?;
    Ok(Self { before, places })
  }

  /// Writes the world map block.
  pub(crate) fn write(&self) -> Vec<u8> {
    let mut bytes = TAG.with_layout(LAYOUT);
    bytes.extend(self.before);
    // No place can be added, so the count still fits in the byte it came from.
    let [count, ..] = self.places.len().to_le_bytes();
    bytes.push(count);
    for place in &self.places {
      bytes.extend(place.before);
      bytes.extend([place.chapter.0, place.state.number()]);
      bytes.extend(place.after);
    }
    bytes
  }

  /// Returns the state of a chapter, or `None` if it isn't on this map.
  pub(crate) fn state(
    &self,
    chapter: chapter::ChapterId,
  ) -> Option<ParalogueState> {
    let mut places = self.places.iter();
    let place = places.find(|place| place.chapter == chapter)?;
    Some(place.state)
  }

  /// Sets the state of a chapter, and returns whether it is on this map.
  pub(crate) fn set_state(
    &mut self,
    chapter: chapter::ChapterId,
    state: ParalogueState,
  ) -> bool {
    let mut places = self.places.iter_mut();
    let place = places.find(|place| place.chapter == chapter);
    let is_there = place.is_some();
    if let Some(place) = place {
      place.state = state;
    }
    is_there
  }
}
