//! Skills.
//!
//! The names, and the order that numbers them, come from the constants of
//! exalt-rs, which is MIT licensed. Its notice is in `third-party/exalt-rs-LICENSE.md`.

use crate::named;
use crate::unit;

named::named! {
  /// The number of a skill. Zero marks an empty slot.
  SkillId(u16);

  /// A skill.
  Skill {
    HpPlus5 = 1, "HP +5";
    StrengthPlus2 = 2, "Strength +2";
    MagicPlus2 = 3, "Magic +2";
    SkillPlus2 = 4, "Skill +2";
    SpeedPlus2 = 5, "Speed +2";
    LuckPlus4 = 6, "Luck +4";
    DefensePlus2 = 7, "Defense +2";
    ResistancePlus2 = 8, "Resistance +2";
    MovementPlus1 = 9, "Movement +1";
    DraconicHex = 10, "Draconic Hex";
    SealStrength = 11, "Seal Strength";
    SealMagic = 12, "Seal Magic";
    SealSpeed = 13, "Seal Speed";
    SealDefense = 14, "Seal Defense";
    SealResistance = 15, "Seal Resistance";
    RallyStrength = 16, "Rally Strength";
    RallyMagic = 17, "Rally Magic";
    Rally = 18, "Rally";
    RallySpeed = 19, "Rally Speed";
    RallyLuck = 20, "Rally Luck";
    RallyDefense = 21, "Rally Defense";
    RallyResistance = 22, "Rally Resistance";
    RallyMovement = 23, "Rally Movement";
    InspiringSong = 24, "Inspiring Song";
    Lethality = 25, "Lethality";
    Aether = 26, "Aether";
    Astra = 27, "Astra";
    DragonFang = 28, "Dragon Fang";
    Sol = 29, "Sol";
    Luna = 30, "Luna";
    RendHeaven = 31, "Rend Heaven";
    Vengeance = 32, "Vengeance";
    Pavise = 33, "Pavise";
    Aegis = 34, "Aegis";
    DragonWard = 35, "Dragon Ward";
    Miracle = 36, "Miracle";
    Counter = 37, "Counter";
    Countermagic = 38, "Countermagic";
    Vantage = 39, "Vantage";
    Beastbane = 40, "Beastbane";
    Golembane = 41, "Golembane";
    NohrianTrust = 42, "Nohrian Trust";
    HoshidanUnity = 43, "Hoshidan Unity";
    Shelter = 44, "Shelter";
    Shove = 45, "Shove";
    Lunge = 46, "Lunge";
    Swap = 47, "Swap";
    Replicate = 48, "Replicate";
    QuickDraw = 49, "Quick Draw";
    StrongRiposte = 50, "Strong Riposte";
    ElbowRoom = 51, "Elbow Room";
    NaturalCover = 52, "Natural Cover";
    Evenhanded = 53, "Evenhanded";
    OddShaped = 54, "Odd Shaped";
    LifeAndDeath = 55, "Life and Death";
    Spendthrift = 56, "Spendthrift";
    DuelistsBlow = 57, "Duelist's Blow";
    DartingBlow = 58, "Darting Blow";
    DeathBlow = 59, "Death Blow";
    CertainBlow = 60, "Certain Blow";
    ArmoredBlow = 61, "Armored Blow";
    WardingBlow = 62, "Warding Blow";
    Trample = 63, "Trample";
    WaryFighter = 64, "Wary Fighter";
    Swordfaire = 65, "Swordfaire";
    Lancefaire = 66, "Lancefaire";
    Axefaire = 67, "Axefaire";
    Shurikenfaire = 68, "Shurikenfaire";
    Bowfaire = 69, "Bowfaire";
    Tomefaire = 70, "Tomefaire";
    Defender = 71, "Defender";
    Charm = 72, "Charm";
    Gentilhomme = 73, "Gentilhomme";
    Demoiselle = 74, "Demoiselle";
    Inspiration = 75, "Inspiration";
    MaleficAura = 76, "Malefic Aura";
    VoiceOfPeace = 77, "Voice of Peace";
    ForeignPrincess = 78, "Foreign Princess";
    Swordbreaker = 79, "Swordbreaker";
    Lancebreaker = 80, "Lancebreaker";
    Axebreaker = 81, "Axebreaker";
    Shurikenbreaker = 82, "Shurikenbreaker";
    Bowbreaker = 83, "Bowbreaker";
    Tomebreaker = 84, "Tomebreaker";
    Gamble = 85, "Gamble";
    Underdog = 86, "Underdog";
    LuckySeven = 87, "Lucky Seven";
    AirSuperiority = 88, "Air Superiority";
    Heartseeker = 89, "Heartseeker";
    Quixotic = 90, "Quixotic";
    GoodFortune = 91, "Good Fortune";
    Relief = 92, "Relief";
    Camaraderie = 93, "Camaraderie";
    Renewal = 94, "Renewal";
    EvenBetter = 95, "Even Better";
    BetterOdds = 96, "Better Odds";
    Amaterasu = 97, "Amaterasu";
    Lifetaker = 98, "Lifetaker";
    PotentPotion = 99, "Potent Potion";
    LiveToServe = 100, "Live to Serve";
    PoisonStrike = 101, "Poison Strike";
    SavageBlow = 102, "Savage Blow";
    GrislyWound = 103, "Grisly Wound";
    SalvageBlow = 104, "Salvage Blow";
    Profiteer = 105, "Profiteer";
    Nobility = 106, "Nobility";
    FutureSight = 107, "Future Sight";
    Aptitude = 108, "Aptitude";
    QuickSalve = 109, "Quick Salve";
    Galeforce = 110, "Galeforce";
    Pass = 111, "Pass";
    Locktouch = 112, "Locktouch";
    Brynhildr = 113, "Brynhildr";
    Dragonskin = 114, "Dragonskin";
    DivineShield = 115, "Divine Shield";
    HitAvoPlus10 = 116, "Hit/Avo +10";
    HitAvoPlus20 = 117, "Hit/Avo +20";
    ResistStatus = 118, "Resist Status";
    ImmuneStatus = 119, "Immune Status";
    BoldStance = 120, "Bold Stance";
    PointBlank = 121, "Point Blank";
    WingedShield = 122, "Winged Shield";
    VoidCurse = 123, "Void Curse";
    SelfDestruct = 124, "Self-Destruct";
    StaffSavant = 125, "Staff Savant";
    Immobilize = 126, "Immobilize";
    InevitableEnd = 127, "Inevitable End";
    EvenKeel = 128, "Even Keel";
    IronWill = 129, "Iron Will";
    Clarity = 130, "Clarity";
    Aggressor = 131, "Aggressor";
    DualStriker = 132, "Dual Striker";
    Awakening = 133, "Awakening";
    TacticalAdvice = 134, "Tactical Advice";
    Solidarity = 135, "Solidarity";
    Ignis = 136, "Ignis";
    RallySpectrum = 137, "Rally Spectrum";
    Paragon = 138, "Paragon";
    ArmorShield = 139, "Armor Shield";
    BeastShield = 140, "Beast Shield";
    Shadowgift = 141, "Shadowgift";
    Strengthtaker = 142, "Strengthtaker";
    Magictaker = 143, "Magictaker";
    Skilltaker = 144, "Skilltaker";
    Speedtaker = 145, "Speedtaker";
    Lucktaker = 146, "Lucktaker";
    Defensetaker = 147, "Defensetaker";
    Resistancetaker = 148, "Resistancetaker";
    Survey = 149, "Survey";
    OpportunityShot = 150, "Opportunity Shot";
    RifledBarrel = 151, "Rifled Barrel";
    Surefooted = 152, "Surefooted";
    WitchsBrew = 153, "Witch's Brew";
    Warp = 154, "Warp";
    ToxicBrew = 155, "Toxic Brew";
    DancingBlade = 156, "Dancing Blade";
    DualGuardsman = 157, "Dual Guardsman";
    HeavyBlade = 158, "Heavy Blade";
    VeteranIntuition = 159, "Veteran Intuition";
    Supportive = 160, "Supportive";
    ForcefulPartner = 161, "Forceful Partner";
    DevotedPartner = 162, "Devoted Partner";
    EvasivePartner = 163, "Evasive Partner";
    FieryBlood = 164, "Fiery Blood";
    MiraculousSave = 165, "Miraculous Save";
    HealingDescant = 166, "Healing Descant";
    QuietStrength = 167, "Quiet Strength";
    FearsomeBlow = 168, "Fearsome Blow";
    Perfectionist = 169, "Perfectionist";
    VowOfFriendship = 170, "Vow of Friendship";
    Pyrotechnics = 171, "Pyrotechnics";
    Capture = 172, "Capture";
    RallyingCry = 173, "Rallying Cry";
    DivineRetribution = 174, "Divine Retribution";
    Optimistic = 175, "Optimistic";
    Pride = 176, "Pride";
    NohrEnmity = 177, "Nohr Enmity";
    TripleThreat = 178, "Triple Threat";
    Competitive = 179, "Competitive";
    ShurikenMastery = 180, "Shuriken Mastery";
    MorbidCelebration = 181, "Morbid Celebration";
    Reciprocity = 182, "Reciprocity";
    Bushido = 183, "Bushido";
    InExtremis = 184, "In Extremis";
    Highwayman = 185, "Highwayman";
    LilysPoise = 186, "Lily's Poise";
    Misfortunate = 187, "Misfortunate";
    Puissance = 188, "Puissance";
    AchingBlood = 189, "Aching Blood";
    Kidnap = 190, "Kidnap";
    Countercurse = 191, "Countercurse";
    RosesThorns = 192, "Rose's Thorns";
    FierceRival = 193, "Fierce Rival";
    Opportunist = 194, "Opportunist";
    FancyFootwork = 195, "Fancy Footwork";
    Bloodthirst = 196, "Bloodthirst";
    FierceMien = 197, "Fierce Mien";
    Unmask = 198, "Unmask";
    Pragmatic = 199, "Pragmatic";
    Collector = 200, "Collector";
    Chivalry = 201, "Chivalry";
    Peacebringer = 202, "Peacebringer";
    WindDisciple = 203, "Wind Disciple";
    Perspicacious = 204, "Perspicacious";
    IcyBlood = 205, "Icy Blood";
    Forager = 206, "Forager";
    DraconicHeir = 207, "Draconic Heir";
    BornSteward = 208, "Born Steward";
    PerfectPitch = 209, "Perfect Pitch";
    Mischievous = 210, "Mischievous";
    LuckyCharm = 211, "Lucky Charm";
    NobleCause = 212, "Noble Cause";
    Optimist = 213, "Optimist";
    SweetTooth = 214, "Sweet Tooth";
    Playthings = 215, "Playthings";
    Calm = 216, "Calm";
    Haiku = 217, "Haiku";
    Prodigy = 218, "Prodigy";
    Vendetta = 219, "Vendetta";
    Gallant = 220, "Gallant";
    GuardedBravery = 221, "Guarded Bravery";
    FierceCounter = 222, "Fierce Counter";
    GoodyBasket = 223, "Goody Basket";
    FortunateSon = 224, "Fortunate Son";
    Bibliophile = 225, "Bibliophile";
    Sisterhood = 226, "Sisterhood";
    Daydream = 227, "Daydream";
    MakeAKilling = 228, "Make a Killing";
  }
}

impl Skill {
  /// Returns whether fedit can teach it to a unit.
  ///
  /// The other skills either belong to one character, who always has it, or
  /// were only ever learned by units that somebody edited. Most of those are
  /// for enemies.
  #[must_use]
  pub const fn can_be_taught(self) -> bool {
    match self {
      Self::Brynhildr
      | Self::Dragonskin
      | Self::DivineShield
      | Self::HitAvoPlus10
      | Self::HitAvoPlus20
      | Self::ResistStatus
      | Self::ImmuneStatus
      | Self::VoidCurse
      | Self::SelfDestruct
      | Self::StaffSavant
      | Self::Immobilize
      | Self::InevitableEnd => false,
      _ => self.id().0 < unit::LEARNED_LEN,
    }
  }
}

impl SkillId {
  /// Number that stands for an empty slot.
  pub(crate) const EMPTY: Self = Self(0);
}
