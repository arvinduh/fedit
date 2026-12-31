//! One unit's record.
//!
//! A record is a run of fixed-size sections around a support list whose length
//! varies. Units on the map have one more section, and the avatar and children
//! each have their own ending. Every byte is kept, including those whose
//! meaning isn't known.

use std::cmp;

use fedit_save;

use crate::avatar;
use crate::character;
use crate::class;
use crate::error;
use crate::held;
use crate::item;
use crate::roster;
use crate::skill;
use crate::stat;

/// Offset of the father's ID in a child's section, followed by a boon and bane
/// if it is an avatar.
const FATHER: usize = 3;

/// Offset of the mother's ID in a child's section, followed by the same.
const MOTHER: usize = 17;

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

/// Offset of the points gained in each stat in the main section.
const GAINED: usize = 0x1F;

/// Offset of the points from statues in the main section.
const FROM_STATUES: usize = 0x27;

/// Offset of the experience with each kind of weapon in the main section.
const WEAPON_EXP: usize = 0x3F;

/// Offset of the current HP in the main section.
const CURRENT_HP: usize = 0x47;

/// Maximum HP that the skill "HP +5" adds while it is equipped.
const HP_PLUS_5: u8 = 5;

/// Offset of the equipped skills in the main section.
const EQUIPPED_SKILLS: usize = 0x59;

/// Offset of the friend with rank A+ in the extra section.
const A_PLUS: usize = 1;

/// Offset of the extra movement from Boots in the extra section.
///
/// Only one public save has numbers here: 1 or 2 for six units, and no Boots
/// left in the convoy. The others, with or without unused Boots, all have 0.
const BOOTS: usize = 0x0C;

/// Offset of the number of battles in the record.
const BATTLES: usize = 0x0A;

/// Offset of the number of battles won in the record.
const VICTORIES: usize = 0x0C;

/// Least experience a unit has with a kind of weapon, which is rank E.
pub const MIN_WEAPON_EXP: u8 = 1;

/// Most experience a unit can have with a kind of weapon, which is rank S.
pub const MAX_WEAPON_EXP: u8 = 251;

/// Most movement that Boots can give a unit, which can use them twice.
///
/// See <https://fireemblemwiki.org/wiki/Boots>.
pub const MAX_BOOTS: u8 = 2;

/// Number of skills that the save can store as learned, counting skill 0.
///
/// The ones after them belong to one character each, who always has them.
pub(crate) const LEARNED_LEN: u16 = 0x14 * 8;

/// Value of the map position of a unit that isn't on the map.
const NOT_ON_MAP: u8 = 0xFF;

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

impl WeaponExp {
  /// Returns the experience with one kind of weapon.
  #[must_use]
  pub const fn get(&self, kind: item::WeaponKind) -> u8 {
    match kind {
      item::WeaponKind::Sword => self.sword,
      item::WeaponKind::Lance => self.lance,
      item::WeaponKind::Axe => self.axe,
      item::WeaponKind::Shuriken => self.shuriken,
      item::WeaponKind::Bow => self.bow,
      item::WeaponKind::Tome => self.tome,
      item::WeaponKind::Staff => self.staff,
      item::WeaponKind::Dragonstone | item::WeaponKind::Beaststone => {
        self.stone
      }
    }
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
    self.parent_at(FATHER)
  }

  /// Returns the child's mother.
  #[must_use]
  pub const fn mother(&self) -> character::CharacterId {
    self.parent_at(MOTHER)
  }

  /// Reads a parent's ID.
  const fn parent_at(&self, at: usize) -> character::CharacterId {
    let id = u16::from_le_bytes([self.bytes[at], self.bytes[at + 1]]);
    character::CharacterId(id)
  }
}

/// What sort of unit a record describes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Origin {
  /// Neither an avatar nor a child.
  Standard,
  /// A player's avatar. Avatars from other players' castles are included, so a
  /// save can hold several.
  Avatar(avatar::Avatar),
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
  /// The friend with rank A+, bonuses, hair color and data that isn't understood
  /// yet.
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
      4 => {
        Origin::Avatar(avatar::Avatar::new(cursor.array().map_err(damaged)?))
      }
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
        bytes.extend(avatar.bytes());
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

  /// Sets the points gained in a stat.
  ///
  /// The current HP is a total that includes the points gained in HP, so it
  /// changes by the difference.
  pub(crate) fn set_growth(&mut self, kind: stat::StatKind, points: i8) {
    let at = GAINED + kind.place();
    let old = self.main[at].cast_signed();
    self.main[at] = points.cast_unsigned();
    if kind == stat::StatKind::Hp {
      self.shift_hp(i16::from(points) - i16::from(old));
    }
  }

  /// Changes the current HP along with the maximum.
  ///
  /// It never goes above what the class allows, so if it is already at that
  /// limit, it can end up below the maximum. That is safe, but HP above the
  /// maximum may not be.
  pub(crate) fn shift_hp(&mut self, change: i16) {
    let hp = self.current_hp();
    if hp == 0 {
      return;
    }
    let class = self.class().known();
    let limit = class.map_or(hp, |class| class.max_hp() + self.skill_hp());
    // HP that is already above the limit doesn't rise, but it can fall.
    let shifted = i16::from(hp) + change;
    let shifted = shifted.clamp(1, i16::from(limit.max(hp)));
    self.main[CURRENT_HP] = u8::try_from(shifted).unwrap_or(hp);
  }

  /// Sets the experience with a kind of weapon.
  pub(crate) const fn set_weapon_exp(
    &mut self,
    kind: item::WeaponKind,
    exp: u8,
  ) {
    let place = match kind {
      item::WeaponKind::Sword => 0,
      item::WeaponKind::Lance => 1,
      item::WeaponKind::Axe => 2,
      item::WeaponKind::Shuriken => 3,
      item::WeaponKind::Bow => 4,
      item::WeaponKind::Tome => 5,
      item::WeaponKind::Staff => 6,
      item::WeaponKind::Dragonstone | item::WeaponKind::Beaststone => 7,
    };
    self.main[WEAPON_EXP + place] = exp;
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

  /// Adds a skill to those it has learned, or removes it from them.
  ///
  /// Returns `false` and changes nothing if the save has no place for it.
  pub(crate) fn set_learned(
    &mut self,
    skill: skill::SkillId,
    is_learned: bool,
  ) -> bool {
    if skill == skill::SkillId::EMPTY || skill.0 >= LEARNED_LEN {
      return false;
    }
    let bit = 1 << (skill.0 % 8);
    let byte = &mut self.learned[usize::from(skill.0 / 8)];
    if is_learned {
      *byte |= bit;
    } else {
      *byte &= !bit;
    }
    true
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

  /// Equips the item in a slot instead of what was equipped, and moves it to
  /// the first slot, as the game does. The items before it move down.
  ///
  /// Returns `false` and changes nothing if the slot holds nothing.
  pub(crate) fn equip(&mut self, slot: usize) -> bool {
    let equipped = self.item(slot).map(held::HeldItem::equipped);
    let Some(Ok(bytes)) = equipped.map(held::HeldItem::unit_bytes) else {
      return false;
    };
    self.unequip();
    self.inventory[..=slot].rotate_right(1);
    self.inventory[0] = bytes;
    true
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

  /// Returns whether it can have a class through normal play.
  ///
  /// Only covers the classes that nobody can get from a friend or partner.
  /// Children can inherit most of them. A character without a known name always
  /// passes.
  ///
  /// See <https://serenesforest.net/fire-emblem-fates/hoshidan-classes/class-changing/>.
  #[must_use]
  pub fn is_usual_class(&self, class: class::Class) -> bool {
    let Some(character) = self.character().known() else {
      return true;
    };
    let is_child = matches!(self.origin, Origin::Child(_));
    match class {
      class::Class::Songstress => character == character::Character::Azura,
      class::Class::NohrPrince
      | class::Class::NohrPrincess
      | class::Class::NohrNobleMale
      | class::Class::NohrNobleFemale
      | class::Class::HoshidoNobleMale
      | class::Class::HoshidoNobleFemale => {
        let corrin = [
          character::Character::CorrinMale,
          character::Character::CorrinFemale,
        ];
        is_child || corrin.contains(&character)
      }
      class::Class::KitsuneMale
      | class::Class::KitsuneFemale
      | class::Class::NineTailsMale
      | class::Class::NineTailsFemale => {
        is_child || character == character::Character::Kaden
      }
      class::Class::WolfskinMale
      | class::Class::WolfskinFemale
      | class::Class::WolfssegnerMale
      | class::Class::WolfssegnerFemale => {
        is_child || character == character::Character::Keaton
      }
      class::Class::VillagerMale | class::Class::VillagerFemale => {
        is_child || character == character::Character::Mozu
      }
      _ => true,
    }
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
  /// Unlike the other stats, this includes the character's and class's share.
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
  pub fn gained_stats(&self) -> stat::Stats {
    self.stats_at(GAINED)
  }

  /// Returns the stat points it gained from statues in the castle.
  #[must_use]
  pub fn statue_stats(&self) -> stat::Stats {
    self.stats_at(FROM_STATUES)
  }

  /// Returns the extra movement it got from Boots.
  ///
  /// The class's own movement isn't in the save.
  #[must_use]
  pub const fn boots(&self) -> u8 {
    self.extra[BOOTS]
  }

  /// Sets the extra movement from Boots.
  pub(crate) const fn set_boots(&mut self, bonus: u8) {
    self.extra[BOOTS] = bonus;
  }

  /// Returns its experience with each weapon type.
  #[must_use]
  pub const fn weapon_exp(&self) -> WeaponExp {
    WeaponExp {
      sword: self.main[WEAPON_EXP],
      lance: self.main[WEAPON_EXP + 1],
      axe: self.main[WEAPON_EXP + 2],
      shuriken: self.main[WEAPON_EXP + 3],
      bow: self.main[WEAPON_EXP + 4],
      tome: self.main[WEAPON_EXP + 5],
      staff: self.main[WEAPON_EXP + 6],
      stone: self.main[WEAPON_EXP + 7],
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
    (1..LEARNED_LEN).filter_map(|raw| {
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

  /// Returns whether the item in a slot is equipped.
  #[must_use]
  pub fn is_slot_equipped(&self, slot: usize) -> bool {
    self.item(slot).is_some_and(|held| held.is_equipped())
  }

  /// Returns its support points, one number for each possible partner.
  ///
  /// The save doesn't say who the partners are. [`crate::Save::supports_of`]
  /// does. Units from elsewhere, such as other players' avatars, have none.
  #[must_use]
  pub fn support_points(&self) -> &[u8] {
    &self.supports
  }

  /// Sets the support points in a place that the unit has.
  pub(crate) fn set_support_points(&mut self, place: usize, points: u8) {
    self.supports[place] = points;
  }

  /// Returns the friend it has rank A+ with, if any.
  ///
  /// Only the unit itself says so. The friend can have rank A+ with someone
  /// else.
  #[must_use]
  pub fn a_plus_partner(&self) -> Option<character::CharacterId> {
    let id = u16::from_le_bytes([self.extra[A_PLUS], self.extra[A_PLUS + 1]]);
    (id != 0).then_some(character::CharacterId(id))
  }

  /// Sets the friend it has rank A+ with.
  pub(crate) fn set_a_plus_partner(
    &mut self,
    friend: Option<character::Character>,
  ) {
    let id = friend.map_or(0, |friend| friend.id().0);
    [self.extra[A_PLUS], self.extra[A_PLUS + 1]] = id.to_le_bytes();
  }

  /// Returns what only an avatar has, if the unit is one.
  #[must_use]
  pub const fn avatar(&self) -> Option<&avatar::Avatar> {
    match &self.origin {
      Origin::Avatar(avatar) => Some(avatar),
      Origin::Standard | Origin::Child(_) => None,
    }
  }

  /// Replaces what only an avatar has.
  pub(crate) const fn set_avatar(&mut self, avatar: avatar::Avatar) {
    self.origin = Origin::Avatar(avatar);
  }

  /// Changes the boon and bane of a parent, if this is a child of that avatar.
  ///
  /// A child can come from the avatar of another player, so the old boon and
  /// bane have to match too.
  pub(crate) fn set_parent_traits(
    &mut self,
    parent: character::CharacterId,
    old: [u8; 2],
    new: [u8; 2],
  ) {
    let Origin::Child(child) = &mut self.origin else {
      return;
    };
    let [low, high] = parent.0.to_le_bytes();
    for at in [FATHER, MOTHER] {
      let place = &mut child.bytes[at..at + 4];
      if *place == [low, high, old[0], old[1]] {
        place[2..].copy_from_slice(&new);
      }
    }
  }

  /// Returns the father and mother, if the unit is a child.
  #[must_use]
  pub const fn parents(&self) -> Option<[character::CharacterId; 2]> {
    match &self.origin {
      Origin::Child(child) => Some([child.father(), child.mother()]),
      Origin::Standard | Origin::Avatar(_) => None,
    }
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

  /// Reads the eight stats stored at an offset in the main section.
  fn stats_at(&self, at: usize) -> stat::Stats {
    let [hp, strength, magic, skill, speed, luck, defense, resistance] =
      std::array::from_fn(|stat| self.main[at + stat].cast_signed());
    stat::Stats {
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
