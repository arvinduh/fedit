//! How a screen shows an Awakening save.
//!
//! Units are numbered in the order that the save lists them.

use fedit_awakening::Character;
use fedit_awakening::Difficulty;
use fedit_awakening::GlobalSave;
use fedit_awakening::Group;
use fedit_awakening::Mode;
use fedit_awakening::ParalogueNeed;
use fedit_awakening::ParalogueState;
use fedit_awakening::Save;
use fedit_awakening::Skill;
use fedit_awakening::SupportRank;
use fedit_awakening::UnitId;
use fedit_awakening::avatar;
use fedit_awakening::check;
use fedit_awakening::convoy;
use fedit_awakening::roster;

use crate::awakening::catalog;
use crate::error::typeset;
use crate::view::Avatar;
use crate::view::Away;
use crate::view::Bond;
use crate::view::Campaign;
use crate::view::Forge;
use crate::view::Forged;
use crate::view::Item;
use crate::view::Money;
use crate::view::Movement;
use crate::view::Paralogue;
use crate::view::Parent;
use crate::view::Problem;
use crate::view::Purse;
use crate::view::Shared;
use crate::view::Store;
use crate::view::Stored;
use crate::view::Unit;
use crate::view::World;
use crate::view::rank_of;
use crate::view::stay_married;

/// Chapter in which Chrom marries, after which his marriage can't change.
const CHROM_MARRIES: u8 = 11;

/// Order of the stats that an asset or flaw can be, by number.
pub(crate) const FOCUS: [avatar::StatFocus; 8] = [
  avatar::StatFocus::Hp,
  avatar::StatFocus::Strength,
  avatar::StatFocus::Magic,
  avatar::StatFocus::Skill,
  avatar::StatFocus::Speed,
  avatar::StatFocus::Luck,
  avatar::StatFocus::Defense,
  avatar::StatFocus::Resistance,
];

/// Describes a save, and the file that all slots share.
pub(crate) fn world(save: &Save, shared: Option<&GlobalSave>) -> World {
  let fallen = save.group(Group::Fallen).iter().map(name_of);
  World {
    units: army(save)
      .map(|(id, unit)| describe(save, id, unit))
      .collect(),
    away: Away::list([Away {
      why: "Fallen",
      names: fallen.collect(),
    }]),
    bonds: bonds(save),
    stores: vec![store(save)],
    forged: forged(save),
    campaign: campaign(save),
    avatar: avatar(save),
    shared: shared.map(shared_of),
    problems: problems(save).iter().map(Problem::new).collect(),
  }
}

/// Describes one of the player's units.
pub(crate) fn describe(save: &Save, id: UnitId, unit: &roster::Unit) -> Unit {
  let stats: Vec<&roster::Stat> = unit.stats().collect();
  let extra = if unit.equipped_skills().contains(&Some(Skill::LimitBreaker)) {
    10
  } else {
    0
  };
  let caps = stats.iter().enumerate();
  let caps =
    caps.map(|(idx, stat)| stat.cap() + if idx == 0 { 0 } else { extra });
  let carried = carried(unit);
  let equipped = unit.equipped_skills().into_iter().flatten();
  let learned = unit.learned_skills().iter().copied();
  let mut learned: Vec<u16> = learned.map(Skill::id).collect();
  learned.sort_unstable();
  let ranks = unit.weapon_exp().map(|exp| rank_of(exp, &catalog::RANKS));
  Unit {
    character: unit.character().slug().to_string(),
    name: name_of(unit),
    female: unit.gender() == roster::Gender::Female,
    army: None,
    class: catalog::class_id(unit.class()),
    classes: classes(unit),
    knows_classes: unit.character().base_classes().is_some(),
    level: unit.level(),
    max_level: max_level(unit.class()),
    exp: unit.exp(),
    max_exp: 99,
    stats: stats.iter().map(|stat| stat.total().into()).collect(),
    lows: stats.iter().map(|stat| stat.base().into()).collect(),
    caps: caps.map(i16::from).collect(),
    statues: Vec::new(),
    hp: None,
    movement: Some(Movement {
      tiles: Some(unit.movement()),
      boots: unit.boots(),
    }),
    battles: unit.battles(),
    victories: unit.victories(),
    falls: None,
    ranks: ranks.to_vec(),
    items: carried.iter().map(|(_, held)| item(save, *held)).collect(),
    equipped: carried
      .iter()
      .position(|(slot, _)| unit.is_slot_equipped(*slot)),
    skills: equipped.map(Skill::id).collect(),
    learned,
    lessons: Vec::new(),
    parents: parents(save, unit),
    hair: unit.avatar().map(|avatar| avatar.hair_color.to_hex()),
    note: None,
    locked: id.group == Group::Deployed && save.is_bookmark(),
  }
}

/// Describes what the convoy has, apart from forged weapons.
fn store(save: &Save) -> Store {
  let regular = save.convoy().regular_count();
  let stored = |item: &convoy::HeldItem| Stored {
    key: item.id().to_string(),
    item: item.id(),
    uses: 0,
    forge: None,
    named: false,
    count: item.uses(),
  };
  let items = save.convoy().iter();
  let items = items.filter(|item| usize::from(item.id()) < regular);
  Store {
    items: items.map(stored).collect(),
    room: None,
  }
}

/// Describes an item, looking up how it was forged.
fn item(save: &Save, item: convoy::HeldItem) -> Item {
  let (base, position) = base_of(save, item);
  let weapon = position.and_then(|position| save.forges().get(position));
  Item {
    item: base.id(),
    uses: item.uses(),
    forge: weapon.map(forge),
  }
}

/// Describes how a weapon was forged.
fn forge(weapon: &convoy::ForgedWeapon) -> Forge {
  let base = convoy::Item::from_id(weapon.weapon_id());
  let is_renamed = weapon.name() != base.name();
  Forge {
    name: if is_renamed { weapon.name() } else { "" }.to_string(),
    might: weapon.might(),
    hit: weapon.hit(),
    crit: weapon.crit(),
    level: 0,
  }
}

/// Describes the playthrough.
fn campaign(save: &Save) -> Campaign {
  let (preview, battle) = (save.preview(), save.is_bookmark());
  let is_plus = save.difficulty() == Difficulty::LunaticPlus;
  Campaign {
    chapter: preview.chapter_label(),
    title: preview.chapter_title(),
    route: None,
    purses: vec![
      Purse {
        money: Money::Gold,
        name: "Gold",
        amount: save.gold(),
        most: fedit_awakening::campaign::MAX_GOLD,
      },
      Purse {
        money: Money::Renown,
        name: "Renown",
        amount: save.renown(),
        most: fedit_awakening::campaign::MAX_RENOWN,
      },
    ],
    seconds: save.play_time().as_secs(),
    difficulty: save.difficulty() as u8,
    difficulty_name: match save.difficulty() {
      Difficulty::Normal => "Normal",
      Difficulty::Hard => "Hard",
      Difficulty::Lunatic => "Lunatic",
      Difficulty::LunaticPlus => "Lunatic+",
    },
    difficulty_held: is_plus.then_some("fedit can’t change Lunatic+ yet."),
    mode: Some(u8::from(save.mode() == Mode::Casual)),
    mode_held: if battle {
      Some("The mode can’t change during a battle.")
    } else if save.group(Group::Fallen).is_empty() {
      None
    } else {
      Some("The mode can’t change while units have fallen.")
    },
    paralogues_held: battle
      .then_some("Paralogues can’t change during a battle."),
    paralogues: (1..)
      .zip(catalog::PARALOGUES)
      .map(|(number, title)| paralogue(save, number, title))
      .collect(),
    facts: Vec::new(),
    cleared: Vec::new(),
  }
}

/// Describes a paralogue, and why it can't be opened.
fn paralogue(save: &Save, number: u8, title: &'static str) -> Paralogue {
  let state = save.paralogue(number);
  let open = matches!(state, Ok(ParalogueState::Unlocked));
  let done = matches!(state, Ok(ParalogueState::Completed));
  let held = match save.paralogue_need(number) {
    ParalogueNeed::Missing(reason) if !open && !done => Some(typeset(&reason)),
    _ => None,
  };
  Paralogue {
    number,
    title,
    child: save.paralogue_child(number).map(Character::name),
    open,
    done,
    held,
  }
}

/// Describes Robin.
fn avatar(save: &Save) -> Option<Avatar> {
  let avatar = save.avatar().ok()?;
  let number = |stat| FOCUS.iter().position(|focus| *focus == stat);
  Some(Avatar {
    unit: robin(save)?,
    build: avatar.build,
    face: avatar.face,
    hair: avatar.hair,
    color: avatar.hair_color.to_hex(),
    decoration: None,
    voice: avatar.voice,
    month: avatar.birthday_month,
    day: avatar.birthday_day,
    asset: number(avatar.asset),
    flaw: number(avatar.flaw),
    name: avatar.name,
  })
}

/// Returns the number of the unit that is Robin.
pub(crate) fn robin(save: &Save) -> Option<usize> {
  army(save).position(|(_, unit)| unit.character().is_robin())
}

/// Describes the file that all slots share.
fn shared_of(global: &GlobalSave) -> Shared {
  Shared {
    cleared: global.game_cleared(),
    lunatic_plus: global.lunatic_plus_unlocked(),
    japanese: global.jp_voice_enabled(),
  }
}

/// Lists the units that a screen shows, in the order that numbers them.
pub(crate) fn army(
  save: &Save,
) -> impl Iterator<Item = (UnitId, &roster::Unit)> {
  save.units().filter(|(id, _)| id.group.is_army())
}

/// Returns what the player calls a unit, which for Robin is the name they chose.
fn name_of(unit: &roster::Unit) -> String {
  let chosen = unit.avatar().map(|avatar| avatar.name);
  let chosen = chosen.filter(|name| !name.trim().is_empty());
  chosen.unwrap_or_else(|| unit.name())
}

/// Returns the highest level in a class.
pub(crate) fn max_level(class: roster::Class) -> u8 {
  class.max_level().unwrap_or(30)
}

/// Lists the classes a unit can have through normal play, by number.
fn classes(unit: &roster::Unit) -> Vec<u16> {
  let mut classes = Vec::new();
  if let Some(bases) = unit.character().base_classes() {
    for base in bases {
      for class in [&[base], base.promotions()].concat() {
        if !classes.contains(&class) {
          classes.push(class);
        }
      }
    }
  } else {
    classes = catalog::classes();
    classes.retain(|class| {
      catalog::can_have(*class, unit.gender())
        && class.is_usual_for(unit.character())
    });
  }
  classes.into_iter().map(catalog::class_id).collect()
}

/// Lists the items a unit carries, with the slot of each.
pub(crate) fn carried(unit: &roster::Unit) -> Vec<(usize, convoy::HeldItem)> {
  let slots = unit.inventory().iter().enumerate();
  slots
    .filter_map(|(slot, item)| Some((slot, (*item)?)))
    .collect()
}

/// Returns what an item was made from, and its place among the forged weapons
/// if it was forged.
pub(crate) fn base_of(
  save: &Save,
  item: convoy::HeldItem,
) -> (convoy::Item, Option<usize>) {
  let position = usize::from(item.id())
    .checked_sub(save.convoy().regular_count())
    .filter(|position| save.forges().get(*position).is_some());
  (save.base_of(item), position)
}

/// Lists the problems to show, in the order that fixes refer to.
///
/// Each stat already shows whether it is above its cap.
pub(crate) fn problems(save: &Save) -> Vec<check::Problem> {
  let mut problems = save.problems();
  problems.retain(|problem| problem.rule != check::Rule::StatCap);
  problems
}

/// Names the parents recorded with a child.
fn parents(save: &Save, unit: &roster::Unit) -> Vec<Parent> {
  let recorded = unit.parents().map(roster::Parents::characters);
  let recorded = recorded.into_iter().flatten().zip([false, true]);
  recorded
    .map(|(character, mother)| {
      let found = army(save)
        .enumerate()
        .find(|(_, (_, unit))| unit.character() == character);
      Parent {
        name: found.map_or_else(
          || character.name().to_string(),
          |(_, (_, unit))| name_of(unit),
        ),
        mother,
        unit: found.map(|(number, _)| number),
      }
    })
    .collect()
}

/// Lists the forged weapons that the player has.
fn forged(save: &Save) -> Vec<Forged> {
  let describe = |weapon: &convoy::ForgedWeapon| {
    let position = weapon.position();
    let holds = |unit: &roster::Unit| {
      let mut items = unit.inventory().iter().flatten();
      items.any(|item| base_of(save, *item).1 == Some(position))
    };
    let carriers: Vec<usize> = army(save)
      .enumerate()
      .filter(|(_, (_, unit))| holds(unit))
      .map(|(number, _)| number)
      .collect();
    let id = save.convoy().forged_item_id(position).ok()?;
    let stored = save.convoy().find_by_id(id);
    let uses = stored.map_or(0, convoy::HeldItem::uses);
    (uses > 0 || !carriers.is_empty()).then(|| Forged {
      position,
      item: weapon.weapon_id(),
      forge: forge(weapon),
      uses,
      carriers,
    })
  };
  save.forges().iter().filter_map(describe).collect()
}

/// Lists the pairs of units that can support each other.
fn bonds(save: &Save) -> Vec<Bond> {
  let units: Vec<&roster::Unit> = army(save).map(|(_, unit)| unit).collect();
  let everyone = save.units().map(|(_, unit)| unit);
  let children: Vec<Child> = everyone.filter_map(Child::new).collect();
  let mut bonds = Vec::new();
  for (a, one) in units.iter().enumerate() {
    for (b, other) in units.iter().enumerate().skip(a + 1) {
      if one.character().is_unique()
        && other.character().is_unique()
        && !are_family(one, other)
      {
        bonds.extend(bond(save, &children, (a, one), (b, other)));
      }
    }
  }
  bonds
}

/// A child who has joined.
struct Child {
  /// The child's name.
  name: String,
  /// The father and mother.
  parents: [Character; 2],
}

impl Child {
  /// Looks up the parents of a unit, if it is a child.
  fn new(unit: &roster::Unit) -> Option<Self> {
    Some(Self {
      name: name_of(unit),
      parents: unit.parents()?.characters(),
    })
  }
}

/// Returns whether two units are parent and child, or share a parent.
fn are_family(a: &roster::Unit, b: &roster::Unit) -> bool {
  let is_child_of = |child: &roster::Unit, parent: &roster::Unit| {
    let parents = child.parents().map(roster::Parents::characters);
    parents.is_some_and(|parents| parents.contains(&parent.character()))
  };
  let are_siblings = a
    .parents()
    .zip(b.parents())
    .is_some_and(|(a, b)| a.are_shared_with(b));
  is_child_of(a, b) || is_child_of(b, a) || are_siblings
}

/// Describes the support between two units, or `None` if they can't have one.
fn bond(
  save: &Save,
  children: &[Child],
  (a, one): (usize, &roster::Unit),
  (b, other): (usize, &roster::Unit),
) -> Option<Bond> {
  let pair = [one.character(), other.character()];
  let top = pair[0].highest_support_with(pair[1]);
  let rank = save.support(pair[0], pair[1]).ok()?;
  if top == SupportRank::None {
    return None;
  }
  // The parents of a child who has joined stay married.
  let child = children
    .iter()
    .find(|child| child.parents.iter().all(|parent| pair.contains(parent)))
    .map(|child| child.name.clone());
  let joined = children
    .iter()
    .find(|child| child.parents.iter().any(|parent| pair.contains(parent)));
  let chroms = (pair.contains(&Character::Chrom)
    && save.is_chapter_done(CHROM_MARRIES))
  .then(|| "Chrom’s marriage can’t change after chapter 11.".to_string());
  let is_on_map = [one, other]
    .iter()
    .any(|unit| is_locked(save, unit.character()));
  let is_married = rank == SupportRank::S;
  let held = if let Some(child) = &child {
    Some(stay_married(child))
  } else if chroms.is_some() && is_married {
    chroms.clone()
  } else if is_on_map {
    Some("Units on the battle map can’t be changed.".to_string())
  } else {
    None
  };
  let limited = joined.map(|child| stay_married(&child.name)).or(chroms);
  let limited = limited.filter(|_| top == SupportRank::S && !is_married);
  let limit = if limited.is_some() {
    SupportRank::A
  } else {
    top
  };
  Some(Bond {
    a,
    b,
    rank: rank as u8,
    top: top as u8,
    limit: limit as u8,
    limited,
    plus: None,
    child,
    held,
  })
}

/// Returns whether a character is on the battle map.
fn is_locked(save: &Save, character: Character) -> bool {
  save.is_bookmark()
    && army(save).any(|(id, unit)| {
      id.group == Group::Deployed && unit.character() == character
    })
}
