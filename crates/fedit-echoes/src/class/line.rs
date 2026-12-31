//! Which classes lead to which, and who normally has them.
//!
//! What a class promotes to comes from a public guide,
//! <https://www.rpgsite.net/feature/5565-fire-emblem-echoes-shadows-of-valentia-guide-class-chart-tree-information-all-classes-explained>.
//! Who has which comes from the classes that each character has in the public
//! saves.

use crate::character::Character;
use crate::class::Class;

/// Classes that a unit has one after the other.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Line {
  /// Alm's own.
  Alm,
  /// Celica's own.
  Celica,
  /// Villagers, before they choose.
  Villager,
  /// Swords, up to Dread Fighter.
  Mercenary,
  /// Heavy armor, up to Baron.
  Soldier,
  /// Bows, up to Bow Knight.
  Archer,
  /// Horses, up to Gold Knight.
  Cavalier,
  /// Pegasi, up to Falcon Knight.
  Pegasus,
  /// Magic, up to Sage for men and to Priestess for women.
  Mage,
  /// White magic, up to Saint.
  Cleric,
}

/// The lines that a man can choose as a villager.
///
/// Dread Fighters can become villagers again, so men who start as mercenaries
/// can get to all of them too.
const VILLAGE_MEN: &[Line] = &[
  Line::Mercenary,
  Line::Soldier,
  Line::Archer,
  Line::Cavalier,
  Line::Mage,
];

/// The lines that a woman can choose as a villager, and the class before.
const VILLAGE_WOMEN: &[Line] = &[
  Line::Villager,
  Line::Cavalier,
  Line::Pegasus,
  Line::Mage,
  Line::Cleric,
];

/// Returns the line that a class is in, or `None` for one that no unit gets by
/// promoting.
pub(crate) const fn of(class: Class) -> Option<Line> {
  Some(match class {
    Class::FighterMale | Class::HeroMale | Class::Conqueror => Line::Alm,
    Class::PriestessCelica | Class::PrincessFemale | Class::Rigain => {
      Line::Celica
    }
    Class::VillagerFemale => Line::Villager,
    Class::MercenaryMale
    | Class::MyrmidonMale
    | Class::DreadFighterMale
    | Class::YashaMale => Line::Mercenary,
    Class::SoldierMale
    | Class::KnightMale
    | Class::BaronMale
    | Class::SpartanMale => Line::Soldier,
    Class::ArcherMale
    | Class::SniperMale
    | Class::BowKnightMale
    | Class::OliphantierMale => Line::Archer,
    Class::CavalierMale
    | Class::PaladinMale
    | Class::PaladinFemale
    | Class::GoldKnightMale
    | Class::GoldKnightFemale
    | Class::SkogulMale
    | Class::SkogulFemale => Line::Cavalier,
    Class::PegasusKnightFemale
    | Class::FalconKnightFemale
    | Class::HarrierFemale => Line::Pegasus,
    Class::MageMale
    | Class::MageFemale
    | Class::SageMale
    | Class::PriestessFemale
    | Class::GuruMale
    | Class::Enchantress => Line::Mage,
    Class::ClericFemale | Class::Saint | Class::Exemplar => Line::Cleric,
    Class::Boy
    | Class::Girl
    | Class::IllusoryMarth
    | Class::IllusoryIke
    | Class::IllusoryLucina
    | Class::IllusoryRobin
    | Class::IllusoryCorrinMale
    | Class::IllusoryCorrinFemale
    | Class::IllusoryRoy
    | Class::Bonewalker
    | Class::Entombed
    | Class::EntombedPoison
    | Class::Balrog
    | Class::FellDragon => return None,
  })
}

/// Returns the lines that a character can be in through normal play.
///
/// The heroes who come with an amiibo have none, because they never promote.
pub(crate) const fn of_character(character: Character) -> &'static [Line] {
  match character {
    Character::Alm => &[Line::Alm],
    Character::Celica => &[Line::Celica],
    Character::Gray
    | Character::Tobin
    | Character::Kliff
    | Character::Atlas
    | Character::Saber
    | Character::Kamui
    | Character::Jesse
    | Character::Deen => VILLAGE_MEN,
    Character::Faye => VILLAGE_WOMEN,
    Character::Lukas | Character::Forsyth | Character::Valbar => {
      &[Line::Soldier]
    }
    Character::Python | Character::Leon => &[Line::Archer],
    Character::Clive
    | Character::Mathilda
    | Character::Zeke
    | Character::Mycen
    | Character::Conrad
    | Character::Randal
    | Character::Fernand
    | Character::Rudolf => &[Line::Cavalier],
    Character::Clair
    | Character::Palla
    | Character::Catria
    | Character::Est
    | Character::Emma => &[Line::Pegasus],
    Character::Luthier
    | Character::Delthea
    | Character::Mae
    | Character::Boey
    | Character::Sonya
    | Character::Nomah
    | Character::Yuzu => &[Line::Mage],
    Character::Silque
    | Character::Tatiana
    | Character::Genny
    | Character::Shade => &[Line::Cleric],
    Character::Marth
    | Character::Ike
    | Character::Lucina
    | Character::Robin
    | Character::CorrinMale
    | Character::CorrinFemale
    | Character::Roy
    | Character::Creation => &[],
  }
}
