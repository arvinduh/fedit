//! How changes are made in Fates saves.

use std::collections::BTreeMap;

use fedit_fates::Class;
use fedit_fates::Difficulty;
use fedit_fates::Draft;
use fedit_fates::Error as Refused;
use fedit_fates::HeldItem;
use fedit_fates::Item;
use fedit_fates::Mode;
use fedit_fates::Save;
use fedit_fates::Unit;
use fedit_fates::UnitDraft;
use fedit_fates::UnitId;
use fedit_fates::class::ClassId;
use fedit_fates::class::Kind;
use fedit_fates::skill::SkillId;

use crate::change::Change;
use crate::error::Error;
use crate::fates::convoy;
use crate::fates::view;
use crate::view::Money;
use crate::view::World;

/// Most experience below the highest level.
const MOST_EXP: u8 = 99;

/// What a unit was before its class changed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Was {
  /// The class.
  class: ClassId,
  /// The level.
  level: u8,
  /// The experience.
  exp: u8,
}

/// An open save, and what is needed to take changes back.
#[derive(Clone, Debug)]
pub(crate) struct State {
  /// The slot that is open.
  pub(crate) save: Save,
  /// Units whose class changed, by number.
  was: BTreeMap<usize, Was>,
}

impl State {
  /// Starts with a save as it was opened.
  pub(crate) const fn new(save: Save) -> Self {
    let was = BTreeMap::new();
    Self { save, was }
  }

  /// Describes the save.
  pub(crate) fn world(&self) -> World {
    view::world(&self.save)
  }

  /// Describes one unit.
  pub(crate) fn describe(
    &self,
    number: usize,
  ) -> Result<crate::view::Unit, Error> {
    Ok(view::describe(&self.save, self.unit(number)?.1))
  }

  /// Makes a change. If it fails, some of it may have been made.
  pub(crate) fn make(&mut self, change: &Change) -> Result<(), Error> {
    match change {
      Change::Level { .. }
      | Change::Exp { .. }
      | Change::Class { .. }
      | Change::Skills { .. } => self.change_units(change),
      Change::Give { .. } | Change::Drop { .. } | Change::Forge { .. } => {
        self.change_items(change)
      }
      Change::Stock { .. }
      | Change::Store { .. }
      | Change::ForgeStored { .. } => self.change_convoy(change),
      Change::Money { .. }
      | Change::Difficulty { .. }
      | Change::Mode { .. } => self.change_campaign(change),
      Change::Fix { problem } => {
        let problems = self.save.problems();
        let problem = problems.get(*problem);
        let fix = problem.and_then(|problem| problem.fixes.first());
        let fix = fix.ok_or(Error::Missing("fix"))?;
        self.was.clear();
        self.edit(|draft| draft.make(&fix.edit))
      }
      _ => Err(Error::NotYet),
    }
  }

  /// Changes numbers, classes and skills of units.
  fn change_units(&mut self, change: &Change) -> Result<(), Error> {
    match change {
      Change::Level { units, to } => {
        self.was.retain(|unit, _| !units.contains(unit));
        self.each(units, |mut unit| {
          set_level(&mut unit, *to);
          Ok(())
        })
      }
      Change::Exp { units, to } => self.each(units, |mut unit| {
        unit.set_exp((*to).min(most_exp(&unit)));
        Ok(())
      }),
      Change::Class { unit, to } => self.set_class(*unit, *to),
      Change::Skills { unit, skills } => self.each(&[*unit], |mut unit| {
        unit.equip_skills(skills.iter().copied().map(SkillId))
      }),
      _ => Err(Error::NotYet),
    }
  }

  /// Changes a class, together with what the new one can't have.
  ///
  /// A unit that goes from a base class to an advanced one is promoted, but
  /// keeps its level.
  fn set_class(&mut self, number: usize, class: u16) -> Result<(), Error> {
    let class = u8::try_from(class).ok().and_then(|id| ClassId(id).known());
    let class = class.ok_or(Error::Missing("class"))?;
    let unit = self.unit(number)?.1;
    let was = self.was.get(&number).copied().unwrap_or(Was {
      class: unit.class(),
      level: unit.level(),
      exp: unit.exp(),
    });
    self.each(&[number], |mut unit| {
      let kind = unit.class().known().map(Class::kind);
      if (kind, class.kind()) == (Some(Kind::Base), Kind::Advanced) {
        unit.promote(class)?;
      } else {
        unit.set_class(class);
      }
      set_level(&mut unit, was.level);
      unit.set_exp(was.exp.min(most_exp(&unit)));
      let mut equipped = unit.inventory().into_iter().flatten();
      let equipped = equipped.find(HeldItem::is_equipped);
      if equipped.is_some_and(|held| !can_use(class, held)) {
        unit.unequip();
      }
      Ok(())
    })?;
    if class.id() == was.class {
      self.was.remove(&number);
    } else {
      self.was.insert(number, was);
    }
    Ok(())
  }

  /// Changes what a unit carries.
  fn change_items(&mut self, change: &Change) -> Result<(), Error> {
    match change {
      Change::Give { unit, place, item } => {
        let item = convoy::item(*item)?;
        self.each(&[*unit], |mut unit| match place {
          Some(place) => swap(&mut unit, *place, item),
          None => unit.give(item).map(drop),
        })
      }
      Change::Drop { unit, place } => {
        self.each(&[*unit], |mut unit| unit.take(*place).map(drop))
      }
      Change::Forge { unit, place, forge } => {
        self.each(&[*unit], |mut unit| unit.forge(*place, forge.level))
      }
      _ => Err(Error::NotYet),
    }
  }

  /// Changes what is in the convoy.
  fn change_convoy(&mut self, change: &Change) -> Result<(), Error> {
    match change {
      Change::Stock { item, .. } => {
        let item = convoy::item(*item)?;
        self.edit(|draft| draft.convoy().add(item).map(drop))
      }
      Change::Store { key, to, .. } => {
        let to = u8::try_from(*to).unwrap_or(u8::MAX);
        self.edit(|draft| convoy::set_count(draft, key, to))
      }
      Change::ForgeStored { key, forge, .. } => {
        self.edit(|draft| convoy::forge(draft, key, forge.level))
      }
      _ => Err(Error::NotYet),
    }
  }

  /// Changes the playthrough itself.
  fn change_campaign(&mut self, change: &Change) -> Result<(), Error> {
    match change {
      Change::Money {
        money: Money::Gold,
        to,
      } => self.set(|draft| draft.set_gold(*to)),
      Change::Difficulty { to } => {
        let difficulty = Difficulty::ALL.get(*to).copied();
        let difficulty = difficulty.ok_or(Error::Missing("difficulty"))?;
        self.set(|draft| draft.set_difficulty(difficulty))
      }
      Change::Mode { to } => {
        let mode = Mode::ALL.get(*to).copied();
        let mode = mode.ok_or(Error::Missing("mode"))?;
        self.set(|draft| draft.set_mode(mode))
      }
      _ => Err(Error::NotYet),
    }
  }

  /// Returns where one of the player's units is in the save.
  fn unit(&self, number: usize) -> Result<(UnitId, &Unit), Error> {
    let mut units = view::army(&self.save);
    units.nth(number).ok_or(Error::Missing("unit"))
  }

  /// Makes changes to the save as one step.
  fn edit(
    &mut self,
    change: impl FnOnce(&mut Draft<'_>) -> Result<(), Refused>,
  ) -> Result<(), Error> {
    self.save.edit(change)?;
    Ok(())
  }

  /// Makes a change that nothing but the rules can refuse.
  fn set(&mut self, change: impl FnOnce(&mut Draft<'_>)) -> Result<(), Error> {
    self.edit(|draft| {
      change(draft);
      Ok(())
    })
  }

  /// Makes the same change to several units as one step.
  fn each(
    &mut self,
    units: &[usize],
    change: impl Fn(UnitDraft<'_>) -> Result<(), Refused>,
  ) -> Result<(), Error> {
    let ids: Result<Vec<UnitId>, Error> =
      units.iter().map(|unit| Ok(self.unit(*unit)?.0)).collect();
    let ids = ids?;
    self.edit(|draft| {
      for id in ids {
        change(draft.unit(id)?)?;
      }
      Ok(())
    })
  }
}

/// Sets a level, up to the highest the unit can reach, where it has no
/// experience.
fn set_level(unit: &mut UnitDraft<'_>, to: u8) {
  let limit = unit.level_limit().unwrap_or(to);
  unit.set_level(to.clamp(1, limit.max(1)));
  unit.set_exp(unit.exp().min(most_exp(unit)));
}

/// Returns the most experience a unit can have at its level.
fn most_exp(unit: &Unit) -> u8 {
  if unit.level_limit() == Some(unit.level()) {
    0
  } else {
    MOST_EXP
  }
}

/// Returns whether units of a class can use an item.
fn can_use(class: Class, held: HeldItem) -> bool {
  let kind = held.item().known().and_then(Item::weapon_kind);
  kind.is_some_and(|kind| class.can_use(kind))
}

/// Puts a new item in place of another. The ones after it stay where they are.
fn swap(
  unit: &mut UnitDraft<'_>,
  place: usize,
  item: Item,
) -> Result<(), Refused> {
  unit.take(place)?;
  let count = unit.inventory().into_iter().flatten().count();
  let mut later = Vec::new();
  for _ in place..count {
    later.push(unit.take(place)?);
  }
  unit.give(item)?;
  for held in later {
    unit.give(held)?;
  }
  Ok(())
}
