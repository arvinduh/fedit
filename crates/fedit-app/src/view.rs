//! A save as plain data for a screen to show.
//!
//! Units are numbered in the order that the save lists them. That order never
//! changes, because adding and removing units is disabled.

use std::array;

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

use crate::catalog;
use crate::error;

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

/// Everything in a save that a screen shows.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct World {
  /// The player's units.
  pub units: Vec<Unit>,
  /// Names of the units that have fallen.
  pub fallen: Vec<String>,
  /// Pairs of units that can support each other.
  pub bonds: Vec<Bond>,
  /// Items in the convoy that aren't forged.
  pub convoy: Vec<Stored>,
  /// Forged weapons that the player has.
  pub forged: Vec<Forged>,
  /// The playthrough itself.
  pub campaign: Campaign,
  /// What the player chose for Robin.
  pub avatar: Option<Avatar>,
  /// What every slot shares, if the folder has the file for it.
  pub shared: Option<Shared>,
  /// What is wrong with the save. A stat above its cap is not listed.
  pub problems: Vec<Problem>,
}

/// A unit.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Unit {
  /// Name of the character's picture files.
  pub character: &'static str,
  /// Name, which the player chose for Robin.
  pub name: String,
  /// Whether the unit is a woman.
  pub female: bool,
  /// Class, by number.
  pub class: u8,
  /// Classes the character can have through normal play. If fedit doesn't know
  /// them, only those tied to other characters are left out.
  pub classes: Vec<u8>,
  /// Whether fedit knows them.
  pub knows_classes: bool,
  /// Level.
  pub level: u8,
  /// Highest level in the class.
  pub max_level: u8,
  /// Experience towards the next level.
  pub exp: u8,
  /// HP, Str, Mag, Skl, Spd, Lck, Def and Res, with points above the cap.
  pub stats: [u8; 8],
  /// Lowest value of each stat, which the class and character add.
  pub lows: [u8; 8],
  /// Highest value of each stat that the game counts.
  pub caps: [u8; 8],
  /// Tiles the unit can move.
  pub movement: u8,
  /// Tiles of that from Boots.
  pub boots: u8,
  /// Battles fought.
  pub battles: u16,
  /// Battles won.
  pub victories: u16,
  /// Rank with swords, lances, axes, bows, tomes and staves, from 0 for E.
  pub ranks: [u8; 6],
  /// Items carried.
  pub items: Vec<Item>,
  /// Place of the equipped one among them.
  pub equipped: Option<usize>,
  /// Equipped skills, by number.
  pub skills: Vec<u16>,
  /// Learned skills, by number.
  pub learned: Vec<u16>,
  /// Father and mother of a child.
  pub parents: Vec<Parent>,
  /// Hair color, for a character the player made.
  pub hair: Option<String>,
  /// Whether the unit is on the battle map, where it can't be changed.
  pub locked: bool,
}

/// One parent of a child.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Parent {
  /// Name.
  pub name: String,
  /// Whether this is the mother.
  pub mother: bool,
  /// The parent's number, if in the army.
  pub unit: Option<usize>,
}

/// An item that a unit carries.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
  /// The item, or what a forged weapon was made from, by number.
  pub item: u16,
  /// Uses left.
  pub uses: u16,
  /// How it was forged.
  pub forge: Option<Forge>,
}

/// How a weapon was forged.
#[derive(Clone, Debug, Default, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Forge {
  /// Name, or nothing if it has the name of what it was made from.
  pub name: String,
  /// Added might.
  pub might: i8,
  /// Added hit rate.
  pub hit: i8,
  /// Added critical rate.
  pub crit: i8,
}

/// An item in the convoy.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stored {
  /// The item, by number.
  pub item: u16,
  /// Uses of all of them together.
  pub uses: u16,
}

/// A forged weapon, wherever it is.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Forged {
  /// Place in the save's list of forged weapons, which it keeps.
  pub position: usize,
  /// What it was made from, by number.
  pub item: u16,
  /// How it was forged.
  pub forge: Forge,
  /// Uses of the one in the convoy, or 0.
  pub uses: u16,
  /// Numbers of the units that carry one.
  pub carriers: Vec<usize>,
}

/// The support between two units.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bond {
  /// Number of one unit.
  pub a: usize,
  /// Number of the other.
  pub b: usize,
  /// Rank, from 0 for none to 4 for S.
  pub rank: u8,
  /// Highest rank the two can ever have.
  pub top: u8,
  /// Highest rank they can have now.
  pub limit: u8,
  /// Name of their child, if the child has joined.
  pub child: Option<String>,
  /// Why the rank can't change.
  pub held: Option<String>,
}

/// The playthrough.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Campaign {
  /// Chapter, such as "Chapter 19".
  pub chapter: String,
  /// Its title.
  pub title: String,
  /// Gold.
  pub gold: u32,
  /// Renown.
  pub renown: u32,
  /// Play time in seconds.
  pub seconds: u64,
  /// Difficulty, from 0 for Normal to 3 for Lunatic+.
  pub difficulty: u8,
  /// Whether fallen units come back.
  pub casual: bool,
  /// Why the difficulty can't change.
  pub difficulty_held: Option<&'static str>,
  /// Why the mode can't change.
  pub mode_held: Option<&'static str>,
  /// Why no paralogue can be opened or closed.
  pub paralogues_held: Option<&'static str>,
  /// Paralogues that a playthrough opens by itself.
  pub paralogues: Vec<Paralogue>,
}

/// A paralogue.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Paralogue {
  /// Number.
  pub number: u8,
  /// Title.
  pub title: &'static str,
  /// Name of the child who joins.
  pub child: Option<&'static str>,
  /// Whether it can be played.
  pub open: bool,
  /// Whether it was won.
  pub done: bool,
  /// What has to happen before it can be opened.
  pub held: Option<String>,
}

/// What the player chose for Robin.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Avatar {
  /// Name.
  pub name: String,
  /// Build, from 0.
  pub build: u8,
  /// Face, from 0.
  pub face: u8,
  /// Hair style, from 0.
  pub hair: u8,
  /// Hair color, such as "#ffffff".
  pub color: String,
  /// Voice, from 0.
  pub voice: u8,
  /// Month of birth, from 1.
  pub month: u8,
  /// Day of birth, from 1.
  pub day: u8,
  /// Stat Robin is good at, by number.
  pub asset: Option<usize>,
  /// Stat Robin is bad at, by number.
  pub flaw: Option<usize>,
}

/// What every slot shares.
#[derive(Clone, Copy, Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shared {
  /// Whether the game was finished once.
  pub cleared: bool,
  /// Whether Lunatic+ can be chosen for a new game.
  pub lunatic_plus: bool,
  /// Whether the voices are Japanese.
  pub japanese: bool,
}

/// Something wrong with the save.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Problem {
  /// What it is about.
  pub subject: String,
  /// What is wrong.
  pub detail: String,
  /// What would solve it, if fedit can do that.
  pub fix: Option<String>,
}

impl World {
  /// Describes a save, and the file that all slots share.
  #[must_use]
  pub fn new(save: &Save, shared: Option<&GlobalSave>) -> Self {
    let regular = save.convoy().regular_count();
    let stored = |item: &convoy::HeldItem| Stored {
      item: item.id(),
      uses: item.uses(),
    };
    Self {
      units: army(save)
        .map(|(id, unit)| Unit::new(save, id, unit))
        .collect(),
      fallen: save.group(Group::Fallen).iter().map(name_of).collect(),
      bonds: bonds(save),
      convoy: save
        .convoy()
        .iter()
        .filter(|item| usize::from(item.id()) < regular)
        .map(stored)
        .collect(),
      forged: forged(save),
      campaign: Campaign::new(save),
      avatar: save.avatar().ok().map(Avatar::new),
      shared: shared.map(Shared::new),
      problems: problems(save).iter().map(Problem::new).collect(),
    }
  }
}

impl Unit {
  /// Describes one of the player's units.
  pub(crate) fn new(save: &Save, id: UnitId, unit: &roster::Unit) -> Self {
    let mut stats = unit.stats();
    let stats: [&roster::Stat; 8] =
      array::from_fn(|_| stats.next().unwrap_or(&unit.hp));
    let extra = if unit.equipped_skills().contains(&Some(Skill::LimitBreaker)) {
      10
    } else {
      0
    };
    let carried = carried(unit);
    let equipped = unit.equipped_skills().into_iter().flatten();
    let learned = unit.learned_skills().iter().copied();
    let mut learned: Vec<u16> = learned.map(Skill::id).collect();
    learned.sort_unstable();
    Self {
      character: unit.character().slug(),
      name: name_of(unit),
      female: unit.gender() == roster::Gender::Female,
      class: catalog::class_id(unit.class()),
      classes: classes(unit),
      knows_classes: unit.character().base_classes().is_some(),
      level: unit.level(),
      max_level: max_level(unit.class()),
      exp: unit.exp(),
      stats: stats.map(roster::Stat::total),
      lows: stats.map(roster::Stat::base),
      caps: array::from_fn(|idx| {
        stats[idx].cap() + if idx == 0 { 0 } else { extra }
      }),
      movement: unit.movement(),
      boots: unit.boots(),
      battles: unit.battles(),
      victories: unit.victories(),
      ranks: unit.weapon_exp().map(rank_of),
      items: carried
        .iter()
        .map(|(_, item)| Item::new(save, *item))
        .collect(),
      equipped: carried
        .iter()
        .position(|(slot, _)| unit.is_slot_equipped(*slot)),
      skills: equipped.map(Skill::id).collect(),
      learned,
      parents: parents(save, unit),
      hair: unit.avatar().map(|avatar| avatar.hair_color.to_hex()),
      locked: id.group == Group::Deployed && save.is_bookmark(),
    }
  }
}

impl Item {
  /// Describes an item, looking up how it was forged.
  fn new(save: &Save, item: convoy::HeldItem) -> Self {
    let (base, position) = base_of(save, item);
    Self {
      item: base.id(),
      uses: item.uses(),
      forge: position
        .and_then(|position| save.forges().get(position))
        .map(Forge::new),
    }
  }
}

impl Forge {
  /// Describes how a weapon was forged.
  fn new(weapon: &convoy::ForgedWeapon) -> Self {
    let base = convoy::Item::from_id(weapon.weapon_id());
    let is_renamed = weapon.name() != base.name();
    Self {
      name: if is_renamed { weapon.name() } else { "" }.to_string(),
      might: weapon.might(),
      hit: weapon.hit(),
      crit: weapon.crit(),
    }
  }
}

impl Campaign {
  /// Describes the playthrough.
  fn new(save: &Save) -> Self {
    let (preview, battle) = (save.preview(), save.is_bookmark());
    let is_plus = save.difficulty() == Difficulty::LunaticPlus;
    Self {
      chapter: preview.chapter_label(),
      title: preview.chapter_title(),
      gold: save.gold(),
      renown: save.renown(),
      seconds: save.play_time().as_secs(),
      difficulty: save.difficulty() as u8,
      casual: save.mode() == Mode::Casual,
      difficulty_held: is_plus.then_some("fedit can’t change Lunatic+ yet."),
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
        .map(|(number, title)| Paralogue::new(save, number, title))
        .collect(),
    }
  }
}

impl Paralogue {
  /// Describes a paralogue, and why it can't be opened.
  fn new(save: &Save, number: u8, title: &'static str) -> Self {
    let state = save.paralogue(number);
    let open = matches!(state, Ok(ParalogueState::Unlocked));
    let done = matches!(state, Ok(ParalogueState::Completed));
    let held = match save.paralogue_need(number) {
      ParalogueNeed::Missing(reason) if !open && !done => Some(reason),
      _ => None,
    };
    Self {
      number,
      title,
      child: save.paralogue_child(number).map(Character::name),
      open,
      done,
      held,
    }
  }
}

impl Avatar {
  /// Describes Robin.
  fn new(avatar: avatar::AvatarCustomization) -> Self {
    let number = |stat| FOCUS.iter().position(|focus| *focus == stat);
    Self {
      build: avatar.build,
      face: avatar.face,
      hair: avatar.hair,
      color: avatar.hair_color.to_hex(),
      voice: avatar.voice,
      month: avatar.birthday_month,
      day: avatar.birthday_day,
      asset: number(avatar.asset),
      flaw: number(avatar.flaw),
      name: avatar.name,
    }
  }
}

impl Shared {
  /// Describes the file that all slots share.
  fn new(global: &GlobalSave) -> Self {
    Self {
      cleared: global.game_cleared(),
      lunatic_plus: global.lunatic_plus_unlocked(),
      japanese: global.jp_voice_enabled(),
    }
  }
}

impl Problem {
  /// Describes a problem.
  fn new(problem: &check::Problem) -> Self {
    Self {
      subject: error::without_place(&problem.subject).to_string(),
      detail: problem.detail.clone(),
      fix: problem
        .fixes
        .first()
        .map(|fix| error::capitalize(&fix.description)),
    }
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
fn classes(unit: &roster::Unit) -> Vec<u8> {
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

/// Returns the rank that weapon experience stands for, from 0 for E.
fn rank_of(exp: u8) -> u8 {
  let reached = catalog::RANKS.iter().skip(1).filter(|&&from| exp >= from);
  u8::try_from(reached.count()).unwrap_or(0)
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
      forge: Forge::new(weapon),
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
  let is_settled = children
    .iter()
    .any(|child| child.parents.iter().any(|parent| pair.contains(parent)));
  let chrom_is_settled =
    pair.contains(&Character::Chrom) && save.is_chapter_done(CHROM_MARRIES);
  let is_on_map = [one, other]
    .iter()
    .any(|unit| is_locked(save, unit.character()));
  let held = if let Some(child) = &child {
    Some(format!(
      "{child} has joined, so {child}’s parents stay married."
    ))
  } else if chrom_is_settled && rank == SupportRank::S {
    Some("Chrom’s marriage can’t change after chapter 11.".to_string())
  } else if is_on_map {
    Some("Units on the battle map can’t be changed.".to_string())
  } else {
    None
  };
  let limit = if (is_settled || chrom_is_settled) && rank != SupportRank::S {
    top.min(SupportRank::A)
  } else {
    top
  };
  Some(Bond {
    a,
    b,
    rank: rank as u8,
    top: top as u8,
    limit: limit as u8,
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
