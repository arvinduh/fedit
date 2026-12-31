//! The rules for items, in units' hands and in the convoys.

use std::collections;

use super::Problem;
use super::Rule;
use crate::army::Army;
use crate::edit::ConvoyEdit;
use crate::edit::Edit;
use crate::edit::UnitEdit;
use crate::held::HeldItem;
use crate::item::Item;
use crate::item::Restriction;
use crate::roster::UnitId;
use crate::save::Save;
use crate::unit::Unit;

/// Checks what a unit holds.
pub(super) fn held(
  save: &Save,
  unit: &Unit,
  id: UnitId,
  name: &str,
) -> Vec<Problem> {
  let mut problems = Vec::new();
  let slots = unit.inventory().iter().enumerate();
  for (slot, held) in slots.filter_map(|(slot, held)| Some((slot, (*held)?))) {
    problems.extend(forge_level(held).map(|(detail, level)| {
      let edit = Edit::Unit(id, UnitEdit::Forge { slot, level });
      let problem = Problem::block(Rule::ForgeLimit, name, detail);
      problem
        .with_items(1)
        .with_fix(format!("make it +{level}"), edit)
    }));
    let item = held.item();
    let is_same = |before: &&Unit| {
      let before = before.item(slot);
      before.is_some_and(|before| before.item() == item)
    };
    let before = save.opened().unit(id).filter(is_same);
    // An item that it already held can still stop fitting, if the class changed.
    // There is no fix, because it would undo what was asked for.
    if before.is_none_or(|before| misfit(before, held).is_none()) {
      problems.extend(misfit(unit, held).map(|why| {
        let detail = format!("it can't use {item}, because {why}");
        Problem::block(Rule::EquippedItem, name, detail)
      }));
    }
    if before.is_some() {
      continue;
    }
    problems.extend(item.known().and_then(Item::unnamed_art).map(|art| {
      let detail = format!(
        "{item} also teaches {art}, which fedit can't add to what it learns"
      );
      Problem::warn(Rule::ItemArts, name, detail)
    }));
  }
  problems
}

/// Returns why a unit can't use an item, or `None` if it can.
fn misfit(unit: &Unit, held: HeldItem) -> Option<String> {
  let Some(item) = held.item().known() else {
    return Some("fedit doesn't know what it is".to_string());
  };
  if let Some(owner) = item.owner()
    && unit.character().known() != Some(owner)
  {
    return Some(format!("only {owner} can"));
  }
  let kind = item.weapon_kind()?;
  let class = unit.class();
  let can_use = class.known().is_some_and(|class| class.can_use(kind));
  (!can_use).then(|| format!("{class} isn't a class for that weapon"))
}

/// Checks what is in the convoys.
pub(super) fn stored(save: &Save) -> Vec<Problem> {
  let check = |army: Army| {
    let slots = save.convoy(army).iter().enumerate();
    slots.filter_map(move |(slot, held)| {
      let (detail, level) = forge_level((*held)?)?;
      let edit = Edit::Convoy(army, ConvoyEdit::Forge { slot, level });
      let place = format!("slot {slot} of {army}'s convoy");
      let problem = Problem::block(Rule::ForgeLimit, place, detail);
      Some(
        problem
          .with_items(1)
          .with_fix(format!("make it +{level}"), edit),
      )
    })
  };
  Army::ALL.into_iter().flat_map(check).collect()
}

/// Checks how far one item is forged.
///
/// Returns what is wrong, and the closest level it can have.
fn forge_level(held: HeldItem) -> Option<(String, u8)> {
  let limit = held.item().known()?.forge_limit().unwrap_or(0);
  let (item, level) = (held.item(), held.forge_level());
  if level <= limit {
    return None;
  }
  let detail = if limit == 0 {
    format!("{item} +{level} can't exist, because it can't be forged")
  } else {
    format!("{item} +{level} is forged past the limit of +{limit}")
  };
  Some((detail, limit))
}

/// Checks that edits only add or remove items they can.
pub(super) fn counts(save: &Save) -> Vec<Problem> {
  let count = |save: &Save| {
    let mut counts = collections::BTreeMap::new();
    for held in save.items() {
      let name = held.name_number();
      *counts.entry((held.item(), name)).or_insert(0_u32) += 1;
    }
    counts
  };
  let (before, after) = (count(save.opened()), count(save));
  let items: collections::BTreeSet<_> =
    before.keys().chain(after.keys()).collect();
  let problems = items.into_iter().filter_map(|kind| {
    let [before, after] =
      [&before, &after].map(|of| of.get(kind).copied().unwrap_or(0));
    let (item, name) = kind;
    let (rule, why) = match item.known().map(Item::restriction) {
      Some(Some(why)) => {
        let rule = match why {
          Restriction::Story => Rule::StoryItem,
          Restriction::Extra => Rule::RestrictedItem,
        };
        (rule, why.to_string())
      }
      None => (Rule::KnownId, "fedit doesn't know it".to_string()),
      // The names are in a block of their own, and each is for one item. So an
      // item from another save could get any of them.
      Some(None) if name.is_some() => {
        let why = "its custom name belongs to one that already exists";
        (Rule::NamedItem, why.to_string())
      }
      Some(None) => return None,
    };
    let what = if after > before {
      "given out"
    } else if after < before && rule == Rule::StoryItem {
      "taken away"
    } else {
      return None;
    };
    let detail = format!("it can't be {what}, because {why}");
    Some(Problem::block(rule, item.to_string(), detail))
  });
  problems.collect()
}
