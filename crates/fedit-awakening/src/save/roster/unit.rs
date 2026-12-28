//! `UnitBlock` character slot domain aggregate and mutators.
//!
//! Owns character entry models in the TINU roster block, coordinating combat stats,
//! equipment, skills, and biological gender resolution.

use std::iter;
use std::ops;

use thiserror;

use crate::save::avatar;
use crate::save::convoy::item;

pub(crate) mod character;
pub(crate) mod class;
pub(crate) mod parents;
pub(crate) mod skill;
pub(crate) mod stat;
pub(crate) mod status;

pub use character::Character;
pub use character::Gender;
pub use class::Class;
pub use class::MAX_LEVEL;
pub use parents::Parent;
pub use parents::Parents;
pub use skill::Skill;
pub use stat::Error as StatError;
pub use stat::Stat;
pub use stat::StatKind;
pub use status::Availability;
pub use status::UnitStatus;

/// Number of inventory slots.
pub const INVENTORY_LEN: usize = 5;

/// Number of slots for equipped skills.
pub const EQUIPPED_SKILLS_LEN: usize = 5;

/// Kinds of weapons that units gain experience with, in the order of
/// [`Unit::weapon_exp`].
pub const WEAPON_KINDS: [item::ItemKind; 6] = [
  item::ItemKind::Sword,
  item::ItemKind::Lance,
  item::ItemKind::Axe,
  item::ItemKind::Bow,
  item::ItemKind::Tome,
  item::ItemKind::Staff,
];

/// Errors that can occur when mutating unit attributes or inventory.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Error {
  /// Units have no rank for the kind of item.
  #[error("there is no weapon rank for '{kind:?}'")]
  NoWeaponRank {
    /// Provided kind.
    kind: item::ItemKind,
  },
  /// Class does not match the character's biological gender.
  #[error("class '{class}' does not match gender '{gender}'")]
  ClassGenderMismatch {
    /// Incompatible class.
    class: Class,
    /// Biological gender.
    gender: Gender,
  },
  /// Target inventory slot index was out of bounds (0..5).
  #[error("unit slot {slot} is out of bounds")]
  SlotOutOfBounds {
    /// Out of bounds slot index.
    slot: usize,
  },
  /// Target inventory slot is empty.
  #[error("unit slot {slot} is empty")]
  EmptySlot {
    /// Empty slot index.
    slot: usize,
  },
  /// Every inventory slot holds something.
  #[error("{unit} carries as many items as there are slots")]
  InventoryFull {
    /// Name of the unit.
    unit: String,
  },
  /// More skills were given than there are slots.
  #[error("{count} skills don't fit in {EQUIPPED_SKILLS_LEN} slots")]
  TooManySkills {
    /// Number of skills.
    count: usize,
  },
  /// Skill 0 stands for an empty slot.
  #[error("skill 0 is an empty slot, so it can't be equipped")]
  NotASkill,
  /// Story anchor character cannot be removed or killed.
  #[error("story anchor unit '{character}' cannot be removed or killed")]
  AnchorUnitProtected {
    /// Protected character.
    character: Character,
  },
  /// Combat stat error.
  #[error(transparent)]
  Stat(#[from] stat::Error),
  /// Unit byte slice length was invalid.
  #[error("invalid unit byte length: expected {expected}, got {actual}")]
  InvalidByteLength {
    /// Expected length.
    expected: usize,
    /// Actual length.
    actual: usize,
  },
  /// Item error.
  #[error(transparent)]
  Item(#[from] item::Error),
}

/// Owned character unit domain representation.
#[derive(Clone, Debug, PartialEq)]
pub struct Unit {
  /// Canonical character enumeration.
  character: Character,
  /// Biological gender of the unit.
  gender: Gender,
  /// Unit class enumeration.
  class: Class,
  /// Character experience level (1..=30).
  level: u8,
  /// Level experience progress (0..=99).
  exp: u8,
  /// Maximum hit points attribute.
  pub hp: Stat,
  /// Physical strength attribute.
  pub strength: Stat,
  /// Magic attribute.
  pub magic: Stat,
  /// Skill attribute.
  pub skill: Stat,
  /// Speed attribute.
  pub speed: Stat,
  /// Luck attribute.
  pub luck: Stat,
  /// Physical defense attribute.
  pub defense: Stat,
  /// Magical resistance attribute.
  pub resistance: Stat,
  /// Current hit points.
  current_hp: u8,
  /// Permanent movement bonus from Boots.
  boots: u8,
  /// Tile on the battle map.
  position: [u8; 2],
  /// Tile of the unit it is paired up with.
  partner_position: [u8; 2],
  /// Whether the unit is in a group that is on the battle map.
  is_on_map: bool,
  /// Experience with each of the [`WEAPON_KINDS`].
  weapon_exp: [u8; 6],
  /// Total battles fought by this unit.
  battles: u16,
  /// Total victories won by this unit.
  victories: u16,
  /// Personal inventory equipment slots (up to 5 items).
  inventory: [Option<item::HeldItem>; 5],
  /// Index of the currently equipped weapon slot (0..5), or None if unarmed.
  equipped_slot: Option<usize>,
  /// Equipped skills.
  equipped_skills: [Option<Skill>; EQUIPPED_SKILLS_LEN],
  /// Learned skills.
  learned_skills: Vec<Skill>,
  /// Support points, in the order of the unit's own list of partners.
  ///
  /// The game leaves out the zeros at the end.
  supports: Vec<u8>,
  /// Parents that are recorded with a child.
  parents: Option<Parents>,
  /// Operational deployment status.
  status: UnitStatus,
  /// Byte offset of this unit entry within the TINU block.
  offset: usize,
  /// Backing raw bytes for lossless roundtrip preservation.
  raw_bytes: Vec<u8>,
}

impl Unit {
  /// Creates the stats of a unit from the points gained from leveling.
  ///
  /// The share of the class and character is missing until
  /// [`Self::rebase_stats`] adds it.
  const fn grown_stats(growths: [i8; 8]) -> [Stat; 8] {
    let mut stats = [Stat::new(StatKind::Hp, 0, 0, 0); 8];
    let mut idx = 0;
    while idx < stats.len() {
      stats[idx] = Stat::new(StatKind::ALL[idx], 0, 0, growths[idx]);
      idx += 1;
    }
    stats
  }

  /// Recalculates what the class and character add to each stat.
  ///
  /// The points gained from leveling stay as they are.
  fn rebase_stats(&mut self) {
    let base = self.class.base_stats(self.gender);
    let max = self.class.max_stats(self.gender);
    let (additions, modifiers) = (self.additions(), self.modifiers());
    let sum = |class: u8, personal: i8| {
      let limit = stat::UNIVERSAL_STAT_CEILING;
      class.saturating_add_signed(personal).min(limit)
    };
    for (idx, stat) in self.stats_mut().enumerate() {
      stat.rebase(
        sum(base[idx], additions[idx]),
        sum(max[idx], modifiers[idx]),
      );
    }
  }

  /// Constructs a new unit with default empty inventory and active status.
  #[must_use]
  pub(crate) fn new(character: Character, class: Class, offset: usize) -> Self {
    let gender = character.gender();
    let [hp, strength, magic, skill, speed, luck, defense, resistance] =
      Self::grown_stats([0; 8]);
    let mut unit = Self {
      character,
      gender,
      class,
      level: 1,
      exp: 0,
      hp,
      strength,
      magic,
      skill,
      speed,
      luck,
      defense,
      resistance,
      current_hp: 0,
      boots: 0,
      position: [0; 2],
      partner_position: [0; 2],
      is_on_map: false,
      weapon_exp: [0; 6],
      battles: 0,
      victories: 0,
      inventory: [None, None, None, None, None],
      equipped_slot: None,
      equipped_skills: [None; EQUIPPED_SKILLS_LEN],
      learned_skills: Vec::new(),
      supports: Vec::new(),
      parents: None,
      status: UnitStatus::Active,
      offset,
      raw_bytes: {
        let mut v = vec![0u8; 187];
        for slot in 0..5 {
          v[26 + slot * 5] = 0x04;
        }
        v
      },
    };
    unit.rebase_stats();
    unit.current_hp = unit.max_hp();
    unit
  }

  /// Parses an owned [`Unit`] from a TINU unit record byte slice.
  ///
  /// The unit counts as active until [`Self::set_group_status`] is called.
  ///
  /// # Errors
  ///
  /// Returns [`Error::InvalidByteLength`] if `raw.len() < 67`.
  #[expect(
    clippy::too_many_lines,
    reason = "Comprehensive binary unit record parser matching Awakening TINU layout"
  )]
  pub(crate) fn from_bytes(raw: &[u8], offset: usize) -> Result<Self, Error> {
    if raw.len() < 67 {
      return Err(Error::InvalidByteLength {
        expected: 67,
        actual: raw.len(),
      });
    }
    let char_id = Character::from_raw(u16::from_le_bytes([raw[1], raw[2]]));
    let class_id = Class::from_raw(raw[3]);
    let mut growths = [0u8; 8];
    growths.copy_from_slice(&raw[10..18]);
    let growths = growths.map(u8::cast_signed);

    let level = raw[18];
    let exp = raw[19];
    let current_hp = raw[20];
    let boots = raw[21];
    let position = [raw[22], raw[23]];
    let partner_position = [raw[24], raw[25]];

    let mut inventory = [None, None, None, None, None];
    let mut equipped_slot = None;
    for (slot, inv_slot) in inventory.iter_mut().enumerate() {
      let off = 26 + slot * 5;
      if off + 5 <= raw.len() {
        let id = u16::from_le_bytes([raw[off + 1], raw[off + 2]]);
        if id != 0 && id != 0xFFFF {
          let raw_uses = u16::from_le_bytes([raw[off + 3], raw[off + 4]]);
          let uses = raw_uses & 0x0FFF;
          let item = item::Item::from_raw(id);
          if let Ok(it) = item::HeldItem::with_uses(item, uses) {
            *inv_slot = Some(it);
          }
          if (raw_uses & 0x1000) != 0 {
            equipped_slot = Some(slot);
          }
        }
      }
    }

    let mut equipped_skills = [None; EQUIPPED_SKILLS_LEN];
    for (slot, skill_slot) in equipped_skills.iter_mut().enumerate() {
      let off = 51 + slot * 2;
      let id = u16::from_le_bytes([raw[off], raw[off + 1]]);
      *skill_slot = (id != 0).then(|| Skill::from_raw(id));
    }

    let mut weapon_exp = [0u8; 6];
    weapon_exp.copy_from_slice(&raw[61..67]);

    let support_size = usize::from(raw.get(67).copied().unwrap_or(0));
    let supports = raw
      .get(68..68 + support_size)
      .map_or_else(Vec::new, <[u8]>::to_vec);
    let unk_idx = 67 + 1 + support_size;
    let unk_size = if unk_idx < raw.len() {
      usize::from(raw[unk_idx])
    } else {
      0
    };
    let flags_off = unk_idx + 1 + unk_size;
    let skill_off = flags_off + 0x2A;
    let end_off = skill_off + 0xD;

    let mut learned_skills = Vec::new();
    if skill_off + 0xD <= raw.len() {
      let skill_bytes = &raw[skill_off..skill_off + 0xD];
      for sk_id in 1..=0x66 {
        let byte_idx = sk_id / 8;
        let bit_idx = sk_id % 8;
        if byte_idx < skill_bytes.len()
          && (skill_bytes[byte_idx] & (1 << bit_idx)) != 0
          && let Ok(sk_u16) = u16::try_from(sk_id)
        {
          learned_skills.push(Skill::from_raw(sk_u16));
        }
      }
    }

    let battles = if end_off + 0x33 <= raw.len() {
      u16::from_le_bytes([raw[end_off + 0x31], raw[end_off + 0x32]])
    } else {
      0
    };
    let victories = if end_off + 0x35 <= raw.len() {
      u16::from_le_bytes([raw[end_off + 0x33], raw[end_off + 0x34]])
    } else {
      0
    };

    let [hp, strength, magic, skill, speed, luck, defense, resistance] =
      Self::grown_stats(growths);
    let mut unit = Self {
      character: char_id,
      gender: char_id.gender(),
      class: class_id,
      level,
      exp,
      hp,
      strength,
      magic,
      skill,
      speed,
      luck,
      defense,
      resistance,
      current_hp,
      boots,
      position,
      partner_position,
      is_on_map: false,
      weapon_exp,
      battles,
      victories,
      inventory,
      equipped_slot,
      equipped_skills,
      learned_skills,
      supports,
      parents: None,
      status: UnitStatus::Active,
      offset,
      raw_bytes: raw.to_vec(),
    };
    unit.gender = unit.stored_gender();
    unit.parents = unit.stored_parents();
    unit.rebase_stats();
    Ok(unit)
  }

  /// Returns the gender of a unit that was just read.
  ///
  /// Only the avatar record tells it for units that share one character.
  fn stored_gender(&self) -> Gender {
    if self.character.is_unique() {
      return self.character.gender();
    }
    self
      .avatar()
      .map_or_else(|| self.character.gender(), |avatar| avatar.gender)
  }

  /// Serializes modified unit fields back into a binary unit record.
  #[must_use]
  pub(crate) fn to_bytes(&self) -> Vec<u8> {
    let mut bytes = if self.raw_bytes.is_empty() {
      let mut v = vec![0u8; 187];
      for slot in 0..5 {
        v[26 + slot * 5] = 0x04;
      }
      v
    } else {
      self.raw_bytes.clone()
    };
    if let (Some(parents), Some(range)) = (self.parents, self.parents_range()) {
      parents.write_stats(&mut bytes[range]);
    }
    // A longer list of supports moves everything after it.
    if let (Ok(len), Some(old_len)) =
      (u8::try_from(self.supports.len()), bytes.get(67).copied())
    {
      let stored = iter::once(len).chain(self.supports.iter().copied());
      bytes.splice(67..68 + usize::from(old_len), stored);
    }
    self.write_back(&mut bytes);
    bytes
  }

  /// Returns where the unit's main record ends, and its last two bytes, which
  /// tell what follows it.
  fn main_record_end(&self) -> Option<(usize, [u8; 2])> {
    let raw = &self.raw_bytes;
    let support_len = usize::from(*raw.get(0x43)?);
    let extra_len = usize::from(*raw.get(0x44 + support_len)?);
    let end = 0xBB + support_len + extra_len;
    Some((end, raw.get(end - 2..end)?.try_into().ok()?))
  }

  /// Locates the avatar record that follows the unit's main record, if any.
  fn avatar_record_range(&self) -> Option<ops::Range<usize>> {
    let (start, tail) = self.main_record_end()?;
    let range = start..start + avatar::AvatarCustomization::LOG_BLOCK_LEN;
    (tail == [1, 6] && range.end <= self.raw_bytes.len()).then_some(range)
  }

  /// Locates the record of a child's parents, if any.
  fn parents_range(&self) -> Option<ops::Range<usize>> {
    let (start, tail) = self.main_record_end()?;
    let range = start..start + parents::RECORD_LEN;
    (tail == [0, 1] && range.end <= self.raw_bytes.len()).then_some(range)
  }

  /// Reads the parents of a child from its record.
  fn stored_parents(&self) -> Option<Parents> {
    let record = &self.raw_bytes[self.parents_range()?];
    Some(Parents::from_record(record.try_into().ok()?))
  }

  /// Returns the parents that are recorded with a child.
  #[must_use]
  pub const fn parents(&self) -> Option<&Parents> {
    self.parents.as_ref()
  }

  /// Copies Robin's asset and flaw to a child of Robin, whose caps they change.
  pub(crate) fn set_robin_parent_stats(
    &mut self,
    asset: avatar::StatFocus,
    flaw: avatar::StatFocus,
  ) {
    if let Some(parents) = &mut self.parents {
      parents.set_robin_stats(asset, flaw);
      self.rebase_stats();
    }
  }

  /// Returns the stored support points.
  pub(crate) fn supports(&self) -> &[u8] {
    &self.supports
  }

  /// Returns the support points at a place, which are 0 past the end.
  pub(crate) fn support_points(&self, place: usize) -> u8 {
    self.supports.get(place).copied().unwrap_or(0)
  }

  /// Sets the support points at a place, and leaves out zeros at the end as the
  /// game does.
  pub(crate) fn set_support_points(&mut self, place: usize, points: u8) {
    if self.supports.len() <= place {
      self.supports.resize(place + 1, 0);
    }
    self.supports[place] = points;
    while self.supports.last() == Some(&0) {
      self.supports.pop();
    }
  }

  /// Returns the raw avatar record, which only avatar units carry.
  #[must_use]
  pub(crate) fn avatar_record(&self) -> Option<&[u8]> {
    self.avatar_record_range().map(|r| &self.raw_bytes[r])
  }

  /// Returns the customization of a unit that was made from an avatar.
  #[must_use]
  pub fn avatar(&self) -> Option<avatar::AvatarCustomization> {
    avatar::AvatarCustomization::parse(self.avatar_record()?).ok()
  }

  /// Changes the avatar record, and the stats that depend on it.
  ///
  /// # Errors
  ///
  /// Returns [`avatar::Error::OffsetOutOfBounds`] if the unit has no record.
  pub(crate) fn set_avatar(
    &mut self,
    custom: &avatar::AvatarCustomization,
  ) -> Result<(), avatar::Error> {
    let range = self.avatar_record_range().unwrap_or(0..0);
    custom.write_back(&mut self.raw_bytes[range])?;
    self.rebase_stats();
    Ok(())
  }

  /// Returns what the character adds to each base stat, with the asset and flaw
  /// of an avatar.
  #[must_use]
  pub fn additions(&self) -> [i8; 8] {
    let mut sum = self.character.additions();
    if let Some(avatar) = self.avatar() {
      let asset = avatar.asset.asset_additions();
      let flaw = avatar.flaw.flaw_additions();
      for (idx, value) in sum.iter_mut().enumerate() {
        *value += asset[idx] + flaw[idx];
      }
    }
    sum
  }

  /// Returns what the character adds to the cap of each stat, with the asset and
  /// flaw of an avatar, and what a child gets from its parents.
  ///
  /// Whether the save tells all of it is up to [`Self::modifiers_known`].
  #[must_use]
  pub fn modifiers(&self) -> [i8; 8] {
    let inherited = self.parents.and_then(|parents| parents.modifiers());
    let mut sum = inherited.unwrap_or_else(|| self.character.modifiers());
    if let Some(avatar) = self.avatar() {
      let asset = avatar.asset.asset_modifiers();
      let flaw = avatar.flaw.flaw_modifiers();
      for (idx, value) in sum.iter_mut().enumerate() {
        *value += asset[idx] + flaw[idx];
      }
    }
    sum
  }

  /// Returns whether [`Self::modifiers`] holds everything the game adds.
  ///
  /// It doesn't for characters fedit doesn't know, nor for a child whose parent
  /// is a child too, such as some Morgans.
  #[must_use]
  pub fn modifiers_known(&self) -> bool {
    match self.character {
      Character::Unknown(_) => false,
      child if child.primary_parent().is_some() || child.is_morgan() => self
        .parents
        .is_some_and(|parents| parents.modifiers().is_some()),
      _ => true,
    }
  }

  /// Returns the most HP the unit can have outside of battle.
  ///
  /// Points above the class's cap don't count, and a skill can add to it.
  #[must_use]
  pub fn max_hp(&self) -> u8 {
    let bonus = if self.equipped_skills.contains(&Some(Skill::HpPlus5)) {
      5
    } else {
      0
    };
    self.hp.total().min(self.hp.cap()) + bonus
  }

  /// Returns the byte offset of this unit entry within the TINU block.
  #[must_use]
  pub const fn offset(&self) -> usize {
    self.offset
  }

  /// Returns the canonical character identity.
  #[must_use]
  pub const fn character(&self) -> Character {
    self.character
  }

  /// Returns the concrete 16-bit identifier of this unit in the save file.
  #[must_use]
  pub(crate) const fn raw_id(&self) -> u16 {
    self.character.raw_id()
  }

  /// Returns the concrete 8-bit class identifier in the save file,
  /// resolved against the unit's biological gender.
  #[must_use]
  pub(crate) const fn class_id(&self) -> u8 {
    self.class.raw_id(self.gender)
  }

  /// Returns the unit's own name if it was made from an avatar, or else that of
  /// its character.
  #[must_use]
  pub fn name(&self) -> String {
    let own = || self.avatar().map(|avatar| avatar.name);
    let own = if self.character.is_unique() {
      None
    } else {
      own()
    };
    own.unwrap_or_else(|| self.character.name().to_string())
  }

  /// Returns true if this unit is an essential story anchor.
  #[must_use]
  pub fn is_story_anchor(&self) -> bool {
    self.character.is_story_anchor()
  }

  /// Returns the current class.
  #[must_use]
  pub const fn class(&self) -> Class {
    self.class
  }

  /// Returns the biological gender of this unit.
  #[must_use]
  pub const fn gender(&self) -> Gender {
    self.gender
  }

  /// Sets the unit's biological gender with class compatibility checks.
  ///
  /// # Errors
  ///
  /// Returns [`Error::ClassGenderMismatch`] if the current class is incompatible
  /// with the requested gender.
  pub(crate) fn set_gender(&mut self, gender: Gender) -> Result<(), Error> {
    if !self.class.is_eligible(gender) {
      return Err(Error::ClassGenderMismatch {
        class: self.class,
        gender,
      });
    }
    self.gender = gender;
    if self.character.is_robin() {
      self.character = match gender {
        Gender::Male => Character::RobinM,
        Gender::Female => Character::RobinF,
      };
    } else if self.character.is_morgan() {
      self.character = match gender {
        Gender::Male => Character::MorganM,
        Gender::Female => Character::MorganF,
      };
    }
    self.rebase_stats();
    Ok(())
  }

  /// Returns an iterator over references to the combat attributes (HP, Str, Mag, Skl, Spd, Lck, Def, Res).
  pub fn stats(&self) -> impl Iterator<Item = &Stat> {
    [
      &self.hp,
      &self.strength,
      &self.magic,
      &self.skill,
      &self.speed,
      &self.luck,
      &self.defense,
      &self.resistance,
    ]
    .into_iter()
  }

  /// Returns an iterator over mutable references to the combat attributes.
  pub(crate) fn stats_mut(&mut self) -> impl Iterator<Item = &mut Stat> {
    [
      &mut self.hp,
      &mut self.strength,
      &mut self.magic,
      &mut self.skill,
      &mut self.speed,
      &mut self.luck,
      &mut self.defense,
      &mut self.resistance,
    ]
    .into_iter()
  }

  /// Returns a reference to the combat stat corresponding to `kind`.
  #[must_use]
  pub const fn stat(&self, kind: StatKind) -> &Stat {
    match kind {
      StatKind::Hp => &self.hp,
      StatKind::Strength => &self.strength,
      StatKind::Magic => &self.magic,
      StatKind::Skill => &self.skill,
      StatKind::Speed => &self.speed,
      StatKind::Luck => &self.luck,
      StatKind::Defense => &self.defense,
      StatKind::Resist => &self.resistance,
    }
  }

  /// Returns the combat stat corresponding to `kind` for editing.
  const fn stat_mut(&mut self, kind: StatKind) -> &mut Stat {
    match kind {
      StatKind::Hp => &mut self.hp,
      StatKind::Strength => &mut self.strength,
      StatKind::Magic => &mut self.magic,
      StatKind::Skill => &mut self.skill,
      StatKind::Speed => &mut self.speed,
      StatKind::Luck => &mut self.luck,
      StatKind::Defense => &mut self.defense,
      StatKind::Resist => &mut self.resistance,
    }
  }

  /// Sets the total of a stat by changing the points gained from leveling.
  ///
  /// # Errors
  ///
  /// Returns [`Error::Stat`] if `total` is below the class's and character's
  /// share, or above 99.
  pub(crate) fn set_stat(
    &mut self,
    kind: StatKind,
    total: u8,
  ) -> Result<(), Error> {
    Ok(self.stat_mut(kind).set_total(total)?)
  }

  /// Sets the points of a stat that were gained from leveling.
  ///
  /// # Errors
  ///
  /// Returns [`Error::Stat`] if the total would be above 99.
  pub(crate) fn set_growth(
    &mut self,
    kind: StatKind,
    growth: u8,
  ) -> Result<(), Error> {
    Ok(self.stat_mut(kind).set_growth(growth)?)
  }

  /// Returns the level-up stat growth bonuses.
  #[must_use]
  pub fn growths(&self) -> [i8; 8] {
    [
      self.hp.growth(),
      self.strength.growth(),
      self.magic.growth(),
      self.skill.growth(),
      self.speed.growth(),
      self.luck.growth(),
      self.defense.growth(),
      self.resistance.growth(),
    ]
  }

  /// Returns how many tiles the unit can move, with the bonus from Boots.
  #[must_use]
  pub fn movement(&self) -> u8 {
    self.class.base_movement().saturating_add(self.boots)
  }

  /// Returns the permanent movement bonus from Boots.
  #[must_use]
  pub const fn boots(&self) -> u8 {
    self.boots
  }

  /// Sets the permanent movement bonus from Boots.
  pub(crate) const fn set_boots(&mut self, bonus: u8) {
    self.boots = bonus;
  }

  /// Returns whether two units hold the same values, wherever they were read
  /// from.
  #[must_use]
  pub(crate) fn same_values(&self, other: &Self) -> bool {
    let values = |unit: &Self| {
      let mut unit = unit.clone();
      unit.raw_bytes.clear();
      unit.offset = 0;
      unit.learned_skills.sort_by_key(|skill| skill.raw_id());
      unit
    };
    values(self) == values(other)
  }

  /// Calculates the displayed combat rating.
  ///
  /// Rating = Str + Mag + Skl + Spd + Lck + Def + Res + Mov.
  #[must_use]
  pub fn rating(&self) -> u16 {
    u16::from(self.strength.total())
      + u16::from(self.magic.total())
      + u16::from(self.skill.total())
      + u16::from(self.speed.total())
      + u16::from(self.luck.total())
      + u16::from(self.defense.total())
      + u16::from(self.resistance.total())
      + u16::from(self.movement())
  }

  /// Returns the experience with each of the [`WEAPON_KINDS`].
  #[must_use]
  pub const fn weapon_exp(&self) -> &[u8; 6] {
    &self.weapon_exp
  }

  /// Returns total battles fought by this unit.
  #[must_use]
  pub const fn battles(&self) -> u16 {
    self.battles
  }

  /// Sets total battles fought by this unit.
  pub(crate) fn set_battles(&mut self, battles: u16) {
    self.battles = battles;
  }

  /// Returns total victories won by this unit.
  #[must_use]
  pub const fn victories(&self) -> u16 {
    self.victories
  }

  /// Sets total victories won by this unit.
  pub(crate) fn set_victories(&mut self, victories: u16) {
    self.victories = victories;
  }

  /// Returns the level.
  #[must_use]
  pub const fn level(&self) -> u8 {
    self.level
  }

  /// Sets the level.
  pub(crate) const fn set_level(&mut self, level: u8) {
    self.level = level;
  }

  /// Returns the experience towards the next level.
  #[must_use]
  pub const fn exp(&self) -> u8 {
    self.exp
  }

  /// Sets the experience towards the next level.
  pub(crate) const fn set_exp(&mut self, exp: u8) {
    self.exp = exp;
  }

  /// Returns the equipped skills, where `None` is an empty slot.
  #[must_use]
  pub const fn equipped_skills(&self) -> [Option<Skill>; EQUIPPED_SKILLS_LEN] {
    self.equipped_skills
  }

  /// Replaces the equipped skills.
  ///
  /// They must also be learned: [`crate::Save::edit`] refuses to equip one that
  /// isn't.
  ///
  /// # Errors
  ///
  /// Fails if there are more than slots, or if one stands for an empty slot.
  pub(crate) fn set_equipped_skills(
    &mut self,
    skills: &[Skill],
  ) -> Result<(), Error> {
    if skills.iter().any(|skill| skill.id() == 0) {
      return Err(Error::NotASkill);
    }
    let count = skills.len();
    if count > EQUIPPED_SKILLS_LEN {
      return Err(Error::TooManySkills { count });
    }
    self.equipped_skills =
      std::array::from_fn(|slot| skills.get(slot).copied());
    Ok(())
  }

  /// Returns the learned skills.
  #[must_use]
  pub fn learned_skills(&self) -> &[Skill] {
    &self.learned_skills
  }

  /// Adds a skill to those the unit has learned.
  pub(crate) fn learn(&mut self, skill: Skill) {
    if !self.learned_skills.contains(&skill) {
      self.learned_skills.push(skill);
    }
  }

  /// Removes a skill from those the unit has learned, and unequips it.
  pub(crate) fn forget(&mut self, skill: Skill) {
    self.learned_skills.retain(|&learned| learned != skill);
    if self.equipped_skills.contains(&Some(skill)) {
      let equipped = self.equipped_skills.into_iter().flatten();
      let mut left = equipped.filter(|&equipped| equipped != skill);
      self.equipped_skills = std::array::from_fn(|_| left.next());
    }
  }

  /// Returns whether the unit has learned a skill.
  #[must_use]
  pub fn has_learned(&self, skill: Skill) -> bool {
    self.learned_skills.contains(&skill)
  }

  /// Changes the unit's class with biological gender eligibility enforcement.
  ///
  /// Nothing else changes. If the new class can't use the equipped weapon or
  /// reach the unit's level, [`crate::Save::edit`] refuses the edit and offers
  /// a fix.
  ///
  /// # Errors
  ///
  /// Returns [`Error::ClassGenderMismatch`] if the unit's biological
  /// gender cannot reclass to the requested class.
  pub(crate) fn set_class(&mut self, class: Class) -> Result<(), Error> {
    if !class.is_eligible(self.gender) {
      return Err(Error::ClassGenderMismatch {
        class,
        gender: self.gender,
      });
    }
    self.class = class;
    self.rebase_stats();
    Ok(())
  }

  /// Returns a borrowed slice of the 5 inventory item slots.
  #[must_use]
  pub const fn inventory(&self) -> &[Option<item::HeldItem>; 5] {
    &self.inventory
  }

  /// Returns a reference to the item at index `slot` (0..5).
  #[must_use]
  pub fn item(&self, slot: usize) -> Option<&item::HeldItem> {
    if slot < 5 {
      self.inventory[slot].as_ref()
    } else {
      None
    }
  }

  /// Returns the index of the currently equipped inventory slot, if any.
  #[must_use]
  pub const fn equipped_slot(&self) -> Option<usize> {
    self.equipped_slot
  }

  /// Returns true if the specified slot is the currently equipped weapon.
  #[must_use]
  pub fn is_slot_equipped(&self, slot: usize) -> bool {
    self.equipped_slot == Some(slot)
  }

  /// Equips the item in a slot, instead of the one that was equipped.
  ///
  /// [`crate::Save::edit`] refuses this if the unit can't use the item.
  ///
  /// # Errors
  ///
  /// - Returns [`Error::SlotOutOfBounds`] if there is no such slot.
  /// - Returns [`Error::EmptySlot`] if the slot has no item.
  pub(crate) const fn equip(&mut self, slot: usize) -> Result<(), Error> {
    if slot >= INVENTORY_LEN {
      return Err(Error::SlotOutOfBounds { slot });
    }
    if self.inventory[slot].is_none() {
      return Err(Error::EmptySlot { slot });
    }
    self.equipped_slot = Some(slot);
    Ok(())
  }

  /// Unequips the currently equipped weapon.
  pub(crate) fn unequip(&mut self) {
    self.equipped_slot = None;
  }

  /// Sets an item in a specific inventory slot (0..5).
  ///
  /// An equipped slot stays equipped, so [`crate::Save::edit`] refuses the edit
  /// if the unit can't use the new item.
  ///
  /// # Errors
  ///
  /// Returns [`Error::SlotOutOfBounds`] if `slot >= 5`.
  pub(crate) fn set_item(
    &mut self,
    slot: usize,
    item: item::HeldItem,
  ) -> Result<(), Error> {
    if slot >= 5 {
      return Err(Error::SlotOutOfBounds { slot });
    }
    self.inventory[slot] = Some(item);
    Ok(())
  }

  /// Puts an item in the first empty slot, and returns that slot.
  ///
  /// # Errors
  ///
  /// Returns [`Error::InventoryFull`] if there is none.
  pub(crate) fn give(&mut self, item: item::HeldItem) -> Result<usize, Error> {
    let empty = self.inventory.iter().position(Option::is_none);
    let slot =
      empty.ok_or_else(|| Error::InventoryFull { unit: self.name() })?;
    self.inventory[slot] = Some(item);
    Ok(slot)
  }

  /// Empties a slot, and returns the item that was in it.
  ///
  /// # Errors
  ///
  /// - Returns [`Error::SlotOutOfBounds`] if there is no such slot.
  /// - Returns [`Error::EmptySlot`] if the slot has no item.
  pub(crate) fn take(&mut self, slot: usize) -> Result<item::HeldItem, Error> {
    let item = self.item(slot).copied();
    self.clear_item(slot)?;
    item.ok_or(Error::EmptySlot { slot })
  }

  /// Clears an item slot (0..5), unequipping it if currently active.
  ///
  /// # Errors
  ///
  /// Returns [`Error::SlotOutOfBounds`] if `slot >= 5`.
  pub(crate) fn clear_item(&mut self, slot: usize) -> Result<(), Error> {
    if slot >= 5 {
      return Err(Error::SlotOutOfBounds { slot });
    }
    self.inventory[slot] = None;
    if self.equipped_slot == Some(slot) {
      self.equipped_slot = None;
    }
    Ok(())
  }

  /// Sets the experience with a kind of weapon.
  ///
  /// # Errors
  ///
  /// Returns [`Error::NoWeaponRank`] if `kind` is not one of the six kinds that
  /// have a rank.
  pub(crate) fn set_weapon_exp(
    &mut self,
    kind: item::ItemKind,
    exp: u8,
  ) -> Result<(), Error> {
    let place = WEAPON_KINDS.iter().position(|&with| with == kind);
    self.weapon_exp[place.ok_or(Error::NoWeaponRank { kind })?] = exp;
    Ok(())
  }

  /// Returns current operational combat status.
  #[must_use]
  pub const fn status(&self) -> UnitStatus {
    self.status
  }

  /// Returns high-level deployment availability status.
  #[must_use]
  pub const fn availability(&self) -> Availability {
    match self.status {
      UnitStatus::Active => Availability::Active,
      UnitStatus::Retreated | UnitStatus::Dead => Availability::Inactive,
    }
  }

  /// Returns true if unit is active and eligible for combat deployment.
  #[must_use]
  pub const fn is_active(&self) -> bool {
    match self.status {
      UnitStatus::Active => true,
      UnitStatus::Retreated | UnitStatus::Dead => false,
    }
  }

  /// Sets operational combat status.
  ///
  /// # Errors
  ///
  /// Returns [`Error::AnchorUnitProtected`] if attempting to set a story
  /// anchor unit to [`UnitStatus::Dead`].
  pub(crate) fn set_status(&mut self, status: UnitStatus) -> Result<(), Error> {
    if self.is_story_anchor() && status == UnitStatus::Dead {
      return Err(Error::AnchorUnitProtected {
        character: self.character,
      });
    }
    self.status = status;
    Ok(())
  }

  /// Sets the status that a unit's group stands for.
  pub(crate) const fn set_group_status(&mut self, status: UnitStatus) {
    self.status = status;
  }

  /// Revives a dead or retreated unit to active status with restored hit points.
  pub(crate) fn revive(&mut self) {
    self.status = UnitStatus::Active;
  }

  /// Returns the current HP.
  #[must_use]
  pub const fn current_hp(&self) -> u8 {
    self.current_hp
  }

  /// Sets the current HP.
  pub(crate) const fn set_current_hp(&mut self, hp: u8) {
    self.current_hp = hp;
  }

  /// Returns the unit's column and row on the map, if it is deployed.
  #[must_use]
  pub const fn position(&self) -> Option<(u8, u8)> {
    if self.is_on_map {
      Some((self.position[0], self.position[1]))
    } else {
      None
    }
  }

  /// Returns the column and row of the unit it is paired up with, if it is
  /// deployed.
  #[must_use]
  pub const fn partner_position(&self) -> Option<(u8, u8)> {
    if self.is_on_map {
      Some((self.partner_position[0], self.partner_position[1]))
    } else {
      None
    }
  }

  /// Sets whether the unit's group is on the battle map.
  pub(crate) const fn set_on_map(&mut self, is_on_map: bool) {
    self.is_on_map = is_on_map;
  }

  /// Puts the unit on a tile of the battle map, alone.
  pub(crate) const fn put_on_map(&mut self, position: [u8; 2]) {
    self.is_on_map = true;
    self.position = position;
    self.partner_position = [0; 2];
  }

  /// Writes modified unit fields back into a raw unit slice.
  #[expect(
    clippy::too_many_lines,
    reason = "Comprehensive binary encoder supporting canonical and legacy layouts"
  )]
  pub(crate) fn write_back(&self, slice: &mut [u8]) {
    if slice.len() < 26 {
      return;
    }
    let is_canonical = slice.len() > 26 && slice[26] == 0x04;
    let base = usize::from(is_canonical);

    let pid = self.raw_id().to_le_bytes();
    let same_character = slice[base..base + 2] == pid;
    slice[base..base + 2].copy_from_slice(&pid);
    // Generic enemies have no known gender, so an unchanged class keeps the
    // gendered ID it was loaded with.
    if !same_character || Class::from_raw(slice[base + 2]) != self.class {
      slice[base + 2] = self.class_id();
    }
    let growths = self.growths();
    let g_start = if is_canonical { 10 } else { 9 };
    for (i, &g) in growths.iter().enumerate() {
      if g_start + i < slice.len() {
        slice[g_start + i] = g.cast_unsigned();
      }
    }
    let lvl_off = if is_canonical { 18 } else { 17 };
    if lvl_off + 2 <= slice.len() {
      slice[lvl_off] = self.level;
      slice[lvl_off + 1] = self.exp;
    }
    let hp_off = if is_canonical { 20 } else { 19 };
    if hp_off < slice.len() {
      slice[hp_off] = self.current_hp;
    }
    let boots_off = 21;
    if boots_off < slice.len() {
      slice[boots_off] = self.boots;
    }
    if is_canonical && slice.len() >= 26 {
      slice[22..24].copy_from_slice(&self.position);
      slice[24..26].copy_from_slice(&self.partner_position);
    }

    let inv_start = if is_canonical { 26 } else { 25 };
    for (i, slot) in self.inventory.iter().enumerate() {
      let off = inv_start + i * 5;
      if off + 5 <= slice.len() {
        if let Some(it) = slot {
          let id = it.item().raw_id().to_le_bytes();
          // Bits above the equipped flag belong to the item, such as the one
          // that marks an enemy's drop, so they stay while the item does.
          let kept_flags = if slice[off + 1..off + 3] == id {
            u16::from_le_bytes([slice[off + 3], slice[off + 4]]) & 0xE000
          } else {
            0
          };
          slice[off] = 0x04;
          slice[off + 1..off + 3].copy_from_slice(&id);
          let equipped_flag = if self.equipped_slot == Some(i) {
            0x1000
          } else {
            0
          };
          let raw_uses = (it.uses() & 0x0fff) | equipped_flag | kept_flags;
          slice[off + 3..off + 5].copy_from_slice(&raw_uses.to_le_bytes());
        } else {
          slice[off] = 0x04;
          slice[off + 1..off + 5].fill(0);
        }
      }
    }

    let skl_start = if is_canonical { 51 } else { 50 };
    for (i, slot) in self.equipped_skills.iter().enumerate() {
      let off = skl_start + i * 2;
      if off + 2 <= slice.len() {
        let id = slot.map_or(0, Skill::raw_id);
        slice[off..off + 2].copy_from_slice(&id.to_le_bytes());
      }
    }

    let wr_start = if is_canonical { 61 } else { 60 };
    if wr_start + 6 <= slice.len() {
      slice[wr_start..wr_start + 6].copy_from_slice(&self.weapon_exp);
    }

    if is_canonical && slice.len() > 67 {
      let support_size = slice[67] as usize;
      let unk_idx = 67 + 1 + support_size;
      let unk_size = if unk_idx < slice.len() {
        slice[unk_idx] as usize
      } else {
        0
      };
      let skill_off = unk_idx + 1 + unk_size + 0x2A;
      let end_off = skill_off + 0xD;
      if end_off + 0x35 <= slice.len() {
        slice[end_off + 0x31..end_off + 0x33]
          .copy_from_slice(&self.battles.to_le_bytes());
        slice[end_off + 0x33..end_off + 0x35]
          .copy_from_slice(&self.victories.to_le_bytes());
      }
      if skill_off + 0xD <= slice.len() {
        slice[skill_off..skill_off + 0xD].fill(0);
        for &sk in &self.learned_skills {
          let id = usize::from(sk.raw_id());
          if id > 0 && id <= 0x66 {
            let byte_idx = skill_off + (id / 8);
            if byte_idx < slice.len() {
              slice[byte_idx] |= 1 << (id % 8);
            }
          }
        }
      }
    } else if slice.len() >= 70 {
      slice[66..68].copy_from_slice(&self.battles.to_le_bytes());
      slice[68..70].copy_from_slice(&self.victories.to_le_bytes());
      for &sk in &self.learned_skills {
        let id = usize::from(sk.raw_id());
        if id > 0 {
          let byte_idx = 70 + (id / 8);
          if byte_idx < slice.len() {
            slice[byte_idx] |= 1 << (id % 8);
          }
        }
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_unit_equipment_and_single_equipped_invariant() {
    let mut unit = Unit::new(Character::Chrom, Class::Lord, 0);

    // Lord can use swords, not axes
    assert!(
      unit
        .set_item(0, item::HeldItem::new(item::Item::Falchion))
        .is_ok()
    );
    assert!(
      unit
        .set_item(
          1,
          item::HeldItem::with_uses(item::Item::SteelAxe, 35)
            .expect("steel axe")
        )
        .is_ok()
    );
    assert!(
      unit
        .set_item(
          2,
          item::HeldItem::with_uses(item::Item::Vulnerary, 3)
            .expect("vulnerary")
        )
        .is_ok()
    );

    // Equip Falchion
    assert!(unit.equip(0).is_ok());
    assert_eq!(unit.equipped_slot(), Some(0));
    assert!(unit.is_slot_equipped(0));

    // Only one item at a time. Whether the unit can use it is up to the rules.
    assert!(unit.equip(1).is_ok());
    assert_eq!(unit.equipped_slot(), Some(1));

    // An empty slot, and one that doesn't exist
    assert!(unit.equip(3).is_err());
    assert!(unit.equip(5).is_err());

    // Unequip
    unit.unequip();
    assert_eq!(unit.equipped_slot(), None);
  }

  #[test]
  fn test_class_change_leaves_weapon_for_the_rules() {
    let mut unit = Unit::new(Character::Chrom, Class::Lord, 0);
    assert!(
      unit
        .set_item(0, item::HeldItem::new(item::Item::Falchion))
        .is_ok()
    );
    assert!(unit.equip(0).is_ok());
    assert_eq!(unit.equipped_slot(), Some(0));

    // An Archer can't use swords, but only the caller may unequip it.
    assert!(unit.set_class(Class::Archer).is_ok());
    assert_eq!(unit.equipped_slot(), Some(0));
  }

  #[test]
  fn test_class_gender_restrictions_and_resolution() {
    let mut chrom = Unit::new(Character::Chrom, Class::Lord, 0);
    // Chrom cannot become a Bride or Pegasus Knight
    assert!(chrom.set_class(Class::Bride).is_err());
    assert!(chrom.set_class(Class::PegasusKnight).is_err());
    assert!(chrom.set_class(Class::DarkFlier).is_err());

    // Chrom can become a Dread Fighter or Berserker
    assert!(chrom.set_class(Class::DreadFighter).is_ok());
    assert!(chrom.set_class(Class::Berserker).is_ok());

    // Reverting to Lord gives ID 0 (Lord M)
    assert!(chrom.set_class(Class::Lord).is_ok());
    let mut slice = [0u8; 32];
    chrom.write_back(&mut slice);
    assert_eq!(slice[2], 0);

    // Lucina
    let mut lucina = Unit::new(Character::Lucina, Class::Lord, 0);
    // Lucina as Lord gives ID 1 (Lord F)
    let mut lucina_slice = [0u8; 32];
    lucina.write_back(&mut lucina_slice);
    assert_eq!(lucina_slice[2], 1);

    // Lucina can become a Bride or Dark Flier, but not a Berserker
    assert!(lucina.set_class(Class::Bride).is_ok());
    assert!(lucina.set_class(Class::DarkFlier).is_ok());
    assert!(lucina.set_class(Class::Berserker).is_err());
  }

  #[test]
  fn test_lord_stats_differ_by_gender() {
    let chrom = Unit::new(Character::Chrom, Class::Lord, 0);
    let lucina = Unit::new(Character::Lucina, Class::Lord, 0);
    assert_eq!((chrom.hp.base(), chrom.speed.cap()), (18 + 2, 26 + 1));
    assert_eq!((lucina.hp.base(), lucina.speed.cap()), (16 + 12, 28));
  }

  #[test]
  fn test_unit_availability_abstractions() {
    let mut cordelia = Unit::new(Character::Cordelia, Class::DarkFlier, 0);
    assert_eq!(cordelia.availability(), Availability::Active);
    assert!(cordelia.is_active());

    assert!(cordelia.set_status(UnitStatus::Dead).is_ok());
    assert_eq!(cordelia.availability(), Availability::Inactive);
    assert!(!cordelia.is_active());

    cordelia.revive();
    assert_eq!(cordelia.availability(), Availability::Active);
    assert!(cordelia.is_active());
  }

  #[test]
  fn test_story_anchor_unit_protection() {
    let mut chrom = Unit::new(Character::Chrom, Class::Lord, 0);
    assert!(chrom.is_story_anchor());
    assert!(chrom.set_status(UnitStatus::Dead).is_err());
    assert!(chrom.set_status(UnitStatus::Retreated).is_ok());
    assert_eq!(chrom.status(), UnitStatus::Retreated);

    let mut donnel = Unit::new(Character::Donnel, Class::Villager, 180);
    assert!(!donnel.is_story_anchor());
    assert!(donnel.set_status(UnitStatus::Dead).is_ok());
    assert_eq!(donnel.status(), UnitStatus::Dead);
    assert_eq!(donnel.hp.growth(), 0);

    donnel.revive();
    assert_eq!(donnel.status(), UnitStatus::Active);
  }

  #[test]
  fn test_unit_skills_and_raw_id() {
    let mut robin = Unit::new(Character::RobinM, Class::Tactician, 0);
    assert_eq!(robin.raw_id(), 0);
    assert!(robin.set_gender(Gender::Female).is_ok());
    assert_eq!(robin.raw_id(), 1);

    assert_eq!(robin.equipped_skills(), [None; 5]);
    let skills = [
      Skill::Veteran,
      Skill::Solidarity,
      Skill::Ignis,
      Skill::RallySpectrum,
      Skill::LimitBreaker,
    ];
    assert!(robin.set_equipped_skills(&skills).is_ok());
    assert_eq!(robin.equipped_skills(), skills.map(Some));
    assert!(robin.set_equipped_skills(&[Skill::Veteran; 6]).is_err());
    assert!(robin.set_equipped_skills(&[Skill::from_id(0)]).is_err());
    assert_eq!(robin.equipped_skills(), skills.map(Some));
    assert!(!robin.has_learned(Skill::Veteran));
    for skill in skills {
      robin.learn(skill);
    }
    robin.learn(Skill::Veteran);
    assert_eq!(robin.learned_skills(), skills);

    // The others move up, so no empty slot is left between them.
    robin.forget(Skill::Veteran);
    assert_eq!(robin.learned_skills(), &skills[1..]);
    let left = [
      Some(Skill::Solidarity),
      Some(Skill::Ignis),
      Some(Skill::RallySpectrum),
      Some(Skill::LimitBreaker),
      None,
    ];
    assert_eq!(robin.equipped_skills(), left);

    let mut slice = [0u8; 80];
    robin.write_back(&mut slice);
    assert_eq!(
      u16::from_le_bytes([slice[50], slice[51]]),
      Skill::Solidarity.raw_id()
    );
    assert_eq!(slice[58..60], [0, 0]);
  }

  #[test]
  fn test_unit_stat_mutations_and_battles() {
    let mut chrom = Unit::new(Character::Chrom, Class::Lord, 0);
    assert!(chrom.hp.set_total(99).is_ok());
    assert_eq!(chrom.hp.total(), 99);
    assert!(chrom.hp.set_total(0).is_err());
    assert!(chrom.strength.set_total(50).is_ok());
    assert_eq!(chrom.strength.total(), 50);
    assert!(chrom.strength.set_total(100).is_err());

    chrom.set_battles(42);
    assert_eq!(chrom.battles(), 42);
    chrom.set_victories(30);
    assert_eq!(chrom.victories(), 30);

    // Direct StatKind query & mutation
    assert_eq!(chrom.stat(StatKind::Hp).total(), 99);
    assert!(chrom.strength.set_total(45).is_ok());
    assert_eq!(chrom.stat(StatKind::Strength).total(), 45);
    let totals: Vec<u8> = chrom.stats().map(Stat::total).collect();
    assert_eq!(totals[0], 99); // HP
    assert_eq!(totals[1], 45); // Str

    let mut slice = [0u8; 80];
    chrom.write_back(&mut slice);
    assert_eq!(u16::from_le_bytes([slice[66], slice[67]]), 42);
    assert_eq!(u16::from_le_bytes([slice[68], slice[69]]), 30);
  }

  #[test]
  fn test_unit_movement_and_boots() {
    let mut paladin = Unit::new(Character::Chrom, Class::Paladin, 0);
    assert_eq!(paladin.movement(), 8);
    assert_eq!(paladin.boots(), 0);

    paladin.set_boots(4);
    assert_eq!(paladin.boots(), 4);
    assert_eq!(paladin.movement(), 12);

    paladin.set_boots(91);
    assert_eq!(paladin.movement(), 99);

    // Reclassing to Tactician (base 5) preserves bonus: 5 + 91 = 96 <= 99
    assert!(paladin.set_class(Class::Tactician).is_ok());
    assert_eq!(paladin.movement(), 96);
  }
}
