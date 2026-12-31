//! The only way to change a save, and the changes as values.
//!
//! [`Save::edit`] lends out a copy of the save to change, and checks the
//! copy. Only if nothing blocks it does the copy replace the save, so a refused
//! edit changes nothing and a [`Save`] never gets worse than it was
//! opened.
//!
//! An [`Edit`] is one of those changes as a value. Suggested fixes are given as
//! values, so that a program can show them before making them.

use fedit_save;
use fedit_save::edit;
use fedit_save::problem;

use crate::avatar::AvatarCustomization;
use crate::campaign;
use crate::character::Character;
use crate::check;
use crate::check::Rule;
use crate::class;
use crate::draft;
use crate::error;
use crate::held;
use crate::item;
use crate::paralogue;
use crate::roster::UnitId;
use crate::save::Save;
use crate::skill;
use crate::stat;

/// One change to a save, as a value.
///
/// [`draft::Draft::make`] makes it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Edit {
  /// Sets the play time, up to 999:59:59.
  PlayTime(fedit_save::PlayTime),
  /// Sets the gold held, up to 999,999.
  Gold(u32),
  /// Sets the difficulty.
  Difficulty(campaign::Difficulty),
  /// Sets what happens to units that fall in battle. Phoenix mode needs Normal
  /// difficulty, and only Classic mode allows units that have already fallen.
  Mode(campaign::Mode),
  /// Sets what the player chose for their avatar.
  Avatar(AvatarCustomization),
  /// Unlocks a paralogue that the story has reached, or locks it again.
  Paralogue {
    /// The paralogue's number, from 1.
    number: u8,
    /// The new state.
    state: paralogue::ParalogueState,
  },
  /// Sets the support rank between two characters, for both of them.
  Support {
    /// One of the two.
    a: Character,
    /// The other one.
    b: Character,
    /// The new rank.
    rank: fedit_save::SupportRank,
  },
  /// Changes one unit.
  Unit(UnitId, UnitEdit),
  /// Changes the convoy.
  Convoy(ConvoyEdit),
}

/// A change to one unit, as a value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UnitEdit {
  /// Changes the class. The level and the points gained from leveling stay.
  Class(class::Class),
  /// Promotes the unit to an advanced class, where it starts over at level 1.
  Promote(class::Class),
  /// Sets the level, up to what the class and Eternal Seals allow. Points
  /// gained from leveling stay.
  Level(u8),
  /// Sets the experience towards the next level, up to 99. It has to be 0 at
  /// the highest level.
  Exp(u8),
  /// Sets the points gained in a stat, up to 80. The current HP changes with
  /// those in HP.
  Growth(stat::StatKind, u8),
  /// Sets the experience with a kind of weapon, from 1 to 251.
  WeaponExp(item::WeaponKind, u8),
  /// Sets the extra movement from Boots, up to 2.
  Boots(u8),
  /// Sets the friend it has rank A+ with. They need rank A.
  APlusPartner(Option<Character>),
  /// Sets the number of battles fought.
  Battles(u16),
  /// Sets the number of battles won.
  Victories(u16),
  /// Adds a skill to those the unit has learned.
  Learn(skill::SkillId),
  /// Removes a skill from those the unit has learned, and unequips it.
  Forget(skill::SkillId),
  /// Replaces the equipped skills with up to five that the unit has learned.
  Skills(Vec<skill::SkillId>),
  /// Puts an item in the first empty slot.
  Give(held::HeldItem),
  /// Removes a carried item. The items after it move up.
  Take {
    /// The inventory slot, from 0 to 4.
    slot: usize,
  },
  /// Equips the weapon in a slot and moves it to the first one, or unequips
  /// everything.
  Equip(Option<usize>),
  /// Sets how many uses a carried item has left, from 1 to as many as a new one
  /// has.
  Uses {
    /// The inventory slot, from 0 to 4.
    slot: usize,
    /// How many are left.
    uses: u8,
  },
  /// Sets the forge level of a carried weapon, up to 7.
  Forge {
    /// The inventory slot, from 0 to 4.
    slot: usize,
    /// The new level, where 0 is a weapon that isn't forged.
    level: u8,
  },
  /// Gives a carried weapon a custom name, or takes it off.
  WeaponName {
    /// The inventory slot, from 0 to 4.
    slot: usize,
    /// The name, of up to 15 characters.
    name: Option<String>,
  },
}

/// A change to the convoy, as a value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConvoyEdit {
  /// Adds one item.
  Add(held::HeldItem),
  /// Removes an entry with all its items. The entries after it move up.
  Remove {
    /// The entry's place, from 0.
    entry: usize,
  },
  /// Sets how many items an entry has, up to 99, where 0 removes it.
  Quantity {
    /// The entry's place, from 0.
    entry: usize,
    /// How many.
    quantity: u8,
  },
  /// Sets how many uses every item in an entry has left, from 1 to as many as a
  /// new one has.
  Uses {
    /// The entry's place, from 0.
    entry: usize,
    /// How many are left.
    uses: u8,
  },
  /// Sets the forge level of every weapon in an entry, up to 7.
  Forge {
    /// The entry's place, from 0.
    entry: usize,
    /// The new level, where 0 is a weapon that isn't forged.
    level: u8,
  },
  /// Gives every weapon in an entry a custom name, or takes it off.
  WeaponName {
    /// The entry's place, from 0.
    entry: usize,
    /// The name, of up to 15 characters.
    name: Option<String>,
  },
}

/// What an accepted edit led to.
pub type Applied = problem::Applied<Rule, Edit>;

impl edit::Editable for Save {
  type Draft<'a> = draft::Draft<'a>;
  type Edit = Edit;
  type Rule = Rule;
  type Error = error::Error;

  const READS_BACK: Rule = Rule::ReadsBack;

  fn draft<'a>(&'a mut self, _: &'a edit::Permit) -> draft::Draft<'a> {
    draft::Draft::new(self)
  }

  fn make(
    draft: &mut draft::Draft<'_>,
    edit: &Edit,
  ) -> Result<(), error::Error> {
    draft.make(edit)
  }

  fn finish(draft: &mut draft::Draft<'_>) {
    draft.finish();
  }

  fn find_problems(&self) -> Vec<check::Problem> {
    self.problems()
  }

  fn read_back(&self) -> Result<(), String> {
    let stored = self.container().and_then(|stored| Self::read(&stored));
    let mut stored = stored.map_err(|err| err.to_string())?;
    stored.opened.clone_from(&self.opened);
    if stored == *self {
      Ok(())
    } else {
      Err("the edit would not be stored correctly".to_string())
    }
  }
}

impl Save {
  /// Changes the save through a [`draft::Draft`], or not at all if the result
  /// isn't safe.
  ///
  /// The changes are made in order, but the rules only look at the result. So
  /// this can turn on Phoenix mode in a Hard save if it also sets Normal
  /// difficulty.
  ///
  /// ```no_run
  /// use fedit_fates::Character;
  /// use fedit_fates::Item;
  /// use fedit_fates::Save;
  ///
  /// let mut save = Save::from_bytes(&std::fs::read("Chapter0")?)?;
  /// let leo = save.find(Character::Leo)?;
  /// save.edit(|draft| {
  ///   draft.set_gold(5000);
  ///   let mut leo = draft.unit(leo)?;
  ///   leo.set_level(20);
  ///   leo.set_exp(0);
  ///   leo.give(Item::Vulnerary)?;
  ///   Ok(())
  /// })?;
  /// std::fs::write("Chapter0-edited", save.to_bytes()?)?;
  /// # Ok::<(), Box<dyn std::error::Error>>(())
  /// ```
  ///
  /// Nothing else can change a save, and a draft can't be kept for later:
  ///
  /// ```compile_fail,E0616
  /// fn change(save: &mut fedit_fates::Save) {
  ///   let _ = &mut save.campaign;
  /// }
  /// ```
  ///
  /// ```compile_fail,E0521
  /// fn change(save: &mut fedit_fates::Save) {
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
  /// Returns [`error::Error::Rejected`] with every problem and its fixes if the
  /// result breaks a rule, or the error that `change` returned.
  pub fn edit(
    &mut self,
    change: impl FnOnce(&mut draft::Draft<'_>) -> Result<(), error::Error>,
  ) -> Result<Applied, error::Error> {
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
    change: impl FnOnce(&mut draft::Draft<'_>) -> Result<(), error::Error>,
  ) -> Result<Applied, error::Error> {
    edit::edit_with_fixes(self, change)
  }

  /// Lists what is wrong with the save.
  ///
  /// These are only warnings, because an edit that would cause anything worse is
  /// refused. Problems that were already in the save when it was opened are
  /// included, and don't stop edits.
  #[must_use]
  pub fn problems(&self) -> Vec<check::Problem> {
    let mut problems = check::find(self);
    problem::mark_existing(&mut problems, &check::find(self.opened()));
    problems
  }

  /// Packs the save into the contents of a save file.
  ///
  /// Every edit was already checked when it was made. The check runs once more
  /// here, so that a mistake in fedit stops the write instead of reaching the
  /// file.
  ///
  /// # Errors
  ///
  /// Returns [`error::Error::Rejected`] if the check fails, or
  /// [`error::Error::Container`] if the save can't be packed.
  pub fn to_bytes(&self) -> Result<Vec<u8>, error::Error> {
    edit::check(self)?;
    let container = self.container()?;
    Ok(fedit_compress::repack(
      &container.preview,
      &container.payload,
    )?)
  }
}
