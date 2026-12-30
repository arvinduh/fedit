//! How changes are made in Echoes saves.

use fedit_echoes::Character;
use fedit_echoes::Difficulty;
use fedit_echoes::Draft;
use fedit_echoes::Error as Refused;
use fedit_echoes::Mode;
use fedit_echoes::PlayTime;
use fedit_echoes::Save;
use fedit_echoes::StatKind;
use fedit_echoes::SupportRank;
use fedit_echoes::Unit;
use fedit_echoes::UnitDraft;
use fedit_echoes::UnitId;
use fedit_echoes::army::Army;
use fedit_echoes::stat;

use crate::change::Change;
use crate::echoes::convoy;
use crate::echoes::view;
use crate::error::Error;
use crate::view::Money;
use crate::view::World;

/// Most battles that a unit can be given.
const MOST_BATTLES: u16 = 9999;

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
      Change::Stat { .. }
      | Change::Level { .. }
      | Change::Exp { .. }
      | Change::Battles { .. }
      | Change::Victories { .. } => self.change_units(change),
      Change::Bond { a, b, to } => {
        let rank = SupportRank::ALL.get(*to).copied();
        let rank = rank.ok_or(Error::Missing("support rank"))?;
        let (a, b) = (self.character(*a)?, self.character(*b)?);
        self.edit(|draft| draft.set_support(a, b, rank))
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
      Change::Time { to } => {
        let time = PlayTime::from_secs(*to).min(PlayTime::MAX);
        self.edit(|draft| {
          draft.set_play_time(time);
          Ok(())
        })
      }
      Change::Difficulty { to } => {
        let difficulty = Difficulty::ALL.get(*to).copied();
        let difficulty = difficulty.ok_or(Error::Missing("difficulty"))?;
        self.edit(|draft| {
          draft.set_difficulty(difficulty);
          Ok(())
        })
      }
      Change::Mode { to } => {
        let mode = Mode::ALL.get(*to).copied();
        let mode = mode.ok_or(Error::Missing("mode"))?;
        self.edit(|draft| {
          draft.set_mode(mode);
          Ok(())
        })
      }
      Change::Fix { problem } => {
        let problems = view::problems(&self.save);
        let problem = problems.get(*problem);
        let fix = problem.and_then(|problem| problem.fixes.first());
        let fix = fix.ok_or(Error::Missing("fix"))?;
        self.edit(|draft| draft.make(&fix.edit))
      }
      _ => Err(Error::NotYet),
    }
  }

  /// Changes numbers of units.
  fn change_units(&mut self, change: &Change) -> Result<(), Error> {
    match change {
      Change::Stat { units, stat, to } => {
        let stat = StatKind::ALL.get(*stat).copied();
        let stat = stat.ok_or(Error::Missing("stat"))?;
        let points = (*to).min(stat::MAX_GROWTH);
        self.each(units, |mut unit| unit.set_growth(stat, points))
      }
      Change::Level { units, to } => self.each(units, |mut unit| {
        unit.set_level(*to);
        Ok(())
      }),
      Change::Exp { units, to } => self.each(units, |mut unit| {
        unit.set_exp(*to);
        Ok(())
      }),
      Change::Battles { unit, to } => self.each(&[*unit], |mut unit| {
        unit.set_battles((*to).min(MOST_BATTLES));
        Ok(())
      }),
      Change::Victories { unit, to } => self.each(&[*unit], |mut unit| {
        unit.set_victories((*to).min(MOST_BATTLES));
        Ok(())
      }),
      _ => Err(Error::NotYet),
    }
  }

  /// Returns where one of the player's units is in the save.
  fn unit(&self, number: usize) -> Result<(UnitId, &Unit), Error> {
    let mut units = view::army(&self.save);
    units.nth(number).ok_or(Error::Missing("unit"))
  }

  /// Returns which character one of the player's units is.
  fn character(&self, number: usize) -> Result<Character, Error> {
    let character = self.unit(number)?.1.character().known();
    character.ok_or(Error::Missing("character"))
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

/// Returns the army that a store belongs to.
fn army(store: usize) -> Result<Army, Error> {
  let army = Army::ALL.get(store).copied();
  army.ok_or(Error::Missing("convoy"))
}
