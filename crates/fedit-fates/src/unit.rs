//! One unit's record.
//!
//! A record is a run of fixed-size sections around a support list whose length
//! varies. Units on the map have one more section, and the avatar and children
//! each have their own ending. Every byte is kept, including those whose
//! meaning isn't known.

use std::cmp;

use fedit_save;
use fedit_save::text;

use crate::character;
use crate::class;
use crate::error;
use crate::held;
use crate::item;
use crate::roster;
use crate::skill;

/// Highest level of any unit.
pub const MAX_LEVEL: u8 = 99;

/// Levels that an Eternal Seal adds to a unit's limit.
const LEVELS_PER_SEAL: u8 = 5;

/// Number of items a unit can carry.
pub const INVENTORY_LEN: usize = 5;

/// Number of skills a unit can equip.
pub const EQUIPPED_SKILLS_LEN: usize = 5;

/// Offset of the level in the main section.
const LEVEL: usize = 0x09;

/// Offset of the experience in the main section.
const EXP: usize = 0x0A;

/// Offset of the level at which the unit promoted in the main section.
const PROMOTED_AT: usize = 0x0B;

/// Offset of the class in the main section.
const CLASS: usize = 0x0F;

/// Offset of the current HP in the main section.
const CURRENT_HP: usize = 0x47;

/// Maximum HP that the skill "HP +5" adds while it is equipped.
const HP_PLUS_5: u8 = 5;

/// Offset of the equipped skills in the main section.
const EQUIPPED_SKILLS: usize = 0x59;

/// Value of the map position of a unit that isn't on the map.
const NOT_ON_MAP: u8 = 0xFF;

/// Points gained in each stat.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Stats {
  /// Hit points.
  pub hp: i8,
  /// Strength.
  pub strength: i8,
  /// Magic.
  pub magic: i8,
  /// Skill.
  pub skill: i8,
  /// Speed.
  pub speed: i8,
  /// Luck.
  pub luck: i8,
  /// Defense.
  pub defense: i8,
  /// Resistance.
  pub resistance: i8,
}

/// Experience with each weapon type.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WeaponExp {
  /// Swords and katanas.
  pub sword: u8,
  /// Lances and naginatas.
  pub lance: u8,
  /// Axes and clubs.
  pub axe: u8,
  /// Daggers and shuriken.
  pub shuriken: u8,
  /// Bows and yumis.
  pub bow: u8,
  /// Tomes and scrolls.
  pub tome: u8,
  /// Staves and rods.
  pub staff: u8,
  /// Dragonstones and beaststones.
  pub stone: u8,
}

/// What only a player's avatar has.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Avatar {
  /// Section bytes.
  bytes: [u8; 0x2C],
}

impl Avatar {
  /// Returns the avatar's name.
  #[must_use]
  pub fn name(&self) -> String {
    text::read_utf16le(&self.bytes[..0x18])
  }
}

/// What only a child unit has.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Child {
  /// Section bytes.
  bytes: [u8; 0x2A],
}

impl Child {
  /// Returns the child's father.
  #[must_use]
  pub const fn father(&self) -> character::CharacterId {
    character::CharacterId(u16::from_le_bytes([self.bytes[3], self.bytes[4]]))
  }
}

/// What sort of unit a record describes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Origin {
  /// Neither an avatar nor a child.
  Standard,
  /// A player's avatar. Avatars from other players' castles are included, so a
  /// save can hold several.
  Avatar(Avatar),
  /// A child of two units.
  Child(Child),
}

/// One unit.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Unit {
  /// Identity, level, stats, flags and equipped skills.
  main: [u8; 0x63],
  /// Carried items.
  inventory: [[u8; held::LEN]; INVENTORY_LEN],
  /// Support points, one byte for each possible partner.
  supports: Vec<u8>,
  /// Bonuses, hair color and data that isn't understood yet.
  extra: [u8; 0x46],
  /// One bit for each learned skill.
  learned: [u8; 0x14],
  /// State on the map, for deployed units.
  deployed: Option<[u8; 0x36]>,
  /// Accessories and battle record.
  record: [u8; 0x13],
  /// What sort of unit it is.
  origin: Origin,
}

impl Unit {
  /// Reads the next unit of a group.
  pub(crate) fn parse(
    cursor: &mut fedit_save::Cursor<'_>,
    is_deployed: bool,
  ) -> Result<Self, error::Error> {
    let tag = roster::TAG;
    let damaged = |source| error::Error::Block { tag, source };
    let main = cursor.array().map_err(damaged)?;
    let mut inventory = [[0; held::LEN]; INVENTORY_LEN];
    for slot in &mut inventory {
      *slot = cursor.array().map_err(damaged)?;
    }
    let support_len = cursor.u8().map_err(damaged)?;
    let supports = cursor.take(support_len.into()).map_err(damaged)?.to_vec();
    let extra = cursor.array().map_err(damaged)?;
    let learned = cursor.array().map_err(damaged)?;
    let deployed = is_deployed
      .then(|| cursor.array())
      .transpose()
      .map_err(damaged)?;
    let record = cursor.array().map_err(damaged)?;
    let origin = match cursor.u8().map_err(damaged)? {
      0 => Origin::Standard,
      1 => Origin::Child(Child {
        bytes: cursor.array().map_err(damaged)?,
      }),
      4 => Origin::Avatar(Avatar {
        bytes: cursor.array().map_err(damaged)?,
      }),
      // The length of any other ending isn't known, so the units after it
      // couldn't be found.
      value => {
        return Err(error::Error::UnknownValue {
          field: "unit ending",
          value,
        });
      }
    };
    Ok(Self {
      main,
      inventory,
      supports,
      extra,
      learned,
      deployed,
      record,
      origin,
    })
  }

  /// Writes the record, exactly as it was read apart from what was changed.
  pub(crate) fn write(&self, bytes: &mut Vec<u8>) {
    bytes.extend(self.main);
    bytes.extend(self.inventory.as_flattened());
    // The list can't grow, so its length still fits in the byte it came from.
    let [support_len, ..] = self.supports.len().to_le_bytes();
    bytes.push(support_len);
    bytes.extend(&self.supports);
    bytes.extend(self.extra);
    bytes.extend(self.learned);
    bytes.extend(self.deployed.iter().flatten());
    bytes.extend(self.record);
    match self.origin {
      Origin::Standard => bytes.push(0),
      Origin::Child(child) => {
        bytes.push(1);
        bytes.extend(child.bytes);
      }
      Origin::Avatar(avatar) => {
        bytes.push(4);
        bytes.extend(avatar.bytes);
      }
    }
  }

  /// Sets the class.
  ///
  /// The current HP is a total that includes the class's share, so it changes
  /// by the difference.
  pub(crate) fn set_class(&mut self, class: class::Class) {
    let old = self.class().known();
    let skill_hp = self.skill_hp();
    // An unknown class could have the highest share of any. Taking away too
    // much is safe, but HP above the maximum may not be.
    let old_share = old.map_or(class::MAX_BASE_HP, class::Class::base_hp);
    let hp = self.current_hp().saturating_sub(skill_hp);
    let hp = hp.saturating_sub(old_share).saturating_add(class.base_hp());
    self.main[CURRENT_HP] = hp.min(class.max_hp()) + skill_hp;
    self.main[CLASS] = class.id().0;
    if class.kind() == class::Kind::Base {
      self.main[PROMOTED_AT] = 0;
    }
  }

  /// Promotes the unit from a base class to an advanced one.
  ///
  /// Returns `false` and changes nothing if the classes aren't those.
  pub(crate) fn promote(&mut self, class: class::Class) -> bool {
    let from = self.class().known().map(class::Class::kind);
    let kinds = (from, class.kind());
    if kinds != (Some(class::Kind::Base), class::Kind::Advanced) {
      return false;
    }
    self.set_class(class);
    self.main[PROMOTED_AT] = self.level();
    self.main[LEVEL] = 1;
    self.main[EXP] = 0;
    true
  }

  /// Returns the HP that equipped skills add.
  fn skill_hp(&self) -> u8 {
    let skill = Some(skill::Skill::HpPlus5.id());
    let is_equipped = self.equipped_skills().contains(&skill);
    if is_equipped { HP_PLUS_5 } else { 0 }
  }

  /// Sets the level.
  pub(crate) const fn set_level(&mut self, level: u8) {
    self.main[LEVEL] = level;
  }

  /// Sets the experience towards the next level.
  pub(crate) const fn set_exp(&mut self, exp: u8) {
    self.main[EXP] = exp;
  }

  /// Equips skills in this order, and empties the slots after them.
  ///
  /// The current HP is a total that includes what skills add, so it changes
  /// with them.
  ///
  /// Returns `false` and changes nothing if there are more skills than slots.
  pub(crate) fn set_equipped_skills(
    &mut self,
    skills: &[skill::SkillId],
  ) -> bool {
    if skills.len() > EQUIPPED_SKILLS_LEN {
      return false;
    }
    let old_skill_hp = self.skill_hp();
    for slot in 0..EQUIPPED_SKILLS_LEN {
      let raw = skills.get(slot).unwrap_or(&skill::SkillId::EMPTY).0;
      let at = EQUIPPED_SKILLS + slot * 2;
      self.main[at..at + 2].copy_from_slice(&raw.to_le_bytes());
    }
    let hp = self.current_hp();
    self.main[CURRENT_HP] = match self.skill_hp().cmp(&old_skill_hp) {
      cmp::Ordering::Equal => hp,
      cmp::Ordering::Greater => hp.saturating_add(HP_PLUS_5),
      // Losing the skill doesn't kill anyone.
      cmp::Ordering::Less => hp.saturating_sub(HP_PLUS_5).max(hp.min(1)),
    };
    true
  }

  /// Puts an item in a slot, in place of what was there.
  pub(crate) fn set_item(
    &mut self,
    slot: usize,
    item: held::HeldItem,
  ) -> Result<(), error::Error> {
    self.inventory[slot] = item.unit_bytes()?;
    Ok(())
  }

  /// Empties a slot, and moves the items after it up, as the game does.
  ///
  /// Returns `None` and changes nothing if the slot holds nothing.
  pub(crate) fn remove_item(&mut self, slot: usize) -> Option<held::HeldItem> {
    let item = self.item(slot)?;
    self.inventory[slot..].rotate_left(1);
    self.inventory[INVENTORY_LEN - 1] = [0; held::LEN];
    Some(item)
  }

  /// Unequips everything.
  pub(crate) fn unequip(&mut self) {
    for slot in &mut self.inventory {
      // This can't fail, because the item already fit in the slot.
      if let Ok(bytes) =
        held::HeldItem::from_unit(*slot).unequipped().unit_bytes()
      {
        *slot = bytes;
      }
    }
  }

  /// Returns the name the player knows it by.
  ///
  /// An avatar's is the one its player chose.
  #[must_use]
  pub fn name(&self) -> String {
    if let Origin::Avatar(avatar) = self.origin {
      avatar.name()
    } else {
      self.character().to_string()
    }
  }

  /// Returns which character it is.
  #[must_use]
  pub const fn character(&self) -> character::CharacterId {
    character::CharacterId(u16::from_le_bytes([
      self.main[0x0D],
      self.main[0x0E],
    ]))
  }

  /// Returns its class.
  #[must_use]
  pub const fn class(&self) -> class::ClassId {
    class::ClassId(self.main[CLASS])
  }

  /// Returns its gender, which decides what classes it can have.
  ///
  /// Follows from who it is. A character without a known name has the gender
  /// that its class is for, or `None` if that doesn't tell either.
  #[must_use]
  pub fn gender(&self) -> Option<character::Gender> {
    let character = self.character().known();
    let of_class = || self.class().known()?.gender();
    character
      .map(character::Character::gender)
      .or_else(of_class)
  }

  /// Returns what sort of unit it is.
  #[must_use]
  pub const fn origin(&self) -> &Origin {
    &self.origin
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

  /// Returns the highest level it can reach, or `None` if its class isn't known.
  ///
  /// Each Eternal Seal raises the limit of its class by 5, up to 99. They don't
  /// work in a base class, which can still promote.
  #[must_use]
  pub fn level_limit(&self) -> Option<u8> {
    let class = self.class().known()?;
    if class.kind() == class::Kind::Base {
      return Some(class.level_limit());
    }
    let class = class.level_limit();
    let seals = self.eternal_seals().saturating_mul(LEVELS_PER_SEAL);
    Some(class.saturating_add(seals).min(MAX_LEVEL))
  }

  /// Returns the level at which it promoted, or `None` if it never did.
  ///
  /// Felicia and Jakob join in an advanced class without having promoted.
  #[must_use]
  pub const fn promoted_at(&self) -> Option<u8> {
    match self.main[PROMOTED_AT] {
      0 => None,
      level => Some(level),
    }
  }

  /// Returns its current HP, which is full in a save made between battles.
  ///
  /// Unlike the other stats, this is the number the game shows.
  #[must_use]
  pub const fn current_hp(&self) -> u8 {
    self.main[CURRENT_HP]
  }

  /// Returns how many times an Eternal Seal raised its level cap.
  #[must_use]
  pub const fn eternal_seals(&self) -> u8 {
    self.main[0x0C]
  }

  /// Returns the stat points it gained from levels.
  ///
  /// These are not the numbers the game shows, which add the character's and
  /// class's own stats. Those aren't in the save.
  #[must_use]
  pub fn gained_stats(&self) -> Stats {
    self.stats_at(0x1F)
  }

  /// Returns the stat points it gained from statues in the castle.
  #[must_use]
  pub fn statue_stats(&self) -> Stats {
    self.stats_at(0x27)
  }

  /// Returns its experience with each weapon type.
  #[must_use]
  pub const fn weapon_exp(&self) -> WeaponExp {
    WeaponExp {
      sword: self.main[0x3F],
      lance: self.main[0x40],
      axe: self.main[0x41],
      shuriken: self.main[0x42],
      bow: self.main[0x43],
      tome: self.main[0x44],
      staff: self.main[0x45],
      stone: self.main[0x46],
    }
  }

  /// Returns its column and row on the map, if it has been placed there.
  #[must_use]
  pub const fn position(&self) -> Option<(u8, u8)> {
    match (self.main[0x48], self.main[0x49]) {
      (NOT_ON_MAP, _) | (_, NOT_ON_MAP) => None,
      position => Some(position),
    }
  }

  /// Returns whether it came from another player's castle.
  #[must_use]
  pub const fn is_einherjar(&self) -> bool {
    self.main[0x4F] & 0x08 != 0
  }

  /// Returns its equipped skills, with `None` for an empty slot.
  #[must_use]
  pub fn equipped_skills(
    &self,
  ) -> [Option<skill::SkillId>; EQUIPPED_SKILLS_LEN] {
    std::array::from_fn(|slot| {
      let at = EQUIPPED_SKILLS + slot * 2;
      let raw = u16::from_le_bytes([self.main[at], self.main[at + 1]]);
      let skill = skill::SkillId(raw);
      (skill != skill::SkillId::EMPTY).then_some(skill)
    })
  }

  /// Returns every skill it has learned, lowest number first.
  pub fn learned_skills(&self) -> impl Iterator<Item = skill::SkillId> {
    // Skill 0 stands for an empty slot, so its bit isn't a skill.
    (1..160).filter_map(|raw| {
      let byte = self.learned[usize::from(raw / 8)];
      (byte >> (raw % 8) & 1 != 0).then_some(skill::SkillId(raw))
    })
  }

  /// Returns its carried items, with `None` for an empty slot.
  #[must_use]
  pub fn inventory(&self) -> [Option<held::HeldItem>; INVENTORY_LEN] {
    self.inventory.map(|bytes| {
      let carried = held::HeldItem::from_unit(bytes);
      (carried.item() != item::ItemId(0)).then_some(carried)
    })
  }

  /// Returns the item in a slot, or `None` if there is no item or no such slot.
  #[must_use]
  pub fn item(&self, slot: usize) -> Option<held::HeldItem> {
    self.inventory().get(slot).copied().flatten()
  }

  /// Returns its support points, one number for each possible partner.
  ///
  /// The save doesn't say who the partners are. That order is in the game's own
  /// data.
  #[must_use]
  pub fn support_points(&self) -> &[u8] {
    &self.supports
  }

  /// Returns how many battles it has fought.
  #[must_use]
  pub const fn battles(&self) -> u16 {
    u16::from_le_bytes([self.record[0x0A], self.record[0x0B]])
  }

  /// Returns how many battles it has won.
  #[must_use]
  pub const fn victories(&self) -> u16 {
    u16::from_le_bytes([self.record[0x0C], self.record[0x0D]])
  }

  /// Reads the eight stats stored at an offset in the main section.
  fn stats_at(&self, at: usize) -> Stats {
    let [hp, strength, magic, skill, speed, luck, defense, resistance] =
      std::array::from_fn(|stat| self.main[at + stat].cast_signed());
    Stats {
      hp,
      strength,
      magic,
      skill,
      speed,
      luck,
      defense,
      resistance,
    }
  }
}
