//! The changes a screen can ask for, and how they are made.
//!
//! Each one goes through [`Save::edit`], so the game's rules decide whether it
//! can be made. Some take care of what would break a rule otherwise, which is
//! said at each of them.

use std::collections::BTreeMap;

use fedit_awakening::Difficulty;
use fedit_awakening::Draft;
use fedit_awakening::Forging;
use fedit_awakening::GlobalSave;
use fedit_awakening::Group;
use fedit_awakening::Mode;
use fedit_awakening::ParalogueState;
use fedit_awakening::PlayTime;
use fedit_awakening::Save;
use fedit_awakening::Skill;
use fedit_awakening::StatKind;
use fedit_awakening::SupportRank;
use fedit_awakening::UnitDraft;
use fedit_awakening::UnitId;
use fedit_awakening::avatar;
use fedit_awakening::convoy;
use fedit_awakening::roster;
use fedit_awakening::save;

use crate::catalog;
use crate::error::Error;
use crate::view;

/// Most uses that a screen offers for one item.
const MOST_USES: u16 = 99;

/// Items that a unit can carry.
const POCKETS: usize = 5;

/// One change to a save, as a screen asks for it.
///
/// Units, classes, items and skills are given by number, as in
/// [`view::World`]. `place` counts among the items that a unit carries.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(tag = "do", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Change {
  /// Sets a stat. Nothing goes below what the class and character add.
  Stat {
    /// The units.
    units: Vec<usize>,
    /// The stat.
    stat: usize,
    /// Its new total, which may be above the cap.
    to: u8,
  },
  /// Raises stats to their cap. Those already there or above stay.
  MaxStats {
    /// The units.
    units: Vec<usize>,
    /// One stat, or all of them.
    stat: Option<usize>,
  },
  /// Sets the level, up to the highest in each unit's class.
  Level {
    /// The units.
    units: Vec<usize>,
    /// The level.
    to: u8,
  },
  /// Sets the experience towards the next level.
  Exp {
    /// The units.
    units: Vec<usize>,
    /// The experience.
    to: u8,
  },
  /// Changes the class.
  ///
  /// The level goes down to the new class's highest if needed, and a weapon the
  /// class can use is equipped in place of one it can't. Going back to the old
  /// class brings both back.
  Class {
    /// The unit.
    unit: usize,
    /// The class.
    to: u8,
  },
  /// Sets the rank with a kind of weapon, from 0 for E.
  Rank {
    /// The unit.
    unit: usize,
    /// The kind, as in [`catalog::RANKED`].
    kind: usize,
    /// The rank.
    to: usize,
  },
  /// Sets the extra movement from Boots.
  Boots {
    /// The unit.
    unit: usize,
    /// Tiles.
    to: u8,
  },
  /// Sets the uses left of an item.
  Uses {
    /// The unit.
    unit: usize,
    /// The item.
    place: usize,
    /// The uses.
    to: u16,
  },
  /// Refills every item to the uses of a new one.
  Refill {
    /// The units.
    units: Vec<usize>,
  },
  /// Gives a unit a new item.
  Give {
    /// The unit.
    unit: usize,
    /// The item to replace, or nothing to add one.
    place: Option<usize>,
    /// The new item.
    item: u16,
  },
  /// Takes an item away.
  Drop {
    /// The unit.
    unit: usize,
    /// The item.
    place: usize,
  },
  /// Equips an item, or nothing.
  Equip {
    /// The unit.
    unit: usize,
    /// The item.
    place: Option<usize>,
  },
  /// Forges a carried weapon. Without a name or a difference it is plain again.
  Forge {
    /// The unit.
    unit: usize,
    /// The weapon.
    place: usize,
    /// Its name and stats.
    forge: view::Forge,
  },
  /// Teaches skills.
  Learn {
    /// The unit.
    unit: usize,
    /// The skills.
    skills: Vec<u16>,
  },
  /// Makes a unit forget a skill, which also takes it off.
  Forget {
    /// The unit.
    unit: usize,
    /// The skill.
    skill: u16,
  },
  /// Sets the skills that are equipped, and teaches those not learned.
  Skills {
    /// The unit.
    unit: usize,
    /// The skills, five at most.
    skills: Vec<u16>,
  },
  /// Sets the support rank of two units.
  ///
  /// A new marriage lowers the support with an earlier spouse to A.
  Bond {
    /// One unit.
    a: usize,
    /// The other.
    b: usize,
    /// The rank, from 0 for none to 4 for S.
    to: usize,
  },
  /// Sets the uses of an item in the convoy. 0 removes it.
  Store {
    /// The item.
    item: u16,
    /// The uses of all of them together.
    to: u16,
  },
  /// Forges one weapon from the convoy.
  ForgeStored {
    /// The weapon.
    item: u16,
    /// Its name and stats.
    forge: view::Forge,
  },
  /// Changes a forged weapon in the convoy.
  Reforge {
    /// The forged weapon.
    position: usize,
    /// Its name and stats.
    forge: view::Forge,
  },
  /// Sets the uses of a forged weapon in the convoy. 0 removes it.
  StoreForged {
    /// The forged weapon.
    position: usize,
    /// The uses.
    to: u16,
  },
  /// Turns a forged weapon in the convoy back into what it was made from.
  Unforge {
    /// The forged weapon.
    position: usize,
  },
  /// Sets the gold.
  Gold {
    /// The amount.
    to: u32,
  },
  /// Sets the renown.
  Renown {
    /// The amount.
    to: u32,
  },
  /// Sets the play time.
  Time {
    /// The time in seconds.
    to: u64,
  },
  /// Sets the difficulty, from 0 for Normal.
  Difficulty {
    /// The difficulty.
    to: u8,
  },
  /// Sets whether fallen units come back.
  Casual {
    /// Whether they do.
    to: bool,
  },
  /// Opens or closes a paralogue.
  Paralogue {
    /// Its number.
    number: u8,
    /// Whether it can be played.
    open: bool,
  },
  /// Changes what the player chose for Robin.
  Avatar {
    /// The new choices.
    to: view::Avatar,
  },
  /// Changes what every slot shares.
  Shared {
    /// The new state.
    to: view::Shared,
  },
  /// Makes the fix that is offered for a problem.
  Fix {
    /// The problem's place in [`view::World::problems`].
    problem: usize,
  },
}

/// What a unit was before its class changed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Was {
  /// The class.
  class: roster::Class,
  /// The level.
  level: u8,
  /// The equipped slot.
  equipped: Option<usize>,
}

/// An open save, and what is needed to take changes back.
#[derive(Clone, Debug)]
pub(crate) struct State {
  /// The slot that is open.
  pub(crate) save: Save,
  /// The file that all slots share.
  pub(crate) shared: Option<GlobalSave>,
  /// Units whose class changed, by number.
  was: BTreeMap<usize, Was>,
}

impl State {
  /// Starts with a save as it was opened.
  pub(crate) const fn new(save: Save, shared: Option<GlobalSave>) -> Self {
    Self {
      save,
      shared,
      was: BTreeMap::new(),
    }
  }

  /// Makes a change. If it fails, some of it may have been made.
  pub(crate) fn make(&mut self, change: &Change) -> Result<(), Error> {
    match change {
      Change::Uses { .. }
      | Change::Refill { .. }
      | Change::Give { .. }
      | Change::Drop { .. }
      | Change::Equip { .. }
      | Change::Forge { .. } => self.change_items(change),
      Change::Store { .. }
      | Change::ForgeStored { .. }
      | Change::Reforge { .. }
      | Change::StoreForged { .. }
      | Change::Unforge { .. } => self.change_convoy(change),
      Change::Bond { a, b, to } => self.set_bond(*a, *b, *to),
      Change::Gold { .. }
      | Change::Renown { .. }
      | Change::Time { .. }
      | Change::Difficulty { .. }
      | Change::Casual { .. }
      | Change::Paralogue { .. } => self.change_campaign(change),
      Change::Avatar { to } => self.set_avatar(to),
      Change::Shared { to } => self.set_shared(*to),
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

  /// Changes numbers, classes and skills of units.
  fn change_units(&mut self, change: &Change) -> Result<(), Error> {
    match change {
      Change::Stat { units, stat, to } => {
        let kind = stat_kind(*stat)?;
        self.each(units, |draft, id| {
          let low = draft.unit(id)?.stat(kind).base();
          draft.unit(id)?.set_stat(kind, (*to).clamp(low, 99))
        })
      }
      Change::MaxStats { units, stat } => {
        let kinds = match stat {
          Some(stat) => vec![stat_kind(*stat)?],
          None => StatKind::ALL.to_vec(),
        };
        self.each(units, |draft, id| {
          for kind in &kinds {
            let mut unit = draft.unit(id)?;
            let (total, cap) = (unit.stat(*kind).total(), cap(&unit, *kind));
            if total < cap {
              unit.set_stat(*kind, cap)?;
            }
          }
          Ok(())
        })
      }
      Change::Level { units, to } => {
        self.forget_classes(units);
        self.each(units, |draft, id| {
          let mut unit = draft.unit(id)?;
          let max = view::max_level(unit.class());
          unit.set_level((*to).clamp(1, max));
          Ok(())
        })
      }
      Change::Exp { units, to } => self.each(units, |draft, id| {
        draft.unit(id)?.set_exp((*to).min(99));
        Ok(())
      }),
      Change::Class { unit, to } => self.set_class(*unit, *to),
      Change::Rank { unit, kind, to } => {
        let kinds = catalog::RANKED.get(*kind);
        let kind = *kinds.ok_or(Error::Missing("weapon rank"))?;
        let exp = catalog::RANKS.get(*to);
        let exp = *exp.ok_or(Error::Missing("weapon rank"))?;
        self.each(&[*unit], |draft, id| {
          draft.unit(id)?.set_weapon_exp(kind, exp)
        })
      }
      Change::Boots { unit, to } => self.each(&[*unit], |draft, id| {
        draft.unit(id)?.set_boots(*to);
        Ok(())
      }),
      Change::Learn { unit, skills } => self.each(&[*unit], |draft, id| {
        let mut unit = draft.unit(id)?;
        for skill in skills {
          unit.learn(Skill::from_id(*skill));
        }
        Ok(())
      }),
      Change::Forget { unit, skill } => self.each(&[*unit], |draft, id| {
        draft.unit(id)?.forget(Skill::from_id(*skill));
        Ok(())
      }),
      Change::Skills { unit, skills } => self.set_skills(*unit, skills),
      _ => Ok(()),
    }
  }

  /// Changes the playthrough itself.
  fn change_campaign(&mut self, change: &Change) -> Result<(), Error> {
    match change {
      Change::Gold { to } => self.set(|draft| draft.set_gold(*to)),
      Change::Renown { to } => self.set(|draft| draft.set_renown(*to)),
      Change::Time { to } => {
        let time = PlayTime::from_secs(*to).min(PlayTime::MAX);
        self.set(|draft| draft.set_play_time(time))
      }
      Change::Difficulty { to } => {
        let difficulty = match to {
          0 => Difficulty::Normal,
          1 => Difficulty::Hard,
          2 => Difficulty::Lunatic,
          _ => Difficulty::LunaticPlus,
        };
        self.set(|draft| draft.set_difficulty(difficulty))
      }
      Change::Casual { to } => {
        let mode = if *to { Mode::Casual } else { Mode::Classic };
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
      _ => Ok(()),
    }
  }

  /// Returns where one of the player's units is in the save.
  pub(crate) fn unit(
    &self,
    number: usize,
  ) -> Result<(UnitId, &roster::Unit), Error> {
    let mut units = view::army(&self.save);
    units.nth(number).ok_or(Error::Missing("unit"))
  }

  /// Makes changes to the save as one step.
  fn edit(
    &mut self,
    change: impl FnOnce(&mut Draft<'_>) -> Result<(), save::Error>,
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
  ///
  /// A unit with full HP keeps full HP, whatever that is afterwards, and no one
  /// ends up with more than that.
  fn each(
    &mut self,
    units: &[usize],
    change: impl Fn(&mut Draft<'_>, UnitId) -> Result<(), save::Error>,
  ) -> Result<(), Error> {
    let ids: Result<Vec<UnitId>, Error> =
      units.iter().map(|unit| Ok(self.unit(*unit)?.0)).collect();
    let ids = ids?;
    self.edit(|draft| {
      for id in ids {
        let unit = draft.unit(id)?;
        let was_full = unit.current_hp() == unit.max_hp();
        change(draft, id)?;
        let mut unit = draft.unit(id)?;
        let full = unit.max_hp();
        if unit.current_hp() > full || (was_full && unit.current_hp() < full) {
          unit.set_current_hp(full);
        }
      }
      Ok(())
    })
  }

  /// Forgets what units were before their class changed, because something
  /// else about them changed since.
  fn forget_classes(&mut self, units: &[usize]) {
    self.was.retain(|unit, _| !units.contains(unit));
  }

  /// Changes a class, together with what the new one can't have.
  fn set_class(&mut self, number: usize, class: u8) -> Result<(), Error> {
    let class = roster::Class::from_id(class);
    let unit = self.unit(number)?.1;
    let was = self.was.get(&number).copied().unwrap_or(Was {
      class: unit.class(),
      level: unit.level(),
      equipped: unit.equipped_slot(),
    });
    let can_use = |item: &convoy::HeldItem| {
      let (base, _) = view::base_of(&self.save, *item);
      class.can_use(base.kind())
    };
    // The weapon the unit had comes first, then the first that fits.
    let carried = view::carried(unit);
    let equipped = was.equipped.and_then(|old| {
      let usable = || carried.iter().filter(|(_, item)| can_use(item));
      let same = usable().find(|(slot, _)| *slot == old);
      same.or_else(|| usable().next()).map(|(slot, _)| *slot)
    });
    let level = was.level.min(view::max_level(class));
    self.each(&[number], |draft, id| {
      let mut unit = draft.unit(id)?;
      unit.set_class(class)?;
      unit.set_level(level);
      unit.equip(equipped)
    })?;
    if class == was.class {
      self.was.remove(&number);
    } else {
      self.was.insert(number, was);
    }
    Ok(())
  }

  /// Equips skills in this order, and learns those that are new.
  fn set_skills(&mut self, unit: usize, skills: &[u16]) -> Result<(), Error> {
    self.each(&[unit], |draft, id| {
      let mut unit = draft.unit(id)?;
      let skills = skills.iter().copied().map(Skill::from_id);
      for skill in skills.clone() {
        unit.learn(skill);
      }
      unit.equip_skills(skills)
    })
  }

  /// Sets a support rank, and ends an earlier marriage for a new one.
  fn set_bond(&mut self, a: usize, b: usize, to: usize) -> Result<(), Error> {
    let rank = SupportRank::ALL.get(to).copied();
    let rank = rank.ok_or(Error::Missing("support rank"))?;
    let (a, b) = (self.unit(a)?.1.character(), self.unit(b)?.1.character());
    let mut ended = Vec::new();
    if rank == SupportRank::S {
      for (one, other) in [(a, b), (b, a)] {
        let spouses = self.save.spouses_of(one).into_iter();
        let earlier = spouses.filter(|spouse| *spouse != other);
        ended.extend(earlier.map(|spouse| (one, spouse)));
      }
    }
    self.edit(|draft| {
      for (one, spouse) in ended {
        draft.set_support(one, spouse, SupportRank::A)?;
      }
      draft.set_support(a, b, rank)
    })
  }

  /// Changes what a unit carries.
  fn change_items(&mut self, change: &Change) -> Result<(), Error> {
    let units = match change {
      Change::Refill { units } => units.as_slice(),
      Change::Uses { unit, .. }
      | Change::Give { unit, .. }
      | Change::Drop { unit, .. }
      | Change::Equip { unit, .. }
      | Change::Forge { unit, .. } => &[*unit],
      _ => &[],
    };
    for number in units {
      let class = self.unit(*number)?.1.class();
      let mut pockets = Pockets::of(self, *number)?;
      match change {
        Change::Uses { place, to, .. } => {
          pockets.at(*place)?.uses = (*to).clamp(1, MOST_USES);
        }
        Change::Refill { .. } => pockets.refill(),
        Change::Give { place, item, .. } => {
          let item = convoy::Item::from_id(*item);
          pockets.give(*place, item, class.can_use(item.kind()))?;
        }
        Change::Drop { place, .. } => {
          pockets.at(*place)?;
          pockets.0.remove(*place);
        }
        Change::Equip { place, .. } => {
          for (at, pocket) in pockets.0.iter_mut().enumerate() {
            pocket.equipped = Some(at) == *place;
          }
        }
        Change::Forge { place, forge, .. } => {
          pockets.at(*place)?.forge = Some(forge.clone());
        }
        _ => {}
      }
      self.carry(*number, &pockets)?;
      if !matches!(change, Change::Uses { .. } | Change::Refill { .. }) {
        self.forget_classes(&[*number]);
      }
    }
    Ok(())
  }

  /// Puts items in a unit's pockets from the first one on, without gaps.
  fn carry(&mut self, number: usize, pockets: &Pockets) -> Result<(), Error> {
    let id = self.unit(number)?.0;
    let before: Vec<usize> = self.positions_of(number)?;
    let save = &self.save;
    let shared: Vec<usize> = before
      .iter()
      .copied()
      .filter(|position| count_of(save, *position) > 1)
      .collect();
    let regular = save.convoy().regular_count();
    self.save.edit(|draft| {
      draft.unit(id)?.equip(None)?;
      for slot in 0..POCKETS {
        let Some(pocket) = pockets.0.get(slot) else {
          draft.unit(id)?.set_item(slot, None)?;
          continue;
        };
        pocket.put(draft, id, slot, &shared, regular)?;
      }
      let equipped = pockets.0.iter().position(|pocket| pocket.equipped);
      draft.unit(id)?.equip(equipped)
    })?;
    self.tidy(&before)
  }

  /// Returns the forged weapons that a unit carries, by position.
  fn positions_of(&self, number: usize) -> Result<Vec<usize>, Error> {
    let carried = view::carried(self.unit(number)?.1);
    let positions = carried
      .iter()
      .filter_map(|(_, item)| view::base_of(&self.save, *item).1);
    Ok(positions.collect())
  }

  /// Removes forged weapons that nobody has any more.
  fn tidy(&mut self, positions: &[usize]) -> Result<(), Error> {
    let unused: Vec<usize> = positions
      .iter()
      .copied()
      .filter(|position| {
        self.save.forges().get(*position).is_some()
          && !self.save.is_forge_in_use(*position)
      })
      .collect();
    if unused.is_empty() {
      return Ok(());
    }
    self.edit(|draft| {
      for position in unused {
        draft.forges().remove(position)?;
      }
      Ok(())
    })
  }

  /// Changes what is in the convoy.
  fn change_convoy(&mut self, change: &Change) -> Result<(), Error> {
    match change {
      Change::Store { item, to } => {
        let item = convoy::Item::from_id(*item);
        self.edit(|draft| draft.convoy().set_uses(item, *to))
      }
      Change::ForgeStored { item, forge } => {
        let item = convoy::Item::from_id(*item);
        let stored = self.save.convoy().find(item);
        let stored = stored.ok_or(Error::Missing("weapon"))?.uses();
        let one = stored.min(full_uses(item));
        let forging = forging(item, forge);
        self.edit(|draft| {
          let mut convoy = draft.convoy();
          convoy.set_uses(item, stored - one)?;
          convoy.add_forged(item, &forging, Some(one))?;
          Ok(())
        })
      }
      Change::Reforge { position, forge } => {
        let (base, id, uses) = self.stored_forge(*position)?;
        let forging = forging(base, forge);
        let is_shared = count_of(&self.save, *position) > 1;
        self.edit(|draft| {
          if !is_shared {
            return draft.forges().change(*position, &forging);
          }
          // A unit carries one like it, which stays as it is.
          let mut convoy = draft.convoy();
          convoy.set_uses(id, 0)?;
          convoy.add_forged(base, &forging, Some(uses))?;
          Ok(())
        })
      }
      Change::StoreForged { position, to } => {
        let (_, id, _) = self.stored_forge(*position)?;
        let uses = (*to).min(MOST_USES);
        self.edit(|draft| draft.convoy().set_uses(id, uses))?;
        self.tidy(&[*position])
      }
      Change::Unforge { position } => {
        let (base, id, uses) = self.stored_forge(*position)?;
        let stored = self.save.convoy().find(base);
        let stored = stored.map_or(0, convoy::HeldItem::uses);
        self.edit(|draft| {
          let mut convoy = draft.convoy();
          convoy.set_uses(id, 0)?;
          convoy.set_uses(base, stored.saturating_add(uses))
        })?;
        self.tidy(&[*position])
      }
      _ => Ok(()),
    }
  }

  /// Returns what a forged weapon in the convoy was made from, the item that
  /// stands for it, and its uses.
  fn stored_forge(
    &self,
    position: usize,
  ) -> Result<(convoy::Item, convoy::Item, u16), Error> {
    let missing = Error::Missing("forged weapon");
    let convoy = self.save.convoy();
    let Some(weapon) = self.save.forges().get(position) else {
      return Err(missing);
    };
    let id = convoy.forged_item_id(position).map_err(save::Error::from)?;
    let stored = convoy.find_by_id(id).ok_or(missing)?;
    let base = convoy::Item::from_id(weapon.weapon_id());
    Ok((base, stored.item(), stored.uses()))
  }

  /// Changes what the player chose for Robin.
  fn set_avatar(&mut self, to: &view::Avatar) -> Result<(), Error> {
    let mut avatar = self.save.avatar()?;
    avatar.name.clone_from(&to.name);
    avatar.build = to.build;
    avatar.face = to.face;
    avatar.hair = to.hair;
    avatar.voice = to.voice;
    avatar.birthday_month = to.month;
    avatar.birthday_day = to.day;
    if let Ok(color) = avatar::Rgb::from_hex(&to.color) {
      avatar.hair_color = color;
    }
    let focus = |number: Option<usize>| view::FOCUS.get(number?).copied();
    avatar.asset = focus(to.asset).unwrap_or(avatar.asset);
    avatar.flaw = focus(to.flaw).unwrap_or(avatar.flaw);
    let robin =
      view::army(&self.save).position(|(_, unit)| unit.character().is_robin());
    let robin: Vec<usize> = robin.into_iter().collect();
    self.each(&robin, |draft, _| draft.set_avatar(&avatar))
  }

  /// Changes what every slot shares.
  fn set_shared(&mut self, to: view::Shared) -> Result<(), Error> {
    let mut shared = self.shared.clone();
    let global = shared.as_mut().ok_or(Error::Missing("shared file"))?;
    if to.cleared != global.game_cleared() {
      global.set_game_cleared(to.cleared)?;
    }
    if to.lunatic_plus != global.lunatic_plus_unlocked() {
      global.set_lunatic_plus_unlocked(to.lunatic_plus)?;
    }
    if to.japanese != global.jp_voice_enabled() {
      global.set_jp_voice_enabled(to.japanese)?;
    }
    self.shared = shared;
    Ok(())
  }
}

/// What a unit carries, in order.
struct Pockets(Vec<Pocket>);

/// One item that a unit carries.
struct Pocket {
  /// The item as it is in the save, which stands for a forged weapon if it was
  /// forged. `None` for a new item.
  old: Option<convoy::HeldItem>,
  /// The item, or what a forged weapon was made from.
  base: convoy::Item,
  /// Its place among the forged weapons, if it was forged.
  position: Option<usize>,
  /// Uses left.
  uses: u16,
  /// Whether it is equipped.
  equipped: bool,
  /// How to forge it, or nothing to leave it as it is.
  forge: Option<view::Forge>,
}

impl Pockets {
  /// Looks at what a unit carries.
  fn of(state: &State, number: usize) -> Result<Self, Error> {
    let unit = state.unit(number)?.1;
    let pockets = view::carried(unit).into_iter().map(|(slot, item)| {
      let (base, position) = view::base_of(&state.save, item);
      Pocket {
        old: Some(item),
        base,
        position,
        uses: item.uses(),
        equipped: unit.is_slot_equipped(slot),
        forge: None,
      }
    });
    Ok(Self(pockets.collect()))
  }

  /// Returns the item at a place.
  fn at(&mut self, place: usize) -> Result<&mut Pocket, Error> {
    self.0.get_mut(place).ok_or(Error::Missing("item"))
  }

  /// Refills every item that has fewer uses than a new one.
  fn refill(&mut self) {
    for pocket in &mut self.0 {
      pocket.uses = pocket.uses.max(full_uses(pocket.base));
    }
  }

  /// Adds a new item, or puts it in place of another.
  ///
  /// A weapon that takes the place of an equipped one is equipped too, if it is
  /// `usable`.
  fn give(
    &mut self,
    place: Option<usize>,
    item: convoy::Item,
    usable: bool,
  ) -> Result<(), Error> {
    let mut new = Pocket {
      old: None,
      base: item,
      position: None,
      uses: full_uses(item),
      equipped: false,
      forge: None,
    };
    if let Some(place) = place {
      let old = self.at(place)?;
      new.equipped = old.equipped && usable;
      *old = new;
    } else if self.0.len() < POCKETS {
      self.0.push(new);
    } else {
      return Err(Error::Missing("free slot"));
    }
    Ok(())
  }
}

impl Pocket {
  /// Puts the item in a slot of a unit, and forges it if asked to.
  ///
  /// `shared` lists the forged weapons that someone else has too, which can't be
  /// changed for one unit alone. `regular` is where the ids of forged weapons
  /// begin.
  fn put(
    &self,
    draft: &mut Draft<'_>,
    id: UnitId,
    slot: usize,
    shared: &[usize],
    regular: usize,
  ) -> Result<(), save::Error> {
    let mut unit = draft.unit(id)?;
    let forging = self.forge.as_ref().map(|to| forging(self.base, to));
    let is_plain = forging.as_ref().is_some_and(|to| {
      to.name == self.base.name() && [to.might, to.hit, to.crit] == [0; 3]
    });
    let kept = self.old.map(|item| item.item());
    let kept = kept.filter(|_| forging.is_none());
    if let Some(item) = kept.or(is_plain.then_some(self.base)) {
      return put_item(&mut unit, slot, item, self.uses);
    }
    let Some(forging) = forging else {
      return put_item(&mut unit, slot, self.base, self.uses);
    };
    let own = self.position.filter(|position| !shared.contains(position));
    if let Some(position) = own {
      let id = u16::try_from(regular + position).unwrap_or(u16::MAX);
      put_item(&mut unit, slot, convoy::Item::from_id(id), self.uses)?;
      return draft.forges().change(position, &forging);
    }
    put_item(&mut unit, slot, self.base, self.uses)?;
    unit.forge(slot, &forging)?;
    Ok(())
  }
}

/// Puts an item with some uses in a slot.
fn put_item(
  unit: &mut UnitDraft<'_>,
  slot: usize,
  item: convoy::Item,
  uses: u16,
) -> Result<(), save::Error> {
  let item = convoy::HeldItem::with_uses(item, uses);
  unit.set_item(slot, Some(item.map_err(convoy::Error::from)?))
}

/// Returns a stat by its number.
fn stat_kind(stat: usize) -> Result<StatKind, Error> {
  let kind = StatKind::ALL.get(stat);
  kind.copied().ok_or(Error::Missing("stat"))
}

/// Returns the highest value of a stat that counts, with Limit Breaker.
fn cap(unit: &roster::Unit, kind: StatKind) -> u8 {
  let extra = unit.equipped_skills().contains(&Some(Skill::LimitBreaker));
  let extra = if extra && kind != StatKind::Hp { 10 } else { 0 };
  unit.stat(kind).cap() + extra
}

/// Returns the uses of a new item. One that never breaks is stored with 1.
fn full_uses(item: convoy::Item) -> u16 {
  u16::from(item.full_uses().unwrap_or(1))
}

/// Turns a screen's forging into the save's, which always has a name.
fn forging(base: convoy::Item, to: &view::Forge) -> Forging {
  let name = to.name.trim();
  Forging {
    name: if name.is_empty() { base.name() } else { name }.to_string(),
    might: to.might,
    hit: to.hit,
    crit: to.crit,
  }
}

/// Counts the units that carry a forged weapon, and the convoy if it is there.
fn count_of(save: &Save, position: usize) -> usize {
  let units = Group::ALL.into_iter().flat_map(|group| save.group(group));
  let carried = units
    .flat_map(view::carried)
    .filter(|(_, item)| view::base_of(save, *item).1 == Some(position));
  let stored = save.convoy().contains_forged_weapon(position);
  carried.count() + usize::from(stored)
}
