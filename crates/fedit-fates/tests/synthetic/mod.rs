//! Builds Fates chapter saves from scratch.
//!
//! No real save is stored in this repository, so the tests write their own. The
//! offsets are spelled out again here instead of being taken from the crate, so
//! a wrong offset there makes a test fail.

/// Length of the preview header.
pub const PREVIEW_LEN: usize = 0xC0;

/// Length of the block index, padding included.
const INDEX_LEN: usize = 0x84;

/// How a unit's record ends.
#[derive(Clone, Copy)]
pub enum Ending {
  Standard,
  Child { father: u16, mother: u16 },
  Avatar { name: &'static str },
}

/// A unit to write. Most fields left at their default are written as zeros.
#[derive(Clone)]
pub struct Unit {
  pub character: u16,
  pub class: u8,
  pub level: u8,
  pub exp: u8,
  pub promoted_at: u8,
  pub seals: u8,
  pub einherjar: bool,
  pub gained: [i8; 8],
  pub weapon_exp: [u8; 8],
  pub hp: u8,
  pub position: (u8, u8),
  pub equipped: [u16; 5],
  pub learned: Vec<u8>,
  /// Item, name reference, and the byte that holds forge level or uses.
  pub items: Vec<(u16, u8, u8)>,
  pub supports: Vec<u8>,
  /// Character of the friend with rank A+.
  pub a_plus: u16,
  /// Extra movement from Boots.
  pub boots: u8,
  pub battles: u16,
  pub victories: u16,
  pub ending: Ending,
  /// Boon and bane of the father and of the mother, for those who are avatars.
  pub parent_traits: [[u8; 2]; 2],
  /// The section of an avatar, instead of the usual one with its name.
  pub avatar: Option<[u8; 0x2C]>,
}

impl Default for Unit {
  fn default() -> Self {
    Self {
      character: 1,
      class: 1,
      level: 1,
      exp: 0,
      promoted_at: 0,
      seals: 0,
      einherjar: false,
      gained: [0; 8],
      weapon_exp: [1; 8],
      hp: 0,
      position: (0xFF, 0xFF),
      equipped: [0; 5],
      learned: vec![],
      items: vec![],
      supports: vec![],
      a_plus: 0,
      boots: 0,
      battles: 0,
      victories: 0,
      ending: Ending::Standard,
      parent_traits: [[0; 2]; 2],
      avatar: None,
    }
  }
}

impl Unit {
  /// Writes the unit's record.
  fn bytes(&self, is_deployed: bool) -> Vec<u8> {
    let mut main = [0; 0x63];
    main[0x00] = 0x07;
    main[0x09] = self.level;
    main[0x0A] = self.exp;
    main[0x0B] = self.promoted_at;
    main[0x0C] = self.seals;
    main[0x0D..0x0F].copy_from_slice(&self.character.to_le_bytes());
    main[0x0F] = self.class;
    main[0x1F..0x27].copy_from_slice(&self.gained.map(i8::cast_unsigned));
    main[0x3F..0x47].copy_from_slice(&self.weapon_exp);
    main[0x47] = self.hp;
    (main[0x48], main[0x49]) = self.position;
    main[0x4F] = if self.einherjar { 0x18 } else { 0 };
    for (slot, skill) in self.equipped.iter().enumerate() {
      main[0x59 + slot * 2..][..2].copy_from_slice(&skill.to_le_bytes());
    }
    let mut bytes = main.to_vec();

    let mut inventory = [0; 5 * 5];
    for (slot, &(item, name, uses)) in self.items.iter().enumerate() {
      let [low, high] = item.to_le_bytes();
      inventory[slot * 5..][..5].copy_from_slice(&[0, low, high, name, uses]);
    }
    bytes.extend(inventory);

    bytes.push(u8::try_from(self.supports.len()).expect("few supports"));
    bytes.extend(&self.supports);
    let mut extra = [0; 0x46];
    extra[1..3].copy_from_slice(&self.a_plus.to_le_bytes());
    extra[0x0C] = self.boots;
    bytes.extend(extra);

    let mut learned = [0; 0x14];
    for &skill in &self.learned {
      learned[usize::from(skill / 8)] |= 1 << (skill % 8);
    }
    bytes.extend(learned);
    if is_deployed {
      bytes.extend([0xFF; 0x36]);
    }

    let mut record = [0; 0x13];
    record[0x00] = 0x02;
    record[0x0A..0x0C].copy_from_slice(&self.battles.to_le_bytes());
    record[0x0C..0x0E].copy_from_slice(&self.victories.to_le_bytes());
    bytes.extend(record);

    match self.ending {
      Ending::Standard => bytes.push(0),
      Ending::Child { father, mother } => {
        let mut section = [0; 0x2A];
        section[0x03..0x05].copy_from_slice(&father.to_le_bytes());
        section[0x05..0x07].copy_from_slice(&self.parent_traits[0]);
        section[0x11..0x13].copy_from_slice(&mother.to_le_bytes());
        section[0x13..0x15].copy_from_slice(&self.parent_traits[1]);
        bytes.push(1);
        bytes.extend(section);
      }
      Ending::Avatar { name } => {
        bytes.push(4);
        bytes.extend(self.avatar.unwrap_or_else(|| avatar(name)));
      }
    }
    bytes
  }
}

/// A chapter save to write.
#[derive(Clone)]
pub struct Save {
  pub avatar_name: &'static str,
  pub chapter_label: &'static str,
  pub chapter_title: &'static str,
  pub battle_prep: bool,
  pub frames: u32,
  pub chapter: u8,
  /// Chapter and turn count.
  pub cleared: Vec<(u8, u8)>,
  pub death_flags: u8,
  pub difficulty: u8,
  pub route: u8,
  pub gold: u32,
  /// Chapters on the world map, with their states.
  pub places: Vec<(u8, u8)>,
  /// Kind of group, then its units.
  pub groups: Vec<(u8, Vec<Unit>)>,
  pub weapon_names: Vec<(u8, &'static str)>,
  /// Item, name reference, forge level or uses, then quantity.
  pub convoy: Vec<(u16, u8, u8, u8)>,
  /// The castle block.
  pub castle: Vec<u8>,
}

impl Default for Save {
  fn default() -> Self {
    Self {
      avatar_name: "Tester",
      chapter_label: "Chapter 3",
      chapter_title: "A Made-Up Title",
      battle_prep: false,
      frames: 0,
      chapter: 1,
      cleared: vec![],
      death_flags: 0,
      difficulty: 0,
      route: 0,
      gold: 0,
      places: vec![(3, 2), (4, 1)],
      groups: vec![(3, vec![Unit::default()])],
      weapon_names: vec![],
      convoy: vec![],
      castle: b"43AC\x07\x08\x09\x0A".to_vec(),
    }
  }
}

impl Save {
  /// Writes the preview header.
  pub fn preview(&self) -> Vec<u8> {
    let mut preview = [0; PREVIEW_LEN];
    preview[0x00] = 0x01;
    preview[0x01..0x05].copy_from_slice(&self.frames.to_le_bytes());
    preview[0x05] = self.chapter;
    preview[0x06] = self.death_flags & 0x0C;
    preview[0x0B] = self.route;
    preview[0x0C] = self.difficulty;
    preview[0x0D] = u8::from(self.battle_prep);
    write_text(&mut preview[0x0F..0x27], self.avatar_name);
    write_text(&mut preview[0x29..0x49], self.chapter_label);
    write_text(&mut preview[0x49..0xBF], self.chapter_title);
    preview.to_vec()
  }

  /// Writes each block, in the order the game does.
  pub fn blocks(&self) -> Vec<Vec<u8>> {
    vec![
      self.campaign(),
      b"80KL\x01\x02\x03".to_vec(),
      self.map(),
      b"POHS\x06".to_vec(),
      self.units(),
      self.names(),
      self.convoy_items(),
      self.castle.clone(),
    ]
  }

  /// Writes the whole save as an unpacked container.
  pub fn container(&self) -> fedit_compress::Container {
    container(self.preview(), &self.blocks())
  }

  /// Writes the campaign block.
  fn campaign(&self) -> Vec<u8> {
    let mut bytes = b"RESU\x06".to_vec();
    bytes.extend(self.frames.to_le_bytes());
    bytes.extend([0; 4]);
    bytes.push(self.chapter);
    bytes.extend([0; 4]);
    bytes.push(u8::try_from(self.cleared.len()).expect("few chapters"));
    for &(chapter, turns) in &self.cleared {
      let mut record = [0; 0x10];
      record[1] = chapter;
      record[2] = turns;
      bytes.extend(record);
    }
    let mut tail = [0; 0x14E];
    tail[0xE5] = self.death_flags;
    tail[0xEA] = self.difficulty;
    tail[0xEB] = self.route;
    tail[0xEE..0xF2].copy_from_slice(&self.gold.to_le_bytes());
    bytes.extend(tail);
    bytes
  }

  /// Writes the world map block.
  fn map(&self) -> Vec<u8> {
    let mut bytes = b"TOPS\x00".to_vec();
    bytes.extend([0x0C; 0x1B]);
    bytes.push(u8::try_from(self.places.len()).expect("few places"));
    for (index, &(chapter, state)) in (0..).zip(&self.places) {
      bytes.extend([0, index, chapter, state]);
      bytes.extend([0xFF; 0x1D]);
    }
    bytes
  }

  /// Writes the unit block.
  fn units(&self) -> Vec<u8> {
    let mut bytes = b"TINU\x01".to_vec();
    for (kind, units) in &self.groups {
      bytes.push(*kind);
      bytes.push(u8::try_from(units.len()).expect("few units"));
      bytes.extend(units.iter().flat_map(|unit| unit.bytes(*kind == 0)));
    }
    bytes.push(0xFF);
    bytes
  }

  /// Writes the weapon name block.
  fn names(&self) -> Vec<u8> {
    let mut bytes = b"IFER\x00".to_vec();
    bytes.push(u8::try_from(self.weapon_names.len()).expect("few names"));
    for (id, name) in &self.weapon_names {
      bytes.push(*id);
      bytes.extend(name.encode_utf16().flat_map(u16::to_le_bytes));
      bytes.extend([0, 0]);
    }
    bytes
  }

  /// Writes the convoy block.
  fn convoy_items(&self) -> Vec<u8> {
    let mut bytes = b"NART\x00".to_vec();
    let count = u16::try_from(self.convoy.len()).expect("few items");
    bytes.extend(count.to_le_bytes());
    for &(item, name, uses, quantity) in &self.convoy {
      let [low, high] = item.to_le_bytes();
      bytes.extend([0, low, high, name, uses, quantity, 0]);
    }
    bytes
  }
}

/// Joins blocks behind an index that lists them.
pub fn container(
  preview: Vec<u8>,
  blocks: &[Vec<u8>],
) -> fedit_compress::Container {
  let mut payload = b"EDNI".to_vec();
  let mut offset = preview.len() + INDEX_LEN;
  for block in blocks {
    let stored = u32::try_from(offset).expect("small save");
    payload.extend(stored.to_le_bytes());
    offset += block.len();
  }
  payload.resize(INDEX_LEN, 0);
  payload.extend(blocks.iter().flatten());
  fedit_compress::Container {
    kind: fedit_compress::ContainerKind::Slot,
    preview,
    payload,
  }
}

/// Writes the section of an avatar who is good at Strength and bad at Defense,
/// and was born on 25 June.
pub fn avatar(name: &str) -> [u8; 0x2C] {
  let mut section = [0; 0x2C];
  write_text(&mut section[..0x18], name);
  section[0x1A..0x1C].copy_from_slice(&[2, 7]);
  section[0x29..0x2B].copy_from_slice(&[6, 25]);
  section
}

/// Writes UTF-16LE text at the front of a zeroed field.
fn write_text(field: &mut [u8], text: &str) {
  let bytes: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
  field[..bytes.len()].copy_from_slice(&bytes);
}
