//! How a screen shows an Echoes save.
//!
//! Units are numbered army by army, and in the order that the save lists them.
//! That never changes, because nobody can change armies.

use fedit_core::assets;
use fedit_echoes::Art;
use fedit_echoes::Character;
use fedit_echoes::Class;
use fedit_echoes::Group;
use fedit_echoes::HeldItem;
use fedit_echoes::Item;
use fedit_echoes::Marks;
use fedit_echoes::Mode;
use fedit_echoes::Problem;
use fedit_echoes::Rule;
use fedit_echoes::Save;
use fedit_echoes::StatKind;
use fedit_echoes::SupportRank;
use fedit_echoes::Unit;
use fedit_echoes::UnitId;
use fedit_echoes::army::Army;
use fedit_echoes::campaign::Difficulty;
use fedit_echoes::unit;

use crate::echoes::catalog;
use crate::echoes::catalog::number_of;
use crate::echoes::convoy;
use crate::view;

/// Describes a save.
pub(crate) fn world(save: &Save) -> view::World {
  view::World {
    units: army(save).map(|(_, unit)| describe(unit)).collect(),
    away: Vec::new(),
    bonds: bonds(save),
    stores: Army::ALL
      .map(|army| convoy::store(save.convoy(army)))
      .to_vec(),
    forged: Vec::new(),
    campaign: campaign(save),
    avatar: None,
    shared: None,
    problems: problems(save).iter().map(view::Problem::new).collect(),
  }
}

/// Lists what is wrong with a save, without whether points are above the cap,
/// which fedit can't check, and without arts it can't add. A screen says so where
/// they change.
pub(crate) fn problems(save: &Save) -> Vec<Problem> {
  let mut problems = save.problems();
  problems
    .retain(|problem| !matches!(problem.rule, Rule::StatCap | Rule::ItemArts));
  problems
}

/// Describes one of the player's units.
pub(crate) fn describe(unit: &Unit) -> view::Unit {
  let character = unit.character().known();
  let stats = list(unit);
  let class = number_of(Class::ALL, unit.class().known());
  let art = |art: fedit_echoes::art::ArtId| number_of(Art::ALL, art.known());
  view::Unit {
    character: character.map_or_else(String::new, slug_of),
    name: unit.name(),
    female: character.is_some_and(is_woman),
    army: unit.army().and_then(place_of),
    class,
    classes: vec![class],
    knows_classes: false,
    level: unit.level(),
    max_level: unit::MAX_LEVEL,
    exp: unit.exp(),
    max_exp: 99,
    lows: stats.map(|points| points.min(0)).to_vec(),
    stats: stats.to_vec(),
    caps: Vec::new(),
    statues: Vec::new(),
    hp: Some(unit.current_hp()),
    movement: None,
    battles: unit.battles(),
    victories: unit.victories(),
    falls: Some(unit.falls()),
    ranks: Vec::new(),
    items: unit.inventory().iter().flatten().map(item).collect(),
    equipped: None,
    skills: Vec::new(),
    learned: unit.learned_arts().iter().copied().map(art).collect(),
    lessons: unit
      .learning_arts()
      .iter()
      .map(|lesson| view::Lesson {
        skill: art(lesson.art()),
        progress: lesson.progress(),
      })
      .collect(),
    parents: Vec::new(),
    hair: None,
    note: None,
    locked: false,
  }
}

/// Describes an item that a unit holds.
fn item(held: &HeldItem) -> view::Item {
  view::Item {
    item: number_of(Item::ALL, held.item().known()),
    uses: 0,
    forge: forge_of(*held),
  }
}

/// Describes how an item was forged. fedit can't read the names of items yet.
pub(crate) fn forge_of(held: HeldItem) -> Option<view::Forge> {
  let level = held.forge_level();
  (level > 0).then(|| view::Forge {
    level,
    ..view::Forge::default()
  })
}

/// Lists the pairs of units that can support each other.
fn bonds(save: &Save) -> Vec<view::Bond> {
  let units: Vec<(usize, Character)> = army(save)
    .enumerate()
    .filter_map(|(number, (_, unit))| Some((number, unit.character().known()?)))
    .collect();
  let mut bonds = Vec::new();
  for (index, one) in units.iter().enumerate() {
    for other in &units[index + 1..] {
      bonds.extend(bond(save, *one, *other));
    }
  }
  bonds
}

/// Describes the support between two units, or `None` if they can't have one.
fn bond(
  save: &Save,
  (number_a, a): (usize, Character),
  (number_b, b): (usize, Character),
) -> Option<view::Bond> {
  let rank = save.support(a, b).ok()?;
  let top = a.highest_support_with(b);
  let limit = save.highest_support_now(a, b).ok()?.max(rank);
  let next = SupportRank::ALL.get(limit as usize + 1);
  Some(view::Bond {
    a: number_a,
    b: number_b,
    rank: rank as u8,
    top: top as u8,
    limit: limit as u8,
    limited: next
      .filter(|next| **next <= top)
      .map(|next| format!("Rank {next} comes later in the story.")),
    plus: None,
    child: None,
    held: None,
  })
}

/// Describes the playthrough.
fn campaign(save: &Save) -> view::Campaign {
  let Marks { gold, silver } = save.joint_marks();
  let purse = |money, name, amount: u16, most: u16| view::Purse {
    money,
    name,
    amount: amount.into(),
    most: most.into(),
  };
  let purses = vec![
    purse(view::Money::GoldMarks, "Gold marks", gold, Marks::MAX.gold),
    purse(
      view::Money::SilverMarks,
      "Silver marks",
      silver,
      Marks::MAX.silver,
    ),
  ];
  let difficulty = Difficulty::ALL
    .iter()
    .position(|of| *of == save.difficulty())
    .unwrap_or(0);
  let fact = |name: &str, value: u16| view::Fact {
    name: name.to_string(),
    value: value.to_string(),
  };
  view::Campaign {
    chapter: format!("Act {}", save.act()),
    title: String::new(),
    route: Some(match save.current_army() {
      Army::Alm => "Playing as Alm",
      Army::Celica => "Playing as Celica",
    }),
    purses: if save.has_joint_purse() {
      purses
    } else {
      Vec::new()
    },
    seconds: save.play_time().as_secs(),
    difficulty: u8::try_from(difficulty).unwrap_or(0),
    difficulty_name: catalog::DIFFICULTIES[difficulty],
    difficulty_held: None,
    mode: Mode::ALL
      .iter()
      .position(|of| *of == save.mode())
      .and_then(|mode| u8::try_from(mode).ok()),
    mode_held: save
      .units()
      .any(|(id, _)| id.group != Group::Camp)
      .then_some("The mode can’t change while units are away from the camp."),
    paralogues_held: None,
    paralogues: Vec::new(),
    facts: vec![
      fact("Turns", save.turns()),
      fact("Turns in this act", save.act_turns()),
    ],
    cleared: Vec::new(),
  }
}

/// Lists the units that a screen shows, in the order that numbers them.
pub(crate) fn army(save: &Save) -> impl Iterator<Item = (UnitId, &Unit)> {
  let armies = Army::ALL.map(Some).into_iter().chain([None]);
  armies.flat_map(|army| {
    let units = save.units();
    units.filter(move |(_, unit)| unit.army() == army)
  })
}

/// Returns the place of an army in the catalog.
fn place_of(army: Army) -> Option<usize> {
  Army::ALL.iter().position(|other| *other == army)
}

/// Names the picture files of a character. Both of Corrin share a name.
pub(crate) fn slug_of(character: Character) -> String {
  match character {
    Character::CorrinMale => "corrin_m".to_string(),
    Character::CorrinFemale => "corrin_f".to_string(),
    _ => assets::slugify(character.name()),
  }
}

/// Returns whether a character is a woman, for pictures that show a class.
const fn is_woman(character: Character) -> bool {
  matches!(
    character,
    Character::Faye
      | Character::Silque
      | Character::Clair
      | Character::Delthea
      | Character::Mathilda
      | Character::Tatiana
      | Character::Celica
      | Character::Mae
      | Character::Genny
      | Character::Sonya
      | Character::Palla
      | Character::Catria
      | Character::Est
      | Character::Emma
      | Character::Yuzu
      | Character::Lucina
      | Character::CorrinFemale
  )
}

/// Lists the points of each stat, in the catalog's order.
fn list(unit: &Unit) -> [i16; 8] {
  let gained = unit.gained_stats();
  StatKind::ALL.map(|stat| gained.get(stat).into())
}
