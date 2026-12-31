//! Classes.
//!
//! The game has separate classes for men and women, so many English names
//! appear twice. Overclasses come from downloadable content.

pub(crate) mod line;

use std::fmt;

use crate::character::Gender;
use crate::item::WeaponKind;
use crate::named;

named::named! {
  /// The ID of a class.
  ClassId;

  /// A class.
  ///
  /// Every ID was found in a real save, so classes no public save holds are
  /// missing. Those are the ones of male villagers and of female cavaliers, and
  /// most classes that only enemies have. "Balrog" is a translation of the label, not a name the English
  /// game is known to use.
  Class {
    VillagerFemale = 0x5C88_8627_DC98_1A83, "Villager", "JID_村人女";
    MercenaryMale = 0x7004_B162_0829_405A, "Mercenary", "JID_傭兵男";
    MyrmidonMale = 0x51F6_019A_C3C9_F466, "Myrmidon", "JID_剣士男";
    DreadFighterMale = 0xCA8D_7B9A_AB17_CF52, "Dread Fighter", "JID_魔戦士男";
    FighterMale = 0x5DA1_786E_DE26_F292, "Fighter", "JID_戦士男";
    HeroMale = 0x6E69_3344_04E7_045A, "Hero", "JID_勇者男";
    SoldierMale = 0x6F77_75A1_4A1B_FE0F, "Soldier", "JID_ソルジャー男";
    KnightMale = 0x6D88_681E_C2F3_12A6, "Knight", "JID_アーマー男";
    BaronMale = 0xF27B_FF58_0992_DBF6, "Baron", "JID_バロン男";
    CavalierMale = 0xBF1E_6D5C_8858_C04A, "Cavalier", "JID_ナイト男";
    PaladinMale = 0x0CCB_8AB7_9900_A689, "Paladin", "JID_パラディン男";
    PaladinFemale = 0x0CCB_8987_9900_A547, "Paladin", "JID_パラディン女";
    GoldKnightMale = 0xC6F1_8533_7EDF_41BD, "Gold Knight", "JID_ゴールドナイト男";
    GoldKnightFemale = 0xC6F1_8403_7EDF_407B, "Gold Knight", "JID_ゴールドナイト女";
    ArcherMale = 0x2677_FF21_2301_E9E3, "Archer", "JID_アーチャー男";
    SniperMale = 0x9A4C_0ED4_B872_8FB2, "Sniper", "JID_スナイパー男";
    BowKnightMale = 0xF3A4_A2D6_F228_B638, "Bow Knight", "JID_ボウナイト男";
    PegasusKnightFemale = 0x9C57_DE50_13D7_629C, "Pegasus Knight", "JID_ペガサスナイト女";
    FalconKnightFemale = 0x9AD8_94A1_C165_42D7, "Falcon Knight", "JID_ファルコンナイト女";
    MageMale = 0xCCCF_3F43_B1AF_0EDD, "Mage", "JID_魔道士男";
    MageFemale = 0xCCCF_3E13_B1AF_0D9B, "Mage", "JID_魔道士女";
    SageMale = 0x5329_C0D5_C63B_DC39, "Sage", "JID_賢者男";
    PriestessFemale = 0x63E3_53F6_EADB_FD20, "Priestess", "JID_神官女";
    PriestessCelica = 0x63E3_5345_EADB_FC27, "Priestess", "JID_神官セ";
    PrincessFemale = 0x85FE_6A18_2411_A5E8, "Princess", "JID_プリンセス女";
    ClericFemale = 0xC680_515F_3B5A_7069, "Cleric", "JID_シスター女";
    Saint = 0x95CE_1EEB_5F57_03F9, "Saint", "JID_聖女";
    Boy = 0x6177_8349_E49A_F9F7, "Boy", "JID_子供男";
    Girl = 0x6177_8219_E49A_F8B5, "Girl", "JID_子供女";
    Conqueror = 0xA3A3_3AA9_5D00_64D9, "Conqueror", "JID_OCアルム男";
    Rigain = 0xCE13_E19B_4C22_F681, "Rigain", "JID_OCセリカ女";
    YashaMale = 0xFD2F_D2EE_797D_53D0, "Yasha", "JID_OC魔戦士男";
    SpartanMale = 0x251E_56AC_D7F8_6074, "Spartan", "JID_OCバロン男";
    SkogulMale = 0x1FC1_4887_50BB_907B, "Skogul", "JID_OCゴールドナイト男";
    SkogulFemale = 0x1FC1_4757_50BB_8F39, "Skogul", "JID_OCゴールドナイト女";
    OliphantierMale = 0xD3E3_302A_042D_40D6, "Oliphantier", "JID_OCボウナイト男";
    HarrierFemale = 0xFEC4_D2F5_0486_58E5, "Harrier", "JID_OCファルコンナイト女";
    GuruMale = 0xB361_DD29_EEF6_8EE7, "Guru", "JID_OC賢者男";
    Enchantress = 0xC41B_704A_1396_AFCE, "Enchantress", "JID_OC神官女";
    Exemplar = 0xA849_403F_FD32_2057, "Exemplar", "JID_OC聖女";
    IllusoryMarth = 0xD2FA_AE37_40C3_4297, "Illusory Hero", "JID_幻影マルス";
    IllusoryIke = 0xCFAF_DEA9_3A13_4209, "Illusory Hero", "JID_幻影アイク";
    IllusoryLucina = 0xC5AB_4AD7_25BE_B6EF, "Illusory Hero", "JID_幻影ルキナ";
    IllusoryRobin = 0xC5AB_E022_25BF_8BFA, "Illusory Hero", "JID_幻影ルフレ";
    IllusoryCorrinMale = 0x748E_D03C_DB90_3F50, "Illusory Hero", "JID_幻影カムイ男";
    IllusoryCorrinFemale = 0x748E_CF0C_DB90_3E0E, "Illusory Hero", "JID_幻影カムイ女";
    IllusoryRoy = 0x7526_914A_A406_5A18, "Illusory Hero", "JID_幻影ロイ";
    Bonewalker = 0x3C3B_0A58_FC89_4B66, "Bonewalker", "JID_スケルトン";
    Entombed = 0x4F5A_EE89_B879_7537, "Entombed", "JID_マミー";
    EntombedPoison = 0xE459_62DB_8183_C323, "Entombed", "JID_マミー毒";
    Balrog = 0xF25F_B7E4_0959_87B8, "Balrog", "JID_バルログ";
    FellDragon = 0x95CD_A7DF_5F56_19F1, "Fell Dragon", "JID_邪竜";
  }
}

impl Class {
  /// Returns why it can't be given to a unit, or `None` if it can.
  #[must_use]
  pub const fn restriction(self) -> Option<Restriction> {
    match self {
      Self::Bonewalker
      | Self::Entombed
      | Self::EntombedPoison
      | Self::Balrog
      | Self::FellDragon => Some(Restriction::Enemy),
      Self::Boy | Self::Girl => Some(Restriction::Story),
      Self::Conqueror
      | Self::Rigain
      | Self::YashaMale
      | Self::SpartanMale
      | Self::SkogulMale
      | Self::SkogulFemale
      | Self::OliphantierMale
      | Self::HarrierFemale
      | Self::GuruMale
      | Self::Enchantress
      | Self::Exemplar
      | Self::IllusoryMarth
      | Self::IllusoryIke
      | Self::IllusoryLucina
      | Self::IllusoryRobin
      | Self::IllusoryCorrinMale
      | Self::IllusoryCorrinFemale
      | Self::IllusoryRoy => Some(Restriction::Extra),
      _ => None,
    }
  }

  /// Returns whether only enemies have it.
  #[must_use]
  pub const fn is_enemy_only(self) -> bool {
    matches!(self.restriction(), Some(Restriction::Enemy))
  }

  /// Returns the gender of the units that can have it, or `None` for the
  /// classes of enemies and for a hero whose gender isn't known.
  #[must_use]
  pub const fn gender(self) -> Option<Gender> {
    match self {
      Self::VillagerFemale
      | Self::PaladinFemale
      | Self::GoldKnightFemale
      | Self::PegasusKnightFemale
      | Self::FalconKnightFemale
      | Self::MageFemale
      | Self::PriestessFemale
      | Self::PriestessCelica
      | Self::PrincessFemale
      | Self::ClericFemale
      | Self::Saint
      | Self::Girl
      | Self::Rigain
      | Self::SkogulFemale
      | Self::HarrierFemale
      | Self::Enchantress
      | Self::Exemplar
      | Self::IllusoryLucina
      | Self::IllusoryCorrinFemale => Some(Gender::Female),
      Self::IllusoryRobin => None,
      _ if self.is_enemy_only() => None,
      _ => Some(Gender::Male),
    }
  }

  /// Returns the same class for units of a gender, if there is one.
  #[must_use]
  pub const fn for_gender(self, gender: Gender) -> Option<Self> {
    match (self, gender) {
      (Self::PaladinMale | Self::PaladinFemale, Gender::Male) => {
        Some(Self::PaladinMale)
      }
      (Self::PaladinMale | Self::PaladinFemale, Gender::Female) => {
        Some(Self::PaladinFemale)
      }
      (Self::GoldKnightMale | Self::GoldKnightFemale, Gender::Male) => {
        Some(Self::GoldKnightMale)
      }
      (Self::GoldKnightMale | Self::GoldKnightFemale, Gender::Female) => {
        Some(Self::GoldKnightFemale)
      }
      (Self::MageMale | Self::MageFemale, Gender::Male) => Some(Self::MageMale),
      (Self::MageMale | Self::MageFemale, Gender::Female) => {
        Some(Self::MageFemale)
      }
      (Self::SkogulMale | Self::SkogulFemale, Gender::Male) => {
        Some(Self::SkogulMale)
      }
      (Self::SkogulMale | Self::SkogulFemale, Gender::Female) => {
        Some(Self::SkogulFemale)
      }
      _ => match (self.gender(), gender) {
        (Some(Gender::Male), Gender::Male)
        | (Some(Gender::Female), Gender::Female) => Some(self),
        _ => None,
      },
    }
  }

  /// Returns the classes that it promotes to, or nothing for the last one.
  ///
  /// Dread Fighters can become villagers again, but no public save has a male
  /// villager to take the ID from.
  #[must_use]
  pub const fn promotions(self) -> &'static [Self] {
    match self {
      Self::VillagerFemale => &[
        Self::PegasusKnightFemale,
        Self::MageFemale,
        Self::ClericFemale,
      ],
      Self::MercenaryMale => &[Self::MyrmidonMale],
      Self::MyrmidonMale => &[Self::DreadFighterMale],
      Self::DreadFighterMale => &[Self::YashaMale],
      Self::FighterMale => &[Self::HeroMale],
      Self::HeroMale => &[Self::Conqueror],
      Self::SoldierMale => &[Self::KnightMale],
      Self::KnightMale => &[Self::BaronMale],
      Self::BaronMale => &[Self::SpartanMale],
      Self::CavalierMale => &[Self::PaladinMale],
      Self::PaladinMale => &[Self::GoldKnightMale],
      Self::PaladinFemale => &[Self::GoldKnightFemale],
      Self::GoldKnightMale => &[Self::SkogulMale],
      Self::GoldKnightFemale => &[Self::SkogulFemale],
      Self::ArcherMale => &[Self::SniperMale],
      Self::SniperMale => &[Self::BowKnightMale],
      Self::BowKnightMale => &[Self::OliphantierMale],
      Self::PegasusKnightFemale => &[Self::FalconKnightFemale],
      Self::FalconKnightFemale => &[Self::HarrierFemale],
      Self::MageMale => &[Self::SageMale],
      Self::MageFemale => &[Self::PriestessFemale],
      Self::SageMale => &[Self::GuruMale],
      Self::PriestessFemale => &[Self::Enchantress],
      Self::PriestessCelica => &[Self::PrincessFemale],
      Self::PrincessFemale => &[Self::Rigain],
      Self::ClericFemale => &[Self::Saint],
      Self::Saint => &[Self::Exemplar],
      _ => &[],
    }
  }

  /// Returns whether units of this class can use a kind of weapon.
  ///
  /// Mages, clerics and those they promote to use none. Neither do monsters and
  /// the heroes from other games, as far as fedit knows.
  #[must_use]
  pub fn can_use(self, kind: WeaponKind) -> bool {
    let own = match self {
      Self::VillagerFemale
      | Self::MercenaryMale
      | Self::MyrmidonMale
      | Self::DreadFighterMale
      | Self::YashaMale
      | Self::Boy
      | Self::FighterMale
      | Self::HeroMale
      | Self::Conqueror
      | Self::PriestessFemale
      | Self::PriestessCelica
      | Self::PrincessFemale
      | Self::Rigain
      | Self::Enchantress => WeaponKind::Sword,
      Self::SoldierMale
      | Self::KnightMale
      | Self::BaronMale
      | Self::SpartanMale
      | Self::CavalierMale
      | Self::PaladinMale
      | Self::PaladinFemale
      | Self::GoldKnightMale
      | Self::GoldKnightFemale
      | Self::SkogulMale
      | Self::SkogulFemale
      | Self::PegasusKnightFemale
      | Self::FalconKnightFemale
      | Self::HarrierFemale => WeaponKind::Lance,
      Self::ArcherMale
      | Self::SniperMale
      | Self::BowKnightMale
      | Self::OliphantierMale => WeaponKind::Bow,
      _ => return false,
    };
    own == kind
  }
}

/// Why a class can't be given to a unit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Restriction {
  /// Only enemies have it.
  Enemy,
  /// Only the children in the prologue have it.
  Story,
  /// It isn't part of the base game, such as the overclasses. A unit that is
  /// given one shows up with an unknown class in the game, which then says that
  /// the downloaded content is damaged. A player reports that in
  /// <https://gbatemp.net/threads/research-fe-sov-save-discussion.471890/page-4>.
  Extra,
}

impl fmt::Display for Restriction {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.pad(match self {
      Self::Enemy => "only enemies have it",
      Self::Story => "it belongs to the story",
      Self::Extra => "it isn't part of the base game",
    })
  }
}
