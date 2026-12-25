//! One unit's record.
//!
//! A record is a run of fixed-size sections around a support list whose length
//! varies. Units on the map have one more section, and the avatar and children
//! each have their own ending. Every byte is kept, including those whose
//! meaning isn't known.

use fedit_save;
use fedit_save::text;

use crate::character;
use crate::class;
use crate::error;
use crate::item;
use crate::roster;
use crate::skill;
use crate::weapon_name;

/// Number of items a unit can carry.
pub const INVENTORY_LEN: usize = 5;

/// Number of skills a unit can equip.
pub const EQUIPPED_SKILLS_LEN: usize = 5;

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

/// An item a unit is carrying.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CarriedItem {
  /// Slot bytes.
  bytes: [u8; 5],
}

impl CarriedItem {
  /// Returns which item it is.
  #[must_use]
  pub const fn item(&self) -> item::ItemId {
    item::ItemId(u16::from_le_bytes([self.bytes[1], self.bytes[2]]))
  }

  /// Returns the name the player gave it, if any.
  #[must_use]
  pub const fn name_id(&self) -> Option<weapon_name::WeaponNameId> {
    weapon_name::WeaponNameId::from_reference(self.bytes[3])
  }

  /// Returns the forge level of a weapon, or the uses left in anything else.
  #[must_use]
  pub const fn forge_or_uses(&self) -> u8 {
    self.bytes[4] & !0x40
  }

  /// Returns whether the unit has it equipped.
  #[must_use]
  pub const fn is_equipped(&self) -> bool {
    self.bytes[4] & 0x40 != 0
  }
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
  inventory: [[u8; 5]; INVENTORY_LEN],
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
    let mut inventory = [[0; 5]; INVENTORY_LEN];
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
    class::ClassId(self.main[0x0F])
  }

  /// Returns what sort of unit it is.
  #[must_use]
  pub const fn origin(&self) -> &Origin {
    &self.origin
  }

  /// Returns its level.
  #[must_use]
  pub const fn level(&self) -> u8 {
    self.main[0x09]
  }

  /// Returns its experience towards the next level.
  #[must_use]
  pub const fn exp(&self) -> u8 {
    self.main[0x0A]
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
      let at = 0x59 + slot * 2;
      let raw = u16::from_le_bytes([self.main[at], self.main[at + 1]]);
      (raw != 0).then_some(skill::SkillId(raw))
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
  pub fn inventory(&self) -> [Option<CarriedItem>; INVENTORY_LEN] {
    self.inventory.map(|bytes| {
      let carried = CarriedItem { bytes };
      (carried.item() != item::ItemId(0)).then_some(carried)
    })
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
