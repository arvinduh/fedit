//! The only way to change a save, and the changes as values.
//!
//! [`Save::edit`] lends out a copy of the save to change, and checks the copy.
//! Only if nothing blocks it does the copy replace the save, so a refused edit
//! changes nothing and a [`Save`] never holds a state that can't be written.
//!
//! An [`Edit`] is one of those changes as a value. Suggested fixes are given as
//! values, so that a program can show them before making them.

use fedit_save::edit;
use fedit_save::problem;

use crate::save::AvatarCustomization;
use crate::save::Difficulty;
use crate::save::Error;
use crate::save::Mode;
use crate::save::ParalogueState;
use crate::save::PlayTime;
use crate::save::Save;
use crate::save::SupportRank;
use crate::save::check;
use crate::save::check::Problem;
use crate::save::check::Rule;
use crate::save::convoy;
use crate::save::draft;
use crate::save::roster;
use crate::save::roster::UnitId;

/// One change to a save, as a value.
///
/// [`draft::Draft::make`] makes it. Variants marked as disabled are always
/// refused, because fedit can't store them correctly yet.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Edit {
  /// Sets the gold held, up to 999,999.
  Gold(u32),
  /// Sets the renown, up to 999,999.
  Renown(u32),
  /// Sets the play time, up to 999:59:59.
  PlayTime(PlayTime),
  /// Sets the difficulty. Lunatic+ is disabled.
  Difficulty(Difficulty),
  /// Sets the game mode. Disabled during a battle, and while units have fallen.
  Mode(Mode),
  /// Sets the current story chapter, where 0 is the Prologue. Disabled.
  Chapter(u8),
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
  /// Changes the items in storage.
  Convoy(ConvoyEdit),
  /// Changes the forged weapons, wherever they are.
  Forges(ForgesEdit),
  /// Changes who is on the battle map, and where. Disabled.
  Battle(BattleEdit),
}

/// A change to one unit, as a value.
///
/// Slots count from 0 to 4.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UnitEdit {
  /// Sets the class. Points gained from leveling stay.
  Class(roster::Class),
  /// Sets the level, up to what the class allows. Points gained from leveling
  /// stay.
  Level(u8),
  /// Sets the experience towards the next level, up to 99.
  Exp(u8),
  /// Sets the total of a stat, with the class's and character's share.
  Stat(roster::StatKind, u8),
  /// Sets the points of a stat that were gained from leveling.
  Growth(roster::StatKind, u8),
  /// Sets the current HP, from 1 to the most the unit can have.
  CurrentHp(u8),
  /// Sets the experience with a kind of weapon, up to 90.
  WeaponExp(convoy::ItemKind, u8),
  /// Sets the extra movement from Boots, up to 91.
  Boots(u8),
  /// Sets the number of battles fought.
  Battles(u16),
  /// Sets the number of battles won.
  Victories(u16),
  /// Adds a skill to those the unit has learned.
  Learn(roster::Skill),
  /// Removes a skill from those the unit has learned, and unequips it.
  Forget(roster::Skill),
  /// Replaces the equipped skills with up to five that the unit has learned.
  Skills(Vec<roster::Skill>),
  /// Puts an item in the first empty slot.
  Give(convoy::HeldItem),
  /// Removes the item in a slot, and unequips it.
  Take {
    /// The inventory slot.
    slot: usize,
  },
  /// Puts an item in a slot, or empties the slot and unequips what was in it.
  Item {
    /// The inventory slot.
    slot: usize,
    /// The new item.
    item: Option<convoy::HeldItem>,
  },
  /// Puts a copy of a forged weapon in a slot.
  ForgedItem {
    /// The inventory slot.
    slot: usize,
    /// The forged weapon's position.
    position: usize,
    /// Its uses, or `None` for those of a new weapon.
    uses: Option<u16>,
  },
  /// Forges the weapon in a slot.
  Forge {
    /// The inventory slot.
    slot: usize,
    /// The new name and stats.
    forging: Forging,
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

/// A change to the items in storage, as a value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConvoyEdit {
  /// Adds an item, with its uses, to what is stored of it.
  Add(convoy::HeldItem),
  /// Removes everything that is stored of an item.
  Remove(convoy::Item),
  /// Sets how many uses of an item are stored, where 0 removes it.
  Uses {
    /// The item.
    item: convoy::Item,
    /// The total uses.
    uses: u16,
  },
  /// Adds a new forged weapon.
  AddForged {
    /// The weapon it is made from.
    base: convoy::Item,
    /// Its name and stats.
    forging: Forging,
    /// Its uses, or `None` for those of a new `base`.
    uses: Option<u16>,
  },
  /// Forges a weapon that is stored.
  Forge {
    /// The weapon.
    item: convoy::Item,
    /// The new name and stats.
    forging: Forging,
  },
}

/// A change to the forged weapons, wherever they are, as a value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ForgesEdit {
  /// Changes the name and stats of a forged weapon.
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
    check::read_back(self)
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
  /// use fedit_awakening::Character;
  /// use fedit_awakening::Error;
  /// use fedit_awakening::Save;
  ///
  /// # let bytes =
  /// #   include_bytes!("../../tests/fixtures/20200831-225628/Chapter0");
  /// let mut save = Save::from_bytes(bytes)?;
  /// let chrom = save.find(Character::Chrom)?;
  /// save.edit(|draft| {
  ///   draft.set_gold(5000);
  ///   draft.unit(chrom)?.set_level(5);
  ///   Ok(())
  /// })?;
  /// assert_eq!(save.gold(), 5000);
  ///
  /// // Level 31 is too high, so the gold isn't changed either.
  /// let refused = save.edit(|draft| {
  ///   draft.set_gold(1);
  ///   draft.unit(chrom)?.set_level(31);
  ///   Ok(())
  /// });
  /// assert!(refused.is_err());
  /// assert_eq!(save.gold(), 5000);
  /// # Ok::<(), Error>(())
  /// ```
  ///
  /// Nothing else can change a save, and a draft can't be kept for later:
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

  /// Lists what is wrong with the save.
  ///
  /// These are only warnings, because an edit that would cause anything worse is
  /// refused. Problems that were already in the save when it was opened are
  /// included, and don't stop edits.
  #[must_use]
  pub fn problems(&self) -> Vec<Problem> {
    check::problems(self)
  }

  /// Packs the save into the contents of a save file.
  ///
  /// Every edit was already checked when it was made. The check runs once more
  /// here, so that a mistake in fedit stops the write instead of reaching the
  /// file.
  ///
  /// # Errors
  ///
  /// Returns [`Error::Rejected`] if the check fails, or [`Error::Container`] if
  /// the save can't be packed.
  pub fn to_bytes(&self) -> Result<Vec<u8>, Error> {
    edit::check(self)?;
    let container = self.container()?;
    Ok(fedit_compress::repack(
      &container.preview,
      &container.payload,
    )?)
  }
}
