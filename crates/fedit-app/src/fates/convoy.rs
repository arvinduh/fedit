//! The convoy of a Fates save: entries of identical items.
//!
//! An entry moves up when one before it is removed, so a screen can't refer to
//! it by its place. It gets a key instead, made of what it holds.

use fedit_fates::ConvoyDraft;
use fedit_fates::Draft;
use fedit_fates::Error as Refused;
use fedit_fates::HeldItem;
use fedit_fates::Item;
use fedit_fates::Save;
use fedit_fates::convoy;
use fedit_fates::item::ItemId;

use crate::error::Error;
use crate::fates::view;
use crate::view::Room;
use crate::view::Store;
use crate::view::Stored;

/// Describes the convoy.
pub(crate) fn store(save: &Save) -> Store {
  let entries = save.convoy();
  let stored = |(key, entry): (String, &convoy::ConvoyItem)| {
    let (uses, forge) = view::state_of(save, entry.held());
    Stored {
      key,
      item: entry.item().0,
      uses,
      named: forge.as_ref().is_some_and(|forge| !forge.name.is_empty()),
      forge,
      count: entry.quantity().into(),
    }
  };
  let taken = entries.iter().map(|entry| usize::from(entry.quantity()));
  Store {
    items: keys(entries).into_iter().zip(entries).map(stored).collect(),
    room: usize::try_from(convoy::MAX_ITEMS).ok().map(|all| Room {
      taken: taken.sum(),
      all,
    }),
  }
}

/// Sets how many items an entry has.
///
/// One that was used up comes back, unless its items had a name.
pub(crate) fn set_count(
  draft: &mut Draft<'_>,
  key: &str,
  to: u8,
) -> Result<(), Refused> {
  let mut convoy = draft.convoy();
  if let Some(entry) = place_of(&convoy, key) {
    return convoy.set_quantity(entry, to);
  }
  let Some(item) = parse(key) else {
    return Ok(());
  };
  let entry = convoy.add(item)?;
  convoy.set_quantity(entry, to)
}

/// Sets how many uses each item of an entry has left, up to those of a new one.
pub(crate) fn set_uses(
  draft: &mut Draft<'_>,
  key: &str,
  to: u8,
) -> Result<(), Refused> {
  let mut convoy = draft.convoy();
  let Some(entry) = place_of(&convoy, key) else {
    return Ok(());
  };
  let full = convoy[entry].held().full_uses().unwrap_or(to);
  convoy.set_uses(entry, to.clamp(1, full.max(1)))?;
  // The game keeps items that are the same together, as far as they fit.
  let stack = convoy[entry];
  let mut others = convoy.iter().enumerate();
  let other = others.find_map(|(place, other)| {
    let is_same = place != entry && other.held() == stack.held();
    let all = other.quantity().checked_add(stack.quantity())?;
    (is_same && all <= convoy::MAX_QUANTITY).then_some((place, all))
  });
  let Some((place, all)) = other else {
    return Ok(());
  };
  convoy.set_quantity(place, all)?;
  convoy.set_quantity(entry, 0)
}

/// Forges one weapon of an entry, and names it.
///
/// Those that already share a name stay together.
pub(crate) fn forge(
  draft: &mut Draft<'_>,
  key: &str,
  level: u8,
  name: Option<&str>,
) -> Result<(), Refused> {
  let Some(entry) = place_of(&draft.convoy(), key) else {
    return Ok(());
  };
  let stack = draft.convoy()[entry];
  let old = name_of(draft, stack.held());
  let mut convoy = draft.convoy();
  let rest = stack.quantity().saturating_sub(1);
  let plain = stack.item().known().filter(|_| old.is_none());
  let Some(item) = plain else {
    convoy.forge(entry, level)?;
    if old.as_deref() == name {
      return Ok(());
    }
    return convoy.set_weapon_name(entry, name);
  };
  if name.is_some() {
    // The others leave first, or they would get the name too.
    convoy.set_quantity(entry, 1)?;
    convoy.forge(entry, level)?;
    convoy.set_weapon_name(entry, name)?;
    if rest > 0 {
      let others = convoy.add(stack.held())?;
      let all = convoy[others].quantity().saturating_add(rest - 1);
      convoy.set_quantity(others, all)?;
    }
    return Ok(());
  }
  let forged = HeldItem::forged(item, level)?;
  if rest == 0 && convoy.iter().all(|other| other.held() != forged) {
    return convoy.forge(entry, level);
  }
  convoy.set_quantity(entry, rest)?;
  convoy.add(forged).map(drop)
}

/// Returns the name that a weapon was given.
pub(crate) fn name_of(save: &Save, held: HeldItem) -> Option<String> {
  save.weapon_name(held.name_id()?)
}

/// Returns the place of the entry that a key is for.
fn place_of(convoy: &ConvoyDraft<'_>, key: &str) -> Option<usize> {
  keys(convoy).iter().position(|other| other == key)
}

/// Returns the item that a key is for, if one like it can be made.
fn parse(key: &str) -> Option<HeldItem> {
  let mut parts = key.split([':', '#']);
  let item = ItemId(parts.next()?.parse().ok()?).known()?;
  let state: u8 = parts.next()?.parse().ok()?;
  if parts.next()? != "0" {
    return None;
  }
  let forged = HeldItem::forged(item, state).ok();
  let new = HeldItem::new(item);
  forged.or_else(|| (new.forge_or_uses() == state).then_some(new))
}

/// Makes a key for each entry. Some saves have two for the same item, which are
/// counted.
fn keys(entries: &[convoy::ConvoyItem]) -> Vec<String> {
  let mut keys = Vec::with_capacity(entries.len());
  for (place, entry) in entries.iter().enumerate() {
    let same = |other: &&convoy::ConvoyItem| other.held() == entry.held();
    let earlier = entries[..place].iter().filter(same).count();
    let name = entry.name_id().map_or(0, |id| id.0);
    let state = entry.forge_or_uses();
    keys.push(format!("{}:{state}:{name}#{earlier}", entry.item().0));
  }
  keys
}

/// Returns the item that a number stands for, if it can be given out by name.
pub(crate) fn item(number: u16) -> Result<Item, Error> {
  ItemId(number).known().ok_or(Error::Missing("item"))
}
