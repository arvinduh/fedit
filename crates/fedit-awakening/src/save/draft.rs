//! A save while it is being changed.
//!
//! [`Save::edit`] lends out a [`Draft`]. Its methods, and those of what can be
//! reached from it, are the changes that can be made. They only fail if there is
//! no place for a value, or if it can't be stored. None of them check the rules:
//! that happens once the draft is given back, because some rules need the whole
//! save.
//!
//! Changes that are always refused have no method here. They only exist as an
//! [`Edit`].

use std::ops;

use crate::save::AvatarCustomization;
use crate::save::BattleEdit;
use crate::save::ConvoyEdit;
use crate::save::Difficulty;
use crate::save::Edit;
use crate::save::Error;
use crate::save::ForgesEdit;
use crate::save::Forging;
use crate::save::Mode;
use crate::save::ParalogueState;
use crate::save::PlayTime;
use crate::save::Save;
use crate::save::SupportRank;
use crate::save::UnitEdit;
use crate::save::convoy;
use crate::save::roster;
use crate::save::roster::UnitId;

/// A copy of a save that can be changed.
///
/// Everything that can be read from a [`Save`] can be read from this too. Only
/// `unit`, `convoy` and `forges` are different: they return what can be changed.
#[derive(Debug)]
pub struct Draft<'a> {
  /// The copy.
  save: &'a mut Save,
}

impl<'a> Draft<'a> {
  /// Lends out a copy of a save.
  pub(crate) const fn new(save: &'a mut Save) -> Self {
    Self { save }
  }
}

impl ops::Deref for Draft<'_> {
  type Target = Save;

  fn deref(&self) -> &Save {
    self.save
  }
}

impl Draft<'_> {
  /// Sets the gold held, up to 999,999.
  pub const fn set_gold(&mut self, gold: u32) {
    self.save.campaign.set_gold(gold);
  }

  /// Sets the renown, up to 999,999.
  pub const fn set_renown(&mut self, renown: u32) {
    self.save.campaign.set_renown(renown);
  }

  /// Sets the play time, up to 999:59:59.
  pub fn set_play_time(&mut self, time: PlayTime) {
    self.save.preview.set_play_time(time);
    self.save.campaign.set_play_time(time);
  }

  /// Sets the difficulty, but not to or from Lunatic+.
  pub const fn set_difficulty(&mut self, difficulty: Difficulty) {
    self.save.preview.set_difficulty(difficulty);
    self.save.campaign.set_difficulty(difficulty);
  }

  /// Sets what happens to units that fall in battle.
  ///
  /// It can't change during a battle, or while units have fallen.
  pub const fn set_mode(&mut self, mode: Mode) {
    self.save.preview.set_mode(mode);
    self.save.campaign.set_mode(mode);
  }

  /// Unlocks a paralogue that the story has reached, or locks it again.
  ///
  /// Paralogues count from 1. They can't be completed this way, and those that
  /// open with `SpotPass` data can't be changed.
  ///
  /// # Errors
  ///
  /// Fails if there is no paralogue with this number.
  pub fn set_paralogue(
    &mut self,
    number: u8,
    state: ParalogueState,
  ) -> Result<(), Error> {
    self.save.set_paralogue(number, state)
  }

  /// Replaces Robin's customization, except for the gender.
  ///
  /// # Errors
  ///
  /// Fails if a value can't be stored, or if there is no Robin.
  pub fn set_avatar(
    &mut self,
    custom: &AvatarCustomization,
  ) -> Result<(), Error> {
    self.save.set_avatar(custom)
  }

  /// Sets the support rank between two characters in the army.
  ///
  /// Chrom's marriage can't change after chapter 11.
  ///
  /// # Errors
  ///
  /// Fails if the two can't have this rank, or if one isn't in the army.
  pub fn set_support(
    &mut self,
    a: roster::Character,
    b: roster::Character,
    rank: SupportRank,
  ) -> Result<(), Error> {
    self.save.set_support(a, b, rank)
  }

  /// Marries a child's fixed parent to another character, as
  /// [`Self::set_support`] does.
  ///
  /// # Errors
  ///
  /// Fails if `child` isn't a child, or if the two can't marry.
  pub fn set_father(
    &mut self,
    child: roster::Character,
    father: roster::Character,
  ) -> Result<(), Error> {
    self.save.set_child_father(child, father)
  }

  /// Returns a unit to change.
  ///
  /// # Errors
  ///
  /// Fails if there is none with this ID, or if it has fallen or is on the
  /// battle map, because fedit can't change those yet.
  pub fn unit(&mut self, id: UnitId) -> Result<UnitDraft<'_>, Error> {
    self.save.unit_mut(id)?;
    let save = &mut *self.save;
    Ok(UnitDraft { save, id })
  }

  /// Returns the convoy to change.
  pub const fn convoy(&mut self) -> ConvoyDraft<'_> {
    ConvoyDraft { save: self.save }
  }

  /// Returns the forged weapons to change.
  pub const fn forges(&mut self) -> ForgesDraft<'_> {
    ForgesDraft { save: self.save }
  }

  /// Makes a change that is given as a value, such as a suggested fix.
  ///
  /// # Errors
  ///
  /// Fails if there is no place for the change, or if a value can't be stored.
  pub fn make(&mut self, edit: &Edit) -> Result<(), Error> {
    match *edit {
      Edit::Gold(gold) => self.set_gold(gold),
      Edit::Renown(renown) => self.set_renown(renown),
      Edit::PlayTime(time) => self.set_play_time(time),
      Edit::Difficulty(difficulty) => self.set_difficulty(difficulty),
      Edit::Mode(mode) => self.set_mode(mode),
      Edit::Chapter(chapter) => self.save.set_chapter(chapter)?,
      Edit::Paralogue { number, state } => self.set_paralogue(number, state)?,
      Edit::Avatar(ref custom) => self.set_avatar(custom)?,
      Edit::Support { a, b, rank } => self.set_support(a, b, rank)?,
      Edit::Father { child, father } => self.set_father(child, father)?,
      Edit::Unit(id, ref edit) => self.unit(id)?.make(edit)?,
      Edit::AddUnit { character, class } => {
        self.save.roster.add_unit(character, class)?;
      }
      Edit::RemoveUnit(id) => {
        self.save.roster.remove_unit(camp_index(id)?)?;
      }
      Edit::Convoy(ref edit) => self.convoy().make(edit)?,
      Edit::Forges(ref edit) => self.forges().make(edit)?,
      Edit::Battle(edit) => self.make_battle(edit)?,
    }
    Ok(())
  }

  /// Makes several changes that are given as values, in order.
  ///
  /// # Errors
  ///
  /// Same as [`Self::make`].
  pub fn make_all(&mut self, edits: &[Edit]) -> Result<(), Error> {
    edits.iter().try_for_each(|edit| self.make(edit))
  }

  /// Makes a change to the units on the battle map, which is always refused
  /// later.
  fn make_battle(&mut self, edit: BattleEdit) -> Result<(), Error> {
    let save = &mut *self.save;
    match edit {
      BattleEdit::Deploy { unit, to } => save.bookmark_deploy_unit(unit, to),
      BattleEdit::Withdraw { unit } => save.bookmark_undeploy_unit(unit),
      BattleEdit::Move { unit, to } => save.bookmark_move_unit(unit, to),
      BattleEdit::Defeat { unit } => save.bookmark_kill_unit(unit),
      BattleEdit::AddEnemy {
        character,
        class,
        to,
      } => save.bookmark_spawn_enemy(character, class, to).map(drop),
      BattleEdit::RemoveEnemy { unit } => save.bookmark_remove_enemy(unit),
      BattleEdit::AddAlly {
        character,
        class,
        to,
      } => save.bookmark_spawn_ally(character, class, to).map(drop),
      BattleEdit::RemoveAlly { unit } => save.bookmark_remove_ally(unit),
    }
  }
}

impl Save {
  /// Returns a unit for editing.
  ///
  /// Whether the battle map keeps values of its own for the units on it is not
  /// decoded, so units on it can't be edited.
  ///
  /// # Errors
  ///
  /// Returns [`Error::UnsupportedEdit`] if the unit can't be edited, or
  /// [`Error::NoSuchUnit`] if there is none at `id`.
  pub(crate) fn unit_mut(
    &mut self,
    id: UnitId,
  ) -> Result<&mut roster::Unit, Error> {
    if self.unit(id).is_none() {
      return Err(Error::NoSuchUnit { id });
    }
    let edit = match id.group {
      roster::Group::Camp => None,
      roster::Group::Deployed if !self.is_bookmark() => None,
      roster::Group::Fallen => Some("editing fallen units"),
      _ => Some("editing units on the battle map"),
    };
    if let Some(edit) = edit {
      return Err(Error::UnsupportedEdit { edit });
    }
    let units = self.roster.groups_mut().group_mut(id.group);
    units.get_mut(id.index).ok_or(Error::NoSuchUnit { id })
  }
}

/// Returns a unit's index in the camp, for edits that only work there.
fn camp_index(id: UnitId) -> Result<usize, Error> {
  if id.group == roster::Group::Camp {
    Ok(id.index)
  } else {
    Err(Error::UnsupportedEdit {
      edit: "removing or reviving units outside the camp",
    })
  }
}

/// A unit in a copy of a save, which can be changed.
///
/// Everything that can be read from a [`roster::Unit`] can be read from this
/// too. Slots count from 0 to 4.
#[derive(Debug)]
pub struct UnitDraft<'a> {
  /// The copy. Forging changes more of it than the unit.
  save: &'a mut Save,
  /// Where the unit is in it. There is always one.
  id: UnitId,
}

impl ops::Deref for UnitDraft<'_> {
  type Target = roster::Unit;

  fn deref(&self) -> &roster::Unit {
    &self.save.group(self.id.group)[self.id.index]
  }
}

impl UnitDraft<'_> {
  /// Returns the unit itself.
  fn unit_mut(&mut self) -> &mut roster::Unit {
    let groups = self.save.roster.groups_mut();
    &mut groups.group_mut(self.id.group)[self.id.index]
  }

  /// Sets the class. Points gained from leveling stay.
  ///
  /// # Errors
  ///
  /// Fails if the class is only for the other gender.
  pub fn set_class(&mut self, class: roster::Class) -> Result<(), Error> {
    Ok(self.unit_mut().set_class(class)?)
  }

  /// Sets the level, up to what the class allows.
  ///
  /// Points gained from leveling stay.
  pub fn set_level(&mut self, level: u8) {
    self.unit_mut().set_level(level);
  }

  /// Sets the experience towards the next level, up to 99.
  pub fn set_exp(&mut self, exp: u8) {
    self.unit_mut().set_exp(exp);
  }

  /// Sets the total of a stat, with the class's and character's share.
  ///
  /// # Errors
  ///
  /// Fails if the total is less than that share, or more than 99.
  pub fn set_stat(
    &mut self,
    kind: roster::StatKind,
    total: u8,
  ) -> Result<(), Error> {
    Ok(self.unit_mut().set_stat(kind, total)?)
  }

  /// Sets the points of a stat that were gained from leveling.
  ///
  /// # Errors
  ///
  /// Fails if the total would be more than 99.
  pub fn set_growth(
    &mut self,
    kind: roster::StatKind,
    growth: u8,
  ) -> Result<(), Error> {
    Ok(self.unit_mut().set_growth(kind, growth)?)
  }

  /// Sets the current HP, from 1 to the most the unit can have.
  pub fn set_current_hp(&mut self, hp: u8) {
    self.unit_mut().set_current_hp(hp);
  }

  /// Sets the experience with a kind of weapon, up to 90.
  ///
  /// # Errors
  ///
  /// Fails if units gain no experience with this kind.
  pub fn set_weapon_exp(
    &mut self,
    kind: convoy::ItemKind,
    exp: u8,
  ) -> Result<(), Error> {
    Ok(self.unit_mut().set_weapon_exp(kind, exp)?)
  }

  /// Sets the extra movement from Boots, up to 91.
  pub fn set_boots(&mut self, bonus: u8) {
    self.unit_mut().set_boots(bonus);
  }

  /// Sets the number of battles fought.
  pub fn set_battles(&mut self, battles: u16) {
    self.unit_mut().set_battles(battles);
  }

  /// Sets the number of battles won.
  pub fn set_victories(&mut self, victories: u16) {
    self.unit_mut().set_victories(victories);
  }

  /// Adds a skill to those the unit has learned.
  pub fn learn(&mut self, skill: roster::Skill) {
    self.unit_mut().learn(skill);
  }

  /// Removes a skill from those the unit has learned, and unequips it.
  pub fn forget(&mut self, skill: roster::Skill) {
    self.unit_mut().forget(skill);
  }

  /// Replaces the equipped skills with up to five that the unit has learned.
  ///
  /// # Errors
  ///
  /// Fails if there are more skills than slots, or if one of them is skill 0,
  /// which stands for an empty slot.
  pub fn equip_skills(
    &mut self,
    skills: impl IntoIterator<Item = roster::Skill>,
  ) -> Result<(), Error> {
    let skills: Vec<_> = skills.into_iter().collect();
    Ok(self.unit_mut().set_equipped_skills(&skills)?)
  }

  /// Puts an item in the first empty slot, and returns that slot.
  ///
  /// # Errors
  ///
  /// Fails if every slot holds something.
  pub fn give(
    &mut self,
    item: impl Into<convoy::HeldItem>,
  ) -> Result<usize, Error> {
    Ok(self.unit_mut().give(item.into())?)
  }

  /// Removes the item in a slot, unequips it, and returns it.
  ///
  /// # Errors
  ///
  /// Fails if the slot is empty or doesn't exist.
  pub fn take(&mut self, slot: usize) -> Result<convoy::HeldItem, Error> {
    Ok(self.unit_mut().take(slot)?)
  }

  /// Puts an item in a slot, or empties the slot and unequips what was in it.
  ///
  /// # Errors
  ///
  /// Fails if there is no such slot.
  pub fn set_item(
    &mut self,
    slot: usize,
    item: Option<convoy::HeldItem>,
  ) -> Result<(), Error> {
    let unit = self.unit_mut();
    Ok(match item {
      Some(item) => unit.set_item(slot, item),
      None => unit.clear_item(slot),
    }?)
  }

  /// Puts a copy of a forged weapon in a slot.
  ///
  /// `position` is the forged weapon's, and `uses` is `None` for those of a new
  /// weapon.
  ///
  /// # Errors
  ///
  /// Fails if there is no such slot or weapon, or if it can't have as many
  /// uses.
  pub fn set_forged_item(
    &mut self,
    slot: usize,
    position: usize,
    uses: Option<u16>,
  ) -> Result<(), Error> {
    self.save.set_forged_item(self.id, slot, position, uses)
  }

  /// Forges the weapon in a slot, and returns the forged weapon's position.
  ///
  /// # Errors
  ///
  /// Fails if the slot holds nothing that can be forged this way.
  pub fn forge(
    &mut self,
    slot: usize,
    forging: &Forging,
  ) -> Result<usize, Error> {
    self.save.forge_carried(self.id, slot, forging)
  }

  /// Equips the item in a slot, or unequips everything.
  ///
  /// # Errors
  ///
  /// Fails if the slot is empty or doesn't exist.
  pub fn equip(&mut self, slot: Option<usize>) -> Result<(), Error> {
    let unit = self.unit_mut();
    match slot {
      Some(slot) => unit.equip(slot)?,
      None => unit.unequip(),
    }
    Ok(())
  }

  /// Makes a change that is given as a value.
  ///
  /// # Errors
  ///
  /// Fails if there is no place for the change, or if a value can't be stored.
  pub fn make(&mut self, edit: &UnitEdit) -> Result<(), Error> {
    match *edit {
      UnitEdit::Class(class) => self.set_class(class)?,
      UnitEdit::Level(level) => self.set_level(level),
      UnitEdit::Exp(exp) => self.set_exp(exp),
      UnitEdit::Stat(kind, total) => self.set_stat(kind, total)?,
      UnitEdit::Growth(kind, growth) => self.set_growth(kind, growth)?,
      UnitEdit::CurrentHp(hp) => self.set_current_hp(hp),
      UnitEdit::WeaponExp(kind, exp) => self.set_weapon_exp(kind, exp)?,
      UnitEdit::Boots(bonus) => self.set_boots(bonus),
      UnitEdit::Battles(battles) => self.set_battles(battles),
      UnitEdit::Victories(victories) => self.set_victories(victories),
      UnitEdit::Learn(skill) => self.learn(skill),
      UnitEdit::Forget(skill) => self.forget(skill),
      UnitEdit::Skills(ref skills) => {
        self.equip_skills(skills.iter().copied())?;
      }
      UnitEdit::Give(item) => drop(self.give(item)?),
      UnitEdit::Take { slot } => drop(self.take(slot)?),
      UnitEdit::Item { slot, item } => self.set_item(slot, item)?,
      UnitEdit::ForgedItem {
        slot,
        position,
        uses,
      } => self.set_forged_item(slot, position, uses)?,
      UnitEdit::Forge { slot, ref forging } => drop(self.forge(slot, forging)?),
      UnitEdit::Equip(slot) => self.equip(slot)?,
      UnitEdit::Status(status) => {
        self.save.set_unit_status(camp_index(self.id)?, status)?;
      }
      UnitEdit::Available(available) => {
        self.save.set_unit_active(camp_index(self.id)?, available)?;
      }
    }
    Ok(())
  }
}

/// The convoy in a copy of a save, which can be changed.
///
/// Everything that can be read from a [`convoy::Convoy`] can be read from this
/// too.
#[derive(Debug)]
pub struct ConvoyDraft<'a> {
  /// The copy. Forging changes more of it than the convoy.
  save: &'a mut Save,
}

impl ops::Deref for ConvoyDraft<'_> {
  type Target = convoy::Convoy;

  fn deref(&self) -> &convoy::Convoy {
    self.save.convoy()
  }
}

impl ConvoyDraft<'_> {
  /// Adds an item, with its uses, to what is stored of it.
  ///
  /// # Errors
  ///
  /// Fails if the convoy has no place for the item, or not for as many uses.
  pub fn add(
    &mut self,
    item: impl Into<convoy::HeldItem>,
  ) -> Result<(), Error> {
    let item = item.into();
    let stored = self.find(item.item()).map_or(0, convoy::HeldItem::uses);
    self.set_uses(item.item(), stored.saturating_add(item.uses()))
  }

  /// Removes everything that is stored of an item, and returns it.
  ///
  /// # Errors
  ///
  /// Fails if none is stored.
  pub fn remove(
    &mut self,
    item: convoy::Item,
  ) -> Result<convoy::HeldItem, Error> {
    let stored = self.find(item).copied();
    let stored = stored.ok_or(convoy::Error::NotStored { item })?;
    self.set_uses(item, 0)?;
    Ok(stored)
  }

  /// Sets how many uses of an item are stored, where 0 removes it.
  ///
  /// # Errors
  ///
  /// Fails if the convoy has no place for the item, or not for as many uses.
  pub fn set_uses(
    &mut self,
    item: convoy::Item,
    uses: u16,
  ) -> Result<(), Error> {
    Ok(self.save.convoy.set_uses(item, uses)?)
  }

  /// Adds a new forged weapon made from `base`, and returns its position.
  ///
  /// `uses` is `None` for those of a new `base`.
  ///
  /// # Errors
  ///
  /// Fails if `base` can't be forged this way, or if there is no room.
  pub fn add_forged(
    &mut self,
    base: convoy::Item,
    forging: &Forging,
    uses: Option<u16>,
  ) -> Result<usize, Error> {
    self.save.store_new_forge(base, forging, uses)
  }

  /// Forges a weapon that is stored, and returns the forged weapon's position.
  ///
  /// # Errors
  ///
  /// Fails if the convoy doesn't hold it, or if it can't be forged this way.
  pub fn forge(
    &mut self,
    item: convoy::Item,
    forging: &Forging,
  ) -> Result<usize, Error> {
    self.save.forge_stored(item, forging)
  }

  /// Makes a change that is given as a value.
  ///
  /// # Errors
  ///
  /// Fails if there is no place for the change, or if a value can't be stored.
  pub fn make(&mut self, edit: &ConvoyEdit) -> Result<(), Error> {
    match *edit {
      ConvoyEdit::Add(item) => self.add(item),
      ConvoyEdit::Remove(item) => self.remove(item).map(drop),
      ConvoyEdit::Uses { item, uses } => self.set_uses(item, uses),
      ConvoyEdit::AddForged {
        base,
        ref forging,
        uses,
      } => self.add_forged(base, forging, uses).map(drop),
      ConvoyEdit::Forge { item, ref forging } => {
        self.forge(item, forging).map(drop)
      }
    }
  }
}

/// The forged weapons in a copy of a save, which can be changed.
///
/// Everything that can be read from a [`convoy::ForgeTable`] can be read from
/// this too.
#[derive(Debug)]
pub struct ForgesDraft<'a> {
  /// The copy. Units and the convoy decide which weapons are in use.
  save: &'a mut Save,
}

impl ops::Deref for ForgesDraft<'_> {
  type Target = convoy::ForgeTable;

  fn deref(&self) -> &convoy::ForgeTable {
    self.save.forges()
  }
}

impl ForgesDraft<'_> {
  /// Changes the name and stats of a forged weapon, wherever it is.
  ///
  /// # Errors
  ///
  /// Fails if there is none at this position, or if it can't be forged this
  /// way.
  pub fn change(
    &mut self,
    position: usize,
    forging: &Forging,
  ) -> Result<(), Error> {
    Ok(self.save.forges.change_weapon(position, forging)?)
  }

  /// Removes a forged weapon that nobody has.
  ///
  /// # Errors
  ///
  /// Fails if there is none at this position, or if somebody has it.
  pub fn remove(&mut self, position: usize) -> Result<(), Error> {
    self.save.remove_forged_weapon(position)
  }

  /// Removes every forged weapon that nobody has.
  pub fn remove_unused(&mut self) {
    self.save.prune_unused_forges();
  }

  /// Makes a change that is given as a value.
  ///
  /// # Errors
  ///
  /// Fails if there is no place for the change, or if a value can't be stored.
  pub fn make(&mut self, edit: &ForgesEdit) -> Result<(), Error> {
    match *edit {
      ForgesEdit::Change {
        position,
        ref forging,
      } => self.change(position, forging),
      ForgesEdit::Remove { position } => self.remove(position),
      ForgesEdit::RemoveUnused => {
        self.remove_unused();
        Ok(())
      }
    }
  }
}
