//! How changes are made in Fates saves.

use std::collections::BTreeMap;

use fedit_fates::AvatarCustomization;
use fedit_fates::Character;
use fedit_fates::Class;
use fedit_fates::Difficulty;
use fedit_fates::Draft;
use fedit_fates::Error as Refused;
use fedit_fates::HeldItem;
use fedit_fates::Item;
use fedit_fates::Mode;
use fedit_fates::ParalogueNeed;
use fedit_fates::ParalogueState;
use fedit_fates::PlayTime;
use fedit_fates::Rgb;
use fedit_fates::Save;
use fedit_fates::StatKind;
use fedit_fates::SupportRank;
use fedit_fates::Unit;
use fedit_fates::UnitDraft;
use fedit_fates::UnitId;
use fedit_fates::class::ClassId;
use fedit_fates::class::Kind;
use fedit_fates::skill::SkillId;
use fedit_fates::stat;

use crate::change::Change;
use crate::error::Error;
use crate::fates::catalog;
use crate::fates::convoy;
use crate::fates::view;
use crate::view::Avatar;
use crate::view::Forge;
use crate::view::Money;
use crate::view::World;

/// Most experience below the highest level.
const MOST_EXP: u8 = 99;

/// Most battles that a unit can be given.
const MOST_BATTLES: u16 = 9999;

/// What a unit was before its class changed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Was {
  /// The class.
  class: ClassId,
  /// The level.
  level: u8,
  /// The experience.
  exp: u8,
  /// The item in the first slot, if it was equipped.
  equipped: Option<HeldItem>,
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
      Change::Give { .. }
      | Change::Drop { .. }
      | Change::Equip { .. }
      | Change::Uses { .. }
      | Change::Refill { .. }
      | Change::Forge { .. } => self.change_items(change),
      Change::Stock { .. }
      | Change::Store { .. }
      | Change::StoreUses { .. }
      | Change::ForgeStored { .. } => self.change_convoy(change),
      Change::Bond { a, b, to } => self.set_bond(*a, *b, *to),
      Change::Friend { unit, to } => self.set_friend(*unit, *to),
      Change::Avatar { to } => self.set_avatar(to),
      Change::Money { .. }
      | Change::Time { .. }
      | Change::Difficulty { .. }
      | Change::Mode { .. }
      | Change::Paralogue { .. } => self.change_campaign(change),
      Change::Fix { problem } => {
        let problems = view::problems(&self.save);
        let problem = problems.get(*problem);
        let fix = problem.and_then(|problem| problem.fixes.first());
        let fix = fix.ok_or(Error::Missing("fix"))?;
        self.was.clear();
        self.edit(|draft| draft.make(&fix.edit))
      }
      _ => self.change_units(change),
    }
  }

  /// Changes what the player chose for Corrin.
  ///
  /// A stat can't be both the boon and the bane, so choosing the one for the
  /// other swaps them.
  fn set_avatar(&mut self, to: &Avatar) -> Result<(), Error> {
    let was = self.save.avatar()?;
    let stat = |number: Option<usize>| StatKind::ALL.get(number?).copied();
    let mut new = AvatarCustomization {
      name: to.name.clone(),
      boon: stat(to.asset).or(was.boon),
      bane: stat(to.flaw).or(was.bane),
      build: to.build,
      face: to.face,
      hair: to.hair,
      hair_color: Rgb::from_hex(&to.color).unwrap_or(was.hair_color),
      decoration: to.decoration.unwrap_or(was.decoration),
      voice: to.voice,
      birthday_month: to.month,
      birthday_day: to.day,
    };
    if new.boon == new.bane {
      if new.boon == was.boon {
        new.boon = was.bane;
      } else {
        new.bane = was.boon;
      }
    }
    self.edit(|draft| draft.set_avatar(&new))
  }

  /// Changes numbers, classes and skills of units.
  fn change_units(&mut self, change: &Change) -> Result<(), Error> {
    match change {
      Change::Stat { units, stat, to } => {
        let stat = StatKind::ALL.get(*stat).copied();
        let stat = stat.ok_or(Error::Missing("stat"))?;
        let points = (*to).min(stat::MAX_GROWTH);
        self.each(units, |mut unit| unit.set_growth(stat, points))
      }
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
      Change::Rank { unit, kind, to } => {
        let kind = catalog::RANKED.get(*kind).map(|(_, kind)| *kind);
        let kind = kind.ok_or(Error::Missing("weapon rank"))?;
        let exp = catalog::RANKS.get(*to).copied();
        let exp = exp.ok_or(Error::Missing("weapon rank"))?;
        self.each(&[*unit], |mut unit| {
          unit.set_weapon_exp(kind, exp);
          Ok(())
        })
      }
      Change::Boots { unit, to } => self.each(&[*unit], |mut unit| {
        unit.set_boots(*to);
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
      Change::Learn { unit, skills } => self.each(&[*unit], |mut unit| {
        let mut skills = skills.iter().copied().map(SkillId);
        skills.try_for_each(|skill| unit.learn(skill))
      }),
      Change::Forget { unit, skill } => self.each(&[*unit], |mut unit| {
        unit.forget(SkillId(*skill));
        Ok(())
      }),
      Change::Skills { unit, skills } => self.each(&[*unit], |mut unit| {
        let skills = skills.iter().copied().map(SkillId);
        let learned: Vec<SkillId> = unit.learned_skills().collect();
        for skill in skills.clone().filter(|skill| !learned.contains(skill)) {
          unit.learn(skill)?;
        }
        unit.equip_skills(skills)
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
      equipped: unit.item(0).filter(HeldItem::is_equipped),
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
      let items = unit.inventory().into_iter().flatten();
      let equipped: Vec<_> = items.filter(HeldItem::is_equipped).collect();
      let is_back = was.equipped.is_some_and(|held| can_use(class, held));
      if equipped.iter().any(|held| !can_use(class, *held)) {
        unit.equip(None)
      } else if equipped.is_empty() && is_back {
        unit.equip(Some(0))
      } else {
        Ok(())
      }
    })?;
    if class.id() == was.class {
      self.was.remove(&number);
    } else {
      self.was.insert(number, was);
    }
    Ok(())
  }

  /// Sets a support rank, and ends an earlier marriage for a new one.
  fn set_bond(&mut self, a: usize, b: usize, to: usize) -> Result<(), Error> {
    let rank = SupportRank::ALL.get(to).copied();
    let rank = rank.ok_or(Error::Missing("support rank"))?;
    let pair = [self.character(a)?, self.character(b)?];
    let mut ended = Vec::new();
    let mut parted = Vec::new();
    for (number, one, other) in [(a, pair[0], pair[1]), (b, pair[1], pair[0])] {
      if rank == SupportRank::S {
        let spouses = self.save.spouses_of(one).into_iter();
        let earlier = spouses.filter(|spouse| *spouse != other);
        ended.extend(earlier.map(|spouse| (one, spouse)));
      }
      let (id, unit) = self.unit(number)?;
      if rank < SupportRank::A && unit.a_plus_partner() == Some(other.id()) {
        parted.push(id);
      }
    }
    let before = Waiting::new(&self.save);
    self.edit(|draft| {
      for (one, spouse) in ended {
        draft.set_support(one, spouse, SupportRank::A)?;
      }
      for id in parted {
        draft.unit(id)?.set_a_plus_partner(None)?;
      }
      draft.set_support(pair[0], pair[1], rank)?;
      before.follow(draft)
    })
  }

  /// Gives a unit rank A+ with a friend, or takes it away.
  fn set_friend(
    &mut self,
    number: usize,
    friend: Option<usize>,
  ) -> Result<(), Error> {
    let id = self.unit(number)?.0;
    let own = self.character(number)?;
    let friend = friend.map(|friend| self.character(friend)).transpose()?;
    self.edit(|draft| {
      if let Some(friend) = friend
        && draft.support(own, friend)? < SupportRank::A
      {
        draft.set_support(own, friend, SupportRank::A)?;
      }
      draft.unit(id)?.set_a_plus_partner(friend)
    })
  }

  /// Changes what a unit carries.
  fn change_items(&mut self, change: &Change) -> Result<(), Error> {
    if let Change::Give { unit, .. }
    | Change::Drop { unit, .. }
    | Change::Equip { unit, .. }
    | Change::Forge { unit, .. } = change
    {
      self.was.remove(unit);
    }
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
      Change::Equip { unit, place } => {
        self.each(&[*unit], |mut unit| unit.equip(*place))
      }
      Change::Uses { unit, place, to } => self.each(&[*unit], |mut unit| {
        let full = unit.item(*place).and_then(|held| held.full_uses());
        let to = u8::try_from(*to).unwrap_or(u8::MAX);
        unit.set_uses(*place, to.clamp(1, full.unwrap_or(to).max(1)))
      }),
      Change::Refill { units } => self.each(units, |mut unit| {
        for (slot, held) in unit.inventory().into_iter().enumerate() {
          let full = held.and_then(|held| Some((held, held.full_uses()?)));
          if let Some((held, full)) = full
            && held.forge_or_uses() < full
          {
            unit.set_uses(slot, full)?;
          }
        }
        Ok(())
      }),
      Change::Forge { unit, place, forge } => {
        let held = self.unit(*unit)?.1.item(*place);
        let old = held.and_then(|held| convoy::name_of(&self.save, held));
        let name = custom_name(forge);
        self.each(&[*unit], |mut unit| {
          unit.forge(*place, forge.level)?;
          if old.as_deref() == name {
            return Ok(());
          }
          unit.set_weapon_name(*place, name)
        })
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
      Change::StoreUses { key, to, .. } => {
        let to = u8::try_from(*to).unwrap_or(u8::MAX);
        self.edit(|draft| convoy::set_uses(draft, key, to))
      }
      Change::ForgeStored { key, forge, .. } => {
        let name = custom_name(forge);
        self.edit(|draft| convoy::forge(draft, key, forge.level, name))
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
      Change::Time { to } => {
        let time = PlayTime::from_secs(*to).min(PlayTime::MAX);
        self.set(|draft| draft.set_play_time(time))
      }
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
      Change::Paralogue { number, open } => {
        let state = if *open {
          ParalogueState::Unlocked
        } else {
          ParalogueState::Locked
        };
        self.edit(|draft| draft.set_paralogue(*number, state))
      }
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

/// The paralogues that the story doesn't allow yet, by number.
struct Waiting(Vec<u8>);

impl Waiting {
  /// Looks them up.
  fn new(save: &Save) -> Self {
    let waits = |number: &u8| {
      matches!(save.paralogue_need(*number), ParalogueNeed::Missing(_))
    };
    let numbers = save.paralogues().map(|(number, _)| number);
    Self(numbers.filter(waits).collect())
  }

  /// Opens those that a marriage made possible, and closes those that wait for
  /// one again.
  fn follow(&self, draft: &mut Draft<'_>) -> Result<(), Refused> {
    let now = Self::new(draft);
    for (number, state) in draft.paralogues().collect::<Vec<_>>() {
      let change = (self.0.contains(&number), now.0.contains(&number), state);
      let state = match change {
        (true, false, ParalogueState::Locked) => ParalogueState::Unlocked,
        (false, true, ParalogueState::Unlocked) => ParalogueState::Locked,
        _ => continue,
      };
      draft.set_paralogue(number, state)?;
    }
    Ok(())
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

/// Returns the name for a weapon. Only one that is forged can have a name.
fn custom_name(forge: &Forge) -> Option<&str> {
  let name = forge.name.trim();
  (forge.level > 0 && !name.is_empty()).then_some(name)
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
