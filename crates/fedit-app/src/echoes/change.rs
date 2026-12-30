//! How changes are made in Echoes saves.

use fedit_echoes::Difficulty;
use fedit_echoes::Draft;
use fedit_echoes::Error as Refused;
use fedit_echoes::Save;
use fedit_echoes::Unit;
use fedit_echoes::UnitDraft;
use fedit_echoes::UnitId;
use fedit_echoes::army::Army;

use crate::change::Change;
use crate::echoes::convoy;
use crate::echoes::view;
use crate::error::Error;
use crate::view::Money;
use crate::view::World;

/// An open save.
#[derive(Clone, Debug)]
pub(crate) struct State {
  /// The slot that is open.
  pub(crate) save: Save,
}

impl State {
  /// Starts with a save as it was opened.
  pub(crate) const fn new(save: Save) -> Self {
    Self { save }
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
    Ok(view::describe(self.unit(number)?.1))
  }

  /// Makes a change. If it fails, some of it may have been made.
  pub(crate) fn make(&mut self, change: &Change) -> Result<(), Error> {
    match change {
      Change::Level { units, to } => {
        self.each(units, |mut unit| unit.set_level(*to))
      }
      Change::Exp { units, to } => {
        self.each(units, |mut unit| unit.set_exp(*to))
      }
      Change::Stock { store, item } => {
        let (army, item) = (army(*store)?, convoy::item(*item)?);
        self.edit(|draft| draft.convoy(army).add(item).map(drop))
      }
      Change::Store { store, key, to } => {
        let army = army(*store)?;
        self.edit(|draft| {
          convoy::set_count(&mut draft.convoy(army), key, usize::from(*to))
        })
      }
      Change::Money { money, to } => {
        let mut marks = self.save.joint_marks();
        let to = u16::try_from(*to).unwrap_or(u16::MAX);
        match money {
          Money::GoldMarks => marks.gold = to,
          Money::SilverMarks => marks.silver = to,
          Money::Gold | Money::Renown => return Err(Error::NotYet),
        }
        self.edit(|draft| draft.set_joint_marks(marks))
      }
      Change::Difficulty { to } => {
        let difficulty = Difficulty::ALL.get(*to).copied();
        let difficulty = difficulty.ok_or(Error::Missing("difficulty"))?;
        self.edit(|draft| {
          draft.set_difficulty(difficulty);
          Ok(())
        })
      }
      Change::Fix { problem } => {
        let problems = self.save.problems();
        let problem = problems.get(*problem);
        let fix = problem.and_then(|problem| problem.fixes.first());
        let fix = fix.ok_or(Error::Missing("fix"))?;
        self.edit(|draft| draft.make(&fix.edit))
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

  /// Makes the same change to several units as one step.
  fn each(
    &mut self,
    units: &[usize],
    change: impl Fn(UnitDraft<'_>),
  ) -> Result<(), Error> {
    let ids: Result<Vec<UnitId>, Error> =
      units.iter().map(|unit| Ok(self.unit(*unit)?.0)).collect();
    let ids = ids?;
    self.edit(|draft| {
      for id in ids {
        change(draft.unit(id)?);
      }
      Ok(())
    })
  }
}

/// Returns the army that a store belongs to.
fn army(store: usize) -> Result<Army, Error> {
  let army = Army::ALL.get(store).copied();
  army.ok_or(Error::Missing("convoy"))
}
