//! Characters.
//!
//! Units from the Alm army come first, then the Celica army, the downloadable
//! characters, the amiibo heroes and characters no player normally has.

use std::fmt;

use crate::named;

named::named! {
  /// The ID of a character.
  CharacterId;

  /// A character.
  ///
  /// Every ID was found in a real save, so characters no public save holds are
  /// missing. Fernand's is only part of the ID of his supports.
  Character {
    Alm = 0x05C2_8237_25C2_E7CD, "Alm", "PID_アルム";
    Lukas = 0x050E_95E3_FD94_EF07, "Lukas", "PID_ルカ";
    Gray = 0x0687_CFC9_2753_4B17, "Gray", "PID_グレイ";
    Tobin = 0xFBDD_5EBD_11AC_31BB, "Tobin", "PID_ロビン";
    Kliff = 0x0679_B0F7_2736_A7A5, "Kliff", "PID_クリフ";
    Faye = 0x061A_7AA8_2673_5C36, "Faye", "PID_エフィ";
    Silque = 0x06EA_709A_281B_7460, "Silque", "PID_シルク";
    Clair = 0x0679_B846_2736_B224, "Clair", "PID_クレア";
    Clive = 0x4EEC_28F7_B37D_903B, "Clive", "PID_クレーベ";
    Forsyth = 0x3370_1327_7BCA_7257, "Forsyth", "PID_フォルス";
    Python = 0x5F93_C06A_1788_4F62, "Python", "PID_パイソン";
    Luthier = 0xCE44_269B_9C95_47AF, "Luthier", "PID_リュート";
    Delthea = 0x441F_1275_0902_7469, "Delthea", "PID_デューテ";
    Mathilda = 0x10DA_5C8F_DED5_B007, "Mathilda", "PID_マチルダ";
    Tatiana = 0x19A0_316A_8531_7D86, "Tatiana", "PID_ティータ";
    Zeke = 0x06FA_AC2D_283A_D9E7, "Zeke", "PID_ジーク";
    Mycen = 0x0F44_BB35_DB9C_AEE5, "Mycen", "PID_マイセン";
    Celica = 0x0722_CAD9_288D_D2C7, "Celica", "PID_セリカ";
    Mae = 0x050E_7052_FD94_B986, "Mae", "PID_メイ";
    Boey = 0x08F5_FA46_2C40_5BC0, "Boey", "PID_ボーイ";
    Genny = 0x3542_72AC_28A3_71F0, "Genny", "PID_ジェニー";
    Saber = 0xD1B3_738B_ED81_8523, "Saber", "PID_セーバー";
    Valbar = 0x084A_BC60_2AE6_6416, "Valbar", "PID_バルボ";
    Leon = 0x050E_99A3_FD94_F45F, "Leon", "PID_レオ";
    Kamui = 0x0641_2D38_26C4_0E36, "Kamui", "PID_カムイ";
    Deen = 0x4E86_6BE0_1E1F_5D84, "Deen", "PID_ディーン";
    Sonya = 0x0742_42B2_28CB_B280, "Sonya", "PID_ソニア";
    Palla = 0x085B_9C2D_2B06_F423, "Palla", "PID_パオラ";
    Catria = 0x86FC_77F8_6771_C7C8, "Catria", "PID_カチュア";
    Est = 0x061A_11B1_2672_C69F, "Est", "PID_エスト";
    Atlas = 0xAB47_1651_07DD_24C9, "Atlas", "PID_アトラス";
    Jesse = 0x3542_2798_28A3_06FC, "Jesse", "PID_ジェシー";
    Nomah = 0x0830_B172_2AAF_FECC, "Nomah", "PID_ノーマ";
    Conrad = 0xFFBC_2717_3A22_4405, "Conrad", "PID_コンラート";
    Emma = 0x0511_57D2_FD98_DC96, "Emma", "PID_エマ";
    Randal = 0xFBA1_BC6F_1135_2645, "Randal", "PID_ランド";
    Yuzu = 0x050E_832D_FD94_D459, "Yuzu", "PID_ユズ";
    Shade = 0x005B_A54F_8FB4_C0EF, "Shade", "PID_シェイド";
    Marth = 0x1E2D_67F1_46C0_9DD5, "Marth", "PID_幻影マルス";
    Ike = 0x1AE2_9863_4010_9D47, "Ike", "PID_幻影アイク";
    Lucina = 0x10DE_0491_2BBC_122D, "Lucina", "PID_幻影ルキナ";
    Robin = 0x10DE_99DC_2BBC_E738, "Robin", "PID_幻影ルフレ";
    CorrinMale = 0xBDFA_0376_E36D_2DDE, "Corrin", "PID_幻影カムイ男";
    CorrinFemale = 0xBDFA_0246_E36D_2C9C, "Corrin", "PID_幻影カムイ女";
    Roy = 0xA350_7184_04B5_0186, "Roy", "PID_幻影ロイ";
    Fernand = 0xADEB_9F26_CBC1_FA18, "Fernand", "PID_フェルナン";
    Rudolf = 0xC236_9FDF_B659_E183, "Rudolf", "PID_ルドルフＨ";
    Creation = 0x195A_B2FE_1935_BC82, "The Creation", "PID_ギムレー";
  }
}

/// A gender, as far as classes depend on it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Gender {
  /// Male.
  Male,
  /// Female.
  Female,
}

impl fmt::Display for Gender {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.pad(match self {
      Self::Male => "male",
      Self::Female => "female",
    })
  }
}

impl Character {
  /// Returns the character's gender, or `None` if it isn't known.
  ///
  /// It is the one of every class they have in the public saves. The amiibo of
  /// Robin has a class of his own that doesn't say.
  #[must_use]
  pub const fn gender(self) -> Option<Gender> {
    match self {
      Self::Faye
      | Self::Silque
      | Self::Clair
      | Self::Delthea
      | Self::Mathilda
      | Self::Tatiana
      | Self::Celica
      | Self::Mae
      | Self::Genny
      | Self::Sonya
      | Self::Palla
      | Self::Catria
      | Self::Est
      | Self::Emma
      | Self::Yuzu
      | Self::Shade
      | Self::Lucina
      | Self::CorrinFemale => Some(Gender::Female),
      Self::Robin | Self::Creation => None,
      _ => Some(Gender::Male),
    }
  }
}
