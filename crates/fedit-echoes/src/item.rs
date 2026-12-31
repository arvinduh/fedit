//! Items: weapons, shields, rings, provisions and keepsakes.

use std::fmt;

use crate::art::Art;
use crate::character::Character;
use crate::named;

/// Defines the items, each with its number, ID, name and label.
macro_rules! items {
  ($(
    $variant:ident = $number:literal, $id:literal, $text:literal
      $(, $label:literal)?;
  )*) => {
    named::named! {
      /// The ID of an item.
      ItemId;

      /// An item, in the order the game numbers them.
      ///
      /// Every ID was found in a real save, so items no public save holds are
      /// missing. The five without a label were named by their place in that
      /// order, which matches the published item lists.
      Item {
        $($variant = $id, $text $(, $label)?;)*
      }
    }

    impl Item {
      /// Returns its place in the game's own item list.
      ///
      /// Some downloadable items share a number.
      #[must_use]
      pub const fn number(self) -> u16 {
        match self {
          $(Self::$variant => $number,)*
        }
      }
    }
  };
}

items! {
  IronSword = 3, 0x740C_1C2E_E28F_D38A, "Iron Sword", "IID_鉄の剣";
  SteelSword = 4, 0x6C10_CC1D_CE57_B125, "Steel Sword", "IID_鋼の剣";
  SilverSword = 5, 0x602C_F745_B4DF_7A81, "Silver Sword", "IID_銀の剣";
  BraveSword = 6, 0x712E_2760_D1E4_1820, "Brave Sword", "IID_勇者の剣";
  ShadowSword = 7, 0x7901_FCF1_926F_1209, "Shadow Sword", "IID_暗黒の剣";
  LightningSword = 8, 0xC861_3853_156B_1EAD, "Lightning Sword", "IID_いかづちの剣";
  BlessedSword = 9, 0x9716_E01A_446C_1E88, "Blessed Sword", "IID_聖なる剣";
  RoyalSword = 10, 0x74E1_1A26_1CF3_318C, "Royal Sword", "IID_王家の剣";
  Falchion = 11, 0x3BDF_9F9A_DF2A_98FC, "Falchion", "IID_ファルシオン";
  Astra = 12, 0x2DEF_F00F_44FA_AAAF, "Astra", "IID_流星";
  GoldenDagger = 13, 0xD583_414B_9DEB_D211, "Golden Dagger", "IID_黄金の短剣";
  Zweihander = 14, 0xAF85_0E9A_B696_845C, "Zweihänder", "IID_ツヴァイハンダー";
  Ladyblade = 15, 0x1FAE_5EFE_C2B7_456C, "Ladyblade", "IID_レディソード";
  Mercurius = 16, 0x801D_268B_2278_C3BB, "Mercurius", "IID_メリクルソード";
  BelovedZofia = 17, 0x7D9B_0909_1000_3B85, "Beloved Zofia", "IID_宝剣ソフィア";
  Ilwoon = 18, 0x85D0_8A8F_CF5C_8843, "Ilwoon", "IID_イルウーン";
  Rapier = 19, 0x0CAB_CBF2_1D8B_7F60, "Rapier", "IID_レイピア";
  IronLance = 21, 0x740C_1CB8_E28F_D432, "Iron Lance", "IID_鉄の槍";
  SteelLance = 22, 0x6C10_CCA7_CE57_B1CD, "Steel Lance", "IID_鋼の槍";
  SilverLance = 23, 0x602C_F7CF_B4DF_7B29, "Silver Lance", "IID_銀の槍";
  Javelin = 24, 0x65A0_5FDB_C1F1_D52D, "Javelin", "IID_手やり";
  Ridersbane = 25, 0x0824_6EEE_FD6F_793C, "Ridersbane", "IID_ナイトキラー";
  BlessedLance = 26, 0x9716_E0A4_446C_1F30, "Blessed Lance", "IID_聖なる槍";
  Gradivus = 27, 0xF9C1_3C46_8A7C_ED68, "Gradivus", "IID_グラディウス";
  Sol = 28, 0x2DED_7B0B_44F6_6991, "Sol", "IID_太陽";
  DumasLance = 29, 0x2215_E231_F575_2BD3, "Duma's Lance", "IID_ドーマの槍";
  EmperorLance = 30, 0x9D74_D7E5_C90F_B6CF, "Emperor Lance", "IID_皇帝の槍";
  Kriemhild = 31, 0x74DB_52A5_2EB4_481F, "Kriemhild", "IID_クリムヒルド";
  Rhomphaia = 32, 0xD284_E5EE_74B6_7CA0, "Rhomphaia", "IID_ロムファイア";
  Saunion = 33, 0xCFAD_01AB_C1DD_618B, "Saunion", "IID_サウニオン";
  DevilAxe = 36, 0x0B93_AD33_61DC_6F8D, "Devil Axe", "IID_デビルアクス";
  IronBow = 38, 0x740C_1CF6_E28F_D44C, "Iron Bow", "IID_鉄の弓";
  SteelBow = 39, 0x6C10_CCE5_CE57_B1E7, "Steel Bow", "IID_鋼の弓";
  SilverBow = 40, 0x602C_F80D_B4DF_7B43, "Silver Bow", "IID_銀の弓";
  BlessedBow = 41, 0x9716_E0E2_446C_1F4A, "Blessed Bow", "IID_聖なる弓";
  Luna = 42, 0x2DEA_7F26_44F1_8974, "Luna", "IID_月光";
  Parthia = 43, 0x979B_896F_66FE_FEA7, "Parthia", "IID_パルティア";
  MilasBow = 44, 0x040F_D597_999E_9CBF, "Mila's Bow", "IID_ミラの弓";
  Longbow = 45, 0x2DED_D3B1_44F7_0845, "Longbow", "IID_長弓";
  KillerBow = 46, 0x5039_B07E_E883_9732, "Killer Bow", "IID_キラーボウ";
  RadiantBow = 47, 0x672D_378B_6B6B_91D1, "Radiant Bow", "IID_シャイニングボウ";
  LeatherShield = 129, 0x669D_B584_C145_CB5C, "Leather Shield", "IID_革の盾";
  IronShield = 130, 0x740C_1C78_E28F_D3E6, "Iron Shield", "IID_鉄の盾";
  SteelShield = 131, 0x6C10_CC67_CE57_B181, "Steel Shield", "IID_鋼の盾";
  RionShield = 132, 0x02BB_8F32_16BE_5BDA, "Rion Shield", "IID_リオン家の盾";
  FugueShield = 133, 0xA57E_7628_6609_F134, "Fugue Shield", "IID_フーガ家の盾";
  SilverShield = 134, 0x602C_F78F_B4DF_7ADD, "Silver Shield", "IID_銀の盾";
  BlessedShield = 135, 0x9716_E064_446C_1EE4, "Blessed Shield", "IID_聖なる盾";
  Dracoshield = 136, 0x7210_CE54_E138_A89A, "Dracoshield", "IID_竜の盾";
  HexlockShield = 137, 0x34EA_1B98_1D5B_F8A2, "Hexlock Shield", "IID_魔封じの盾";
  EmperorShield = 138, 0x9D74_D7A5_C90F_B683, "Emperor Shield", "IID_皇帝の盾";
  DumasShield = 139, 0x2215_E1F1_F575_2B87, "Duma's Shield", "IID_ドーマの盾";
  RoyalShield = 140, 0x74E1_1A70_1CF3_31E8, "Royal Shield", "IID_王家の盾";
  BlessedRing = 142, 0x2CE3_6DD9_E635_7A3D, "Blessed Ring", "IID_聖なる指輪";
  AngelRing = 143, 0xAFAC_1309_F370_63EF, "Angel Ring", "IID_天使の指輪";
  SpeedRing = 144, 0x4137_B5F9_D99E_7B8B, "Speed Ring", "IID_速さの指輪";
  MageRing = 145, 0xD6C6_13BF_6C8E_99CD, "Mage Ring", "IID_魔道の指輪";
  PrayerRing = 146, 0xAC54_1A4E_3CBD_0164, "Prayer Ring", "IID_祈りの指輪";
  GrimoireRing = 147, 0x58EF_1C05_A4D3_7F95, "Grimoire Ring", "IID_奥義書";
  CoralRing = 148, 0xB7A0_B9DE_3968_B9BC, "Coral Ring", "IID_サンゴの指輪";
  MilasRing = 149, 0x3F72_094E_8136_60EA, "Mila's Ring", "IID_ミラの指輪";
  AnimusRing = 150, 0xFFFC_4ABB_8877_F195, "Animus Ring", "IID_怨嗟の指輪";
  DemonRing = 151, 0x13E4_76DC_2599_9888, "Demon Ring", "IID_悪魔の指輪";
  KeepsakeRing = 152, 0xB9B3_FD3E_D7AF_37CE, "Keepsake Ring", "IID_形見の指輪";
  HandmadeDoll = 153, 0xD46C_D76C_0EA9_18C8, "Handmade Doll", "IID_お土産の人形";
  DragonScale = 155, 0x310F_FE3B_E8F9_3693, "Dragon Scale", "IID_竜のうろこ";
  BearCarving = 158, 0xCFC0_DD84_2A32_B956, "Bear Carving", "IID_木彫りのクマ";
  MilaCarving = 159, 0xCFC1_90C0_2A33_B912, "Mila Carving", "IID_木彫りのミラ";
  DumaCarving = 160, 0xE46C_7898_AC26_5240, "Duma Carving", "IID_木彫りのドーマ";
  CoralFragment = 161, 0x327E_7B8F_B85B_CC73, "Coral Fragment", "IID_サンゴのかけら";
  BlackPearl = 162, 0x5F62_188F_B497_8F27, "Black Pearl", "IID_黒真珠";
  GargoyleEar = 163, 0x1220_DAB9_0F6E_F7CD, "Gargoyle Ear", "IID_ガーゴイルの耳";
  RedTricorn = 165, 0x1ECA_D16B_BE23_73E5, "Red Tricorn", "IID_赤い三角帽子";
  DubiousMask = 166, 0xE22B_DAA2_92BF_00F0, "Dubious Mask", "IID_怪しい仮面";
  DumasHelm = 167, 0x2215_E169_F575_2AE1, "Duma's Helm", "IID_ドーマの兜";
  MilasDiadem = 168, 0x2A4C_8114_FE3B_F210, "Mila's Diadem", "IID_ミラの髪飾り";
  Ale = 169, 0x5817_1B81_9F19_3071, "Ale", "IID_エール";
  LeftoverAle = 170, 0x90EA_C504_E31F_F2C0, "Leftover Ale", "IID_のみかけのエール";
  Soup = 171, 0x5906_ABFD_A0FF_595D, "Soup", "IID_スープ";
  ColdSoup = 172, 0xBEBD_A6C6_FB94_D782, "Cold Soup", "IID_さめたスープ";
  Wine = 173, 0x6CDD_84FF_D551_74E1, "Wine", "IID_葡萄酒";
  Garlic = 174, 0x396B_6A63_6689_2681, "Garlic", "IID_にんにく";
  RamWine = 175, 0x7522_8A0C_07A9_0DB6, "Ram Wine", "IID_ラムの葡萄酒";
  DrinkingWater = 176, 0x5C52_CA3C_AB0B_4316, "Drinking Water", "IID_飲み水";
  DumaMoss = 177, 0xF422_B33A_9F90_C522, "Duma Moss", "IID_ドーマのコケ";
  Herring = 178, 0x5A05_2825_A303_8A69, "Herring", "IID_ニシン";
  DagonFillet = 179, 0xEA6F_980B_7B31_F917, "Dagon Fillet", "IID_ダゴンのきりみ";
  Yogurt = 180, 0x6CA5_41E8_D432_E126, "Yogurt", "IID_発酵乳";
  MedicinalSyrup = 181, 0xB772_8F94_FE40_964E, "Medicinal Syrup";
  Orange = 182, 0x108F_74EE_F0B4_71B4, "Orange", "IID_オレンジ";
  ExoticSpice = 183, 0x641B_B411_2EE7_9EE1, "Exotic Spice", "IID_異国のスパイス";
  Sausage = 184, 0x2CF5_1B13_3079_95FB, "Sausage", "IID_ソーセージ";
  DriedShieldfish = 185, 0x2958_2600_E31E_06FE, "Dried Shieldfish";
  Carrot = 186, 0x396B_2354_6688_C12A, "Carrot", "IID_にんじん";
  Butter = 187, 0x5A4B_BC3C_A392_B264, "Butter", "IID_バター";
  Honey = 188, 0x0A44_0B5E_C4AB_359C, "Honey", "IID_はちみつ";
  Ham = 189, 0x2DE9_AF23_44EF_40CD, "Ham", "IID_ハム";
  Bread = 190, 0x2DE9_B6B8_44EF_4B92, "Bread", "IID_パン";
  LeftoverBread = 191, 0xF835_F40D_0442_06C7, "Leftover Bread", "IID_かじったパン";
  BreadPiece = 192, 0xB164_3E7B_B48E_251D, "Bread Piece", "IID_パンのかけら";
  HardBread = 193, 0x42C6_207A_3BE4_5C58, "Hard Bread", "IID_かたいパン";
  DriedMeat = 194, 0x8481_9C37_EEB3_5A95, "Dried Meat", "IID_ほしにく";
  RawMeat = 195, 0x035D_418D_CB42_B9F3, "Raw Meat", "IID_なまにく";
  ManaHerbs = 196, 0xDB7E_2B04_19B6_8EC8, "Mana Herbs", "IID_マナの草";
  Flour = 197, 0x640E_E7BF_BF6C_97F5, "Flour", "IID_小麦粉";
  HoleyCheese = 198, 0xFE76_BBAD_6988_51AD, "Holey Cheese", "IID_穴あきチーズ";
  BlueCheese = 199, 0x9FD8_CF90_BB23_3854, "Blue Cheese", "IID_青カビチーズ";
  SweetCookie = 200, 0xCBA1_6D9B_6B27_C749, "Sweet Cookie", "IID_スイートクッキー";
  PegasusCheese = 201, 0x087E_A34E_BA2C_DD44, "Pegasus Cheese", "IID_聖獣のチーズ";
  Nectar = 202, 0x56BA_57D2_EEEA_5098, "Nectar", "IID_ネクタル";
  FruitOfLife = 203, 0x80A5_0AD0_FFCE_7422, "Fruit of Life", "IID_生命の木の実";
  Ambrosia = 204, 0xAF72_E616_6DA4_A548, "Ambrosia", "IID_アンブロシア";
  GoldenApple = 205, 0x5CA8_22C1_2CD3_7569, "Golden Apple", "IID_黄金のリンゴ";
  Soma = 206, 0x593F_0A08_A171_BD28, "Soma", "IID_ソーマ";
  Nethergranate = 207, 0x89AA_AA36_608A_EC46, "Nethergranate";
  CellKey = 214, 0xB8A4_370B_3E71_ECF3, "Cell Key", "IID_牢獄の鍵";
  ExaltedFalchion = 238, 0x400A_D2B2_969F_1E14, "Exalted Falchion", "IID_神剣ファルシオン";
  Ragnell = 238, 0x6EA2_193E_5418_E22C, "Ragnell", "IID_ラグネル";
  BindingBlade = 238, 0x3AB7_04D9_6479_A9E9, "Binding Blade", "IID_封印の剣";
  Yato = 238, 0x735B_8CAB_E32A_6437, "Yato", "IID_夜刀神";
  VeninEdge = 238, 0x6C3B_12A0_D2B2_FDDC, "Venin Edge", "IID_毒の剣";
  VeninLance = 239, 0x6C3B_132A_D2B2_FE84, "Venin Lance", "IID_毒の槍";
  VeninBow = 240, 0x6C3B_1368_D2B2_FE9E, "Venin Bow", "IID_毒の弓";
  SagesShield = 242, 0x2801_94FB_B09A_8003, "Sage's Shield", "IID_賢者の盾";
  Boots = 243, 0x5A9F_5587_A43C_AC97, "Boots", "IID_ブーツ";
  ElevenShield = 248, 0xF64C_45A0_8FE3_D13A, "Eleven Shield", "IID_イレブンシールド";
  AquariusShard = 400, 0x24B5_6CCB_A8D3_1139, "Aquarius Shard", "IID_星のアクエリアス";
  PiscesShard = 401, 0xD95D_B64B_BC11_69FD, "Pisces Shard", "IID_星のピスケス";
  AriesShard = 402, 0x790F_1802_C698_40AC, "Aries Shard", "IID_星のアリエス";
  TaurusShard = 403, 0x816C_37DE_2E6A_8220, "Taurus Shard", "IID_星のタウルス";
  GeminiShard = 404, 0x0F32_40DD_000B_091F, "Gemini Shard", "IID_星のジェミニ";
  CancerShard = 405, 0x5465_A108_B292_D120, "Cancer Shard", "IID_星のキャンサー";
  LeoShard = 406, 0x8650_0473_4B92_8E61, "Leo Shard", "IID_星のレオ";
  VirgoShard = 407, 0x3EDC_B308_3C12_F8A0, "Virgo Shard", "IID_星のバルゴ";
  LibraShard = 408, 0x3245_1A43_2283_0B9B, "Libra Shard", "IID_星のリブラ";
  ScorpioShard = 409, 0x155D_DEB8_2A14_62D0, "Scorpio Shard", "IID_星のスコーピオ";
  SagittariusShard = 410, 0xD05B_D820_EEF2_9DC4, "Sagittarius Shard";
  CapricornShard = 411, 0x6CE9_BBF7_5185_BF2F, "Capricorn Shard";
  StarJacinth = 412, 0x8659_B6C0_4BA2_9FF4, "Star Jacinth", "IID_星の宝珠";
  PythonsBow = 433, 0xCA52_52AC_E648_A100, "Python's Bow", "IID_パイソンの弓";
  ClairsLance = 434, 0x196D_8A0A_58D3_A010, "Clair's Lance", "IID_クレアの槍";
  ClivesLance = 435, 0x0EF9_AC7B_6E67_852F, "Clive's Lance", "IID_クレーベの槍";
  LukassShield = 436, 0xD825_4EA7_8561_8B3F, "Lukas's Shield", "IID_ルカの盾";
}

/// A kind of weapon that a unit can use, by its class.
///
/// Anyone can hold the items that aren't weapons, such as shields and rings.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WeaponKind {
  /// Swords.
  Sword,
  /// Lances.
  Lance,
  /// Axes, which only enemies use.
  Axe,
  /// Bows.
  Bow,
}

impl fmt::Display for WeaponKind {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.pad(match self {
      Self::Sword => "Sword",
      Self::Lance => "Lance",
      Self::Axe => "Axe",
      Self::Bow => "Bow",
    })
  }
}

impl WeaponKind {
  /// Every kind of weapon.
  pub const ALL: [Self; 4] = [Self::Sword, Self::Lance, Self::Axe, Self::Bow];
}

/// First number of the items that belong to the downloaded chapters.
const FIRST_DOWNLOADED: u16 = 400;

impl Item {
  /// Returns which kind of weapon it is, or `None` if it isn't one.
  #[must_use]
  pub const fn weapon_kind(self) -> Option<WeaponKind> {
    // The game keeps each kind together in its list.
    match self.number() {
      3..=19 | 238 => Some(WeaponKind::Sword),
      21..=33 | 239 | 434..=435 => Some(WeaponKind::Lance),
      36 => Some(WeaponKind::Axe),
      38..=47 | 240 | 433 => Some(WeaponKind::Bow),
      _ => None,
    }
  }

  /// Returns the highest forge level it can have, or `None` if it isn't a
  /// weapon.
  ///
  /// The limit is 0 for weapons that the smithy doesn't take. For those of
  /// downloaded chapters, it is the highest level in any public save.
  #[must_use]
  pub const fn forge_limit(self) -> Option<u8> {
    if self.weapon_kind().is_none() {
      return None;
    }
    Some(match self {
      Self::Astra
      | Self::Sol
      | Self::Luna
      | Self::Kriemhild
      | Self::DevilAxe
      | Self::VeninEdge
      | Self::VeninLance
      | Self::VeninBow
      | Self::ExaltedFalchion
      | Self::Ragnell
      | Self::BindingBlade
      | Self::Yato => 0,
      Self::Falchion
      | Self::Mercurius
      | Self::BelovedZofia
      | Self::Gradivus
      | Self::Parthia => 1,
      Self::ClairsLance => 4,
      Self::IronSword
      | Self::SteelSword
      | Self::SilverSword
      | Self::IronLance
      | Self::SteelLance
      | Self::SilverLance
      | Self::IronBow
      | Self::SteelBow
      | Self::SilverBow
      | Self::PythonsBow => 5,
      Self::ClivesLance => 6,
      _ => 3,
    })
  }

  /// Returns the combat arts it teaches, in the order the game lists them.
  ///
  /// See [`Self::unnamed_art`] for those of a few shields and a ring.
  #[must_use]
  pub const fn arts(self) -> &'static [Art] {
    match self {
      Self::IronSword => &[Art::WrathStrike, Art::Windsweep],
      Self::SteelSword => &[Art::Sunder, Art::CrosswiseCut],
      Self::SilverSword => &[Art::DuelistSword, Art::Roundhouse],
      Self::BraveSword => &[Art::Penetrate, Art::Grounder],
      Self::LightningSword => &[Art::Thunderclap, Art::Foudroyant],
      Self::RoyalSword => &[Art::Subdue, Art::DoubleLion, Art::Scendscale],
      Self::Falchion => &[Art::Scendscale],
      Self::Astra => &[Art::AstralBlade],
      Self::GoldenDagger | Self::MilasBow => &[Art::Plenitude, Art::EarthsBoon],
      Self::Zweihander => &[Art::Sunder, Art::Penetrate, Art::Tigerstance],
      Self::Ladyblade => &[Art::Hexblade, Art::Flamberge],
      Self::BelovedZofia => &[Art::Subdue, Art::Swap, Art::RagnarokOmega],
      Self::Ilwoon => &[Art::WrathStrike, Art::Lunge, Art::DeathBlow],
      Self::Rapier => &[Art::Subdue, Art::ShadowGambit, Art::Destreza],
      Self::IronLance => &[Art::HitAndRun, Art::Longearche],
      Self::SteelLance => &[Art::Armorcrush, Art::TempestLance],
      Self::SilverLance => &[Art::Mistdancer, Art::Overrun],
      Self::Sol => &[Art::SolarThrust],
      Self::DumasLance => &[Art::Vendetta],
      Self::EmperorLance => &[Art::Subdue, Art::Shove, Art::LioninePoise],
      Self::Rhomphaia => {
        &[Art::Armorcrush, Art::Knightkneeler, Art::Dragonhaze]
      }
      Self::Saunion => &[Art::Swap, Art::Defensive, Art::Archballista],
      Self::ClairsLance => &[Art::Mistdancer],
      Self::ClivesLance => &[Art::WrathStrike, Art::Armorcrush, Art::Lunge],
      Self::IronBow => &[Art::CurvedShot],
      Self::SteelBow => &[Art::HeavyDraw],
      Self::SilverBow => &[Art::WardArrow],
      Self::Luna => &[Art::LunarFlash],
      Self::Parthia => &[Art::TranceShot],
      Self::Longbow => &[Art::Encloser],
      Self::KillerBow => &[Art::HuntersVolley],
      Self::RadiantBow => &[Art::CelestialBow],
      Self::PythonsBow => &[Art::CurvedShot, Art::HeavyDraw, Art::Encloser],
      Self::LeatherShield | Self::FugueShield => &[Art::Swap],
      Self::IronShield => &[Art::Shove],
      Self::SteelShield => &[Art::Defensive],
      Self::RionShield => &[Art::Shove, Art::Defensive],
      Self::EmperorShield => &[Art::Swap, Art::Shove, Art::Defensive],
      Self::DumasShield => &[Art::Pavise],
      _ => &[],
    }
  }

  /// Returns the name of an art it teaches that isn't in [`Art`].
  ///
  /// The name comes from published lists. No unit in a public save holds one of
  /// these items, so which ID the art has isn't known.
  #[must_use]
  pub const fn unnamed_art(self) -> Option<&'static str> {
    match self {
      Self::FugueShield | Self::CoralRing => Some("Coral Cover"),
      Self::RoyalShield => Some("Earth's Kiss"),
      _ => None,
    }
  }

  /// Returns the only character who can use it, if there is one.
  #[must_use]
  pub const fn owner(self) -> Option<Character> {
    match self {
      Self::RoyalSword | Self::Falchion => Some(Character::Alm),
      Self::BelovedZofia => Some(Character::Celica),
      _ => None,
    }
  }

  /// Returns why it can't be given out, or `None` if it can.
  #[must_use]
  pub const fn restriction(self) -> Option<Restriction> {
    match self {
      Self::Falchion | Self::CellKey => Some(Restriction::Story),
      Self::ExaltedFalchion
      | Self::Ragnell
      | Self::BindingBlade
      | Self::Yato => Some(Restriction::Extra),
      _ if self.number() >= FIRST_DOWNLOADED => Some(Restriction::Extra),
      _ => None,
    }
  }
}

/// Why an item can't be given out.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Restriction {
  /// The story gives it to someone, and can count on it being there. It can't be
  /// taken away either.
  Story,
  /// It isn't part of the base game, such as those of the downloaded chapters.
  Extra,
}

impl fmt::Display for Restriction {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.pad(match self {
      Self::Story => "it belongs to the story",
      Self::Extra => "it isn't part of the base game",
    })
  }
}
