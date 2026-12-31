//! One unit's record.
//!
//! A record is a run of fixed-size sections around two lists of combat arts and
//! two item slots. Units on the map have one more section. Every byte is kept,
//! including those whose meaning isn't known.

use fedit_save;

use crate::army;
use crate::art;
use crate::character;
use crate::class;
use crate::error;
use crate::held;
use crate::item;
use crate::roster;
use crate::stat;

/// Layout of the whole record.
const LAYOUT: u8 = 0x15;

/// Layout of the list of arts being learned.
const LEARNING_LAYOUT: u8 = 1;

/// Layout of the battle record.
const RECORD_LAYOUT: u8 = 3;

/// Offset of the level in the main section.
const LEVEL: usize = 0x01;

/// Offset of the experience in the main section.
const EXP: usize = 0x02;

/// Offset of the character in the main section.
const CHARACTER: usize = 0x03;

/// Offset of the class in the main section.
const CLASS: usize = 0x0B;

/// Offset of the points gained in each stat in the main section.
const GAINED: usize = 0x18;

/// Offset of the current HP in the main section.
const CURRENT_HP: usize = 0x20;

/// Offset of the number of battles in the record.
const BATTLES: usize = 0x06;

/// Offset of the number of battles won in the record.
const VICTORIES: usize = 0x08;

/// Offset of the number of times the unit fell in the record.
const FALLS: usize = 0x0A;

/// Highest level of any unit.
pub const MAX_LEVEL: u8 = 20;

/// Value of the map position of a unit that isn't on the map.
const NOT_ON_MAP: u8 = 0xFF;

/// A combat art a unit is still learning.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LearningArt {
  /// Which art it is.
  art: art::ArtId,
  /// Progress so far.
  progress: u8,
}

impl LearningArt {
  /// Returns which art it is.
  #[must_use]
  pub const fn art(&self) -> art::ArtId {
    self.art
  }

  /// Returns the progress so far.
  ///
  /// How much is needed isn't in the save.
  #[must_use]
  pub const fn progress(&self) -> u8 {
    self.progress
  }
}

/// One unit.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Unit {
  /// Identity, level, stats, position and flags.
  main: [u8; 0x31],
  /// Combat arts it has learned.
  learned: Vec<art::ArtId>,
  /// Bytes between the two lists of arts, which aren't understood yet.
  between_arts: [u8; 2],
  /// Combat arts it is still learning.
  learning: Vec<LearningArt>,
  /// Item slots. Every unit in the public saves only fills the first.
  items: [Option<held::HeldItem>; 2],
  /// Army, owner and creation time.
  origin: [u8; 0x18],
  /// State on the map, for deployed units.
  deployed: Option<[u8; 0x36]>,
  /// Battle record.
  record: [u8; 0x17],
}

impl Unit {
  /// Reads the next unit of a group.
  pub(crate) fn parse(
    cursor: &mut fedit_save::Cursor<'_>,
    is_deployed: bool,
  ) -> Result<Self, error::Error> {
    let tag = roster::TAG;
    let damaged = |source| error::Error::Block { tag, source };
    let main: [u8; 0x31] = cursor.array().map_err(damaged)?;
    error::expect("unit layout", main[0], LAYOUT)?;
    let learned_len = cursor.u8().map_err(damaged)?;
    let learned = (0..learned_len)
      .map(|_| parse_art(cursor))
      .collect::<Result<_, _>>()
      .map_err(damaged)?;
    let between_arts = cursor.array().map_err(damaged)?;
    let learning_layout = cursor.u8().map_err(damaged)?;
    error::expect("art list layout", learning_layout, LEARNING_LAYOUT)?;
    let learning_len = cursor.u8().map_err(damaged)?;
    let learning = (0..learning_len)
      .map(|_| {
        let art = parse_art(cursor)?;
        let progress = cursor.u8()?;
        Ok(LearningArt { art, progress })
      })
      .collect::<Result<_, _>>()
      .map_err(damaged)?;
    let items = [
      held::HeldItem::parse(cursor, tag)?,
      held::HeldItem::parse(cursor, tag)?,
    ];
    let origin = cursor.array().map_err(damaged)?;
    let deployed = is_deployed
      .then(|| cursor.array())
      .transpose()
      .map_err(damaged)?;
    let record: [u8; 0x17] = cursor.array().map_err(damaged)?;
    error::expect("battle record layout", record[5], RECORD_LAYOUT)?;
    Ok(Self {
      main,
      learned,
      between_arts,
      learning,
      items,
      origin,
      deployed,
      record,
    })
  }

  /// Writes the record, exactly as it was read apart from what was changed.
  pub(crate) fn write(&self, bytes: &mut Vec<u8>) {
    // Only the list of arts being learned grows, by those in `Item::arts` and
    // each of them once. Should its length ever not fit in the byte, the save
    // wouldn't read back, and the edit is refused.
    let [learned_len, ..] = self.learned.len().to_le_bytes();
    let [learning_len, ..] = self.learning.len().to_le_bytes();
    bytes.extend(self.main);
    bytes.push(learned_len);
    bytes.extend(self.learned.iter().flat_map(|art| art.0.to_le_bytes()));
    bytes.extend(self.between_arts);
    bytes.extend([LEARNING_LAYOUT, learning_len]);
    for learning in &self.learning {
      bytes.extend(learning.art.0.to_le_bytes());
      bytes.push(learning.progress);
    }
    for slot in self.items {
      held::HeldItem::write(slot, bytes);
    }
    bytes.extend(self.origin);
    bytes.extend(self.deployed.iter().flatten());
    bytes.extend(self.record);
  }

  /// Changes the class.
  ///
  /// Nothing else in the record depends on it. In three public saves of one
  /// player, Alm and Celica have another class but the same everything else, and
  /// a character's HP without the points gained is the same in every class.
  pub(crate) fn set_class(&mut self, class: class::Class) {
    let id = class.id().0.to_le_bytes();
    self.main[CLASS..CLASS + id.len()].copy_from_slice(&id);
  }

  /// Promotes the unit to a class that its own one leads to.
  ///
  /// Returns `false` and changes nothing if it leads somewhere else.
  pub(crate) fn promote(&mut self, class: class::Class) -> bool {
    let from = self.class().known();
    if !from.is_some_and(|from| from.promotions().contains(&class)) {
      return false;
    }
    self.set_class(class);
    self.set_level(1);
    self.set_exp(0);
    true
  }

  /// Sets the level.
  pub(crate) const fn set_level(&mut self, level: u8) {
    self.main[LEVEL] = level;
  }

  /// Sets the experience towards the next level.
  pub(crate) const fn set_exp(&mut self, exp: u8) {
    self.main[EXP] = exp;
  }

  /// Sets the points gained in a stat.
  ///
  /// The current HP is a total that includes the points gained in HP, so it
  /// changes by the difference, but never to more than anyone can have.
  pub(crate) fn set_growth(&mut self, kind: stat::StatKind, points: i8) {
    let at = GAINED + kind.place();
    let old = self.main[at].cast_signed();
    self.main[at] = points.cast_unsigned();
    let hp = self.current_hp();
    if kind != stat::StatKind::Hp || hp == 0 {
      return;
    }
    // HP that is already above the limit doesn't rise, but it can fall.
    let shifted = i16::from(hp) + i16::from(points) - i16::from(old);
    let shifted = shifted.clamp(1, i16::from(stat::MAX_HP.max(hp)));
    self.main[CURRENT_HP] = u8::try_from(shifted).unwrap_or(hp);
  }

  /// Sets the number of battles fought.
  pub(crate) fn set_battles(&mut self, battles: u16) {
    let stored = &mut self.record[BATTLES..BATTLES + 2];
    stored.copy_from_slice(&battles.to_le_bytes());
  }

  /// Sets the number of battles won.
  pub(crate) fn set_victories(&mut self, victories: u16) {
    let stored = &mut self.record[VICTORIES..VICTORIES + 2];
    stored.copy_from_slice(&victories.to_le_bytes());
  }

  /// Hands the unit an item, or returns `false` if it already holds one.
  ///
  /// The unit starts to learn the item's arts. Like in the game, those come last
  /// in the list, and keep the progress they already had.
  pub(crate) fn give(&mut self, item: held::HeldItem) -> bool {
    if self.items.iter().any(Option::is_some) {
      return false;
    }
    self.items[0] = Some(item);
    let arts = item.item().known().map_or(&[][..], item::Item::arts);
    for art in arts.iter().map(|art| art.id()) {
      if self.learned.contains(&art) {
        continue;
      }
      let place = self.learning.iter().position(|own| own.art == art);
      let new = LearningArt { art, progress: 0 };
      let own = place.map_or(new, |place| self.learning.remove(place));
      self.learning.push(own);
    }
    true
  }

  /// Takes the item in a slot, and returns it.
  ///
  /// The unit keeps the arts it learned and those it made progress with. The
  /// others leave with the item, like in the game.
  pub(crate) fn take(&mut self, slot: usize) -> Option<held::HeldItem> {
    let item = self.items.get_mut(slot)?.take()?;
    let learned = &self.learned;
    let is_kept =
      |own: &LearningArt| own.progress > 0 && !learned.contains(&own.art);
    self.learning.retain(is_kept);
    Some(item)
  }

  /// Replaces the item in a slot with the same one in another state.
  pub(crate) const fn set_item(&mut self, slot: usize, item: held::HeldItem) {
    self.items[slot] = Some(item);
  }

  /// Returns the name the player knows it by, which is the character's.
  #[must_use]
  pub fn name(&self) -> String {
    self.character().to_string()
  }

  /// Returns which character it is.
  #[must_use]
  pub fn character(&self) -> character::CharacterId {
    character::CharacterId(self.id_at(CHARACTER))
  }

  /// Returns its class.
  #[must_use]
  pub fn class(&self) -> class::ClassId {
    class::ClassId(self.id_at(CLASS))
  }

  /// Returns its gender, which decides what classes it can have.
  ///
  /// Follows from who it is. A character without a known name has the gender that
  /// its class is for. `None` if neither tells.
  #[must_use]
  pub fn gender(&self) -> Option<character::Gender> {
    match self.character().known() {
      Some(character) => character.gender(),
      None => self.class().known()?.gender(),
    }
  }

  /// Returns whether it can have a class through normal play, without
  /// downloaded items that make anyone a villager.
  ///
  /// A character without a known name always passes. The heroes who come with an
  /// amiibo never change theirs.
  #[must_use]
  pub fn is_usual_class(&self, class: class::Class) -> bool {
    let Some(character) = self.character().known() else {
      return true;
    };
    let lines = class::line::of_character(character);
    if lines.is_empty() {
      return self.class() == class.id();
    }
    let line = class::line::of(class);
    line.is_some_and(|line| lines.contains(&line))
  }

  /// Returns which army it is in, if that is one of the player's.
  #[must_use]
  pub const fn army(&self) -> Option<army::Army> {
    army::Army::from_number(self.origin[0x03])
  }

  /// Returns its level.
  #[must_use]
  pub const fn level(&self) -> u8 {
    self.main[LEVEL]
  }

  /// Returns its experience towards the next level.
  #[must_use]
  pub const fn exp(&self) -> u8 {
    self.main[EXP]
  }

  /// Returns the stat points it gained.
  ///
  /// These are not the numbers the game shows, which add the character's own
  /// stats. Those aren't in the save.
  #[must_use]
  pub fn gained_stats(&self) -> stat::Stats {
    let [
      hp,
      attack,
      skill,
      speed,
      luck,
      defense,
      resistance,
      movement,
    ] = std::array::from_fn(|stat| self.main[GAINED + stat].cast_signed());
    stat::Stats {
      hp,
      attack,
      skill,
      speed,
      luck,
      defense,
      resistance,
      movement,
    }
  }

  /// Returns the HP it has left.
  #[must_use]
  pub const fn current_hp(&self) -> u8 {
    self.main[CURRENT_HP]
  }

  /// Returns its column and row on the map, if it has been placed there.
  #[must_use]
  pub const fn position(&self) -> Option<(u8, u8)> {
    match (self.main[0x21], self.main[0x22]) {
      (NOT_ON_MAP, _) | (_, NOT_ON_MAP) => None,
      position => Some(position),
    }
  }

  /// Returns the combat arts it has learned.
  #[must_use]
  pub fn learned_arts(&self) -> &[art::ArtId] {
    &self.learned
  }

  /// Returns the combat arts it is still learning.
  #[must_use]
  pub fn learning_arts(&self) -> &[LearningArt] {
    &self.learning
  }

  /// Returns its item slots, with `None` for an empty one.
  ///
  /// The game lets a unit hold one item, and the second slot is empty in every
  /// public save.
  #[must_use]
  pub const fn inventory(&self) -> &[Option<held::HeldItem>; 2] {
    &self.items
  }

  /// Returns the item in a slot, or `None` if it is empty or doesn't exist.
  #[must_use]
  pub fn item(&self, slot: usize) -> Option<held::HeldItem> {
    self.items.get(slot).copied().flatten()
  }

  /// Returns how many battles it has fought.
  #[must_use]
  pub const fn battles(&self) -> u16 {
    u16::from_le_bytes([self.record[BATTLES], self.record[BATTLES + 1]])
  }

  /// Returns how many battles it has won.
  #[must_use]
  pub const fn victories(&self) -> u16 {
    u16::from_le_bytes([self.record[VICTORIES], self.record[VICTORIES + 1]])
  }

  /// Returns how many times it has fallen in battle.
  #[must_use]
  pub const fn falls(&self) -> u16 {
    u16::from_le_bytes([self.record[FALLS], self.record[FALLS + 1]])
  }

  /// Reads an ID at an offset in the main section.
  fn id_at(&self, at: usize) -> u64 {
    u64::from_le_bytes(std::array::from_fn(|byte| self.main[at + byte]))
  }
}

/// Reads the ID of a combat art.
fn parse_art(
  cursor: &mut fedit_save::Cursor<'_>,
) -> Result<art::ArtId, fedit_save::Error> {
  cursor.array().map(u64::from_le_bytes).map(art::ArtId)
}
