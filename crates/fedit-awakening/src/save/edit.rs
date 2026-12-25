//! The only way to change a save, and the changes as values.
//!
//! [`Save::edit`] lends out a copy of the save to change, and checks the copy.
//! Only if nothing blocks it does the copy replace the save, so a refused edit
//! changes nothing and a [`Save`] never holds a state that can't be written.
//!
//! An [`Edit`] is one of those changes as a value. Suggested fixes are given as
//! values, so that a program can show them before making them.
//!
//! The setters behind each change are private to this crate. They only look at
//! the value they set. Rules between values are in [`crate::check`].

use fedit_save::edit;
use fedit_save::problem;

use crate::save::AvatarCustomization;
use crate::save::Difficulty;
use crate::save::Error;
use crate::save::GameMode;
use crate::save::ParalogueState;
use crate::save::PlayTime;
use crate::save::Save;
use crate::save::SupportRank;
use crate::save::check::Problem;
use crate::save::check::Rule;
use crate::save::check::UnitId;
use crate::save::convoy;
use crate::save::draft;
use crate::save::roster;

/// One change to a save, as a value.
///
/// [`draft::Draft::make`] makes it. Variants marked as disabled are always refused, because fedit can't store
/// them correctly yet.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Edit {
  /// Sets the gold.
  Gold(u32),
  /// Sets the renown.
  Renown(u32),
  /// Sets the play time.
  PlayTime(PlayTime),
  /// Sets the difficulty. Lunatic+ is disabled.
  Difficulty(Difficulty),
  /// Sets the game mode. Disabled during a battle, and while units have fallen.
  Mode(GameMode),
  /// Sets the current story chapter, where 0 is the Prologue. Disabled.
  Chapter(u16),
  /// Unlocks a paralogue that the story has reached, or locks it again.
  ///
  /// Completing one, and those that open with `SpotPass` data, are disabled.
  Paralogue {
    /// The paralogue's number, from 1.
    number: u8,
    /// The new state.
    state: ParalogueState,
  },
  /// Replaces Robin's customization. Changing the gender is disabled.
  Avatar(AvatarCustomization),
  /// Sets the support rank between two characters in the army.
  ///
  /// Changing Chrom's marriage after chapter 11 is disabled.
  Support {
    /// One of the characters.
    a: roster::Character,
    /// The other character.
    b: roster::Character,
    /// The new rank.
    rank: SupportRank,
  },
  /// Marries a child's fixed parent to another character, as
  /// [`Self::Support`] does.
  Father {
    /// The child.
    child: roster::Character,
    /// The other parent.
    father: roster::Character,
  },
  /// Changes one unit.
  Unit(UnitId, UnitEdit),
  /// Adds a new unit to the camp. Disabled.
  AddUnit {
    /// Who joins.
    character: roster::Character,
    /// Their class.
    class: roster::Class,
  },
  /// Removes a unit from the camp. Disabled.
  RemoveUnit(UnitId),
  /// Sets how many uses of an item the convoy holds. 0 removes the item.
  Convoy {
    /// The item.
    item: convoy::ItemType,
    /// The total uses.
    uses: u16,
  },
  /// Changes the forged weapons.
  Forge(ForgeEdit),
  /// Changes who is on the battle map, and where. Disabled.
  Battle(BattleEdit),
}

/// A change to one unit, as a value.
///
/// Slots count from 0 to 4.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnitEdit {
  /// Sets the class. Points gained from leveling stay.
  Class(roster::Class),
  /// Sets the level.
  Level(u8),
  /// Sets the experience towards the next level.
  Exp(u8),
  /// Sets the total of a stat, with the class's and character's share.
  Stat(roster::StatKind, u8),
  /// Sets the points of a stat that were gained from leveling.
  Growth(roster::StatKind, u8),
  /// Sets the current HP.
  CurrentHp(u8),
  /// Sets the experience with a kind of weapon.
  WeaponExp(convoy::ItemKind, u8),
  /// Sets the extra movement from Boots.
  Boots(u8),
  /// Sets the number of battles fought.
  Battles(u16),
  /// Sets the number of battles won.
  Victories(u16),
  /// Adds a skill to those the unit has learned.
  Learn(roster::Skill),
  /// Removes a skill from those the unit has learned, and unequips it.
  Forget(roster::Skill),
  /// Equips a skill, or empties the slot with [`roster::Skill::None`].
  Skill {
    /// The skill slot.
    slot: usize,
    /// The new skill.
    skill: roster::Skill,
  },
  /// Puts an item in a slot, or empties the slot and unequips what was in it.
  Item {
    /// The inventory slot.
    slot: usize,
    /// The new item.
    item: Option<convoy::Item>,
  },
  /// Equips the item in a slot, or unequips everything.
  Equip(Option<usize>),
  /// Kills, retreats or revives the unit. Disabled.
  Status(roster::UnitStatus),
  /// Makes the unit available or not, as the game mode allows. Disabled.
  Available(bool),
}

/// The name of a forged weapon, and how it differs from its base.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Forging {
  /// The weapon's name.
  pub name: String,
  /// Change to the base's might.
  pub might: i8,
  /// Change to the base's hit rate.
  pub hit: i8,
  /// Change to the base's critical rate.
  pub crit: i8,
}

/// A change to the forged weapons.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ForgeEdit {
  /// Adds a new forged weapon to the convoy.
  New {
    /// The weapon it is made from.
    base: convoy::ItemType,
    /// Its name and stats.
    forging: Forging,
    /// Its uses, or `None` for those of a new `base`.
    uses: Option<u16>,
  },
  /// Forges a weapon that a unit carries.
  Carried {
    /// The unit.
    unit: UnitId,
    /// The inventory slot, from 0 to 4.
    slot: usize,
    /// The new name and stats.
    forging: Forging,
  },
  /// Forges a weapon in the convoy.
  Stored {
    /// The weapon.
    item: convoy::ItemType,
    /// The new name and stats.
    forging: Forging,
  },
  /// Gives a unit a copy of a forged weapon.
  Give {
    /// The unit.
    unit: UnitId,
    /// The inventory slot, from 0 to 4.
    slot: usize,
    /// The forged weapon's position.
    position: usize,
    /// Its uses, or `None` for those of a new weapon.
    uses: Option<u16>,
  },
  /// Changes a forged weapon wherever it is.
  Change {
    /// The forged weapon's position.
    position: usize,
    /// The new name and stats.
    forging: Forging,
  },
  /// Removes a forged weapon that nobody has.
  Remove {
    /// The forged weapon's position.
    position: usize,
  },
  /// Removes every forged weapon that nobody has.
  RemoveUnused,
}

/// A change to the units on the battle map.
///
/// Indexes count within the unit's group, and positions are `[x, y]`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BattleEdit {
  /// Moves a unit from the camp onto the map.
  Deploy {
    /// Index in the camp.
    unit: usize,
    /// Where to put the unit.
    to: [u8; 2],
  },
  /// Moves a deployed unit back to the camp.
  Withdraw {
    /// Index among the deployed units.
    unit: usize,
  },
  /// Moves a deployed unit to another tile.
  Move {
    /// Index among the deployed units.
    unit: usize,
    /// Where to put the unit.
    to: [u8; 2],
  },
  /// Kills a deployed unit, or makes it retreat in Casual mode.
  Defeat {
    /// Index among the deployed units.
    unit: usize,
  },
  /// Adds an enemy.
  AddEnemy {
    /// Who to add.
    character: roster::Character,
    /// Their class.
    class: roster::Class,
    /// Where to put the enemy.
    to: [u8; 2],
  },
  /// Removes an enemy.
  RemoveEnemy {
    /// Index among the enemies.
    unit: usize,
  },
  /// Adds an ally.
  AddAlly {
    /// Who to add.
    character: roster::Character,
    /// Their class.
    class: roster::Class,
    /// Where to put the ally.
    to: [u8; 2],
  },
  /// Removes an ally.
  RemoveAlly {
    /// Index among the allies.
    unit: usize,
  },
}

/// What an accepted edit led to.
pub type Applied = problem::Applied<Rule, Edit>;

impl edit::Editable for Save {
  type Draft<'a> = draft::Draft<'a>;
  type Edit = Edit;
  type Rule = Rule;
  type Error = Error;

  const READS_BACK: Rule = Rule::ReadsBack;

  fn draft<'a>(&'a mut self, _: &'a edit::Permit) -> draft::Draft<'a> {
    draft::Draft::new(self)
  }

  fn make(draft: &mut draft::Draft<'_>, edit: &Edit) -> Result<(), Error> {
    draft.make(edit)
  }

  fn find_problems(&self) -> Vec<Problem> {
    self.problems()
  }

  fn read_back(&self) -> Result<(), String> {
    self.stored_correctly()
  }
}

impl Save {
  /// Changes the save through a [`draft::Draft`], or not at all if the result
  /// isn't safe.
  ///
  /// The changes are made in order, but the rules only look at the result. So
  /// this can change a class and unequip the weapon that the new class can't
  /// use.
  ///
  /// ```
  /// use fedit_awakening::Save;
  /// use fedit_awakening::check::UnitId;
  /// use fedit_awakening::save::Error;
  ///
  /// # let bytes =
  /// #   include_bytes!("../../tests/fixtures/20200831-225628/Chapter0");
  /// let mut save = Save::from_bytes(bytes)?;
  /// save.edit(|draft| {
  ///   draft.set_gold(5000)?;
  ///   draft.unit(UnitId::camp(0))?.set_level(5)
  /// })?;
  /// assert_eq!(save.gold(), 5000);
  ///
  /// // Level 31 is too high, so the gold isn't changed either.
  /// let refused = save.edit(|draft| {
  ///   draft.set_gold(1)?;
  ///   draft.unit(UnitId::camp(0))?.set_level(31)
  /// });
  /// assert!(refused.is_err());
  /// assert_eq!(save.gold(), 5000);
  /// # Ok::<(), Error>(())
  /// ```
  ///
  /// Nothing else can change a save, and a draft can't be kept for later:
  ///
  /// ```compile_fail,E0624
  /// fn change(save: &mut fedit_awakening::Save) {
  ///   let _ = save.set_gold(5000);
  /// }
  /// ```
  ///
  /// ```compile_fail,E0616
  /// fn change(save: &mut fedit_awakening::Save) {
  ///   let _ = &mut save.roster;
  /// }
  /// ```
  ///
  /// ```compile_fail,E0521
  /// fn change(save: &mut fedit_awakening::Save) {
  ///   let mut kept = None;
  ///   let _ = save.edit(|draft| {
  ///     kept = Some(draft);
  ///     Ok(())
  ///   });
  /// }
  /// ```
  ///
  /// # Errors
  ///
  /// Returns [`Error::Rejected`] with every problem and its fixes if the result
  /// breaks a rule, or the error that `change` returned.
  pub fn edit(
    &mut self,
    change: impl FnOnce(&mut draft::Draft<'_>) -> Result<(), Error>,
  ) -> Result<Applied, Error> {
    edit::edit(self, change)
  }

  /// Changes the save like [`Self::edit`], and also makes the first fix offered
  /// for each problem that causes.
  ///
  /// # Errors
  ///
  /// Same as [`Self::edit`], if a problem is left after the fixes.
  pub fn edit_with_fixes(
    &mut self,
    change: impl FnOnce(&mut draft::Draft<'_>) -> Result<(), Error>,
  ) -> Result<Applied, Error> {
    edit::edit_with_fixes(self, change)
  }

  /// Makes one change without checking the result.
  pub(crate) fn change(&mut self, edit: &Edit) -> Result<(), Error> {
    match edit {
      Edit::Gold(gold) => self.set_gold(*gold),
      Edit::Renown(renown) => self.set_renown(*renown),
      Edit::PlayTime(time) => self.set_play_time(*time),
      Edit::Difficulty(difficulty) => self.set_difficulty(*difficulty),
      Edit::Mode(mode) => self.set_mode(*mode),
      Edit::Chapter(chapter) => self.set_chapter(*chapter),
      Edit::Paralogue { number, state } => {
        self.set_paralogue_state(*number, *state)
      }
      Edit::Avatar(custom) => self.set_avatar_customization(custom),
      Edit::Support { a, b, rank } => self.set_support(*a, *b, *rank),
      Edit::Father { child, father } => self.set_child_father(*child, *father),
      Edit::Unit(id, edit) => self.change_unit(*id, *edit),
      Edit::AddUnit { character, class } => {
        self.roster.add_unit(*character, *class)?;
        Ok(())
      }
      Edit::RemoveUnit(id) => {
        self.roster.remove_unit(camp_index(*id)?)?;
        Ok(())
      }
      Edit::Convoy { item, uses } => {
        let id = usize::from(item.raw_id());
        Ok(self.convoy.set_durability(id, *uses)?)
      }
      Edit::Forge(edit) => self.change_forges(edit),
      Edit::Battle(edit) => self.change_battle(*edit),
    }
  }

  /// Returns a unit for editing.
  ///
  /// Whether the battle map keeps values of its own for the units on it is not
  /// decoded, so units on it can't be edited.
  ///
  /// # Errors
  ///
  /// Returns [`Error::UnsupportedEdit`] if the unit can't be edited, or
  /// [`Error::Roster`] if there is none at `id`.
  pub(crate) fn unit_mut(
    &mut self,
    id: UnitId,
  ) -> Result<&mut roster::Unit, Error> {
    match id.group {
      roster::Group::Camp => {}
      roster::Group::Deployed if !self.is_bookmark() => {}
      roster::Group::Dead => {
        return Err(Error::UnsupportedEdit {
          edit: "editing fallen units",
        });
      }
      _ => {
        return Err(Error::UnsupportedEdit {
          edit: "editing units on the battle map",
        });
      }
    }
    let units = self.roster.groups_mut().group_mut(id.group);
    let missing = roster::Error::UnitIndexOutOfBounds { index: id.index };
    Ok(units.get_mut(id.index).ok_or(missing)?)
  }

  /// Makes one change to a unit.
  pub(crate) fn change_unit(
    &mut self,
    id: UnitId,
    edit: UnitEdit,
  ) -> Result<(), Error> {
    let unit = self.unit_mut(id)?;
    match edit {
      UnitEdit::Class(class) => unit.set_class(class)?,
      UnitEdit::Level(level) => unit.set_level(level)?,
      UnitEdit::Exp(exp) => unit.set_exp(exp)?,
      UnitEdit::Stat(kind, total) => unit.set_stat(kind, total)?,
      UnitEdit::Growth(kind, growth) => unit.set_growth(kind, growth)?,
      UnitEdit::CurrentHp(hp) => unit.set_current_hp(hp)?,
      UnitEdit::WeaponExp(kind, exp) => unit.set_weapon_exp(kind, exp)?,
      UnitEdit::Boots(bonus) => unit.set_boots_movement(bonus)?,
      UnitEdit::Battles(battles) => unit.set_battles(battles),
      UnitEdit::Victories(victories) => unit.set_victories(victories),
      UnitEdit::Learn(skill) => unit.learn_skill(skill),
      UnitEdit::Forget(skill) => unit.unlearn_skill(skill),
      UnitEdit::Skill { slot, skill } => unit.set_skill(slot, skill)?,
      UnitEdit::Item { slot, item } => match item {
        Some(item) => unit.set_item(slot, item)?,
        None => unit.clear_item(slot)?,
      },
      UnitEdit::Equip(slot) => match slot {
        Some(slot) => unit.equip(slot)?,
        None => unit.unequip(),
      },
      UnitEdit::Status(status) => {
        self.set_unit_status(camp_index(id)?, status)?;
      }
      UnitEdit::Available(available) => {
        self.set_unit_active(camp_index(id)?, available)?;
      }
    }
    Ok(())
  }

  /// Makes one change to the forged weapons.
  fn change_forges(&mut self, edit: &ForgeEdit) -> Result<(), Error> {
    match edit {
      ForgeEdit::New {
        base,
        forging,
        uses,
      } => self.forge_and_store(*base, forging, *uses).map(drop),
      ForgeEdit::Carried {
        unit,
        slot,
        forging,
      } => self.forge_unit_weapon(*unit, *slot, forging).map(drop),
      ForgeEdit::Stored { item, forging } => {
        self.forge_convoy_item(*item, forging).map(drop)
      }
      ForgeEdit::Give {
        unit,
        slot,
        position,
        uses,
      } => self.give_forged_weapon_to_unit(*unit, *slot, *position, *uses),
      ForgeEdit::Change { position, forging } => {
        Ok(self.forges.change_weapon(*position, forging)?)
      }
      ForgeEdit::Remove { position } => self.remove_forged_weapon(*position),
      ForgeEdit::RemoveUnused => {
        self.prune_unused_forges();
        Ok(())
      }
    }
  }

  /// Makes one change to the units on the battle map.
  fn change_battle(&mut self, edit: BattleEdit) -> Result<(), Error> {
    match edit {
      BattleEdit::Deploy { unit, to } => self.bookmark_deploy_unit(unit, to),
      BattleEdit::Withdraw { unit } => self.bookmark_undeploy_unit(unit),
      BattleEdit::Move { unit, to } => self.bookmark_move_unit(unit, to),
      BattleEdit::Defeat { unit } => self.bookmark_kill_unit(unit),
      BattleEdit::AddEnemy {
        character,
        class,
        to,
      } => self.bookmark_spawn_enemy(character, class, to).map(drop),
      BattleEdit::RemoveEnemy { unit } => self.bookmark_remove_enemy(unit),
      BattleEdit::AddAlly {
        character,
        class,
        to,
      } => self.bookmark_spawn_ally(character, class, to).map(drop),
      BattleEdit::RemoveAlly { unit } => self.bookmark_remove_ally(unit),
    }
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
