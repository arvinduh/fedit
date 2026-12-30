//! Items and weapons.
//!
//! The names, and the order that numbers them, come from the constants of
//! exalt-rs, which is MIT licensed. Its notice is in `third-party/exalt-rs-LICENSE.md`.

use std::fmt;

use crate::named;

named::named! {
  /// The number of an item. Zero marks an empty slot.
  ItemId(u16);

  /// An item or weapon.
  Item {
    BronzeSword = 1, "Bronze Sword";
    IronSword = 2, "Iron Sword";
    SteelSword = 3, "Steel Sword";
    SilverSword = 4, "Silver Sword";
    BraveSword = 5, "Brave Sword";
    IronKukri = 6, "Iron Kukri";
    SteelKukri = 7, "Steel Kukri";
    SilverKukri = 8, "Silver Kukri";
    Armorslayer = 9, "Armorslayer";
    Wyrmslayer = 10, "Wyrmslayer";
    KillingEdge = 11, "Killing Edge";
    LevinSword = 12, "Levin Sword";
    Ganglari = 13, "Ganglari";
    Siegfried = 14, "Siegfried";
    Bottle = 15, "Bottle";
    Umbrella = 16, "Umbrella";
    NohrianBlade = 17, "Nohrian Blade";
    LeosIceblade = 18, "Leo's Iceblade";
    SelenasBlade = 19, "Selena's Blade";
    LaslowsBlade = 20, "Laslow's Blade";
    BrassKatana = 21, "Brass Katana";
    IronKatana = 22, "Iron Katana";
    SteelKatana = 23, "Steel Katana";
    SilverKatana = 24, "Silver Katana";
    VengeKatana = 25, "Venge Katana";
    IronKatti = 26, "Iron Katti";
    SteelKatti = 27, "Steel Katti";
    SilverKatti = 28, "Silver Katti";
    Kodachi = 29, "Kodachi";
    Wakizashi = 30, "Wakizashi";
    AxeSplitter = 31, "Axe Splitter";
    DualKatana = 32, "Dual Katana";
    PracticeKatana = 33, "Practice Katana";
    SpiritKatana = 34, "Spirit Katana";
    HagakureBlade = 35, "Hagakure Blade";
    Yato = 36, "Yato";
    NobleYato = 37, "Noble Yato";
    BlazingYato = 38, "Blazing Yato";
    GrimYato = 39, "Grim Yato";
    ShadowYato = 40, "Shadow Yato";
    AlphaYato = 41, "Alpha Yato";
    OmegaYato = 42, "Omega Yato";
    Raijinto = 43, "Raijinto";
    DaikonRadish = 44, "Daikon Radish";
    Parasol = 45, "Parasol";
    RaiderKatana = 46, "Raider Katana";
    SunriseKatana = 47, "Sunrise Katana";
    TakumisShinai = 48, "Takumi's Shinai";
    HanasKatana = 49, "Hana's Katana";
    HinatasKatana = 50, "Hinata's Katana";
    BronzeLance = 51, "Bronze Lance";
    IronLance = 52, "Iron Lance";
    SteelLance = 53, "Steel Lance";
    SilverLance = 54, "Silver Lance";
    BraveLance = 55, "Brave Lance";
    IronJavelin = 56, "Iron Javelin";
    SteelJavelin = 57, "Steel Javelin";
    SilverJavelin = 58, "Silver Javelin";
    Javelin = 59, "Javelin";
    Spear = 60, "Spear";
    BeastKiller = 61, "Beast Killer";
    KillerLance = 62, "Killer Lance";
    BlessedLance = 63, "Blessed Lance";
    Broom = 64, "Broom";
    Stick = 65, "Stick";
    HexlockSpear = 66, "Hexlock Spear";
    XandersLance = 67, "Xander's Lance";
    EffiesLance = 68, "Effie's Lance";
    PerisLance = 69, "Peri's Lance";
    BrassNaginata = 70, "Brass Naginata";
    IronNaginata = 71, "Iron Naginata";
    SteelNaginata = 72, "Steel Naginata";
    SilverNaginata = 73, "Silver Naginata";
    VengeNaginata = 74, "Venge Naginata";
    IronNageyari = 75, "Iron Nageyari";
    SteelNageyari = 76, "Steel Nageyari";
    SilverNageyari = 77, "Silver Nageyari";
    Swordcatcher = 78, "Swordcatcher";
    DualNaginata = 79, "Dual Naginata";
    GuardNaginata = 80, "Guard Naginata";
    BoltNaginata = 81, "Bolt Naginata";
    Waterwheel = 82, "Waterwheel";
    BambooPole = 83, "Bamboo Pole";
    PineBranch = 84, "Pine Branch";
    RaiderNaginata = 85, "Raider Naginata";
    BoldNaginata = 86, "Bold Naginata";
    HinokasSpear = 87, "Hinoka's Spear";
    SubakisPike = 88, "Subaki's Pike";
    OborosSpear = 89, "Oboro's Spear";
    BronzeAxe = 90, "Bronze Axe";
    IronAxe = 91, "Iron Axe";
    SteelAxe = 92, "Steel Axe";
    SilverAxe = 93, "Silver Axe";
    BraveAxe = 94, "Brave Axe";
    IronStarAxe = 95, "Iron Star Axe";
    SteelStarAxe = 96, "Steel Star Axe";
    SilverStarAxe = 97, "Silver Star Axe";
    HandAxe = 98, "Hand Axe";
    Tomahawk = 99, "Tomahawk";
    Hammer = 100, "Hammer";
    BoltAxe = 101, "Bolt Axe";
    KillerAxe = 102, "Killer Axe";
    Aurgelmir = 103, "Aurgelmir";
    Bolverk = 104, "Bölverk";
    FryingPan = 105, "Frying Pan";
    BoneAxe = 106, "Bone Axe";
    RaiderAxe = 107, "Raider Axe";
    BerserkersAxe = 108, "Berserker's Axe";
    CamillasAxe = 109, "Camilla's Axe";
    ArthursAxe = 110, "Arthur's Axe";
    BerukasAxe = 111, "Beruka's Axe";
    BrassClub = 112, "Brass Club";
    IronClub = 113, "Iron Club";
    SteelClub = 114, "Steel Club";
    SilverClub = 115, "Silver Club";
    VengeClub = 116, "Venge Club";
    IronMace = 117, "Iron Mace";
    SteelMace = 118, "Steel Mace";
    SilverMace = 119, "Silver Mace";
    ThrowingClub = 120, "Throwing Club";
    BatteringClub = 121, "Battering Club";
    PikeRuinClub = 122, "Pike-Ruin Club";
    DualClub = 123, "Dual Club";
    GreatClub = 124, "Great Club";
    CarpStreamer = 125, "Carp Streamer";
    Hoe = 126, "Hoe";
    AdamantClub = 127, "Adamant Club";
    RinkahsClub = 128, "Rinkah's Club";
    RyomasClub = 129, "Ryoma's Club";
    FugasClub = 130, "Fuga's Club";
    BronzeDagger = 131, "Bronze Dagger";
    IronDagger = 132, "Iron Dagger";
    SteelDagger = 133, "Steel Dagger";
    SilverDagger = 134, "Silver Dagger";
    SoldiersKnife = 135, "Soldier's Knife";
    FruitKnife = 136, "Fruit Knife";
    HuntersKnife = 137, "Hunter's Knife";
    KrisKnife = 138, "Kris Knife";
    QuillPen = 139, "Quill Pen";
    StaleBread = 140, "Stale Bread";
    RaiderKnife = 141, "Raider Knife";
    VotiveCandle = 142, "Votive Candle";
    SacrificialKnife = 143, "Sacrificial Knife";
    FeliciasPlate = 144, "Felicia's Plate";
    JakobsTray = 145, "Jakob's Tray";
    BrassShuriken = 146, "Brass Shuriken";
    IronShuriken = 147, "Iron Shuriken";
    SteelShuriken = 148, "Steel Shuriken";
    SilverShuriken = 149, "Silver Shuriken";
    SpysShuriken = 150, "Spy's Shuriken";
    DualShuriken = 151, "Dual Shuriken";
    StingShuriken = 152, "Sting Shuriken";
    BarbShuriken = 153, "Barb Shuriken";
    FlameShuriken = 154, "Flame Shuriken";
    Chakram = 155, "Chakram";
    Chopstick = 156, "Chopstick";
    HairPin = 157, "Hair Pin";
    Caltrop = 158, "Caltrop";
    KazesNeedle = 159, "Kaze's Needle";
    SaizosStar = 160, "Saizo's Star";
    KagerosDart = 161, "Kagero's Dart";
    BronzeBow = 162, "Bronze Bow";
    IronBow = 163, "Iron Bow";
    SteelBow = 164, "Steel Bow";
    SilverBow = 165, "Silver Bow";
    CrescentBow = 166, "Crescent Bow";
    IronShortbow = 167, "Iron Shortbow";
    SteelShortbow = 168, "Steel Shortbow";
    SilverShortbow = 169, "Silver Shortbow";
    MiniBow = 170, "Mini Bow";
    KillerBow = 171, "Killer Bow";
    BlessedBow = 172, "Blessed Bow";
    ShiningBow = 173, "Shining Bow";
    RubberBow = 174, "Rubber Bow";
    ViolinBow = 175, "Violin Bow";
    CupidBow = 176, "Cupid Bow";
    HuntersBow = 177, "Hunter's Bow";
    AnnasBow = 178, "Anna's Bow";
    NilessBow = 179, "Niles's Bow";
    BrassYumi = 180, "Brass Yumi";
    IronYumi = 181, "Iron Yumi";
    SteelYumi = 182, "Steel Yumi";
    SilverYumi = 183, "Silver Yumi";
    SpysYumi = 184, "Spy's Yumi";
    IronHankyu = 185, "Iron Hankyu";
    SteelHankyu = 186, "Steel Hankyu";
    SilverHankyu = 187, "Silver Hankyu";
    DualYumi = 188, "Dual Yumi";
    IllusoryYumi = 189, "Illusory Yumi";
    SurefireYumi = 190, "Surefire Yumi";
    Pursuer = 191, "Pursuer";
    FujinYumi = 192, "Fujin Yumi";
    FujinYumi2 = 193, "Fujin Yumi";
    Skadi = 194, "Skadi";
    BambooYumi = 195, "Bamboo Yumi";
    HarpYumi = 196, "Harp Yumi";
    RaiderYumi = 197, "Raider Yumi";
    SpellbaneYumi = 198, "Spellbane Yumi";
    SidelongYumi = 199, "Sidelong Yumi";
    MikotosYumi = 200, "Mikoto's Yumi";
    SetsunasYumi = 201, "Setsuna's Yumi";
    Fire = 202, "Fire";
    Thunder = 203, "Thunder";
    Fimbulvetr = 204, "Fimbulvetr";
    Ragnarok = 205, "Ragnarok";
    Ginnungagap = 206, "Ginnungagap";
    Lightning = 207, "Lightning";
    Mjolnir = 208, "Mjölnir";
    Nosferatu = 209, "Nosferatu";
    Excalibur = 210, "Excalibur";
    Brynhildr = 211, "Brynhildr";
    Ember = 212, "Ember";
    Missiletainn = 213, "Missiletainn";
    DisrobingGale = 214, "Disrobing Gale";
    SpeedThunder = 215, "Speed Thunder";
    Moonlight = 216, "Moonlight";
    IagosTome = 217, "Iago's Tome";
    OdinsGrimoire = 218, "Odin's Grimoire";
    RatSpirit = 219, "Rat Spirit";
    OxSpirit = 220, "Ox Spirit";
    TigerSpirit = 221, "Tiger Spirit";
    RabbitSpirit = 222, "Rabbit Spirit";
    DragonSpirit = 223, "Dragon Spirit";
    CalamityGate = 224, "Calamity Gate";
    SnakeSpirit = 225, "Snake Spirit";
    HorseSpirit = 226, "Horse Spirit";
    SheepSpirit = 227, "Sheep Spirit";
    Paper = 228, "Paper";
    MalevolentText = 229, "Malevolent Text";
    MonkeySpirit = 230, "Monkey Spirit";
    BirdSpirit = 231, "Bird Spirit";
    InkPainting = 232, "Ink Painting";
    IzanasScroll = 233, "Izana's Scroll";
    Heal = 234, "Heal";
    Mend = 235, "Mend";
    Physic = 236, "Physic";
    Recover = 237, "Recover";
    Fortify = 238, "Fortify";
    Freeze = 239, "Freeze";
    Enfeeble = 240, "Enfeeble";
    Entrap = 241, "Entrap";
    EntrapB027 = 242, "Entrap";
    Bifrost = 243, "Bifröst";
    CandyCane = 244, "Candy Cane";
    MushroomStaff = 245, "Mushroom Staff";
    BouquetStaff = 246, "Bouquet Staff";
    ElisesStaff = 247, "Elise's Staff";
    LilithsStaff = 248, "Lilith's Staff";
    BloomFestal = 249, "Bloom Festal";
    SunFestal = 250, "Sun Festal";
    WaneFestal = 251, "Wane Festal";
    MoonFestal = 252, "Moon Festal";
    GreatFestal = 253, "Great Festal";
    Rescue = 254, "Rescue";
    Silence = 255, "Silence";
    HexingRod = 256, "Hexing Rod";
    Lantern = 257, "Lantern";
    DumplingRod = 258, "Dumpling Rod";
    BambooBranch = 259, "Bamboo Branch";
    SakurasRod = 260, "Sakura's Rod";
    PurificationRod = 261, "Purification Rod";
    Dragonstone = 262, "Dragonstone";
    DragonstonePlus = 263, "Dragonstone+";
    Beaststone = 264, "Beaststone";
    Beastrune = 265, "Beastrune";
    BeaststonePlus = 266, "Beaststone+";
    DraconicRage = 267, "Draconic Rage";
    DarkBreath = 268, "Dark Breath";
    DragonBreath = 269, "Dragon Breath";
    DragonBreath2 = 270, "Dragon Breath";
    ShackledFist = 271, "Shackled Fist";
    Gauntlet = 272, "Gauntlet";
    Rock = 273, "Rock";
    MassiveRock = 274, "Massive Rock";
    AstralBreath = 275, "Astral Breath";
    AstralBlessing = 276, "Astral Blessing";
    Vulnerary = 277, "Vulnerary";
    Concoction = 278, "Concoction";
    Elixir = 279, "Elixir";
    HpTonic = 280, "HP Tonic";
    StrengthTonic = 281, "Strength Tonic";
    MagicTonic = 282, "Magic Tonic";
    SkillTonic = 283, "Skill Tonic";
    SpeedTonic = 284, "Speed Tonic";
    LuckTonic = 285, "Luck Tonic";
    DefenseTonic = 286, "Defense Tonic";
    ResistanceTonic = 287, "Resistance Tonic";
    AzurasSalve = 288, "Azura's Salve";
    GuntersPotion = 289, "Gunter's Potion";
    AsugisConfect = 290, "Asugi's Confect";
    RainbowTonic = 291, "Rainbow Tonic";
    SeedOfTrust = 292, "Seed of Trust";
    AllegroHarp = 293, "Allegro Harp";
    ShellHorn = 294, "Shell Horn";
    Saw = 295, "Saw";
    BigSaw = 296, "Big Saw";
    DoorKey = 297, "Door Key";
    ChestKey = 298, "Chest Key";
    MasterKey = 299, "Master Key";
    SeraphRobe = 300, "Seraph Robe";
    EnergyDrop = 301, "Energy Drop";
    SpiritDust = 302, "Spirit Dust";
    SecretBook = 303, "Secret Book";
    Speedwing = 304, "Speedwing";
    GoddessIcon = 305, "Goddess Icon";
    Dracoshield = 306, "Dracoshield";
    Talisman = 307, "Talisman";
    DragonHerbs = 308, "Dragon Herbs";
    Boots = 309, "Boots";
    ArmsScroll = 310, "Arms Scroll";
    MasterSeal = 311, "Master Seal";
    HeartSeal = 312, "Heart Seal";
    PartnerSeal = 313, "Partner Seal";
    FriendshipSeal = 314, "Friendship Seal";
    EternalSeal = 315, "Eternal Seal";
    DreadScroll = 316, "Dread Scroll";
    EbonWing = 317, "Ebon Wing";
    Ganglari2 = 318, "Ganglari";
    GoldBar = 319, "Gold Bar";
    BattleSeal = 320, "Battle Seal";
    VisitationSeal = 321, "Visitation Seal";
    OffspringSeal = 322, "Offspring Seal";
    SightingLens = 323, "Sighting Lens";
    WitchsMark = 324, "Witch's Mark";
    Paragon = 325, "Paragon";
    ArmorShield = 326, "Armor Shield";
    BeastShield = 327, "Beast Shield";
    WingedShield = 328, "Winged Shield";
    PointBlank = 329, "Point Blank";
    BoldStance = 330, "Bold Stance";
    Strengthtaker = 331, "Strengthtaker";
    Magictaker = 332, "Magictaker";
    Skilltaker = 333, "Skilltaker";
    Speedtaker = 334, "Speedtaker";
    Lucktaker = 335, "Lucktaker";
    Defensetaker = 336, "Defensetaker";
    Resistancetaker = 337, "Resistancetaker";
    MasterEmblem = 338, "Master Emblem";
    Falchion = 339, "Falchion";
    Ragnell = 340, "Ragnell";
    ParallelFalchion = 341, "Parallel Falchion";
    Thoron = 342, "Thoron";
    MarthsSpatha = 343, "Marth's Spatha";
    IkesBackup = 344, "Ike's Backup";
    LucinasEstoc = 345, "Lucina's Estoc";
    RobinsPrimer = 346, "Robin's Primer";
  }
}

/// A kind of weapon that a unit can use, by its class.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WeaponKind {
  /// Swords and katanas.
  Sword,
  /// Lances and naginatas.
  Lance,
  /// Axes and clubs.
  Axe,
  /// Daggers and shuriken.
  Shuriken,
  /// Bows and yumi.
  Bow,
  /// Tomes and scrolls.
  Tome,
  /// Staves and rods.
  Staff,
  /// Dragonstones.
  Dragonstone,
  /// Beaststones and beastrunes.
  Beaststone,
}

impl fmt::Display for WeaponKind {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.pad(match self {
      Self::Sword => "Sword",
      Self::Lance => "Lance",
      Self::Axe => "Axe",
      Self::Shuriken => "Shuriken",
      Self::Bow => "Bow",
      Self::Tome => "Tome",
      Self::Staff => "Staff",
      Self::Dragonstone => "Dragonstone",
      Self::Beaststone => "Beaststone",
    })
  }
}

impl WeaponKind {
  /// Every kind of weapon.
  ///
  /// The last two share their experience.
  pub const ALL: [Self; 9] = [
    Self::Sword,
    Self::Lance,
    Self::Axe,
    Self::Shuriken,
    Self::Bow,
    Self::Tome,
    Self::Staff,
    Self::Dragonstone,
    Self::Beaststone,
  ];
}

/// Highest level a weapon can be forged to.
pub const MAX_FORGE_LEVEL: u8 = 7;

impl Item {
  /// Returns the highest forge level it can have, or `None` if it isn't a
  /// weapon.
  ///
  /// The limit is 0 for weapons the smithy doesn't take, and for those that no
  /// known save has forged.
  #[must_use]
  pub const fn forge_limit(self) -> Option<u8> {
    match self {
      Self::Siegfried
      | Self::Yato
      | Self::NobleYato
      | Self::BlazingYato
      | Self::GrimYato
      | Self::ShadowYato
      | Self::AlphaYato
      | Self::OmegaYato
      | Self::Raijinto
      | Self::FujinYumi
      | Self::FujinYumi2
      | Self::Brynhildr
      | Self::Falchion
      | Self::Ragnell
      | Self::ParallelFalchion
      | Self::Thoron => Some(0),
      Self::Ganglari2
      | Self::MarthsSpatha
      | Self::IkesBackup
      | Self::LucinasEstoc
      | Self::RobinsPrimer => Some(MAX_FORGE_LEVEL),
      _ => {
        let number = self.id().0;
        if number <= Self::IzanasScroll.id().0 {
          Some(MAX_FORGE_LEVEL)
        } else if Self::Dragonstone.id().0 <= number
          && number <= Self::AstralBreath.id().0
        {
          // Stones, and the weapons of monsters.
          Some(0)
        } else {
          None
        }
      }
    }
  }

  /// Returns which kind of weapon it is, or `None` if it isn't one that players
  /// can use.
  #[must_use]
  pub const fn weapon_kind(self) -> Option<WeaponKind> {
    Some(match self {
      Self::Ganglari2
      | Self::Falchion
      | Self::Ragnell
      | Self::ParallelFalchion
      | Self::MarthsSpatha
      | Self::IkesBackup
      | Self::LucinasEstoc => WeaponKind::Sword,
      Self::Thoron | Self::RobinsPrimer => WeaponKind::Tome,
      // The others are in order.
      _ => match self.id().0 {
        0..=50 => WeaponKind::Sword,
        51..=89 => WeaponKind::Lance,
        90..=130 => WeaponKind::Axe,
        131..=161 => WeaponKind::Shuriken,
        162..=201 => WeaponKind::Bow,
        202..=233 => WeaponKind::Tome,
        234..=261 => WeaponKind::Staff,
        262..=263 => WeaponKind::Dragonstone,
        264..=266 => WeaponKind::Beaststone,
        _ => return None,
      },
    })
  }

  /// Returns the uses of a new one, or `None` for weapons and for items that no
  /// known save has a new one of.
  ///
  /// Some items count no uses, and have 0.
  #[must_use]
  pub const fn full_uses(self) -> Option<u8> {
    match self {
      Self::Heal | Self::BloomFestal => Some(20),
      Self::Mend | Self::SunFestal => Some(15),
      Self::SakurasRod => Some(10),
      Self::Physic
      | Self::Recover
      | Self::CandyCane
      | Self::MushroomStaff
      | Self::WaneFestal
      | Self::MoonFestal
      | Self::Lantern => Some(5),
      Self::Freeze | Self::Enfeeble | Self::Silence => Some(4),
      Self::BouquetStaff
      | Self::HexingRod
      | Self::DumplingRod
      | Self::BambooBranch
      | Self::Vulnerary => Some(3),
      Self::Fortify
      | Self::Entrap
      | Self::GreatFestal
      | Self::Rescue
      | Self::Concoction => Some(2),
      Self::GoldBar
      | Self::BattleSeal
      | Self::VisitationSeal
      | Self::MasterEmblem => Some(0),
      _ if self.forge_limit().is_some() || self.restriction().is_some() => None,
      // The remaining staves, tonics, stat boosters, seals and scrolls.
      _ => Some(1),
    }
  }

  /// Returns why it can't be handed out, or `None` if it can.
  #[must_use]
  pub const fn restriction(self) -> Option<Restriction> {
    match self {
      Self::Siegfried
      | Self::Yato
      | Self::NobleYato
      | Self::BlazingYato
      | Self::GrimYato
      | Self::ShadowYato
      | Self::AlphaYato
      | Self::OmegaYato
      | Self::Raijinto
      | Self::FujinYumi
      | Self::FujinYumi2
      | Self::Brynhildr => Some(Restriction::Story),
      Self::EntrapB027
      | Self::DraconicRage
      | Self::DarkBreath
      | Self::DragonBreath
      | Self::DragonBreath2
      | Self::ShackledFist
      | Self::Gauntlet
      | Self::Rock
      | Self::MassiveRock
      | Self::AstralBreath
      | Self::AstralBlessing => Some(Restriction::Enemy),
      Self::Ganglari
      | Self::Saw
      | Self::BigSaw
      | Self::DoorKey
      | Self::ChestKey
      | Self::MasterKey => Some(Restriction::Unseen),
      _ => None,
    }
  }
}

/// Why an item can't be handed out.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Restriction {
  /// The story gives it to someone, and can count on it being there. It can't be
  /// taken away either.
  Story,
  /// Only enemies use it.
  Enemy,
  /// No known save holds one.
  Unseen,
}

impl fmt::Display for Restriction {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.pad(match self {
      Self::Story => "it belongs to the story",
      Self::Enemy => "it is only for enemies",
      Self::Unseen => "no known save has one",
    })
  }
}
