//! Names and numbers that are the same for every save of a game.
//!
//! A screen gets these when it opens a save. Everything else refers to them by
//! number.

/// Number that stands for something fedit has no name for.
pub const UNKNOWN: u16 = u16::MAX;

/// Everything a screen needs to name what a save holds.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
  /// The game, as in the names of its picture folders.
  pub game: &'static str,
  /// What fedit can change in its saves.
  pub can: Vec<Ability>,
  /// Stats, in the order of a unit's.
  pub stats: Vec<Stat>,
  /// Whether the stats are what the game shows. If not, they are only the points
  /// a unit gained, because its saves hold nothing else.
  pub totals: bool,
  /// The most that a stat can be set to.
  pub stat_limit: u8,
  /// Kinds of weapon that have a rank, in the order of a unit's ranks.
  pub ranked: Vec<&'static str>,
  /// The ranks, lowest first.
  pub ranks: Vec<&'static str>,
  /// Names of the armies, for a game with more than one.
  pub armies: Vec<&'static str>,
  /// Difficulties that can be chosen, easiest first.
  pub difficulties: Vec<&'static str>,
  /// What can happen to fallen units, hardest first.
  pub modes: Vec<&'static str>,
  /// The most tiles that Boots can add to a unit's movement.
  pub boots: u8,
  /// Items a unit can carry.
  pub carried: usize,
  /// Skills a unit can equip.
  pub equipped: usize,
  /// The most of one item that a store can have.
  pub stored: u16,
  /// Most letters in the name of a forged weapon.
  pub forge_name_len: usize,
  /// What the player can choose for their avatar, for a game that has one.
  pub looks: Option<Looks>,
  /// Classes. Nobody can change to one that neither men nor women can have.
  pub classes: Vec<Class>,
  /// What a player should know who changes a class, because the game does more.
  pub on_class: Option<&'static str>,
  /// Items, weapons included.
  pub items: Vec<Item>,
  /// Skills, or combat arts.
  pub skills: Vec<Skill>,
}

/// Something that fedit can change in the saves of some games, but not in all.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Ability {
  /// Stats.
  Stats,
  /// Ranks with weapons.
  Ranks,
  /// Class.
  Class,
  /// Which item is equipped.
  Equip,
  /// Uses left of an item.
  Uses,
  /// Moving items between a unit and the convoy of its army.
  Stow,
  /// Naming a forged weapon.
  ForgeNames,
  /// Teaching skills and making a unit forget them.
  Lessons,
  /// Counts of battles and wins.
  Battles,
  /// Play time.
  Time,
}

/// What a player can choose for their avatar.
#[derive(Clone, Copy, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Looks {
  /// What the game calls the stats that the avatar is good and bad at.
  pub traits: [&'static str; 2],
  /// How many builds there are.
  pub builds: u8,
  /// How many faces there are.
  pub faces: u8,
  /// How many hair styles there are.
  pub hairs: u8,
  /// How many hair decorations there are, with none as the first.
  pub decorations: u8,
  /// How many voices there are.
  pub voices: u8,
  /// What a player should know who gives the avatar another name.
  pub on_rename: Option<&'static str>,
}

/// A stat.
#[derive(Clone, Copy, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stat {
  /// Name.
  pub name: &'static str,
  /// The name in a few letters.
  pub short: &'static str,
}

/// A class.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Class {
  /// Number that stands for it.
  pub id: u16,
  /// Name.
  pub name: &'static str,
  /// Name of its picture files.
  pub slug: String,
  /// Whether men can have it.
  pub male: bool,
  /// Whether women can have it.
  pub female: bool,
  /// Kinds of weapon it can use.
  pub uses: Vec<&'static str>,
}

/// An item.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
  /// Number that stands for it.
  pub id: u16,
  /// Name.
  pub name: &'static str,
  /// Name of its picture file.
  pub slug: String,
  /// Kind.
  pub kind: &'static str,
  /// Uses of a new one, or 0 if it never breaks.
  pub uses: u8,
  /// What it does in battle, if fedit knows.
  pub power: Option<Power>,
  /// Whether it can be equipped.
  pub weapon: bool,
  /// Whether a unit can carry it.
  pub portable: bool,
  /// Whether it can be forged.
  pub forgeable: bool,
  /// How often it can be forged, for a game in which that is all there is to
  /// forging.
  pub forge_levels: u8,
  /// Whether it can be given out and taken away.
  pub supply: Supply,
  /// The only character who can use it, by the name of their picture files.
  pub owner: Option<String>,
  /// A combat art it teaches, but that fedit can't add to a unit's.
  pub lost_art: Option<&'static str>,
}

/// Whether fedit can give an item out and take it away.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Supply {
  /// Both.
  Free,
  /// It can only be taken away.
  Limited,
  /// Neither. The story counts on it.
  Kept,
}

/// What a weapon does in battle.
#[derive(Clone, Copy, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Power {
  /// Might.
  pub might: u8,
  /// Hit rate.
  pub hit: u8,
  /// Critical rate.
  pub crit: u8,
}

/// A skill.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Skill {
  /// Number that stands for it.
  pub id: u16,
  /// Name.
  pub name: &'static str,
  /// Name of its picture file.
  pub slug: String,
  /// Whether it can be taught.
  pub free: bool,
}

impl Stat {
  /// Describes stats by their names and the short ones.
  pub(crate) fn list(all: &[[&'static str; 2]]) -> Vec<Self> {
    let stat = |[name, short]: &[&'static str; 2]| Self { name, short };
    all.iter().map(stat).collect()
  }
}

#[cfg(test)]
mod tests {
  use crate::awakening;
  use crate::echoes;
  use crate::fates;

  /// Counts the different numbers in a list.
  fn count(ids: impl Iterator<Item = u16>) -> usize {
    let mut ids: Vec<u16> = ids.collect();
    ids.sort_unstable();
    ids.dedup();
    ids.len()
  }

  #[test]
  fn numbers_stand_for_one_thing_each() {
    let catalogs = [
      awakening::catalog::new(),
      fates::catalog::new(),
      echoes::catalog::new(),
    ];
    for catalog in catalogs {
      let (game, classes) = (catalog.game, &catalog.classes);
      let (items, skills) = (&catalog.items, &catalog.skills);
      let ids = [
        count(classes.iter().map(|class| class.id)),
        count(items.iter().map(|item| item.id)),
        count(skills.iter().map(|skill| skill.id)),
      ];
      let counts = [classes.len(), items.len(), skills.len()];
      assert_eq!(ids, counts, "{game}");
    }
  }
}
