//! Builds Echoes chapter saves from scratch.
//!
//! No real save is stored in this repository, so the tests write their own. The
//! offsets are spelled out again here instead of being taken from the crate, so
//! a wrong offset there makes a test fail.

/// Length of the preview header.
pub const PREVIEW_LEN: usize = 0xC0;

/// Length of the block index, padding included.
const INDEX_LEN: usize = 0x84;

/// An item to write.
#[derive(Clone, Copy, Default)]
pub struct Item {
  pub id: u64,
  pub number: u16,
  /// Number of a custom name, or 0 for none.
  pub name: u8,
  pub forge_level: u8,
}

/// Writes an item slot, which can be empty.
fn slot(item: Option<Item>) -> Vec<u8> {
  let Some(item) = item else {
    return vec![2, 0];
  };
  let mut bytes = vec![2, 1];
  bytes.extend(item.number.to_le_bytes());
  let high_number = if item.number >= 400 { 0x08 } else { 0 };
  bytes.extend([item.name, item.forge_level << 4 | high_number]);
  bytes.extend(item.id.to_le_bytes());
  bytes
}

/// A unit to write. Fields left at their default are written as zeros.
#[derive(Clone)]
pub struct Unit {
  pub character: u64,
  pub class: u64,
  pub army: u8,
  pub level: u8,
  pub exp: u8,
  pub gained: [i8; 8],
  pub current_hp: u8,
  pub position: (u8, u8),
  pub learned: Vec<u64>,
  /// Art, then progress.
  pub learning: Vec<(u64, u8)>,
  pub item: Option<Item>,
  pub battles: u16,
  pub victories: u16,
  pub falls: u16,
}

impl Default for Unit {
  fn default() -> Self {
    Self {
      character: 1,
      class: 1,
      army: 1,
      level: 1,
      exp: 0,
      gained: [0; 8],
      current_hp: 0,
      position: (0xFF, 0xFF),
      learned: vec![],
      learning: vec![],
      item: None,
      battles: 0,
      victories: 0,
      falls: 0,
    }
  }
}

impl Unit {
  /// Writes the unit's record.
  fn bytes(&self, is_deployed: bool) -> Vec<u8> {
    let mut main = [0; 0x31];
    main[0x00] = 0x15;
    main[0x01] = self.level;
    main[0x02] = self.exp;
    main[0x03..0x0B].copy_from_slice(&self.character.to_le_bytes());
    main[0x0B..0x13].copy_from_slice(&self.class.to_le_bytes());
    main[0x18..0x20].copy_from_slice(&self.gained.map(i8::cast_unsigned));
    main[0x20] = self.current_hp;
    (main[0x21], main[0x22]) = self.position;
    main[0x2F] = 0xFF;
    let mut bytes = main.to_vec();

    bytes.push(u8::try_from(self.learned.len()).expect("few arts"));
    bytes.extend(self.learned.iter().flat_map(|art| art.to_le_bytes()));
    bytes.extend([0, 0, 1]);
    bytes.push(u8::try_from(self.learning.len()).expect("few arts"));
    for (art, progress) in &self.learning {
      bytes.extend(art.to_le_bytes());
      bytes.push(*progress);
    }
    bytes.extend(slot(self.item));
    bytes.extend(slot(None));

    let mut origin = [0; 0x18];
    origin[0x02] = self.army + 2;
    origin[0x03] = self.army;
    bytes.extend(origin);
    if is_deployed {
      bytes.extend([0xFF; 0x36]);
    }

    let mut record = [0; 0x17];
    record[0x00] = 2;
    record[0x05] = 3;
    record[0x06..0x08].copy_from_slice(&self.battles.to_le_bytes());
    record[0x08..0x0A].copy_from_slice(&self.victories.to_le_bytes());
    record[0x0A..0x0C].copy_from_slice(&self.falls.to_le_bytes());
    bytes.extend(record);
    bytes
  }
}

/// A chapter save to write.
#[derive(Clone)]
pub struct Save {
  pub frames: u32,
  /// Number of script variables.
  pub variables: u16,
  pub difficulty: u8,
  /// Flags, where 0x80 is Casual mode.
  pub flags: u8,
  pub army: u8,
  pub act: u8,
  pub turns: u16,
  pub act_turns: u16,
  pub month: u8,
  pub year: u16,
  /// Shift-JIS labels of the current map.
  pub map_labels: [&'static [u8]; 6],
  /// Item numbers in the list before the money.
  pub listed_items: Vec<u16>,
  /// Gold and silver: joint, then both armies.
  pub marks: [(u16, u16); 3],
  pub player_name: &'static str,
  pub greeting: &'static str,
  /// Kind of group, then its units.
  pub groups: Vec<(u8, Vec<Unit>)>,
  pub convoys: [Vec<Option<Item>>; 2],
  /// ID of a pair, then its rank, points, earlier points and the points for the
  /// next rank.
  pub supports: Vec<(u64, [u8; 4])>,
}

impl Default for Save {
  fn default() -> Self {
    Self {
      frames: 0,
      variables: 0,
      difficulty: 0,
      flags: 0,
      army: 1,
      act: 1,
      turns: 0,
      act_turns: 0,
      month: 0,
      year: 401,
      map_labels: [b""; 6],
      listed_items: vec![],
      marks: [(0, 0); 3],
      player_name: "",
      greeting: "",
      groups: vec![(3, vec![Unit::default()])],
      convoys: [vec![], vec![]],
      supports: vec![],
    }
  }
}

impl Save {
  /// Writes each block, in the order the game does.
  pub fn blocks(&self) -> Vec<Vec<u8>> {
    vec![
      self.campaign(),
      b"TOPS\x09\x05".to_vec(),
      self.units(),
      self.convoy_items(),
      b"IFER\x32\x06".to_vec(),
      self.support_ranks(),
    ]
  }

  /// Writes the preview header.
  pub fn preview(&self) -> Vec<u8> {
    let mut preview = vec![7; PREVIEW_LEN];
    preview[0x05..0x09].copy_from_slice(&self.frames.to_le_bytes());
    preview[0x0A] = self.flags;
    preview[0x0F] = self.difficulty;
    preview[0x10] = u8::from(self.flags & 0x80 == 0);
    preview
  }

  /// Writes the whole save as an unpacked container.
  pub fn container(&self) -> fedit_compress::Container {
    container(self.preview(), &self.blocks())
  }

  /// Writes the campaign block.
  fn campaign(&self) -> Vec<u8> {
    let mut bytes = b"2RSU\x16".to_vec();
    bytes.extend(self.frames.to_le_bytes());
    bytes.extend([9; 5]);
    bytes.extend([0, 0, 0, 0, 1, 0, 8]);
    bytes.extend(self.variables.to_le_bytes());
    for _ in 0..self.variables {
      bytes.extend([0xAB; 13]);
    }

    let mut progress = [0; 0x37];
    progress[0x00] = self.flags;
    progress[0x04] = 4;
    progress[0x05] = self.difficulty;
    progress[0x09] = self.army;
    progress[0x0A] = self.act;
    progress[0x0B..0x0D].copy_from_slice(&self.turns.to_le_bytes());
    progress[0x0E..0x10].copy_from_slice(&self.act_turns.to_le_bytes());
    progress[0x10] = self.month;
    progress[0x11..0x13].copy_from_slice(&self.year.to_le_bytes());
    progress[0x23] = 5;
    bytes.extend(progress);
    for _ in 0..4 {
      bytes.extend([0; 4]);
      bytes.extend([0xCD; 20]);
    }
    for label in self.map_labels {
      bytes.extend(label);
      bytes.push(0);
    }

    bytes.push(0);
    bytes.push(u8::try_from(self.listed_items.len()).expect("few items"));
    bytes.extend(self.listed_items.iter().flat_map(|item| item.to_le_bytes()));
    for (gold, silver) in self.marks {
      bytes.extend(gold.to_le_bytes());
      bytes.extend(silver.to_le_bytes());
    }
    let owner = [0xEF; 16];
    bytes.push(0);
    bytes.extend(owner);
    bytes.extend([5, 0]);
    bytes.extend(owner);
    for text in [self.player_name, self.greeting] {
      bytes.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
      bytes.extend([0, 0]);
    }
    bytes.extend([0x12, 0x7C, 0x7F]);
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

  /// Writes the convoy block.
  fn convoy_items(&self) -> Vec<u8> {
    let mut bytes = b"NART\x01".to_vec();
    for convoy in &self.convoys {
      let count = u16::try_from(convoy.len()).expect("few items");
      bytes.extend(count.to_le_bytes());
      bytes.extend(convoy.iter().copied().flat_map(slot));
    }
    bytes
  }

  /// Writes the support block.
  fn support_ranks(&self) -> Vec<u8> {
    let mut bytes = b"ILER".to_vec();
    let count = u32::try_from(self.supports.len()).expect("few pairs");
    bytes.extend(count.to_le_bytes());
    for (pair, status) in &self.supports {
      bytes.extend(pair.to_le_bytes());
      bytes.extend([0xAC, 0x24, 0x1B, 0]);
      bytes.extend(status);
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
