//! The convoys of an Echoes save: slots with one item each.
//!
//! A screen shows identical items together. Their key is made of what they are.

use std::num;

use fedit_echoes::ConvoyDraft;
use fedit_echoes::Error as Refused;
use fedit_echoes::HeldItem;
use fedit_echoes::Item;

use crate::echoes::catalog::number_of;
use crate::echoes::view;
use crate::error::Error;
use crate::view::Room;
use crate::view::Store;
use crate::view::Stored;

/// Describes the convoy of one army.
pub(crate) fn store(slots: &[Option<HeldItem>]) -> Store {
  let mut items: Vec<Stored> = Vec::new();
  for held in slots.iter().flatten() {
    let key = key_of(held);
    if let Some(same) = items.iter_mut().find(|other| other.key == key) {
      same.count += 1;
      continue;
    }
    items.push(Stored {
      key,
      item: number_of(Item::ALL, held.item().known()),
      uses: 0,
      forge: view::forge_of(*held),
      named: held.name_number().is_some(),
      count: 1,
    });
  }
  Store {
    items,
    room: Some(Room {
      taken: slots.iter().flatten().count(),
      all: slots.len(),
    }),
  }
}

/// Sets how many items of one kind a convoy has.
///
/// The last ones are removed first. New ones are copies of what is there, or
/// new items if there are none left.
pub(crate) fn set_count(
  convoy: &mut ConvoyDraft<'_>,
  key: &str,
  to: usize,
) -> Result<(), Refused> {
  let slots = convoy.iter().enumerate();
  let same = slots.filter_map(|(slot, held)| {
    let held = (*held)?;
    (key_of(&held) == key).then_some((slot, held))
  });
  let same: Vec<(usize, HeldItem)> = same.collect();
  for (slot, _) in same.iter().skip(to).rev() {
    convoy.remove(*slot)?;
  }
  let one = same.first().map(|(_, held)| *held);
  if let Some(one) = one.or_else(|| parse(key)) {
    for _ in same.len()..to {
      convoy.add(one)?;
    }
  }
  Ok(())
}

/// Makes a key for an item.
fn key_of(held: &HeldItem) -> String {
  let name = held.name_number().map_or(0, num::NonZero::get);
  format!("{}:{}:{name}", held.item().0, held.forge_level())
}

/// Returns the item that a key is for, if it is one without a name.
fn parse(key: &str) -> Option<HeldItem> {
  let level = key.split(':').nth(1)?.parse().ok()?;
  let mut items = Item::ALL.iter();
  items.find_map(|item| {
    let held = HeldItem::forged(*item, level).ok()?;
    (key_of(&held) == key).then_some(held)
  })
}

/// Returns the first slot of a convoy with an item of one kind.
pub(crate) fn find(
  convoy: &[Option<HeldItem>],
  key: &str,
) -> Result<usize, Error> {
  let mut slots = convoy.iter();
  let slot = slots.position(|held| held.is_some_and(|of| key_of(&of) == key));
  slot.ok_or(Error::Missing("item"))
}

/// Returns the item that a number stands for.
pub(crate) fn item(number: u16) -> Result<Item, Error> {
  let item = Item::ALL.get(usize::from(number)).copied();
  item.ok_or(Error::Missing("item"))
}
