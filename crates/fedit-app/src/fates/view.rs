//! How a screen shows a Fates save.
//!
//! Units are numbered in the order that the save lists them.

use fedit_core::assets;
use fedit_fates::Character;
use fedit_fates::Class;
use fedit_fates::Difficulty;
use fedit_fates::Gender;
use fedit_fates::Group;
use fedit_fates::HeldItem;
use fedit_fates::Mode;
use fedit_fates::ParalogueNeed;
use fedit_fates::ParalogueState;
use fedit_fates::Problem;
use fedit_fates::Route;
use fedit_fates::Rule;
use fedit_fates::Save;
use fedit_fates::StatKind;
use fedit_fates::SupportRank;
use fedit_fates::Unit;
use fedit_fates::UnitId;
use fedit_fates::campaign;
use fedit_fates::stat::Stats;

use crate::error::typeset;
use crate::fates::catalog;
use crate::fates::convoy;
use crate::view;
use crate::view::rank_of;
use crate::view::stay_married;

/// Level that units of any class can reach.
const SAFE_LEVEL: u8 = 20;

/// Describes a save.
pub(crate) fn world(save: &Save) -> view::World {
  let away = |group| save.group(group).iter().map(Unit::name).collect();
  view::World {
    units: army(save).map(|(_, unit)| describe(save, unit)).collect(),
    away: view::Away::list([
      view::Away {
        why: "Fallen",
        names: away(Group::Fallen),
      },
      view::Away {
        why: "Killed in the story",
        names: away(Group::KilledByStory),
      },
      view::Away {
        why: "Away for now",
        names: away(Group::Absent),
      },
    ]),
    bonds: bonds(save),
    stores: vec![convoy::store(save)],
    forged: Vec::new(),
    campaign: campaign(save),
    avatar: avatar(save),
    shared: None,
    problems: problems(save).iter().map(view::Problem::new).collect(),
  }
}

/// Lists what is wrong with a save, without what fedit can't check.
///
/// That is whether points are above the cap and whether a rank is high enough
/// for a weapon. A screen says so where they change.
pub(crate) fn problems(save: &Save) -> Vec<Problem> {
  let mut problems = save.problems();
  problems.retain(|problem| match problem.rule {
    Rule::StatCap => false,
    Rule::EquippedItem => problem.is_blocking() || problem.existing,
    _ => true,
  });
  problems
}

/// Describes the player's own Corrin.
fn avatar(save: &Save) -> Option<view::Avatar> {
  let of = save.avatar().ok()?;
  let own = save.avatar_id()?;
  let unit = army(save).position(|(id, _)| id == own)?;
  let is_woman = save.unit(own)?.gender() == Some(Gender::Female);
  let number = |stat: Option<StatKind>| {
    StatKind::ALL.iter().position(|of| Some(*of) == stat)
  };
  Some(view::Avatar {
    unit,
    build: of.build,
    face: of.face,
    hair: of.hair,
    color: of.hair_color.to_hex(),
    decoration: is_woman.then_some(of.decoration),
    voice: of.voice,
    month: of.birthday_month,
    day: of.birthday_day,
    asset: number(of.boon),
    flaw: number(of.bane),
    name: of.name,
  })
}

/// Describes one of the player's units.
pub(crate) fn describe(save: &Save, unit: &Unit) -> view::Unit {
  let character = unit.character();
  let gender = unit.gender();
  let class = unit.class().known();
  let level_limit = unit.level_limit();
  let stats = list(unit.gained_stats());
  let exp = unit.weapon_exp();
  let ranks = catalog::RANKED.iter();
  let ranks = ranks.map(|(_, kind)| rank_of(exp.get(*kind), &catalog::RANKS));
  let carried: Vec<HeldItem> = unit.inventory().into_iter().flatten().collect();
  let equipped = unit.equipped_skills().into_iter().flatten();
  let classes = Class::ALL.iter().filter(|class| {
    unit.is_usual_class(**class)
      && gender.is_some_and(|gender| catalog::is_for(**class, gender))
  });
  view::Unit {
    character: character.known().map_or_else(String::new, slug_of),
    name: unit.name(),
    female: gender == Some(Gender::Female),
    army: None,
    class: unit.class().0.into(),
    classes: classes.map(|class| class.id().0.into()).collect(),
    knows_classes: false,
    level: unit.level(),
    max_level: class.and(level_limit).unwrap_or(SAFE_LEVEL),
    exp: unit.exp(),
    max_exp: if level_limit == Some(unit.level()) {
      0
    } else {
      99
    },
    lows: stats.map(|points| points.min(0)).to_vec(),
    stats: stats.to_vec(),
    caps: Vec::new(),
    statues: list(unit.statue_stats()).to_vec(),
    hp: Some(unit.current_hp()),
    movement: Some(view::Movement {
      tiles: None,
      boots: unit.boots(),
    }),
    battles: unit.battles(),
    victories: unit.victories(),
    falls: None,
    ranks: ranks.collect(),
    equipped: carried.iter().position(HeldItem::is_equipped),
    items: carried.into_iter().map(|held| item(save, held)).collect(),
    skills: equipped.map(|skill| skill.0).collect(),
    learned: unit.learned_skills().map(|skill| skill.0).collect(),
    lessons: Vec::new(),
    parents: parents(save, unit),
    hair: unit
      .avatar()
      .map(|avatar| avatar.choices().hair_color.to_hex()),
    note: unit.is_einherjar().then_some("Einherjar"),
    locked: false,
  }
}

/// Describes an item that a unit carries.
fn item(save: &Save, held: HeldItem) -> view::Item {
  let (uses, forge) = state_of(save, held);
  view::Item {
    item: held.item().0,
    uses,
    forge,
  }
}

/// Returns the uses an item has left, or how a weapon was forged.
///
/// One number holds either, depending on what the item is.
pub(crate) fn state_of(
  save: &Save,
  held: HeldItem,
) -> (u16, Option<view::Forge>) {
  let number = held.forge_or_uses();
  let name = convoy::name_of(save, held);
  let level = if held.forge_limit().is_some() {
    number
  } else {
    0
  };
  let uses = if held.forge_limit().is_some() {
    0
  } else {
    number.into()
  };
  let is_forged = level > 0 || name.is_some();
  let forge = is_forged.then(|| view::Forge {
    name: name.unwrap_or_default(),
    level,
    ..view::Forge::default()
  });
  (uses, forge)
}

/// Describes the playthrough.
fn campaign(save: &Save) -> view::Campaign {
  let preview = save.preview();
  let cleared = save.cleared_chapters().iter();
  view::Campaign {
    chapter: preview.chapter_label(),
    title: preview.chapter_title(),
    route: Some(match save.route() {
      Route::Birthright => "Birthright",
      Route::Conquest => "Conquest",
      Route::Revelation => "Revelation",
    }),
    purses: vec![view::Purse {
      money: view::Money::Gold,
      name: "Gold",
      amount: save.gold(),
      most: campaign::MAX_GOLD,
    }],
    seconds: save.play_time().as_secs(),
    difficulty: place_of(&Difficulty::ALL, &save.difficulty()),
    difficulty_name: match save.difficulty() {
      Difficulty::Normal => "Normal",
      Difficulty::Hard => "Hard",
      Difficulty::Lunatic => "Lunatic",
    },
    difficulty_held: None,
    mode: Some(place_of(&Mode::ALL, &save.mode())),
    mode_held: (!save.group(Group::Fallen).is_empty())
      .then_some("The mode can’t change while units have fallen."),
    paralogues_held: None,
    paralogues: save
      .paralogues()
      .map(|(number, state)| paralogue(save, number, state))
      .collect(),
    facts: Vec::new(),
    cleared: cleared
      .map(|cleared| view::Fact {
        name: cleared.chapter().to_string(),
        value: match cleared.turns() {
          1 => "1 turn".to_string(),
          turns => format!("{turns} turns"),
        },
      })
      .collect(),
  }
}

/// Describes a paralogue, and why it can't be opened.
fn paralogue(
  save: &Save,
  number: u8,
  state: ParalogueState,
) -> view::Paralogue {
  let held = match save.paralogue_need(number) {
    ParalogueNeed::Missing(reason) if state == ParalogueState::Locked => {
      Some(typeset(&reason))
    }
    _ => None,
  };
  let title = catalog::PARALOGUES.get(usize::from(number).wrapping_sub(1));
  view::Paralogue {
    number,
    title: title.copied().unwrap_or_default(),
    child: save.paralogue_child(number).map(Character::name),
    open: state == ParalogueState::Unlocked,
    done: state == ParalogueState::Completed,
    held,
  }
}

/// Returns the place of a value in a list of all there are.
fn place_of<T: PartialEq>(all: &[T], value: &T) -> u8 {
  let place = all.iter().position(|other| other == value);
  place.and_then(|place| place.try_into().ok()).unwrap_or(0)
}

/// Lists the units that a screen shows, in the order that numbers them.
pub(crate) fn army(save: &Save) -> impl Iterator<Item = (UnitId, &Unit)> {
  save.units().filter(|(id, _)| id.group.is_with_army())
}

/// Names the picture files of a character. Those of both genders share a name.
fn slug_of(character: Character) -> String {
  match character {
    Character::CorrinMale => "corrin_m".to_string(),
    Character::CorrinFemale => "corrin_f".to_string(),
    Character::KanaMale => "kana_m".to_string(),
    Character::KanaFemale => "kana_f".to_string(),
    _ => assets::slugify(character.name()),
  }
}

/// Lists the points of each stat, in the catalog's order.
fn list(stats: Stats) -> [i16; 8] {
  StatKind::ALL.map(|stat| stats.get(stat).into())
}

/// Names the parents that are recorded with a child.
fn parents(save: &Save, unit: &Unit) -> Vec<view::Parent> {
  let recorded = unit.parents().into_iter().flatten().zip([false, true]);
  recorded
    .map(|(parent, is_second)| {
      let mut found = army(save).enumerate();
      let found = found.find(|(_, (_, unit))| unit.character() == parent);
      let gender = parent.known().map(Character::gender);
      view::Parent {
        name: found
          .map_or_else(|| parent.to_string(), |(_, (_, unit))| unit.name()),
        mother: gender.map_or(is_second, |gender| gender == Gender::Female),
        unit: found.map(|(number, _)| number),
      }
    })
    .collect()
}

/// A child who has joined, and whose parents are married.
struct Child {
  /// The child's name.
  name: String,
  /// The parents.
  parents: [Character; 2],
}

impl Child {
  /// Looks up the parents of a unit, if it is a child.
  ///
  /// Those of a child from another save aren't married in this one.
  fn new(save: &Save, unit: &Unit) -> Option<Self> {
    let parents = known_parents(unit)?;
    let rank = save.support(parents[0], parents[1]).ok()?;
    (rank == SupportRank::S).then(|| Self {
      name: unit.name(),
      parents,
    })
  }
}

/// Returns the characters who are a unit's parents, if it is a child.
fn known_parents(unit: &Unit) -> Option<[Character; 2]> {
  let [one, other] = unit.parents()?;
  Some([one.known()?, other.known()?])
}

/// Lists the pairs of units that can support each other, as far as fedit knows
/// where the save keeps that.
fn bonds(save: &Save) -> Vec<view::Bond> {
  let everyone = save.units().map(|(_, unit)| unit);
  let children: Vec<Child> =
    everyone.filter_map(|unit| Child::new(save, unit)).collect();
  let units: Vec<(usize, Character, &Unit)> = army(save)
    .enumerate()
    .filter_map(|(number, (_, unit))| {
      Some((number, supporter(save, unit)?, unit))
    })
    .collect();
  let mut bonds = Vec::new();
  for (index, one) in units.iter().enumerate() {
    for other in &units[index + 1..] {
      bonds.extend(bond(save, &children, *one, *other));
    }
  }
  bonds
}

/// Returns a unit's character, if this is the one unit with their supports.
///
/// Another player's avatar has none.
fn supporter(save: &Save, unit: &Unit) -> Option<Character> {
  let has_supports = |unit: &Unit| !unit.support_points().is_empty();
  let rivals = save.units().filter(|(_, other)| {
    other.character() == unit.character() && has_supports(other)
  });
  let is_only_one = has_supports(unit) && rivals.count() == 1;
  unit.character().known().filter(|_| is_only_one)
}

/// Returns whether two units are parent and child, or share a parent.
///
/// The save keeps their support in another way, which fedit can't read yet.
fn are_family(
  (a, one): (Character, &Unit),
  (b, other): (Character, &Unit),
) -> bool {
  let (of_a, of_b) = (known_parents(one), known_parents(other));
  let is_parent = |parents: Option<[Character; 2]>, of| {
    parents.is_some_and(|parents| parents.contains(&of))
  };
  let are_siblings = of_a.zip(of_b).is_some_and(|(of_a, of_b)| {
    of_a.iter().zip(&of_b).any(|(one, other)| one == other)
  });
  is_parent(of_a, b) || is_parent(of_b, a) || are_siblings
}

/// Describes the support between two units, or `None` if they can't have one.
fn bond(
  save: &Save,
  children: &[Child],
  (number_a, a, one): (usize, Character, &Unit),
  (number_b, b, other): (usize, Character, &Unit),
) -> Option<view::Bond> {
  let top = a.highest_support_with(b);
  if top == SupportRank::None || are_family((a, one), (b, other)) {
    return None;
  }
  let rank = save.support(a, b).ok()?;
  // The parents of a child who has joined stay married.
  let is_parent = |child: &&Child, of: Character| child.parents.contains(&of);
  let child = children
    .iter()
    .find(|child| is_parent(child, a) && is_parent(child, b))
    .map(|child| child.name.clone());
  let limited = children
    .iter()
    .find(|child| is_parent(child, a) || is_parent(child, b))
    .filter(|_| top == SupportRank::S && rank != SupportRank::S)
    .map(|child| stay_married(&child.name));
  let has_plus =
    |unit: &Unit, friend: Character| unit.a_plus_partner() == Some(friend.id());
  Some(view::Bond {
    a: number_a,
    b: number_b,
    rank: rank as u8,
    top: top as u8,
    limit: if limited.is_some() {
      SupportRank::A as u8
    } else {
      top as u8
    },
    limited,
    plus: a
      .can_reach_a_plus_with(b)
      .then(|| [has_plus(one, b), has_plus(other, a)]),
    held: child.as_deref().map(stay_married),
    child,
  })
}
