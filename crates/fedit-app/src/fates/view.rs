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
use fedit_fates::Problem;
use fedit_fates::Route;
use fedit_fates::Rule;
use fedit_fates::Save;
use fedit_fates::StatKind;
use fedit_fates::Unit;
use fedit_fates::UnitId;
use fedit_fates::campaign;
use fedit_fates::stat::Stats;
use fedit_fates::unit::Origin;

use crate::fates::catalog;
use crate::fates::convoy;
use crate::view;
use crate::view::rank_of;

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
    bonds: Vec::new(),
    stores: vec![convoy::store(save)],
    forged: Vec::new(),
    campaign: campaign(save),
    avatar: None,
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
    movement: None,
    battles: unit.battles(),
    victories: unit.victories(),
    ranks: ranks.collect(),
    equipped: carried.iter().position(HeldItem::is_equipped),
    items: carried.into_iter().map(|held| item(save, held)).collect(),
    skills: equipped.map(|skill| skill.0).collect(),
    learned: unit.learned_skills().map(|skill| skill.0).collect(),
    lessons: Vec::new(),
    parents: father(save, unit).into_iter().collect(),
    hair: None,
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
    paralogues: Vec::new(),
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

/// Names the father that is recorded with a child.
fn father(save: &Save, unit: &Unit) -> Option<view::Parent> {
  let Origin::Child(child) = unit.origin() else {
    return None;
  };
  let father = child.father();
  let mut found = army(save).enumerate();
  let found = found.find(|(_, (_, unit))| unit.character() == father);
  Some(view::Parent {
    name: found
      .map_or_else(|| father.to_string(), |(_, (_, unit))| unit.name()),
    mother: false,
    unit: found.map(|(number, _)| number),
  })
}
