//! Facts about each class.
//!
//! The HP numbers and weapons are those that Serenes Forest lists under
//! <https://serenesforest.net/fire-emblem-fates/>. In every public save that no
//! other editor changed, they add up to the HP that the game stored.

use crate::class::Class;
use crate::class::Kind;
use crate::item::WeaponKind;

/// A class, whichever the gender.
#[derive(Clone, Copy, Debug)]
pub(super) struct Line {
  /// The version for men, if there is one.
  pub(super) male: Option<Class>,
  /// The version for women, if there is one.
  pub(super) female: Option<Class>,
  /// Where it is on the way from base to advanced classes.
  pub(super) kind: Kind,
  /// Weapons it can use.
  pub(super) weapons: &'static [WeaponKind],
  /// HP it adds to a unit's own.
  pub(super) base_hp: u8,
  /// Most HP a unit can have in it.
  pub(super) max_hp: u8,
}

/// Defines the classes, as versions for men and women where there are both.
macro_rules! lines {
  ($(
    $($male:ident)? / $($female:ident)?:
    $kind:ident [$($weapon:ident)*] $base_hp:literal to $max_hp:literal;
  )*) => {
    /// Returns the facts about a class.
    pub(super) const fn of(class: Class) -> Line {
      match class {
        $($(| Class::$male)? $(| Class::$female)? => Line {
          male: lines!(@version $($male)?),
          female: lines!(@version $($female)?),
          kind: Kind::$kind,
          weapons: &[$(WeaponKind::$weapon),*],
          base_hp: $base_hp,
          max_hp: $max_hp,
        },)*
      }
    }
  };
  (@version) => { None };
  (@version $class:ident) => { Some(Class::$class) };
}

lines! {
  NohrPrince / NohrPrincess: Base [Sword Dragonstone] 17 to 40;
  CavalierMale / CavalierFemale: Base [Sword Lance] 17 to 40;
  KnightMale / KnightFemale: Base [Lance] 19 to 45;
  FighterMale / FighterFemale: Base [Axe] 19 to 45;
  MercenaryMale / MercenaryFemale: Base [Sword] 17 to 40;
  OutlawMale / OutlawFemale: Base [Bow] 16 to 35;
  WyvernRiderMale / WyvernRiderFemale: Base [Axe] 17 to 40;
  DarkMageMale / DarkMageFemale: Base [Tome] 16 to 35;
  TroubadourMale / TroubadourFemale: Base [Staff] 15 to 35;
  WolfskinMale / WolfskinFemale: Base [Beaststone] 19 to 45;
  SamuraiMale / SamuraiFemale: Base [Sword] 17 to 40;
  OniSavageMale / OniSavageFemale: Base [Axe] 18 to 45;
  SpearFighterMale / SpearFighterFemale: Base [Lance] 17 to 40;
  DivinerMale / DivinerFemale: Base [Tome] 15 to 35;
  Monk / ShrineMaiden: Base [Staff] 16 to 35;
  SkyKnightMale / SkyKnightFemale: Base [Lance] 16 to 35;
  ArcherMale / ArcherFemale: Base [Bow] 17 to 40;
  NinjaMale / NinjaFemale: Base [Shuriken] 16 to 35;
  ApothecaryMale / ApothecaryFemale: Base [Bow] 18 to 45;
  KitsuneMale / KitsuneFemale: Base [Beaststone] 16 to 40;
  VillagerMale / VillagerFemale: Base [Lance] 17 to 35;

  NohrNobleMale / NohrNobleFemale: Advanced [Sword Tome Dragonstone] 18 to 60;
  PaladinMale / PaladinFemale: Advanced [Sword Lance] 19 to 60;
  GreatKnightMale / GreatKnightFemale: Advanced [Sword Lance Axe] 21 to 65;
  GeneralMale / GeneralFemale: Advanced [Lance Axe] 22 to 70;
  BerserkerMale / BerserkerFemale: Advanced [Axe] 24 to 70;
  HeroMale / HeroFemale: Advanced [Sword Axe] 20 to 60;
  BowKnightMale / BowKnightFemale: Advanced [Sword Bow] 18 to 55;
  AdventurerMale / AdventurerFemale: Advanced [Bow Staff] 17 to 50;
  WyvernLordMale / WyvernLordFemale: Advanced [Lance Axe] 19 to 60;
  MaligKnightMale / MaligKnightFemale: Advanced [Axe Tome] 18 to 55;
  SorcererMale / SorcererFemale: Advanced [Tome] 17 to 50;
  DarkKnightMale / DarkKnightFemale: Advanced [Sword Tome] 19 to 55;
  StrategistMale / StrategistFemale: Advanced [Tome Staff] 16 to 45;
  Butler / Maid: Advanced [Shuriken Staff] 18 to 50;
  WolfssegnerMale / WolfssegnerFemale: Advanced [Beaststone] 22 to 65;
  HoshidoNobleMale / HoshidoNobleFemale:
    Advanced [Sword Staff Dragonstone] 19 to 60;
  SwordmasterMale / SwordmasterFemale: Advanced [Sword] 18 to 55;
  MasterOfArmsMale / MasterOfArmsFemale: Advanced [Sword Lance Axe] 20 to 65;
  OniChieftainMale / OniChieftainFemale: Advanced [Axe Tome] 19 to 60;
  BlacksmithMale / BlacksmithFemale: Advanced [Sword Axe] 21 to 65;
  SpearMasterMale / SpearMasterFemale: Advanced [Lance] 18 to 60;
  BasaraMale / BasaraFemale: Advanced [Lance Tome] 20 to 65;
  OnmyojiMale / OnmyojiFemale: Advanced [Tome Staff] 16 to 45;
  GreatMaster /: Advanced [Lance Staff] 19 to 55;
  / Priestess: Advanced [Bow Staff] 19 to 50;
  FalconKnightMale / FalconKnightFemale: Advanced [Lance Staff] 18 to 55;
  KinshiKnightMale / KinshiKnightFemale: Advanced [Lance Bow] 17 to 50;
  SniperMale / SniperFemale: Advanced [Bow] 19 to 55;
  MasterNinjaMale / MasterNinjaFemale: Advanced [Sword Shuriken] 17 to 55;
  MechanistMale / MechanistFemale: Advanced [Shuriken Bow] 18 to 60;
  MerchantMale / MerchantFemale: Advanced [Lance Bow] 20 to 65;
  NineTailsMale / NineTailsFemale: Advanced [Beaststone] 19 to 55;

  / Songstress: Special [Lance] 16 to 45;
  DreadFighterMale / DreadFighterFemale: Special [Sword Axe Shuriken] 19 to 55;
  DarkFalconMale / DarkFalconFemale: Special [Lance Tome] 17 to 45;
  Ballistician /: Special [Bow] 18 to 50;
  / Witch: Special [Tome] 17 to 50;
  Lodestar /: Special [Sword] 19 to 60;
  Vanguard /: Special [Sword Axe] 21 to 65;
  / GreatLord: Special [Sword Lance] 18 to 60;
  Grandmaster /: Special [Sword Tome] 18 to 55;

  Lancer /: Enemy [Lance] 17 to 60;
  Faceless /: Enemy [] 18 to 70;
  Stoneborn /: Enemy [] 20 to 70;
  Automaton /: Enemy [Bow] 16 to 60;
  AstralDragon /: Enemy [Staff] 18 to 60;
  FeralDragonMale / FeralDragonFemale: Enemy [] 17 to 60;
  BlightDragon /: Enemy [] 18 to 80;
  SilentDragon /: Enemy [] 21 to 80;
  SilentDragon2 /: Enemy [] 21 to 80;
  NohrianKing /: Enemy [Axe] 18 to 80;
  EmptyVessel /: Enemy [Axe] 19 to 80;
}
