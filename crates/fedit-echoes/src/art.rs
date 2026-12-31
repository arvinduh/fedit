//! Combat arts, which units learn from the weapon, shield or ring they hold.

use crate::named;

named::named! {
  /// The ID of a combat art.
  ArtId;

  /// A combat art.
  ///
  /// Every ID was found in a real save. The ones without a label were named by
  /// which items teach them: a unit's arts always include those of the item it
  /// holds. The three named after a character are translations of the label, not
  /// names the English game is known to use.
  Art {
    WrathStrike = 0x5D67_0AED_7BF7_D69B, "Wrath Strike";
    Windsweep = 0xFEEE_4429_A3EF_B089, "Windsweep", "SID_鉄剣２";
    CrosswiseCut = 0x0516_AE2B_2B10_DA2F, "Crosswise Cut";
    Sunder = 0x2704_519C_347C_5A3A, "Sunder";
    DuelistSword = 0x7259_5E74_FBA8_4476, "Duelist Sword";
    Roundhouse = 0x2704_519D_347C_5A3B, "Roundhouse";
    Penetrate = 0x4DB2_D1EA_C352_A374, "Penetrate", "SID_切り抜け";
    Grounder = 0xF6E6_5209_93A2_8ABD, "Grounder", "SID_特効飛";
    Thunderclap = 0xEA4C_98FA_0E22_CDBE, "Thunderclap", "SID_射程＋１";
    Foudroyant = 0xFABF_49DD_9E20_9F95, "Foudroyant", "SID_雷剣２";
    Subdue = 0xF081_7ECF_834F_D833, "Subdue", "SID_手加減";
    DoubleLion = 0xE1D7_AD1F_5D7F_954D, "Double Lion", "SID_２連撃";
    Scendscale = 0x251A_4E3C_232A_7C94, "Scendscale", "SID_アルム奥義";
    RagnarokOmega = 0x7601_75DE_F30E_21EE, "Ragnarok Ω", "SID_セリカ奥義";
    AstralBlade = 0xE201_F3A2_5DD5_6020, "Astral Blade", "SID_５連撃";
    Plenitude = 0x33A4_0E75_8FBA_E275, "Plenitude", "SID_HP吸収";
    EarthsBoon = 0xEAF2_F03E_7606_259E, "Earth's Boon", "SID_金剣２";
    Tigerstance = 0x10CB_00A8_B531_B568, "Tigerstance", "SID_技ダメージ";
    Hexblade = 0x1E9A_2E65_5E2E_B99D, "Hexblade", "SID_魔法攻撃";
    Flamberge = 0xEDC1_9EF1_7E66_F439, "Flamberge", "SID_女剣２";
    Lunge = 0x4DAF_586B_C34C_CFA3, "Lunge", "SID_切り込み";
    DeathBlow = 0xD696_DF8A_8032_4C56, "Death Blow", "SID_特効鎧２";
    ShadowGambit = 0x3408_4C3B_CA35_A349, "Shadow Gambit", "SID_地形無視";
    Destreza = 0x2DD7_FE75_6FA5_3979, "Destreza";
    HitAndRun = 0x7259_5E73_FBA8_4475, "Hit and Run";
    Longearche = 0xFEF0_4A33_A3F3_32F1, "Longearche", "SID_鉄槍２";
    Armorcrush = 0xF6E6_513B_93A2_89B3, "Armorcrush", "SID_特効鎧";
    TempestLance = 0xF6F4_FA22_8FBB_108C, "Tempest Lance", "SID_鋼槍２";
    Mistdancer = 0xEB11_2549_7642_D9E7, "Mistdancer", "SID_銀槍１";
    Overrun = 0xEB11_254A_7642_D9E8, "Overrun", "SID_銀槍２";
    SolarThrust = 0x5D67_0AEF_7BF7_D69D, "Solar Thrust";
    Vendetta = 0xD3B9_26F2_9DB8_4E40, "Vendetta";
    LioninePoise = 0x088F_866F_1DA2_943F, "Lionine Poise", "SID_後手必殺";
    Dragonhaze = 0x4991_F925_C4EC_08D5, "Dragonhaze", "SID_速さダメージ";
    Knightkneeler = 0xF6E6_5285_93A2_8B39, "Knightkneeler", "SID_特効馬";
    Archballista = 0xEA4C_98FB_0E22_CDBF, "Archballista", "SID_射程＋２";
    CurvedShot = 0x0516_AE2A_2B10_DA2E, "Curved Shot";
    HeavyDraw = 0x5D67_0AEE_7BF7_D69C, "Heavy Draw";
    WardArrow = 0xF88F_B471_9904_1871, "Ward Arrow", "SID_魔封じ";
    LunarFlash = 0x3CBD_1CFB_4CCB_53DF, "Lunar Flash", "SID_必中";
    TranceShot = 0xEA4C_98FC_0E22_CDC0, "Trance Shot", "SID_射程＋３";
    Encloser = 0xF249_7938_88ED_8600, "Encloser", "SID_足止め";
    HuntersVolley = 0x3CB9_D7F9_4CC5_CAB1, "Hunter's Volley", "SID_殺弓";
    CelestialBow = 0xF6E6_51D7_93A2_8A97, "Celestial Bow", "SID_特効魔";
    Swap = 0xF5D2_06AB_9422_57A5, "Swap", "SID_入れ替え";
    Shove = 0x5340_0DD0_EF9A_B38A, "Shove", "SID_体当たり";
    Defensive = 0x8D45_A9BE_7544_85B4, "Defensive";
    Pavise = 0x860A_4DA3_795C_A60B, "Pavise";
    EmmaCombatArt = 0x00FE_D03B_D049_0613, "Emma's Combat Art", "SID_エマ戦技";
    RandalCombatArt = 0x47E6_0B18_73F5_A5BA, "Randal's Combat Art", "SID_ランド戦技";
    YuzuCombatArt = 0x1D70_D616_80ED_0CA6, "Yuzu's Combat Art", "SID_ユズ戦技";
  }
}
