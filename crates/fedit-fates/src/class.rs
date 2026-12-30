//! Classes.
//!
//! The names, and the order that numbers them, come from the constants of
//! exalt-rs, which is MIT licensed. Its notice is in `third-party/exalt-rs-LICENSE.md`.

use crate::character;
use crate::item;
use crate::named;

mod line;

/// Highest base HP of any class.
pub(crate) const MAX_BASE_HP: u8 = 24;

/// Where a class is on the way from base to advanced classes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
  /// Promotes to an advanced class.
  Base,
  /// What a base class promotes to.
  Advanced,
  /// Has nothing to promote to or from.
  Special,
  /// Only enemies have it.
  Enemy,
}

named::named! {
  /// The number of a class.
  ClassId(u8);

  /// A class.
  ///
  /// A class open to both genders has a number for each.
  Class {
    NohrNobleMale = 1, "Nohr Noble";
    NohrNobleFemale = 2, "Nohr Noble";
    NohrPrince = 3, "Nohr Prince";
    NohrPrincess = 4, "Nohr Princess";
    HoshidoNobleMale = 5, "Hoshido Noble";
    HoshidoNobleFemale = 6, "Hoshido Noble";
    PaladinMale = 7, "Paladin";
    PaladinFemale = 8, "Paladin";
    CavalierMale = 9, "Cavalier";
    CavalierFemale = 10, "Cavalier";
    GreatKnightMale = 11, "Great Knight";
    GreatKnightFemale = 12, "Great Knight";
    KnightMale = 13, "Knight";
    KnightFemale = 14, "Knight";
    GeneralMale = 15, "General";
    GeneralFemale = 16, "General";
    BerserkerMale = 17, "Berserker";
    BerserkerFemale = 18, "Berserker";
    FighterMale = 19, "Fighter";
    FighterFemale = 20, "Fighter";
    HeroMale = 21, "Hero";
    HeroFemale = 22, "Hero";
    MercenaryMale = 23, "Mercenary";
    MercenaryFemale = 24, "Mercenary";
    BowKnightMale = 25, "Bow Knight";
    BowKnightFemale = 26, "Bow Knight";
    OutlawMale = 27, "Outlaw";
    OutlawFemale = 28, "Outlaw";
    AdventurerMale = 29, "Adventurer";
    AdventurerFemale = 30, "Adventurer";
    SwordmasterMale = 31, "Swordmaster";
    SwordmasterFemale = 32, "Swordmaster";
    SamuraiMale = 33, "Samurai";
    SamuraiFemale = 34, "Samurai";
    MasterOfArmsMale = 35, "Master of Arms";
    MasterOfArmsFemale = 36, "Master of Arms";
    OniChieftainMale = 37, "Oni Chieftain";
    OniChieftainFemale = 38, "Oni Chieftain";
    OniSavageMale = 39, "Oni Savage";
    OniSavageFemale = 40, "Oni Savage";
    BlacksmithMale = 41, "Blacksmith";
    BlacksmithFemale = 42, "Blacksmith";
    SpearMasterMale = 43, "Spear Master";
    SpearMasterFemale = 44, "Spear Master";
    SpearFighterMale = 45, "Spear Fighter";
    SpearFighterFemale = 46, "Spear Fighter";
    BasaraMale = 47, "Basara";
    BasaraFemale = 48, "Basara";
    DivinerMale = 49, "Diviner";
    DivinerFemale = 50, "Diviner";
    OnmyojiMale = 51, "Onmyoji";
    OnmyojiFemale = 52, "Onmyoji";
    Monk = 53, "Monk";
    ShrineMaiden = 54, "Shrine Maiden";
    GreatMaster = 55, "Great Master";
    Priestess = 56, "Priestess";
    FalconKnightMale = 57, "Falcon Knight";
    FalconKnightFemale = 58, "Falcon Knight";
    SkyKnightMale = 59, "Sky Knight";
    SkyKnightFemale = 60, "Sky Knight";
    KinshiKnightMale = 61, "Kinshi Knight";
    KinshiKnightFemale = 62, "Kinshi Knight";
    ArcherMale = 63, "Archer";
    ArcherFemale = 64, "Archer";
    SniperMale = 65, "Sniper";
    SniperFemale = 66, "Sniper";
    WyvernLordMale = 67, "Wyvern Lord";
    WyvernLordFemale = 68, "Wyvern Lord";
    WyvernRiderMale = 69, "Wyvern Rider";
    WyvernRiderFemale = 70, "Wyvern Rider";
    MaligKnightMale = 71, "Malig Knight";
    MaligKnightFemale = 72, "Malig Knight";
    MasterNinjaMale = 73, "Master Ninja";
    MasterNinjaFemale = 74, "Master Ninja";
    NinjaMale = 75, "Ninja";
    NinjaFemale = 76, "Ninja";
    MechanistMale = 77, "Mechanist";
    MechanistFemale = 78, "Mechanist";
    ApothecaryMale = 79, "Apothecary";
    ApothecaryFemale = 80, "Apothecary";
    MerchantMale = 81, "Merchant";
    MerchantFemale = 82, "Merchant";
    SorcererMale = 83, "Sorcerer";
    SorcererFemale = 84, "Sorcerer";
    DarkMageMale = 85, "Dark Mage";
    DarkMageFemale = 86, "Dark Mage";
    DarkKnightMale = 87, "Dark Knight";
    DarkKnightFemale = 88, "Dark Knight";
    StrategistMale = 89, "Strategist";
    StrategistFemale = 90, "Strategist";
    TroubadourMale = 91, "Troubadour";
    TroubadourFemale = 92, "Troubadour";
    Butler = 93, "Butler";
    Maid = 94, "Maid";
    WolfskinMale = 95, "Wolfskin";
    WolfskinFemale = 96, "Wolfskin";
    WolfssegnerMale = 97, "Wolfssegner";
    WolfssegnerFemale = 98, "Wolfssegner";
    KitsuneMale = 99, "Kitsune";
    KitsuneFemale = 100, "Kitsune";
    NineTailsMale = 101, "Nine-Tails";
    NineTailsFemale = 102, "Nine-Tails";
    Songstress = 103, "Songstress";
    VillagerMale = 104, "Villager";
    VillagerFemale = 105, "Villager";
    Lancer = 106, "Lancer";
    Faceless = 107, "Faceless";
    Stoneborn = 108, "Stoneborn";
    Automaton = 109, "Automaton";
    AstralDragon = 110, "Astral Dragon";
    FeralDragonMale = 111, "Feral Dragon";
    FeralDragonFemale = 112, "Feral Dragon";
    BlightDragon = 113, "Blight Dragon";
    SilentDragon = 114, "Silent Dragon";
    SilentDragon2 = 115, "Silent Dragon";
    NohrianKing = 116, "Nohrian King";
    EmptyVessel = 117, "Empty Vessel";
    DreadFighterMale = 118, "Dread Fighter";
    DreadFighterFemale = 119, "Dread Fighter";
    DarkFalconMale = 120, "Dark Falcon";
    DarkFalconFemale = 121, "Dark Falcon";
    Ballistician = 122, "Ballistician";
    Witch = 123, "Witch";
    Lodestar = 124, "Lodestar";
    Vanguard = 125, "Vanguard";
    GreatLord = 126, "Great Lord";
    Grandmaster = 127, "Grandmaster";
  }
}

impl Class {
  /// Returns where it is on the way from base to advanced classes.
  #[must_use]
  pub const fn kind(self) -> Kind {
    line::of(self).kind
  }

  /// Returns whether only enemies have it.
  #[must_use]
  pub const fn is_enemy_only(self) -> bool {
    matches!(self.kind(), Kind::Enemy)
  }

  /// Returns the gender of the units that can have it, or `None` for the
  /// classes of enemies.
  #[must_use]
  pub const fn gender(self) -> Option<character::Gender> {
    let line = line::of(self);
    match (line.kind, line.male) {
      (Kind::Enemy, _) => None,
      (_, Some(male)) if male.id().0 == self.id().0 => {
        Some(character::Gender::Male)
      }
      _ => Some(character::Gender::Female),
    }
  }

  /// Returns the same class for units of a gender, if there is one.
  #[must_use]
  pub const fn for_gender(self, gender: character::Gender) -> Option<Self> {
    match gender {
      character::Gender::Male => line::of(self).male,
      character::Gender::Female => line::of(self).female,
    }
  }

  /// Returns whether its units can use a kind of weapon.
  ///
  /// Each weapon also needs a certain rank, which fedit doesn't know.
  #[must_use]
  pub fn can_use(self, kind: item::WeaponKind) -> bool {
    line::of(self).weapons.contains(&kind)
  }

  /// Returns the HP it adds to a unit's own.
  #[must_use]
  pub const fn base_hp(self) -> u8 {
    line::of(self).base_hp
  }

  /// Returns the most HP a unit can have in it, without skills.
  #[must_use]
  pub const fn max_hp(self) -> u8 {
    line::of(self).max_hp
  }

  /// Returns the highest level its units can reach without Eternal Seals.
  ///
  /// Special classes go up to 40, and so do those of a few bosses.
  #[must_use]
  pub const fn level_limit(self) -> u8 {
    match (self.kind(), self) {
      (Kind::Special, _)
      | (_, Self::BlightDragon | Self::NohrianKing | Self::EmptyVessel) => 40,
      _ => 20,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn no_class_has_a_higher_base_hp() {
    let highest = Class::ALL.iter().map(|class| class.base_hp()).max();
    assert_eq!(highest, Some(MAX_BASE_HP), "the constant is up to date");
  }
}
